use std::time::Duration;

use anyhow::Result;

use super::{ReportData, ReportFormat, ReportGenerator};
use crate::{
    cli::output,
    scan::types::{SecretMatch, Warning},
};

/// Generate reports based on comma-separated filenames with format detection
pub fn generate(
    matches: &[&SecretMatch],
    warnings: &[&Warning],
    total_files: usize,
    total_skipped: usize,
    elapsed: Duration,
    report_files: &str,
) -> Result<()> {
    let current_dir = std::env::current_dir()?;
    let filenames: Vec<&str> = report_files.split(',').map(|s| s.trim()).collect();

    for filename in filenames {
        if filename.is_empty() {
            continue;
        }

        // Determine format based on file extension
        let format = if filename.ends_with(".json") {
            ReportFormat::Json
        } else if filename.ends_with(".html") {
            ReportFormat::Html
        } else if filename.ends_with(".txt") {
            ReportFormat::Text
        } else if filename.ends_with(".csv") {
            ReportFormat::Csv
        } else {
            // Default to JSON if no extension or unknown extension
            ReportFormat::Json
        };

        // Generate report with custom filename
        let report_data = ReportData {
            matches,
            warnings,
            total_files,
            total_skipped,
            elapsed,
        };

        let report_path =
            ReportGenerator::generate_custom_report(&report_data, &current_dir, format, filename)?;

        output::styled!(
            "{} Report saved to: {}",
            ("📄", "info_symbol"),
            (report_path.display().to_string(), "file_path")
        );
    }

    Ok(())
}
