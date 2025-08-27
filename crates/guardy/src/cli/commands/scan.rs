use std::path::PathBuf;

use anyhow::Result;
use clap::Args;
use serde::Serialize;

use crate::scan::{Scanner, types::ScanMode};

#[derive(Args, Clone, Serialize)]
pub struct ScanArgs {
    /// Files or directories to scan
    #[arg(value_name = "PATH")]
    pub paths: Vec<PathBuf>,

    /// Scan all files (including binary files)
    #[arg(long)]
    pub include_binary: Option<bool>,

    /// Maximum file size to scan in MB
    #[arg(long)]
    pub max_file_size: Option<usize>,

    /// Show statistics after scanning
    #[arg(long)]
    pub stats: bool,

    /// Follow symbolic links
    #[arg(long)]
    pub follow_symlinks: Option<bool>,

    /// Disable entropy analysis (faster but less accurate)
    #[arg(long)]
    pub no_entropy: Option<bool>,

    /// Set entropy threshold (default: 0.00001)
    #[arg(long)]
    pub entropy_threshold: Option<f64>,

    /// Additional patterns to ignore (regex)
    #[arg(long, value_delimiter = ',')]
    pub ignore_patterns: Vec<String>,

    /// Additional paths to ignore (glob patterns)
    #[arg(long, value_delimiter = ',')]
    pub ignore_paths: Vec<String>,

    /// Additional comment patterns to ignore
    #[arg(long, value_delimiter = ',')]
    pub ignore_comments: Vec<String>,

    /// Custom secret patterns to add (regex)
    #[arg(long, value_delimiter = ',')]
    pub custom_patterns: Vec<String>,

    /// Output format
    #[arg(long, default_value = "text")]
    pub format: OutputFormat,

    /// Only count matches, don't show details
    #[arg(long)]
    pub count_only: Option<bool>,

    /// Show matched text content (potentially sensitive)
    #[arg(long)]
    pub show_content: Option<bool>,

    /// Show detailed finding information (gitleaks-style format)
    #[arg(long)]
    pub show: Option<bool>,

    /// Show actual secret values (use with caution - very sensitive)
    #[arg(long)]
    pub sensitive: Option<bool>,

    /// Generate reports in specified formats (comma-separated filenames)
    /// Examples: --report=results.json, --report=results.json,report.html
    #[arg(long)]
    pub report: Option<String>,

    /// List all available secret detection patterns and exit
    #[arg(long)]
    pub list_patterns: Option<bool>,

    /// Processing mode: auto (smart default), parallel, or sequential
    #[arg(long, value_enum)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<ScanMode>,

    /// Enable TTY progress bars (default: true, use --tty=false to disable)
    #[arg(long)]
    pub tty: Option<bool>,
}

#[derive(Clone, Debug, clap::ValueEnum, serde::Serialize)]
pub enum OutputFormat {
    /// Human-readable text output
    Text,
    /// JSON format
    Json,
    /// CSV format
    Csv,
    /// Simple list of files with secrets
    Files,
}

pub async fn execute(args: ScanArgs, verbose_level: u8) -> Result<()> {
    let scanner = Scanner::new()?;
    let stats = scanner.scan(&args.paths)?;

    // Show summary stats based on verbosity level
    match verbose_level {
        0 => {}, // No extra output for default level
        1 => {
            // Basic summary
            println!(
                "\n📊 Files: {} scanned, {} matches found",
                stats.files_scanned, stats.total_matches
            );
        },
        _ => {
            // Detailed summary for -vv and above
            println!("\n📊 Detailed Scan Summary:");
            println!("  Files scanned: {}", stats.files_scanned);
            println!("  Files skipped: {}", stats.files_skipped);
            println!("  Processing errors: {}", stats.processing_errors);
            println!("  Total matches: {}", stats.total_matches);
            println!("  Duration: {}ms", stats.scan_duration_ms);
        },
    }

    Ok(())
}
