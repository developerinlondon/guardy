//! Path-based filtering using globset for efficient pattern matching

use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use anyhow::Result;
use globset::{Glob, GlobSet, GlobSetBuilder};
use smallvec::SmallVec;

use crate::scan::filters::{Filter, FilterDecision};

/// Filter based on path patterns and gitignore
/// Uses globset for O(n) matching where n is the number of patterns
#[derive(Clone)]
pub struct PathFilter {
    /// Compiled glob patterns for efficient matching
    ignore_set: Arc<GlobSet>,
    /// Original patterns for debugging and stats
    patterns: Arc<Vec<String>>,
    /// Usage statistics per pattern (atomic for thread safety)
    pattern_usage: Arc<Vec<AtomicUsize>>,
    /// Running total of all pattern usage (atomic for live stats)
    total_usage: Arc<AtomicUsize>,
    /// Running count of patterns that have been used (atomic for live stats)
    active_patterns_count: Arc<AtomicUsize>,
}

impl PathFilter {
    /// Create a new path filter with the given ignore patterns
    pub fn new(ignore_patterns: Arc<Vec<String>>) -> Self {
        let mut builder = GlobSetBuilder::new();

        // Add each pattern to the glob set
        for pattern in ignore_patterns.iter() {
            // Handle both glob patterns and simple directory names
            let glob_pattern = if pattern.contains('*') || pattern.contains('?') {
                pattern.clone()
            } else {
                // Convert directory name to glob pattern
                format!("**/{}", pattern.trim_matches('/'))
            };

            if let Ok(glob) = Glob::new(&glob_pattern) {
                builder.add(glob);
            } else {
                tracing::warn!("Invalid glob pattern: {}", pattern);
            }
        }

        let ignore_set = builder.build().unwrap_or_else(|e| {
            tracing::error!("Failed to build glob set: {}", e);
            GlobSet::empty()
        });

        // Initialize usage counters for each pattern
        let pattern_usage: Vec<AtomicUsize> = (0..ignore_patterns.len())
            .map(|_| AtomicUsize::new(0))
            .collect();

        tracing::debug!(
            "[PathFilter] Initialized with {} patterns",
            ignore_patterns.len()
        );

        Self {
            ignore_set: Arc::new(ignore_set),
            patterns: ignore_patterns,
            pattern_usage: Arc::new(pattern_usage),
            total_usage: Arc::new(AtomicUsize::new(0)),
            active_patterns_count: Arc::new(AtomicUsize::new(0)),
        }
    }

}

impl Filter for PathFilter {
    type Input = Path;
    type Output = FilterDecision;

    fn filter(&self, path: &Path) -> Result<FilterDecision> {
        // Check if path matches any ignore pattern and get which ones
        let matches: Vec<_> = self.ignore_set.matches(path);
        if !matches.is_empty() {
            // Increment usage counter for each matching pattern (atomic, thread-safe)
            for match_idx in &matches {
                if let Some(counter) = self.pattern_usage.get(*match_idx) {
                    let prev_count = counter.fetch_add(1, Ordering::Relaxed);
                    
                    // Update running totals
                    self.total_usage.fetch_add(1, Ordering::Relaxed);
                    
                    // If this is the first use of this pattern, increment active patterns count
                    if prev_count == 0 {
                        self.active_patterns_count.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }

            return Ok(FilterDecision::Skip("matched ignore pattern"));
        }

        // All directory filtering is now handled by globset patterns above

        Ok(FilterDecision::Process)
    }

    fn name(&self) -> &'static str {
        "PathFilter"
    }

    fn get_stats(&self) -> SmallVec<[(String, String); 8]> {
        let mut stats = SmallVec::new();
        
        // Use O(1) running totals for efficiency (no iteration needed!)
        let total_usage = self.total_usage.load(Ordering::Relaxed);
        let active_patterns = self.active_patterns_count.load(Ordering::Relaxed);

        // Build summary stats using efficient running totals
        stats.push(("Total patterns".to_string(), self.patterns.len().to_string()));
        stats.push(("Active patterns".to_string(), active_patterns.to_string()));
        stats.push(("Total usage".to_string(), total_usage.to_string()));
        
        // Only iterate for detailed pattern breakdown if there are active patterns
        if active_patterns > 0 {
            for (pattern, counter) in self.patterns.iter().zip(self.pattern_usage.iter()) {
                let count = counter.load(Ordering::Relaxed);
                if count > 0 {
                    stats.push((format!("Pattern: {pattern}"), count.to_string()));
                }
            }
        }

        stats
    }
}
