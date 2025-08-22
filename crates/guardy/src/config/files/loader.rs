//! Configuration file discovery and loading
//!
//! Provides hierarchical config file discovery with priority ordering:
//! 1. Current working directory: ./guardy.{json,yaml,yml,toml}
//! 2. Parent directories up to root: ../guardy.{json,yaml,yml,toml}
//! 3. User config directory: ~/.config/guardy.{json,yaml,yml,toml}
//! 4. System config: /etc/guardy.{json,yaml,yml,toml}

use std::{
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

use anyhow::{Context, Result};
use serde::de::DeserializeOwned;

/// Supported configuration file formats for loading
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ConfigFileFormat {
    Json,
    Yaml,
    Toml,
}

impl ConfigFileFormat {
    /// Get file extensions for this format
    pub fn extensions(&self) -> &'static [&'static str] {
        match self {
            ConfigFileFormat::Json => &["json"],
            ConfigFileFormat::Yaml => &["yaml", "yml"],
            ConfigFileFormat::Toml => &["toml"],
        }
    }

    /// Parse content with this format
    pub fn parse<T: DeserializeOwned>(&self, content: &str, path: &Path) -> Result<T> {
        let start = Instant::now();

        let result = match self {
            ConfigFileFormat::Json => serde_json::from_str(content)
                .with_context(|| format!("Failed to parse JSON config file: {}", path.display())),
            ConfigFileFormat::Yaml => serde_yml::from_str(content)
                .with_context(|| format!("Failed to parse YAML config file: {}", path.display())),
            ConfigFileFormat::Toml => toml::from_str(content)
                .with_context(|| format!("Failed to parse TOML config file: {}", path.display())),
        };

        let duration = start.elapsed();
        tracing::debug!(
            "⚡ Parsed {} config in {:?}: {}",
            format!("{self:?}").to_lowercase(),
            duration,
            path.display()
        );

        result
    }

    /// Detect format from file extension
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "json" => Some(ConfigFileFormat::Json),
            "yaml" | "yml" => Some(ConfigFileFormat::Yaml),
            "toml" => Some(ConfigFileFormat::Toml),
            _ => None,
        }
    }
}

/// Configuration file discovery service
pub struct ConfigFileLoader {
    base_name: String,
}

impl ConfigFileLoader {
    /// Create a new config file loader
    pub fn new(base_name: impl Into<String>) -> Self {
        Self {
            base_name: base_name.into(),
        }
    }

    /// Discover all config files in priority order with git-aware traversal
    /// Returns all found config files for merging (highest priority first)
    pub fn discover_all_config_files(&self) -> Vec<(PathBuf, ConfigFileFormat)> {
        let start = Instant::now();
        let mut found_files = Vec::new();
        let mut checked_paths = Vec::new();

        // 1. Current working directory and up to git root
        if let Ok(current_dir) = std::env::current_dir() {
            let mut dir = current_dir.clone();

            // Check current directory first
            if let Some(found) = self.check_directory(&dir, &mut checked_paths) {
                found_files.push(found);
                tracing::trace!("Found config in current dir: {}", dir.display());
            }

            // Traverse up to git root
            while dir.pop() {
                // Check for git root
                let git_dir = dir.join(".git");
                let is_git_root = git_dir.exists() && (git_dir.is_dir() || git_dir.is_file());

                // Check for config in this directory
                if let Some(found) = self.check_directory(&dir, &mut checked_paths) {
                    found_files.push(found);
                    tracing::trace!("Found config in parent dir: {}", dir.display());
                }

                // Stop at git root (but still check git root directory)
                if is_git_root {
                    tracing::trace!("Reached git root: {}", dir.display());
                    break;
                }
            }
        }

        // 2. User config directory
        if let Some(config_dir) = dirs::config_dir()
            && let Some(found) = self.check_directory(&config_dir, &mut checked_paths)
        {
            found_files.push(found);
            tracing::trace!("Found config in user dir: {}", config_dir.display());
        }

        // 3. System config directory
        if let Some(found) = self.check_directory("/etc", &mut checked_paths) {
            found_files.push(found);
            tracing::trace!("Found config in system dir: /etc");
        }

        let duration = start.elapsed();
        tracing::debug!(
            "⚡ Discovered {} config files in {:?} (checked {} paths)",
            found_files.len(),
            duration,
            checked_paths.len()
        );

        found_files
    }

    /// Check for config files in a specific directory
    fn check_directory(
        &self,
        dir: impl AsRef<Path>,
        checked_paths: &mut Vec<PathBuf>,
    ) -> Option<(PathBuf, ConfigFileFormat)> {
        let dir = dir.as_ref();

        // Check all supported formats in priority order: JSON > YAML > TOML
        let formats = [
            ConfigFileFormat::Json,
            ConfigFileFormat::Yaml,
            ConfigFileFormat::Toml,
        ];

        for format in formats {
            for ext in format.extensions() {
                let path = dir.join(format!("{}.{}", self.base_name, ext));
                checked_paths.push(path.clone());

                if path.exists() && path.is_file() {
                    tracing::trace!("Found config file: {}", path.display());
                    return Some((path, format));
                }
            }
        }

        None
    }

    /// Load and parse a config file
    pub fn load_config_file<T: DeserializeOwned>(
        &self,
        path: &Path,
        format: ConfigFileFormat,
    ) -> Result<T> {
        let start = Instant::now();

        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;

        let read_duration = start.elapsed();
        tracing::debug!(
            "⚡ Read config file in {:?}: {} ({} bytes)",
            read_duration,
            path.display(),
            content.len()
        );

        let config = format.parse(&content, path)?;

        let total_duration = start.elapsed();
        tracing::debug!("⚡ Total config loading time: {:?}", total_duration);

        Ok(config)
    }

