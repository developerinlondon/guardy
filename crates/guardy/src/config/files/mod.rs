//! File-based configuration loading and management
//!
//! This module provides hierarchical configuration file discovery, loading,
//! and merging functionality with support for JSON, YAML, and TOML formats.

pub mod global;
pub mod loader;

// Re-export only what's actually used
pub use global::MERGED_FILE_CONFIG;
