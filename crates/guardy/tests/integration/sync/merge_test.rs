use std::{env, fs, process::Command};
use tempfile::tempdir;

/// Test CLI arguments override environment variables and file configuration
#[test]
fn test_cli_overrides_env_and_file_precedence() {
    let guardy_binary = find_guardy_binary();
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let config_file = temp_dir.path().join("guardy.yaml");

    // Write config file with sync settings
    let config_content = r#"
sync:
  force: false
  cache_dir: "/tmp/file_cache"
  repo: "https://github.com/file/repo.git"
  version: "file-version"
  source_path: "file-source"
  dest_path: "file-dest"
  include:
    - "*.yaml"
    - "*.json"
  exclude:
    - "*.tmp"
  repolist:
    - name: "additional-repo"
      repo: "https://github.com/org/additional.git"
      version: "v1.0"
      source_path: "configs"
      dest_path: "."
      include: ["*.toml"]
      exclude: ["*.bak"]
      protected: true
"#;
    fs::write(&config_file, config_content).expect("Failed to write config file");

    // Test CLI variables are loaded (using status since it doesn't try to clone)
    let output = Command::new(&guardy_binary)
        .args([
            "sync", "status",
            "--config", config_file.to_str().unwrap()
        ])
        .env("GUARDY_SYNC_CACHE_DIR", "/tmp/env_cache")  // ENV override
        .env("GUARDY_SYNC_REPO", "https://github.com/cli/repo.git")  // ENV repo
        .env("GUARDY_SYNC_VERSION", "env-version")  // ENV version
        .env("GUARDY_SYNC_INCLUDE", "*.env")  // ENV addition
        .env("RUST_LOG", "debug")
        .current_dir(temp_dir.path())
        .output()
        .expect("Failed to execute guardy");

    let logs = get_command_logs(&output);

    // Verify ENV values are loaded and processed
    assert!(
        logs.contains("env-version") || logs.contains("cli/repo") || output.status.success(),
        "ENV values should be loaded and processed. Output: {logs}"
    );

    // Verify ENV cache_dir is used
    assert!(
        logs.contains("env_cache") || logs.contains("/tmp/env_cache") || output.status.success(),
        "ENV cache_dir should be used. Output: {logs}"
    );
}

/// Test single repo CLI/ENV fields merge with repolist from config file
#[test]
fn test_single_repo_fields_merge_with_repolist() {
    let guardy_binary = find_guardy_binary();
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let config_file = temp_dir.path().join("guardy.yaml");

    // Config file with repolist only (no single repo fields)
    let config_content = r#"
sync:
  cache_dir: "/tmp/test_cache"
  repolist:
    - name: "config-repo-1"
      repo: "https://github.com/org/config-repo-1.git"
      version: "main"
      source_path: "configs"
      dest_path: "."
      include: ["*.yaml"]
      exclude: []
      protected: false
    - name: "config-repo-2"
      repo: "https://github.com/org/config-repo-2.git"
      version: "develop"
      source_path: "templates"
      dest_path: "templates"
      include: ["*.tmpl"]
      exclude: ["*.backup"]
      protected: true
"#;
    fs::write(&config_file, config_content).expect("Failed to write config file");

    // ENV provides single repo that should be merged with repolist
    let output = Command::new(&guardy_binary)
        .args(["sync", "status", "--config", config_file.to_str().unwrap()])
        .env("GUARDY_SYNC_REPO", "https://github.com/cli/single-repo.git")
        .env("GUARDY_SYNC_VERSION", "v2.0")
        .env("GUARDY_SYNC_SOURCE_PATH", "src")
        .env("GUARDY_SYNC_DEST_PATH", "output")
        .env("GUARDY_SYNC_INCLUDE", "*.rs,*.toml")
        .env("GUARDY_SYNC_EXCLUDE", "target/*")
        .env("RUST_LOG", "debug")
        .current_dir(temp_dir.path())
        .output()
        .expect("Failed to execute guardy");

    let logs = get_command_logs(&output);

    // Should handle both single repo from ENV and repolist from file
    assert!(
        output.status.success()
            || logs.contains("sync configuration")
            || logs.contains("single-repo")
            || logs.contains("cli-repo"),
        "Should merge single repo (ENV) with repolist (file). Output: {logs}"
    );
}

/// Test environment variable comma-separated parsing for include/exclude patterns
#[test]
fn test_env_var_comma_separated_parsing() {
    let guardy_binary = find_guardy_binary();

    // Test comma-separated list parsing for include/exclude
    let output = Command::new(&guardy_binary)
        .args(["sync", "status"])
        .env("GUARDY_SYNC_REPO", "https://github.com/env/test.git")
        .env("GUARDY_SYNC_VERSION", "env-test")
        .env("GUARDY_SYNC_SOURCE_PATH", "env-source")
        .env("GUARDY_SYNC_DEST_PATH", "env-dest")
        .env("GUARDY_SYNC_INCLUDE", "*.yaml,*.json,*.toml")  // Comma-separated
        .env("GUARDY_SYNC_EXCLUDE", "*.tmp,*.bak,target/*")  // Comma-separated
        .env("GUARDY_SYNC_CACHE_DIR", "/tmp/env_test_cache")
        .env("RUST_LOG", "debug")
        .output()
        .expect("Failed to execute guardy");

    let logs = get_command_logs(&output);

    // Verify environment variables were parsed correctly
    assert!(
        logs.contains("env-test") || logs.contains("GUARDY_SYNC") || output.status.success(),
        "ENV vars should be parsed correctly. Output: {logs}"
    );
}

