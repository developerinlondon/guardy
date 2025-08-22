use std::{fs, path::Path};

use guardy::config::{
    core::CONFIG,
    hooks::{HookCommand, HookDefinition},
};

#[tokio::test]
async fn test_hooks_config_loading_from_global_config() {
    // Test that the hooks configuration loads properly from the global CONFIG
    let hooks_config = &CONFIG.hooks;

    // Test that global settings have defaults
    assert!(!hooks_config.skip_all);
    assert!(hooks_config.parallel);

    // Test that hook definitions are loaded (should be defaults if no file)
    assert!(!hooks_config.pre_commit.skip);
    assert!(!hooks_config.commit_msg.skip);

    println!("✅ Global hooks config loaded successfully");
}

#[tokio::test]
async fn test_hooks_config_loading_from_test_file() {
    // Test loading configuration from the test config file
    let test_config_path = "tests/integration/hooks/test-config.toml";

    if !Path::new(test_config_path).exists() {
        panic!("Test config file not found: {test_config_path}");
    }

    let config_content =
        fs::read_to_string(test_config_path).expect("Failed to read test config file");

    println!("📄 Test config content:");
    println!("{config_content}");

    // Parse TOML to verify structure
    let parsed_toml: toml::Value =
        toml::from_str(&config_content).expect("Failed to parse test config as TOML");

    let hooks_section = parsed_toml
        .get("hooks")
        .expect("No [hooks] section found in test config");

    // Test that we can deserialize the pre_commit section
    if let Some(pre_commit_section) = hooks_section.get("pre_commit") {
        let pre_commit: HookDefinition = pre_commit_section
            .clone()
            .try_into()
            .expect("Failed to deserialize pre_commit as HookDefinition");

        assert!(pre_commit.parallel);
        assert!(!pre_commit.skip);
        assert_eq!(pre_commit.commands.len(), 2);

        // Check rust-format command
        let rust_format = pre_commit
            .commands
            .get("rust-format")
            .expect("rust-format command not found");
        assert_eq!(rust_format.run, "cargo fmt --check");
        assert_eq!(rust_format.description, "Format Rust code");
        assert!(rust_format.stage_fixed);
        assert_eq!(rust_format.glob.as_ref(), &vec!["*.rs".to_string()]);

        println!(
            "✅ pre_commit hook deserialized correctly with {} commands",
            pre_commit.commands.len()
        );
    }

    // Test that we can deserialize the commit_msg section
    if let Some(commit_msg_section) = hooks_section.get("commit_msg") {
        let commit_msg: HookDefinition = commit_msg_section
            .clone()
            .try_into()
            .expect("Failed to deserialize commit_msg as HookDefinition");

        assert!(!commit_msg.skip);
        assert_eq!(commit_msg.commands.len(), 1);

        let conventional = commit_msg
            .commands
            .get("conventional")
            .expect("conventional command not found");
        assert_eq!(conventional.run, "guardy hooks validate-commit");

        println!(
            "✅ commit_msg hook deserialized correctly with {} commands",
            commit_msg.commands.len()
        );
    }

    println!("✅ Test config file parsing completed successfully!");
}

#[test]
fn test_hook_command_defaults() {
    // Test that HookCommand has proper defaults
    let cmd: HookCommand = serde_json::from_str(r#"{"run": "echo test"}"#)
        .expect("Failed to deserialize minimal HookCommand");

    assert_eq!(cmd.run, "echo test");
    assert_eq!(cmd.description, "");
    assert!(!cmd.continue_on_error);
    assert!(!cmd.all_files);
    assert!(!cmd.stage_fixed);
    assert!(cmd.glob.is_empty());
    assert!(cmd.file_types.is_empty());
}

#[test]
fn test_hook_definition_defaults() {
    // Test that HookDefinition has proper defaults
    let hook: HookDefinition =
        serde_json::from_str(r#"{}"#).expect("Failed to deserialize empty HookDefinition");

    assert!(!hook.parallel);
    assert!(!hook.skip);
    assert!(hook.commands.is_empty());
    assert!(hook.scripts.is_empty());
}
