use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

use indicatif::{MultiProgress, ProgressBar, ProgressStyle};

/// Scanning statistics tracked atomically across threads
#[derive(Debug, Default)]
pub struct ScanningStats {
    pub scanned: AtomicUsize,
    pub with_secrets: AtomicUsize,
    pub warnings: AtomicUsize,
}

impl ScanningStats {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn increment_scanned(&self) {
        self.scanned.fetch_add(1, Ordering::Relaxed);
    }

    pub fn increment_with_secrets(&self) {
        self.with_secrets.fetch_add(1, Ordering::Relaxed);
    }

    pub fn increment_warnings(&self) {
        self.warnings.fetch_add(1, Ordering::Relaxed);
    }

    // Note: binary file filtering now happens during directory walk phase

    pub fn get_counts(&self) -> (usize, usize, usize) {
        (
            self.scanned.load(Ordering::Relaxed),
            self.with_secrets.load(Ordering::Relaxed),
            self.warnings.load(Ordering::Relaxed),
        )
    }
}

/// Enhanced progress reporter with live statistics using indicatif
#[derive(Clone)]
pub struct StatisticsProgressReporter {
    #[allow(dead_code)]
    // Required for indicatif coordination - see https://docs.rs/indicatif/latest/indicatif/struct.MultiProgress.html
    multi_progress: MultiProgress,
    overall_bar: Option<ProgressBar>,
    pub worker_bars: Vec<ProgressBar>,
    stats: Arc<ScanningStats>,
    pub is_parallel: bool,
    worker_counts: Arc<Vec<AtomicUsize>>, // Per-worker file counts
    last_update_time: Arc<AtomicU64>,     // Last update time in milliseconds
    collection_complete: Arc<std::sync::atomic::AtomicBool>, // Track if result collection is done
}

