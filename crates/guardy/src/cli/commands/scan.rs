use std::{path::PathBuf, time::Instant};

use anyhow::Result;
use clap::Args;
use serde::Serialize;

use crate::{
    cli::output,
    config::CONFIG,
    scan::{
        Scanner,
        types::{ScanMode, ScanResult, ScanStats, SecretMatch, Warning},
    },
    shared::time::format_time,
};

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
    // CONFIG not needed here - Scanner uses it directly
    use regex::Regex;

    use crate::scan::static_data::patterns::get_pattern_library;

    let total_start = Instant::now();

    // Get the global pattern library
    let pattern_lib_start = Instant::now();
    let pattern_lib = get_pattern_library();
    let pattern_lib_duration = pattern_lib_start.elapsed();
    tracing::info!(
        "⏱️  Pattern library initialization: {}",
        format_time(pattern_lib_duration)
    );

    // Handle --list-patterns flag
    if args.list_patterns.unwrap_or(false) {
        output::styled!(
            "{} Available Secret Detection Patterns ({} total):",
            ("📋", "info_symbol"),
            (pattern_lib.count().to_string(), "property")
        );
        println!();

        for pattern in pattern_lib.patterns() {
            if verbose_level > 0 {
                output::styled!(
                    "📋 {} - {}",
                    (pattern.name.clone(), "property"),
                    (pattern.description.clone(), "symbol")
                );
            } else {
                output::styled!("  - {}", (pattern.name.clone(), "property"));
            }
        }
        return Ok(());
    }

    // Validate custom patterns (but don't add them here - they're handled by the scanner config)
    let custom_pattern_start = Instant::now();
    for custom_pattern in &args.custom_patterns {
        if let Err(e) = Regex::new(custom_pattern) {
            output::styled!(
                "{} Invalid custom pattern '{}': {}",
                ("⚠️", "warning_symbol"),
                (custom_pattern, "property"),
                (e.to_string(), "error")
            );
        }
    }
    let custom_pattern_duration = custom_pattern_start.elapsed();
    if !args.custom_patterns.is_empty() {
        tracing::info!(
            "⏱️  Custom pattern validation: {}",
            format_time(custom_pattern_duration)
        );
    }

    // Create scanner using global GUARDY_CONFIG (includes CLI overrides)
    let config_start = Instant::now();
    let scanner_create_start = Instant::now();
    let scanner = Scanner::new()?;
    let config_duration = config_start.elapsed();
    tracing::info!(
        "⏱️  Configuration loading: {}",
        format_time(config_duration)
    );
    let scanner_create_duration = scanner_create_start.elapsed();
    tracing::info!(
        "⏱️  Scanner creation: {}",
        format_time(scanner_create_duration)
    );

    let total_startup_duration = total_start.elapsed();
    tracing::info!(
        "⏱️  Total startup time: {}",
        format_time(total_startup_duration)
    );

    // Debug output for integration tests to verify configuration
    tracing::debug!(
        "Scanner config check: show={}, sensitive={}",
        CONFIG.scanner.show,
        CONFIG.scanner.sensitive
    );

    println!(); // Add spacing before user-facing messages
    output::styled!("{} Starting security scan...", ("ℹ", "info_symbol"));
    let start_time = Instant::now();

    // Determine paths to scan
    let scan_paths = if args.paths.is_empty() {
        // Default to current directory
        vec![PathBuf::from(".")]
    } else {
        args.paths.clone()
    };

    // Scan all paths and collect detailed results
    let mut all_scan_results = Vec::new();

    for path in &scan_paths {
        if path.is_file() {
            let matches = scanner.scan_file(path)?;
            // Note: If scan_file() returns, the file was processed (binary filtering is internal)
            // For individual file scanning, we assume all files that don't error were processed
            // This is a limitation - ideally scan_file() would return processing status

            all_scan_results.push(ScanResult {
                matches,
                stats: ScanStats {
                    files_scanned: 1, // Single file was processed
                    files_skipped: 0, // No skipping at this level
                    total_matches: 0, // Will be updated below
                    scan_duration_ms: 0,
                },
                warnings: Vec::new(),
            });
        } else if path.is_dir() {
            let scan_result = scanner.scan_directory(path, None)?;
            all_scan_results.push(scan_result);
        } else {
            output::styled!(
                "{} Path not found: {}",
                ("⚠️", "warning_symbol"),
                (path.display().to_string(), "file_path")
            );
        }
    }

    let elapsed = start_time.elapsed();

    // Create iterator over all matches (no collection - saves memory)
    let all_matches = all_scan_results
        .iter()
        .flat_map(|r| r.matches.iter());
    let total_files: usize = all_scan_results.iter().map(|r| r.stats.files_scanned).sum();
    let total_skipped: usize = all_scan_results.iter().map(|r| r.stats.files_skipped).sum();

    // Handle count-only mode
    if args.count_only.unwrap_or(false) {
        let count = all_matches.count();
        println!("{}", count);
        if count > 0 {
            std::process::exit(1);
        }
        return Ok(());
    }

    // Collect all warnings for all output formats
    let all_warnings: Vec<_> = all_scan_results
        .iter()
        .flat_map(|r| r.warnings.iter())
        .collect();

    // Check if we have any matches for exit code (before consuming iterator)
    let has_matches = all_scan_results
        .iter()
        .any(|r| !r.matches.is_empty());

    // Handle different output formats (recreate iterator for each use)
    match args.format {
        OutputFormat::Json => {
            let matches: Vec<_> = all_scan_results
                .iter()
                .flat_map(|r| r.matches.iter())
                .collect();
            print_json_results(
                &matches,
                total_files,
                total_skipped,
                elapsed,
                &all_warnings,
            )?;
        },
        OutputFormat::Csv => {
            let matches: Vec<_> = all_scan_results
                .iter()
                .flat_map(|r| r.matches.iter())
                .collect();
            print_csv_results(&matches)?;
        },
        OutputFormat::Files => {
            let matches: Vec<_> = all_scan_results
                .iter()
                .flat_map(|r| r.matches.iter())
                .collect();
            print_files_only(&matches);
        },
        OutputFormat::Text => {
            let matches: Vec<_> = all_scan_results
                .iter()
                .flat_map(|r| r.matches.iter())
                .collect();
            print_text_results(
                &matches,
                total_files,
                total_skipped,
                elapsed,
                &args,
                verbose_level,
                &all_warnings,
            )?;
        },
    }

    // Exit with error code if secrets found
    if has_matches {
        std::process::exit(1);
    }

    Ok(())
}