    /// Discover and load all config files, merging them in priority order
    /// Higher priority configs (closer to current directory) override lower priority ones
    pub fn discover_and_load_merged<T>(&self) -> Result<Option<T>>
    where
        T: DeserializeOwned + Default + Clone + serde::Serialize,
    {
        let files = self.discover_all_config_files();
        if files.is_empty() {
            return Ok(None);
        }

        let start = Instant::now();

        // Start with default config and merge each file (lowest to highest priority)
        let mut merged_config = T::default();

        // Process files in reverse order (lowest priority first)
        // This way higher priority files override lower priority ones
        for (path, format) in files.into_iter().rev() {
            match self.load_config_file::<T>(&path, format) {
                Ok(file_config) => {
                    // Merge using serde: serialize merged + deserialize over file config
                    merged_config = self.merge_configs(merged_config, file_config)?;
                    tracing::debug!("✅ Merged config from: {}", path.display());
                },
                Err(e) => {
                    tracing::warn!("⚠️  Failed to load config file {}: {}", path.display(), e);
                    // Continue with other files rather than failing completely
                },
            }
        }

        let duration = start.elapsed();
        tracing::debug!("⚡ Total config merging time: {:?}", duration);

        Ok(Some(merged_config))
    }

    /// Merge two config structs using serde for deep merging
    /// The `override_config` takes precedence over `base_config`
    fn merge_configs<T>(&self, base_config: T, override_config: T) -> Result<T>
    where
        T: DeserializeOwned + serde::Serialize,
    {
        // Convert both configs to serde_json::Value for merging
        let mut base_value = serde_json::to_value(base_config)?;
        let override_value = serde_json::to_value(override_config)?;

        // Perform deep merge
        Self::merge_json_values(&mut base_value, override_value);

        // Convert back to the target type
        let merged_config = serde_json::from_value(base_value)?;
        Ok(merged_config)
    }

    /// Deep merge two JSON values
    /// Values from `override_value` take precedence over `base_value`
    fn merge_json_values(base: &mut serde_json::Value, override_val: serde_json::Value) {
        match (&mut *base, override_val) {
            (serde_json::Value::Object(base_map), serde_json::Value::Object(override_map)) => {
                for (key, value) in override_map {
                    match base_map.get_mut(&key) {
                        Some(base_value) => {
                            // Recursively merge nested objects
                            Self::merge_json_values(base_value, value);
                        },
                        None => {
                            // Insert new key-value pair
                            base_map.insert(key, value);
                        },
                    }
                }
            },
            (base_ref, override_val) => {
                // For non-objects, override completely
                *base_ref = override_val;
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};
    use tempfile::TempDir;

    use super::*;

    #[derive(Debug, Serialize, Deserialize, PartialEq)]
    struct TestConfig {
        name: String,
        count: i32,
        enabled: bool,
    }

    #[test]
    fn test_config_format_detection() {
        assert_eq!(
            ConfigFileFormat::from_extension("json"),
            Some(ConfigFileFormat::Json)
        );
        assert_eq!(
            ConfigFileFormat::from_extension("yaml"),
            Some(ConfigFileFormat::Yaml)
        );
        assert_eq!(
            ConfigFileFormat::from_extension("yml"),
            Some(ConfigFileFormat::Yaml)
        );
        assert_eq!(
            ConfigFileFormat::from_extension("toml"),
            Some(ConfigFileFormat::Toml)
        );
        assert_eq!(ConfigFileFormat::from_extension("unknown"), None);
    }

    #[test]
    fn test_json_parsing() {
        let content = r#"{"name": "test", "count": 42, "enabled": true}"#;
        let format = ConfigFileFormat::Json;
        let config: TestConfig = format.parse(content, Path::new("test.json")).unwrap();

        assert_eq!(config.name, "test");
        assert_eq!(config.count, 42);
        assert!(config.enabled);
    }

    #[test]
    fn test_yaml_parsing() {
        let content = r#"
name: test
count: 42
enabled: true
"#;
        let format = ConfigFileFormat::Yaml;
        let config: TestConfig = format.parse(content, Path::new("test.yaml")).unwrap();

        assert_eq!(config.name, "test");
        assert_eq!(config.count, 42);
        assert!(config.enabled);
    }

    #[test]
    fn test_toml_parsing() {
        let content = r#"
name = "test"
count = 42
enabled = true
"#;
        let format = ConfigFileFormat::Toml;
        let config: TestConfig = format.parse(content, Path::new("test.toml")).unwrap();

        assert_eq!(config.name, "test");
        assert_eq!(config.count, 42);
        assert!(config.enabled);
    }

    #[test]
    fn test_file_discovery_priority() {
        let temp_dir = TempDir::new().unwrap();
        let temp_path = temp_dir.path();

        // Create files in different formats
        std::fs::write(temp_path.join("guardy.toml"), "name = \"toml\"").unwrap();
        std::fs::write(temp_path.join("guardy.yaml"), "name: yaml").unwrap();
        std::fs::write(temp_path.join("guardy.json"), r#"{"name": "json"}"#).unwrap();

        let loader = ConfigFileLoader::new("guardy");

        // Change to temp directory for testing
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(temp_path).unwrap();

        // Should find JSON first (highest priority)
        let files = loader.discover_all_config_files();
        if let Some((path, format)) = files.first() {
            assert_eq!(*format, ConfigFileFormat::Json);
            assert!(path.ends_with("guardy.json"));
        } else {
            panic!("Should have found a config file");
        }

        // Restore original directory
        std::env::set_current_dir(original_dir).unwrap();
    }
}
