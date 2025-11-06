use std::{fs, process::Command};

use tempfile::TempDir;

/// Test that commands actually execute by spawning a separate process
/// This test checks what should be the core functionality of the hook executor
#[tokio::test]
async fn test_commands_actually_execute() {
    // Save original directory (in case previous tests left us in a deleted temp dir)
    let original_dir = std::env::current_dir().unwrap_or_else(|_| {
        // If current dir is invalid, use the project root
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    });
    struct DirGuard(std::path::PathBuf);
    impl Drop for DirGuard {
        fn drop(&mut self) {
            let _ = std::env::set_current_dir(&self.0);
        }
    }
    let _guard = DirGuard(original_dir.clone());

    // Create a temporary directory for testing
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    // Initialize git repo
    Command::new("git")
        .args(["init"])
        .current_dir(temp_path)
        .output()
        .expect("Failed to init git repo");

    Command::new("git")
        .args(["config", "user.name", "Test User"])
        .current_dir(temp_path)
        .output()
        .expect("Failed to set git user.name");

    Command::new("git")
        .args(["config", "user.email", "test@example.com"])
        .current_dir(temp_path)
        .output()
        .expect("Failed to set git user.email");

    // Create a test file that will be created by our hook command
    let output_file = temp_path.join("hook_executed.txt");

    // Create guardy.yaml with a simple command that creates a file
    let config_content = format!(
        r#"hooks:
  pre-commit:
    parallel: true
    commands:
      test-echo:
        run: echo "HOOK EXECUTED" > {}
        priority: 1
"#,
        output_file.display()
    );

    let config_path = temp_path.join("guardy.yaml");
    fs::write(&config_path, config_content).expect("Failed to write config");

    // Create a test file and stage it
    let test_file = temp_path.join("test.txt");
    fs::write(&test_file, "test content").expect("Failed to create test file");

    Command::new("git")
        .args(["add", "test.txt"])
        .current_dir(temp_path)
        .output()
        .expect("Failed to stage test file");

    // Build the guardy binary path (use original directory, not current)
    let guardy_bin = original_dir.join("target").join("debug").join("guardy");

    // Ensure the binary is built
    let build_output = Command::new("cargo")
        .args(["build", "--bin", "guardy"])
        .output()
        .expect("Failed to build guardy binary");

    assert!(
        build_output.status.success(),
        "Failed to build guardy binary"
    );

    // Run the hook using the guardy binary with custom config and tracing
    let output = Command::new(&guardy_bin)
        .args([
            "--config",
            config_path.to_str().unwrap(),
            "hooks",
            "run",
            "pre-commit",
        ])
        .current_dir(temp_path)
        .env("RUST_LOG", "trace")
        .output()
        .expect("Failed to run guardy hooks");

    println!("Guardy output: {}", String::from_utf8_lossy(&output.stdout));
    println!("Guardy stderr: {}", String::from_utf8_lossy(&output.stderr));

    // Let's also check what the config file actually contains
    println!("Config file contents:");
    println!("{}", fs::read_to_string(&config_path).unwrap());

    // Check that the command executed successfully
    assert!(
        output.status.success(),
        "Guardy hook execution should succeed"
    );

    // Most importantly: Check that the file was actually created by the command
    assert!(
        output_file.exists(),
        "Hook command should have created output file at {}",
        output_file.display()
    );

    // Verify the content
    let content = fs::read_to_string(&output_file).expect("Failed to read hook output file");
    assert!(
        content.trim() == "HOOK EXECUTED",
        "Hook output file should contain expected content, got: '{}'",
        content.trim()
    );

    println!("✅ Hook command actually executed and created expected file");
}

// TODO: Add more comprehensive tests using subprocess approach
// - Test multiple commands execute in priority order
// - Test failed command handling
// - Test continue_on_error behavior