/// Truncate long lines for display to prevent overwhelming output from minified files
fn truncate_line_for_display(line: &str, max_length: usize) -> String {
    let trimmed = line.trim();
    if trimmed.len() <= max_length {
        trimmed.to_string()
    } else {
        format!(
            "{}... [line truncated, {} chars total]",
            &trimmed[..max_length],
            trimmed.len()
        )
    }
}

fn print_text_results(
    matches: &[&SecretMatch],
    total_files: usize,
    total_skipped: usize,
    elapsed: std::time::Duration,
    args: &ScanArgs,
    verbose_level: u8,
    warnings: &[&Warning],
) -> Result<()> {
    use crate::config::CONFIG;
    if matches.is_empty() {
        output::styled!("{} No secrets detected!", ("✔", "success_symbol"));

        // Print statistics if requested
        if args.stats {
            println!();
            output::styled!(
                "{} {}",
                ("📊", "info_symbol"),
                ("Scan Statistics", "property")
            );
            output::styled!("  Files scanned: {}", (total_files.to_string(), "symbol"));
            if total_skipped > 0 {
                output::styled!("  Files skipped: {}", (total_skipped.to_string(), "symbol"));
            }
            output::styled!("  Secrets found: {}", ("0", "symbol"));
            output::styled!("  Scan time: {}", (format_time(elapsed), "symbol"));
            if !warnings.is_empty() {
                output::styled!("  Warnings: {}", (warnings.len().to_string(), "symbol"));
            }
        }

        return Ok(());
    }

    // Handle report generation if --report flag is provided
    if let Some(report_files) = &args.report {
        crate::scan::reports::generate(
            matches,
            warnings,
            total_files,
            total_skipped,
            elapsed,
            report_files,
        )?;
    }

    // Check if we should use gitleaks-style detailed output
    // Show detailed output only when explicitly requested via GUARDY_SCAN_SHOW=1
    // Verbose flag should only control debug/trace logging, not scan results display
    let show_detailed = CONFIG.scanner.show;
    let show_secrets = CONFIG.scanner.sensitive;

    tracing::debug!(
        "Scanner config check: show={}, sensitive={}, verbose_level={}, show_detailed={}",
        CONFIG.scanner.show,
        CONFIG.scanner.sensitive,
        verbose_level,
        show_detailed
    );

    if show_detailed {
        // Group secrets by file for cleaner display
        let grouped_matches = group_matches_by_file(matches);

        println!();

        // Limit verbose output to 20 findings to prevent scrolling
        let total_findings = matches.len();
        let mut displayed_count = 0;
        const MAX_DISPLAY: usize = 20;

        'outer: for (file_path, file_matches) in &grouped_matches {
            output::styled!("📄 {}", (file_path, "file_path"));

            for secret_match in file_matches {
                if displayed_count >= MAX_DISPLAY {
                    break 'outer;
                }

                // Extract the prefix before the secret for context
                let prefix = if secret_match.start_pos > 0
                    && secret_match.start_pos <= secret_match.line_content.len()
                {
                    secret_match.line_content[..secret_match.start_pos].trim_start()
                } else {
                    ""
                };

                // Format the location as L{line}:{column} with padding
                let location = format!("L{}:{}", secret_match.line_number, secret_match.start_pos);
                let padded_location = format!("{location:8}");

                // Build the pattern display with optional entropy
                let pattern_display =
                    if CONFIG.scanner.enable_entropy_analysis && secret_match.entropy > 0.01 {
                        format!(
                            "[{} • {:.3}]",
                            secret_match.pattern.name, secret_match.entropy
                        )
                    } else {
                        format!("[{}]", secret_match.pattern.name)
                    };

                // Build the finding display with redacted secret
                let finding = if show_secrets {
                    format!("{}{}", prefix, secret_match.matched_text)
                } else {
                    format!("{prefix}<redacted>")
                };

                // Truncate if too long
                let finding_display = truncate_line_for_display(&finding, 200);

                output::styled!(
                    "  {} {}: {}",
                    (padded_location, "number"),
                    (pattern_display, "id_value"),
                    (finding_display, "symbol")
                );

                displayed_count += 1;
            }
            println!(); // Add spacing between files
        }

        // Show message if there are more findings
        if total_findings > MAX_DISPLAY {
            if args.report.is_some() {
                output::styled!(
                    "... and {} more findings (full results saved to report)",
                    ((total_findings - MAX_DISPLAY).to_string(), "number")
                );
            } else {
                output::styled!(
                    "... and {} more findings. Use {} to save full results",
                    ((total_findings - MAX_DISPLAY).to_string(), "number"),
                    ("--report=results.json", "property")
                );
            }
            println!();
        }
    } else {
        // Non-verbose mode: Just show summary without file details
        // Group matches by file just to get count
        let grouped_matches = group_matches_by_file(matches);
        let affected_files = grouped_matches.len();

        println!();

        // Show just top few files if there aren't too many
        if affected_files <= 5 {
            for (file_path, file_matches) in &grouped_matches {
                output::styled!(
                    "📄 {} ({})",
                    (file_path, "file_path"),
                    (
                        format!(
                            "{} secret{}",
                            file_matches.len(),
                            if file_matches.len() == 1 { "" } else { "s" }
                        ),
                        "id_value"
                    )
                );
            }
        }
        // Note: No summary here - we'll show the consolidated summary below
    }

    // Consolidated end-of-scan summary
    println!();

    // Get files with secrets count for comprehensive summary
    let grouped_matches = group_matches_by_file(matches);
    let files_with_secrets = grouped_matches.len();

    // Single consolidated summary line
    if warnings.is_empty() {
        output::styled!(
            "{} Found {} potential secrets in {} files!",
            ("⚠", "error"), // Red color for secrets
            (matches.len().to_string(), "error"),
            (files_with_secrets.to_string(), "error")
        );
    } else {
        output::styled!(
            "{} Found {} warnings and {} potential secrets in {} files!",
            ("⚠", "error"), // Red color for main message
            (warnings.len().to_string(), "warning"),
            (matches.len().to_string(), "error"),
            (files_with_secrets.to_string(), "error")
        );
    }

    // Usage guidance on next line
    output::styled!(
        "   {} Use {} to show details, {} for full report in any format",
        ("💡", "info_symbol"),
        ("--show", "property"),
        ("--report=results.json/html/csv/txt", "property")
    );

    // Print statistics if requested
    if args.stats {
        println!();
        output::styled!(
            "{} {}",
            ("📊", "info_symbol"),
            ("Scan Statistics", "property")
        );
        output::styled!("  Files scanned: {}", (total_files.to_string(), "symbol"));
        if total_skipped > 0 {
            output::styled!("  Files skipped: {}", (total_skipped.to_string(), "symbol"));
        }
        output::styled!("  Secrets found: {}", (matches.len().to_string(), "symbol"));
        output::styled!("  Scan time: {}", (format_time(elapsed), "symbol"));
        if !warnings.is_empty() {
            output::styled!("  Warnings: {}", (warnings.len().to_string(), "symbol"));
        }
    }

    Ok(())
}