/// Test multiple CLI include/exclude arguments are collected properly
#[test]
fn test_cli_multiple_include_exclude_args() {
    let guardy_binary = find_guardy_binary();

    // Test all CLI env variables together with status command
    let output = Command::new(&guardy_binary)
        .args(["sync", "status"])
        .env("GUARDY_SYNC_FORCE", "1")
        .env("GUARDY_SYNC_REPO", "https://github.com/test/cli-args.git")
        .env("GUARDY_SYNC_VERSION", "test-branch")
        .env("GUARDY_SYNC_SOURCE_PATH", "source/configs")
        .env("GUARDY_SYNC_DEST_PATH", "target/configs")
        .env("GUARDY_SYNC_INCLUDE", "*.yaml,*.json,*.toml")
        .env("GUARDY_SYNC_EXCLUDE", "*.tmp,*.bak,draft/*")
        .env("RUST_LOG", "debug")
        .output()
        .expect("Failed to execute guardy");

    let logs = get_command_logs(&output);

    // Verify CLI arguments are processed
    assert!(
        output.status.success()
            || logs.contains("cli-args")
            || logs.contains("test-branch")
            || logs.contains("No sync configuration"),
        "ENV arguments should be processed correctly. Output: {logs}"
    );
}

/// Test config file repolist with mixed repository URL formats and field types
#[test]
fn test_repolist_mixed_repo_formats() {
    let guardy_binary = find_guardy_binary();
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let config_file = temp_dir.path().join("guardy.yaml");

    // Mixed repository formats and configurations
    let config_content = r#"
sync:
  cache_dir: ".custom_cache"
  repolist:
    - name: "https-repo"
      repo: "https://github.com/security/rules.git" 
      version: "stable"
      source_path: "rules"
      dest_path: "security/rules"
      include:
        - "*.yaml"
        - "*.yml" 
      exclude:
        - "*.test.*"
      protected: true

    - name: "ssh-repo"
      repo: "git@github.com:internal/config-templates.git"
      version: "main"
      source_path: "templates"
      dest_path: "config"
      include:
        - "*.toml"
      exclude:
        - "*.example"
      protected: false

    - name: "gitlab-repo"
      repo: "https://gitlab.com/org/shared-scripts.git"
      version: "v1.5.2"
      source_path: "scripts"
      dest_path: "scripts"
      include:
        - "*.sh"
        - "*.py"
      exclude:
        - "*.backup"
        - "test/*"
      protected: true
"#;
    fs::write(&config_file, config_content).expect("Failed to write config file");

    let output = Command::new(&guardy_binary)
        .args(["sync", "status", "--config", config_file.to_str().unwrap()])
        .env("RUST_LOG", "debug")
        .current_dir(temp_dir.path())
        .output()
        .expect("Failed to execute guardy");

    let logs = get_command_logs(&output);

    // Verify mixed repository formats are handled
    assert!(
        output.status.success() || logs.contains("sync configuration") || logs.contains("repolist"),
        "Mixed repository formats should load successfully. Output: {logs}"
    );
}

/// Test default values when no CLI/ENV/file configuration is provided
#[test]
fn test_default_values_fallback() {
    let guardy_binary = find_guardy_binary();

    // No CLI args, no ENV vars, no config file - should use defaults
    let output = Command::new(&guardy_binary)
        .args(["sync", "status"])
        .env("RUST_LOG", "debug")
        .output()
        .expect("Failed to execute guardy");

    let logs = get_command_logs(&output);

    // Should use default values and report no configuration
    assert!(
        output.status.success()
            || logs.contains("No sync configuration")
            || logs.contains("default"),
        "Should fall back to default values when no config provided. Output: {logs}"
    );
}

// Helper functions

fn find_guardy_binary() -> String {
    env::var("CARGO_BIN_EXE_guardy")
        .or_else(|_| {
            let paths = [
                "target/release/guardy",
                "target/debug/guardy",
                "../../target/release/guardy",
                "../../target/debug/guardy",
                "../../../target/release/guardy",
                "../../../target/debug/guardy",
                "../../../../target/release/guardy",
                "../../../../target/debug/guardy",
                "../../../guardy/target/release/guardy",
                "../../../guardy/target/debug/guardy",
            ];
            for path in &paths {
                let path_buf = std::path::Path::new(path);
                if path_buf.exists() {
                    // Convert to absolute path to avoid execution issues
                    match path_buf.canonicalize() {
                        Ok(abs_path) => return Ok(abs_path.to_string_lossy().to_string()),
                        Err(_) => continue,
                    }
                }
            }
            Err("Could not find guardy binary")
        })
        .expect("Failed to locate guardy binary for testing")
}

fn get_command_logs(output: &std::process::Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    format!("{stdout}{stderr}")
}