impl StatisticsProgressReporter {
    /// Create a sequential progress reporter with live statistics
    pub fn sequential(total_files: usize) -> Self {
        let multi_progress = MultiProgress::new();

        let style = ProgressStyle::with_template(
            "🔍 [{elapsed_precise}] {bar:40.cyan/blue} {pos:>7}/{len:7} files {spinner} {msg}",
        )
        .unwrap()
        .progress_chars("#>-")
        .tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ");

        let main_bar = multi_progress.add(ProgressBar::new(total_files as u64));
        main_bar.set_style(style);
        // Enable steady_tick for continuous animation even during delays
        main_bar.enable_steady_tick(std::time::Duration::from_millis(100));

        let now_millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        Self {
            multi_progress,
            overall_bar: Some(main_bar),
            worker_bars: Vec::new(),
            stats: Arc::new(ScanningStats::new()),
            is_parallel: false,
            worker_counts: Arc::new(Vec::new()),
            last_update_time: Arc::new(AtomicU64::new(now_millis)),
            collection_complete: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    /// Create a parallel progress reporter with per-worker bars and live statistics
    pub fn parallel(total_files: usize, worker_count: usize) -> Self {
        let multi_progress = MultiProgress::new();
        let mut worker_bars = Vec::new();

        // Simple color scheme that should work in most terminals
        let worker_colors = ["green/black", "blue/black", "red/black", "yellow/black"];

        // Calculate actual maximum files per worker (some workers might get fewer)
        let max_files_per_worker = total_files.div_ceil(worker_count); // Round up division

        // Create worker bars with different colors and styles
        for worker_id in 0..worker_count {
            let color = worker_colors[worker_id % worker_colors.len()];
            let style = ProgressStyle::with_template(&format!(
                "[Scanner {:02}] {{bar:40.{}}} {{pos:>7}}/{{len:7}} {{msg}}",
                worker_id + 1,
                color
            ))
            .unwrap()
            .progress_chars("#>-");

            // Set initial length based on maximum files per worker (will expand dynamically if
            // needed)
            let worker_bar = multi_progress
                .add(ProgressBar::new(max_files_per_worker as u64))
                .with_finish(indicatif::ProgressFinish::Abandon); // Prevent automatic finishing when reaching 100%
            worker_bar.set_style(style);
            // Enable steady_tick for continuous animation even during delays
            worker_bar.enable_steady_tick(std::time::Duration::from_millis(100));
            worker_bars.push(worker_bar);
        }

        // Overall progress bar with bold white styling to stand out - custom percentage on same
        // line
        let overall_style = ProgressStyle::with_template(
            "Overall:\n[{elapsed_precise}] {bar:40.white/black} {pos:>7}/{len:7} {msg}",
        )
        .unwrap()
        .progress_chars("#>-");

        let overall_bar = multi_progress.add(ProgressBar::new(total_files as u64));
        overall_bar.set_style(overall_style);
        // Enable steady_tick for continuous animation even during delays
        overall_bar.enable_steady_tick(std::time::Duration::from_millis(100));

        // Initialize per-worker counters
        let worker_counts: Vec<AtomicUsize> =
            (0..worker_count).map(|_| AtomicUsize::new(0)).collect();

        let now_millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        Self {
            multi_progress,
            overall_bar: Some(overall_bar),
            worker_bars,
            stats: Arc::new(ScanningStats::new()),
            is_parallel: true,
            worker_counts: Arc::new(worker_counts),
            last_update_time: Arc::new(AtomicU64::new(now_millis)),
            collection_complete: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    /// Update worker bar with current file being processed (throttled to ~50ms)
    pub fn update_worker_file(&self, worker_id: usize, _file_path: &str) {
        if let Some(worker_bar) = self.worker_bars.get(worker_id) {
            // Always increment this worker's file count
            if let Some(worker_count) = self.worker_counts.get(worker_id) {
                let current_count = worker_count.fetch_add(1, Ordering::Relaxed) + 1;

                // Throttle UI updates to ~50ms intervals for human eye animation
                let now_millis = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis() as u64;

                let last_update = self.last_update_time.load(Ordering::Relaxed);
                if now_millis.saturating_sub(last_update) >= 50 || current_count.is_multiple_of(100)
                {
                    worker_bar.set_position(current_count as u64);
                    self.last_update_time.store(now_millis, Ordering::Relaxed);
                }
            }

            // No set_message() calls - let built-in spinner animation handle visual feedback
        }
    }

    /// Update overall progress and statistics display (throttled to ~50ms)
    pub fn update_overall(&self, completed: usize, total: usize) {
        if let Some(ref overall_bar) = self.overall_bar {
            // Throttle UI updates to ~50ms intervals
            let now_millis = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;

            let last_update = self.last_update_time.load(Ordering::Relaxed);
            let should_update = now_millis.saturating_sub(last_update) >= 50
                || completed == total
                || completed.is_multiple_of(1000); // Also update every 1000 files

            if should_update {
                // Just use the actual completed count - floor division in percentage will handle
                // the rest
                overall_bar.set_position(completed as u64);

                // Calculate percentage with floor rounding to 2 decimal places
                let percentage = if total > 0 {
                    let ratio = completed as f64 / total as f64;
                    // Floor to 2 decimal places: 99.999% becomes 99.99%
                    (ratio * 100.0 * 100.0).floor() / 100.0
                } else {
                    0.0
                };

                // Update statistics message - show "Finalizing..." during collection
                let (scanned, with_secrets, warnings) = self.stats.get_counts();
                let stats_msg =
                    if completed == total && !self.collection_complete.load(Ordering::Relaxed) {
                        format!(
                            "[{percentage:.2}%] Finalizing results...\n📊 Scanned: {scanned} | \
                             With Secrets: {with_secrets}"
                        )
                    } else {
                        format!(
                            "[{percentage:.2}%]\n📊 Scanned: {scanned} | With Secrets: \
                             {with_secrets} | Warnings: {warnings}"
                        )
                    };
                overall_bar.set_message(stats_msg);

                self.last_update_time.store(now_millis, Ordering::Relaxed);
            }
        }
    }

    /// Get shared statistics for external updates
    pub fn stats(&self) -> Arc<ScanningStats> {
        self.stats.clone()
    }

    /// Mark a specific scanner as completed (called when scanner thread finishes)
    #[allow(dead_code)] // Currently unused but may be needed for future optimizations
    pub fn mark_scanner_complete(&self, worker_id: usize) {
        if let Some(worker_bar) = self.worker_bars.get(worker_id)
            && let Some(worker_count) = self.worker_counts.get(worker_id)
        {
            let final_count = worker_count.load(Ordering::Relaxed);
            // Set the length to match the final count so progress shows 100%
            worker_bar.set_length(final_count as u64);
            worker_bar.set_position(final_count as u64);
            worker_bar.set_message("✓".to_string()); // Show completion marker
            // DO NOT call finish() - keep the bar visible
        }
    }

    /// Mark collection as complete and update final message
    pub fn mark_collection_complete(&self, _total: usize) {
        self.collection_complete.store(true, Ordering::Relaxed);

        // Update final message keeping the same format as normal updates
        if let Some(ref overall_bar) = self.overall_bar {
            let (scanned, with_secrets, warnings) = self.stats.get_counts();
            let final_msg = format!(
                "[100.00%]\n📊 Scanned: {scanned} | With Secrets: {with_secrets} | Warnings: \
                 {warnings}"
            );
            overall_bar.set_message(final_msg);
        }
    }

    /// Finish all progress bars properly but keep them visible
    pub fn finish(&self) {
        // Scanner bars are set to Abandon finish behavior, so they stay visible automatically
        // Just add completion markers for active scanners
        for (worker_id, worker_bar) in self.worker_bars.iter().enumerate() {
            if let Some(worker_count) = self.worker_counts.get(worker_id) {
                let final_count = worker_count.load(Ordering::Relaxed);
                if final_count > 0 {
                    // Set final length and position for 100% display
                    worker_bar.set_length(final_count as u64);
                    worker_bar.set_position(final_count as u64);
                    worker_bar.set_message("✓".to_string()); // Show completion marker
                }
                // Unused scanners (final_count == 0) will show 0/max naturally
            }
        }

        // Finish overall bar only
        if let Some(ref overall_bar) = self.overall_bar {
            overall_bar.finish();
        }

        // DON'T clear the multi-progress display - keep it visible
    }
}

/// Factory functions for common progress reporters
pub mod factories {
    use super::*;

    /// Create an enhanced statistics progress reporter for sequential scanning
    pub fn enhanced_sequential_reporter(total_files: usize) -> StatisticsProgressReporter {
        StatisticsProgressReporter::sequential(total_files)
    }

    /// Create an enhanced statistics progress reporter for parallel scanning
    pub fn enhanced_parallel_reporter(
        total_files: usize,
        worker_count: usize,
    ) -> StatisticsProgressReporter {
        StatisticsProgressReporter::parallel(total_files, worker_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_statistics_progress_reporter_sequential() {
        let reporter = StatisticsProgressReporter::sequential(100);

        // Test basic functionality
        reporter.update_overall(50, 100);
        reporter.finish();
    }

    #[test]
    fn test_statistics_progress_reporter_parallel() {
        let reporter = StatisticsProgressReporter::parallel(100, 4);

        // Test worker updates
        reporter.update_worker_file(0, "/test/file.rs");
        reporter.update_overall(50, 100);
        reporter.finish();
    }

    #[test]
    fn test_factory_functions() {
        let _sequential = factories::enhanced_sequential_reporter(100);
        let _parallel = factories::enhanced_parallel_reporter(100, 4);
    }
}