fn print_json_results(
    matches: &[&SecretMatch],
    total_files: usize,
    total_skipped: usize,
    elapsed: std::time::Duration,
    warnings: &[&Warning],
) -> Result<()> {
    use serde_json::json;

    let results = json!({
        "results": matches.iter().map(|m| json!({
            "file": m.file_path,
            "line": m.line_number,
            "type": m.pattern.name,
            "matched_text": m.matched_text,
            "start_pos": m.start_pos,
            "end_pos": m.end_pos
        })).collect::<Vec<_>>(),
        "warnings": warnings.iter().map(|w| json!({
            "message": w.message
        })).collect::<Vec<_>>(),
        "statistics": {
            "files_scanned": total_files,
            "files_skipped": total_skipped,
            "secrets_found": matches.len(),
            "warnings_count": warnings.len(),
            "scan_duration_ms": elapsed.as_millis()
        }
    });

    println!("{}", serde_json::to_string_pretty(&results)?);
    Ok(())
}

fn print_csv_results(matches: &[&SecretMatch]) -> Result<()> {
    println!("file,line,type,content");
    for secret_match in matches {
        println!(
            "{},{},{},\"{}\"",
            secret_match.file_path,
            secret_match.line_number,
            secret_match.pattern.name,
            secret_match.line_content.trim().replace('"', "\"\"")
        );
    }
    Ok(())
}

fn print_files_only(matches: &[&SecretMatch]) {
    let mut files: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for secret_match in matches {
        files.insert(&secret_match.file_path);
    }

    for file in files {
        println!("{file}");
    }
}

/// Group secret matches by file path for more concise display
fn group_matches_by_file<'a>(
    matches: &'a [&'a SecretMatch],
) -> Vec<(String, Vec<&'a SecretMatch>)> {
    use std::collections::HashMap;

    let mut grouped: HashMap<String, Vec<&'a SecretMatch>> = HashMap::new();
    for secret_match in matches {
        grouped
            .entry(secret_match.file_path.clone())
            .or_default()
            .push(*secret_match);
    }

    let mut result: Vec<_> = grouped.into_iter().collect();
    result.sort_by(|a, b| a.0.cmp(&b.0)); // Sort by file path
    result
}
