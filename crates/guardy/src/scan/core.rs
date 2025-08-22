// All filtering now handled through cached filters in Scanner struct and collect_file_paths
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context, Result};
use ignore::WalkBuilder;

use super::types::{ScanResult, ScanStats, Scanner, SecretMatch, Warning};
use crate::{config::CONFIG, parallel::ExecutionStrategy};

// ============================================================================
// IMPORTANT: All scanner types should be defined in types.rs, not here!
// This keeps the codebase modular and prevents type duplication.
// Only implement behavior (impl blocks) in this file.
// ============================================================================

impl Scanner {
    pub fn new() -> Result<Self> {
        // Initialize filters once from CONFIG for reuse throughout scanning
        let scanner_config = &CONFIG.scanner;
        let binary_filter = std::sync::Arc::new(super::filters::directory::BinaryFilter::new(
            !scanner_config.include_binary,
        ));
        let path_filter = std::sync::Arc::new(super::filters::directory::PathFilter::new(
            scanner_config.ignore_paths.clone(),
        ));
        let size_filter = std::sync::Arc::new(super::filters::directory::SizeFilter::new(
            scanner_config.max_file_size_mb,
        ));

        // Initialize content filters for optimization
        let prefilter = std::sync::Arc::new(super::filters::content::ContextPrefilter::new());
        let regex_executor = std::sync::Arc::new(super::filters::content::RegexExecutor::new());
        let comment_filter = std::sync::Arc::new(super::filters::content::CommentFilter::new());

        Ok(Scanner {
            binary_filter,
            path_filter,
            size_filter,
            prefilter,
            regex_executor,
            comment_filter,
        })
    }

    // All filters are initialized from GUARDY_CONFIG and cached for performance
    // These Arc-wrapped filters are reused throughout the scanning process

    // Config parsing functions removed - now using GUARDY_CONFIG directly

    /// Scan specific paths
    pub fn scan_paths(&self, paths: &[PathBuf]) -> Result<ScanResult> {
        let start_time = std::time::Instant::now();
        let mut all_matches = Vec::new();
        let mut stats = ScanStats::default();
        let mut warnings: Vec<Warning> = Vec::new();

        for path in paths {
            match self.scan_single_path(path) {
                Ok(mut matches) => {
                    stats.files_scanned += 1;
                    stats.total_matches += matches.len();
                    all_matches.append(&mut matches);
                },
                Err(e) => {
                    stats.files_skipped += 1;
                    warnings.push(Warning {
                        message: format!("Failed to scan {}: {}", path.display(), e),
                    });
                },
            }
        }

        stats.scan_duration_ms = start_time.elapsed().as_millis() as u64;

        Ok(ScanResult {
            matches: all_matches,
            stats,
            warnings,
        })
    }

    /// Build a WalkBuilder with common directory filtering logic and statistics tracking
    pub(crate) fn build_directory_walker(
        &self,
        path: &Path,
        path_filter_counter: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    ) -> WalkBuilder {
        let mut builder = WalkBuilder::new(path);
        builder
            .follow_links(CONFIG.scanner.follow_symlinks)
            .git_ignore(true) // Respect .gitignore files
            .git_global(true) // Respect global gitignore
            .git_exclude(true) // Respect .git/info/exclude
            .hidden(false) // Don't ignore hidden files by default
            .parents(true); // Check parent directories for .gitignore

        // Create directory handler for fast directory filtering
        let directory_handler = super::directory::DirectoryHandler::new();
        let path_filter = self.path_filter.clone();

        builder.filter_entry(move |entry| {
            // FIRST: Fast directory filtering by name (prevents descent)
            if entry.file_type().is_some_and(|ft| ft.is_dir())
                && let Some(dir_name) = entry.file_name().to_str()
                && directory_handler.should_filter_directory(dir_name)
            {
                tracing::trace!("Skipping directory: {}", entry.path().display());
                path_filter_counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                return false; // Don't descend into this directory
            }

            // SECOND: Apply PathFilter for file patterns (user-configurable)
            // Only check files, not directories (directories already handled above)
            if entry.file_type().is_some_and(|ft| ft.is_file()) {
                use super::filters::Filter;
                match path_filter.filter(entry.path()) {
                    Ok(super::filters::FilterDecision::Skip(reason)) => {
                        tracing::trace!("Skipped file {}: {}", entry.path().display(), reason);
                        path_filter_counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        return false;
                    },
                    Ok(super::filters::FilterDecision::Process) => {
                        tracing::trace!("Allowed file {}", entry.path().display());
                    },
                    Err(e) => {
                        tracing::warn!("Path filter failed for {}: {}", entry.path().display(), e);
                    },
                }
            }

            true // Allow everything else
        });

        builder
    }

    /// Scan a directory recursively with optional execution strategy
    /// By default uses smart mode (auto-detects parallel vs sequential)
    pub fn scan_directory(
        &self,
        path: &Path,
        strategy: Option<ExecutionStrategy>,
    ) -> Result<ScanResult> {
        let directory_handler = super::directory::DirectoryHandler::new();
        directory_handler.scan(Arc::new(self.clone()), path, strategy)
    }

