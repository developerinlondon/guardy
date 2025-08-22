use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use anyhow::Result;
use crossbeam::channel::{Receiver, Sender, bounded};

/// Generic parallel execution framework for processing work items
/// This framework can be used by any module that needs parallel processing
pub struct ParallelExecutor<T, R> {
    max_workers: usize,
    buffer_size: usize,
    _phantom: std::marker::PhantomData<(T, R)>,
}

/// Chunk of results from a worker to reduce channel traffic
#[derive(Debug)]
struct ResultChunk<R> {
    results: Vec<R>,
}

/// Context for worker threads to avoid too many function parameters
struct WorkerContext<T, R, F, P> {
    worker_id: usize,
    work_rx: Receiver<T>,
    result_tx: Sender<ResultChunk<R>>,
    progress_counter: Arc<AtomicUsize>,
    total_items: usize,
    processor: Arc<F>,
    progress_reporter: Option<Arc<P>>,
}

impl<T, R> ParallelExecutor<T, R>
where
    T: Send + Sync + 'static,
    R: Send + Sync + 'static,
{
    pub fn new(max_workers: usize) -> Self {
        // Calculate buffer size using configurable multiplier
        let multiplier = crate::config::CONFIG.scanner.channel_buffer_multiplier as usize;
        let buffer_size = (max_workers * multiplier).max(64); // Minimum 64 slots

        Self {
            max_workers,
            buffer_size,
            _phantom: std::marker::PhantomData,
        }
    }

    /// Execute work items in parallel using optimized chunked distribution
    ///
    /// This method pre-distributes work into balanced chunks to reduce contention
    /// and provide better load balancing compared to the simple producer-consumer pattern.
    pub fn execute<F, P>(
        &self,
        work_items: Vec<T>,
        processor: F,
        progress_reporter: Option<P>,
    ) -> Result<Vec<R>>
    where
        F: Fn(&T, usize) -> R + Send + Sync + 'static, // Add worker_id parameter
        P: Fn(usize, usize, usize) + Send + Sync + 'static, // (current, total, worker_id)
    {
        if work_items.is_empty() {
            return Ok(Vec::new());
        }

        let actual_workers = std::cmp::min(self.max_workers, work_items.len());
        let (work_tx, work_rx): (Sender<T>, Receiver<T>) = bounded(self.buffer_size);
        let (result_tx, result_rx): (Sender<ResultChunk<R>>, Receiver<ResultChunk<R>>) =
            bounded(self.buffer_size);

        let progress_counter = Arc::new(AtomicUsize::new(0));
        let total_items = work_items.len();

        // Wrap processor and progress_reporter in Arc for sharing
        let processor = Arc::new(processor);
        let progress_reporter = progress_reporter.map(Arc::new);

        // Get stack size from config (convert MB to bytes)
        let stack_size_bytes = crate::config::CONFIG.scanner.stack_size_mb as usize * 1024 * 1024;

        // Use crossbeam::thread::scope with custom stack size
        tracing::debug!("Starting crossbeam scope with {} workers", actual_workers);
        let scope_start_time = std::time::Instant::now();
        let scope_result = crossbeam::thread::scope(|s| -> Result<Vec<R>> {
            // Spawn worker threads with custom stack size
            for worker_id in 0..actual_workers {
                let ctx = WorkerContext {
                    worker_id,
                    work_rx: work_rx.clone(),
                    result_tx: result_tx.clone(),
                    progress_counter: progress_counter.clone(),
                    total_items,
                    processor: processor.clone(),
                    progress_reporter: progress_reporter.clone(),
                };

                s.builder()
                    .name(format!("scanner-{worker_id:02}"))
                    .stack_size(stack_size_bytes)
                    .spawn(move |_| self.worker_thread(ctx))
                    .map_err(|e| {
                        anyhow::anyhow!("Failed to spawn scanner thread {}: {}", worker_id, e)
                    })?;
            }

            // Producer thread: send work to workers (also with custom stack size)
            let work_tx_clone = work_tx.clone();
            s.builder()
                .name("guardy-producer".to_string())
                .stack_size(stack_size_bytes)
                .spawn(move |_| {
                    for work_item in work_items {
                        if work_tx_clone.send(work_item).is_err() {
                            break; // Workers dropped
                        }
                    }
                })
                .map_err(|e| anyhow::anyhow!("Failed to spawn producer thread: {}", e))?;

            // Drop senders so receivers know when work is done
            drop(work_tx);
            drop(result_tx);

            // Collector: gather results
            tracing::debug!("Starting result collection for {} items", total_items);
            let collection_start = std::time::Instant::now();
            let results = self.collect_results(result_rx, total_items);
            let collection_time = collection_start.elapsed();
            tracing::debug!(
                "Finished result collection in {:.3}s, got {} results",
                collection_time.as_secs_f64(),
                results.len()
            );

            // Channels already dropped at lines 118-119, preparing for thread cleanup
            tracing::debug!("Channels dropped, preparing for thread cleanup");
            Ok(results)
        });
        let scope_total_time = scope_start_time.elapsed();

        tracing::debug!(
            "Crossbeam scope exited after {:.3}s total, starting cleanup",
            scope_total_time.as_secs_f64()
        );
        let cleanup_start = std::time::Instant::now();
        let scope_result = scope_result
            .map_err(|_| anyhow::anyhow!("Thread panic occurred during parallel execution"))?;
        let cleanup_time = cleanup_start.elapsed();
        tracing::debug!(
            "Crossbeam cleanup completed in {:.3}s",
            cleanup_time.as_secs_f64()
        );
        scope_result
    }

    fn worker_thread<F, P>(&self, ctx: WorkerContext<T, R, F, P>)
    where
        F: Fn(&T, usize) -> R, // Add worker_id parameter
        P: Fn(usize, usize, usize),
    {
        let chunk_size = crate::config::CONFIG.scanner.result_chunk_size;
        let mut chunk = Vec::with_capacity(chunk_size);

        while let Ok(work_item) = ctx.work_rx.recv() {
            let result = (ctx.processor)(&work_item, ctx.worker_id); // Pass worker_id
            chunk.push(result);

            // Send chunk when it's full
            if chunk.len() >= chunk_size {
                let chunk_to_send = ResultChunk {
                    results: std::mem::replace(&mut chunk, Vec::with_capacity(chunk_size)),
                };

                if ctx.result_tx.send(chunk_to_send).is_err() {
                    break; // Receiver dropped
                }
            }

            // Update progress (now throttled inside progress reporter)
            let current = ctx.progress_counter.fetch_add(1, Ordering::Relaxed) + 1;
            if let Some(ref reporter) = ctx.progress_reporter {
                // Call reporter every time - throttling now handled inside progress reporter
                reporter(current, ctx.total_items, ctx.worker_id);
            }
        }

        // Send any remaining results in final chunk
        if !chunk.is_empty() {
            let final_chunk = ResultChunk { results: chunk };

            let _ = ctx.result_tx.send(final_chunk); // Ignore errors on final send
        }
    }

    fn collect_results(&self, result_rx: Receiver<ResultChunk<R>>, total_items: usize) -> Vec<R> {
        let mut results = Vec::with_capacity(total_items);
        let mut items_processed = 0;
        let mut chunks_received = 0;

        // Use blocking recv() for maximum speed - now collecting chunks instead of individual
        // results
        while items_processed < total_items {
            match result_rx.recv() {
                Ok(chunk) => {
                    let chunk_size = chunk.results.len();
                    results.extend(chunk.results);
                    items_processed += chunk_size;
                    chunks_received += 1;

                    // Debug log chunk reception for performance monitoring
                    if chunks_received % 20 == 0 || items_processed >= total_items {
                        tracing::debug!(
                            "Collection progress: received {} chunks, {}/{} items ({:.1}%)",
                            chunks_received,
                            items_processed,
                            total_items,
                            (items_processed as f64 / total_items as f64) * 100.0
                        );
                    }
                },
                Err(_) => {
                    tracing::debug!(
                        "Collection ended: channel disconnected with {}/{} items from {} chunks",
                        items_processed,
                        total_items,
                        chunks_received
                    );
                    // All senders dropped - we're done
                    break;
                },
            }
        }

        tracing::debug!(
            "Collection complete: received {} items in {} chunks",
            results.len(),
            chunks_received
        );
        results
    }
}

