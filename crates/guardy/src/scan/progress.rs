//! Live progress display for scanning operations

use std::time::Duration;
use std::thread;

use indicatif::{ProgressBar, ProgressStyle};

/// Creates and manages a live progress display for scanning
pub struct ProgressDisplay {
    progress_bar: ProgressBar,
}

impl ProgressDisplay {
    /// Create a new progress display
    pub fn new(show_progress: bool) -> Self {
        let progress_bar = if show_progress {
            let pb = ProgressBar::new_spinner();
            pb.set_style(
                ProgressStyle::default_spinner()
                    .template("📊 Scanning... [{elapsed}] {msg}")
                    .expect("Invalid template")
            );
            pb
        } else {
            ProgressBar::hidden()
        };

        Self {
            progress_bar,
        }
    }

    /// Start the background progress updating thread
    pub fn start_background_updates(&self) -> thread::JoinHandle<()> {
        let pb = self.progress_bar.clone();
        
        thread::spawn(move || {
            while !pb.is_finished() {
                let (files_processed, binary_filtered, size_filtered, path_filtered, processing_failed, matches_found) = 
                    super::counters::get_counts();
                
                let total_skipped = binary_filtered + size_filtered + path_filtered;
                
                let message = format!(
                    "Files: {files_processed} scanned | {total_skipped} skipped ({binary_filtered} binary, {size_filtered} size, {path_filtered} path) | {processing_failed} errors | 🔍 {matches_found} matches"
                );
                
                pb.set_message(message);
                pb.tick();
                
                thread::sleep(Duration::from_millis(100)); // Update every 100ms
            }
        })
    }

    /// Finish the progress display and show final stats
    pub fn finish(&self, stats: &super::types::ScanStats) {
        let duration = std::time::Duration::from_millis(stats.scan_duration_ms);
        let formatted_time = crate::shared::time::format_time(duration);
        
        let message = format!(
            "✅ Completed: {} files scanned, {} skipped, {} matches found in {}",
            stats.files_scanned,
            stats.files_skipped,
            stats.total_matches,
            formatted_time
        );
        
        self.progress_bar.finish_with_message(message);
    }

}