    /// Scan a single file
    pub fn scan_file(&self, path: &Path) -> Result<Vec<SecretMatch>> {
        self.scan_single_path(path)
    }

    pub(crate) fn scan_single_path(&self, path: &Path) -> Result<Vec<SecretMatch>> {
        // All filtering (path, size, binary) now happens during directory walk for better
        // performance Files reaching this method have already passed all filters

        // Read entire file content at once
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read file: {}", path.display()))?;

        // Check for guardy:ignore-file directive in first 10 lines
        // This allows us to skip entire files (like our own reports) without processing
        if content
            .lines()
            .take(10)
            .any(|line| line.contains("guardy:ignore-file"))
        {
            tracing::debug!(
                "Skipping file {} due to guardy:ignore-file directive",
                path.display()
            );
            return Ok(Vec::new());
        }

        // Scan the entire content for matches
        self.scan_content(&content, path)
    }

    /// Scan entire file content for secrets using optimized filter pipeline
    fn scan_content(&self, content: &str, file_path: &Path) -> Result<Vec<SecretMatch>> {
        use super::filters::{
            Filter,
            content::{CommentFilterInput, RegexInput},
        };

        let file_path_str = file_path.to_string_lossy().to_string();

        // Step 1: Aho-Corasick prefilter - eliminates ~85% of patterns before regex execution
        let active_patterns = self.prefilter.filter(content).context("Prefilter failed")?;

        if active_patterns.is_empty() {
            tracing::trace!(
                "No active patterns for file {}, skipping regex execution",
                file_path_str
            );
            return Ok(Vec::new());
        }

        tracing::trace!(
            "Prefilter found {} active patterns for file {}",
            active_patterns.len(),
            file_path_str
        );

        // Step 2: Regex execution on pre-filtered patterns (~15% of original)
        let regex_input = RegexInput {
            content: content.to_string(),
            file_path: file_path_str.clone(),
            active_patterns,
        };

        let matches = self
            .regex_executor
            .filter(&regex_input)
            .context("Regex execution failed")?;

        if matches.is_empty() {
            return Ok(Vec::new());
        }

        tracing::trace!(
            "Regex executor found {} matches for file {}",
            matches.len(),
            file_path_str
        );

        // Step 3: Apply entropy analysis if enabled
        let mut filtered_matches = Vec::new();
        if CONFIG.scanner.enable_entropy_analysis {
            for mut secret_match in matches {
                // Calculate and store entropy
                secret_match.entropy = super::entropy::calculate_randomness_probability(
                    secret_match.matched_text.as_bytes(),
                );

                // Use pattern-specific threshold or default
                let threshold = secret_match
                    .pattern
                    .entropy_threshold
                    .unwrap_or(CONFIG.scanner.entropy_threshold);

                // Use the comprehensive entropy analysis function
                if super::entropy::is_likely_secret(secret_match.matched_text.as_bytes(), threshold)
                {
                    filtered_matches.push(secret_match);
                } else {
                    tracing::trace!(
                        "Match '{}' [{}] failed entropy analysis (prob: {:.2e} < threshold: \
                         {:.2e}) in file {} at line {}",
                        secret_match.matched_text,
                        secret_match.pattern.name,
                        secret_match.entropy,
                        threshold,
                        file_path_str,
                        secret_match.line_number
                    );
                }
            }
        } else {
            filtered_matches = matches;
        }

        if filtered_matches.is_empty() {
            return Ok(Vec::new());
        }

        // Step 4: Comment filter for guardy:ignore directives
        let comment_input = CommentFilterInput {
            matches: filtered_matches,
            file_content: content.to_string(),
        };

        let final_matches = self
            .comment_filter
            .filter(&comment_input)
            .context("Comment filter failed")?;

        tracing::trace!(
            "Final pipeline result: {} matches for file {}",
            final_matches.len(),
            file_path_str
        );

        Ok(final_matches)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;

    #[test]
    fn test_scanner_creation() {
        let scanner = Scanner::new();
        assert!(scanner.is_ok());
    }

    #[test]
    fn test_file_scanning() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test_secrets.txt");

        // Read test content from encrypted fixtures
        let fixtures_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/test_secrets.txt");
        let test_content = fs::read_to_string(fixtures_path)
            .expect("Failed to read test fixtures - ensure git-crypt is unlocked");

        fs::write(&test_file, test_content).unwrap();

        let scanner = Scanner::new().unwrap();
        let result = scanner.scan_file(&test_file).unwrap();

        // Should find some secrets but filter out obvious fake ones with entropy analysis
        assert!(!result.is_empty());

        // Check that we found reasonable matches
        for secret_match in &result {
            println!(
                "Found: {} - {}",
                secret_match.matched_text, secret_match.pattern.name
            );
        }
    }

    // Removed test_scan_directory - was causing CI timeouts and will be replaced by scan2
    // implementation
}