/// Sequential execution strategy for comparison/fallback
pub struct SequentialExecutor;

impl SequentialExecutor {
    pub fn execute<T, R, F, P>(
        work_items: Vec<T>,
        processor: F,
        progress_reporter: Option<P>,
    ) -> Vec<R>
    where
        F: Fn(&T, usize) -> R,      // Add worker_id parameter
        P: Fn(usize, usize, usize), // (current, total, worker_id)
    {
        let total_items = work_items.len();
        let mut results = Vec::with_capacity(total_items);

        for (index, work_item) in work_items.iter().enumerate() {
            let result = processor(work_item, 0); // Sequential uses worker_id 0
            results.push(result);

            // Show progress
            let current = index + 1;
            if let Some(reporter) = &progress_reporter
                && (current.is_multiple_of(5) || current == total_items)
            {
                reporter(current, total_items, 0); // worker_id = 0 for sequential
            }
        }

        results
    }
}

/// Execution strategy enum for choosing between parallel and sequential
#[derive(Debug, Clone)]
pub enum ExecutionStrategy {
    Sequential,
    Parallel { workers: usize },
}

impl ExecutionStrategy {
    pub fn execute<T, R, F, P>(
        &self,
        work_items: Vec<T>,
        processor: F,
        progress_reporter: Option<P>,
    ) -> Result<Vec<R>>
    where
        T: Send + Sync + 'static,
        R: Send + Sync + 'static,
        F: Fn(&T, usize) -> R + Send + Sync + 'static, // Add worker_id parameter
        P: Fn(usize, usize, usize) + Send + Sync + 'static,
    {
        match self {
            ExecutionStrategy::Sequential => Ok(SequentialExecutor::execute(
                work_items,
                processor,
                progress_reporter,
            )),
            ExecutionStrategy::Parallel { workers } => {
                let executor = ParallelExecutor::new(*workers);
                executor.execute(work_items, processor, progress_reporter)
            },
        }
    }

    /// Calculate optimal workers based on available system resources and configuration limits
    ///
    /// This method implements **resource-aware worker calculation** that respects system
    /// capabilities and user configuration without any domain-specific knowledge.
    ///
    /// # Parameters
    /// - `max_threads_config`: User-specified maximum threads (0 = no limit)
    /// - `thread_percentage`: Percentage of CPU cores to utilize (e.g., 75 for 75%)
    ///
    /// # Returns
    /// Maximum number of workers that can be used based on system resources and configuration
    ///
    /// # Algorithm
    /// ```text
    /// 1. Detect available CPU cores: num_cpus::get()
    /// 2. Apply percentage: cores * thread_percentage / 100
    /// 3. Apply config limit: min(max_threads_config, percentage_result) if max_threads_config > 0
    /// 4. Ensure minimum: max(1, final_result)
    /// ```
    ///
    /// # Examples
    /// ```rust
    /// use guardy::parallel::ExecutionStrategy;
    ///
    /// // These examples show the calculation logic but results depend on actual system
    /// let workers = ExecutionStrategy::calculate_optimal_workers(0, 75);
    /// assert!(workers >= 1); // Always at least 1 worker
    ///
    /// let workers = ExecutionStrategy::calculate_optimal_workers(8, 75);
    /// assert!(workers <= 8); // Respects max limit
    ///
    /// let workers = ExecutionStrategy::calculate_optimal_workers(0, 50);
    /// assert!(workers >= 1); // Always at least 1 worker
    /// ```
    ///
    /// # Design Principle
    /// This method focuses solely on **system resources** and **user preferences**.
    /// It does NOT consider:
    /// - Workload characteristics (file counts, task types)
    /// - Domain-specific optimization
    /// - Application logic
    ///
    /// Domain-specific adaptations should be handled by the calling module.
    pub fn calculate_optimal_workers(max_threads_config: u16, thread_percentage: u8) -> usize {
        let available_cores = num_cpus::get();

        // Calculate workers based on percentage of available cores
        let workers_by_percentage =
            std::cmp::max(1, (available_cores * thread_percentage as usize) / 100);

        // Apply config limit if specified (0 means use percentage calculation only)
        if max_threads_config > 0 {
            std::cmp::min(max_threads_config as usize, workers_by_percentage)
        } else {
            workers_by_percentage
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sequential_executor() {
        let work_items = vec![1, 2, 3, 4, 5];
        let results = SequentialExecutor::execute(
            work_items,
            |x, _worker_id| x * 2,
            None::<fn(usize, usize, usize)>,
        );
        assert_eq!(results, vec![2, 4, 6, 8, 10]);
    }

    #[test]
    fn test_parallel_executor() {
        let executor = ParallelExecutor::new(2);
        let work_items = vec![1, 2, 3, 4, 5];
        let results = executor
            .execute(
                work_items,
                |x, _worker_id| x * 2,
                None::<fn(usize, usize, usize)>,
            )
            .unwrap();

        // Results may be in different order due to parallel execution
        let mut sorted_results = results;
        sorted_results.sort();
        assert_eq!(sorted_results, vec![2, 4, 6, 8, 10]);
    }

    #[test]
    fn test_execution_strategy() {
        let work_items = vec![1, 2, 3];

        // Test sequential strategy
        let sequential = ExecutionStrategy::Sequential;
        let seq_results = sequential
            .execute(
                work_items.clone(),
                |x, _worker_id| x * 3,
                None::<fn(usize, usize, usize)>,
            )
            .unwrap();
        assert_eq!(seq_results, vec![3, 6, 9]);

        // Test parallel strategy
        let parallel = ExecutionStrategy::Parallel { workers: 2 };
        let par_results = parallel
            .execute(
                work_items,
                |x, _worker_id| x * 3,
                None::<fn(usize, usize, usize)>,
            )
            .unwrap();
        let mut sorted_par_results = par_results;
        sorted_par_results.sort();
        assert_eq!(sorted_par_results, vec![3, 6, 9]);
    }

    #[test]
    fn test_strategy_selection() {
        // Test manual strategy creation (replacing auto function tests)
        let sequential = ExecutionStrategy::Sequential;
        assert!(matches!(sequential, ExecutionStrategy::Sequential));

        let parallel = ExecutionStrategy::Parallel { workers: 8 };
        assert!(matches!(parallel, ExecutionStrategy::Parallel { .. }));

        // Verify worker count extraction
        if let ExecutionStrategy::Parallel { workers } = parallel {
            assert_eq!(workers, 8);
        }
    }
}
