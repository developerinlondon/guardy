use guardy::config::hooks::{ConventionalCommitsConfig, HookDefinition};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

/// Helper to create a temporary commit message file
fn create_commit_msg_file(content: &str) -> (TempDir, PathBuf) {
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("COMMIT_EDITMSG");
    fs::write(&file_path, content).unwrap();
    (temp_dir, file_path)
}

/// Helper to create a HookDefinition with conventional commits config
fn create_hook_def(config: Option<ConventionalCommitsConfig>) -> HookDefinition {
    HookDefinition {
        parallel: false,
        skip: false,
        builtin: vec!["conventional_commits".to_string()],
        commands: HashMap::new(),
        scripts: HashMap::new(),
        conventional_commits: config,
    }
}

#[test]
fn test_conventional_commits_config_default() {
    let config = ConventionalCommitsConfig::default();
    assert!(config.allowed_types.is_none());
    assert!(!config.enforce_scope);
}

#[test]
fn test_conventional_commits_config_custom_types() {
    let config = ConventionalCommitsConfig {
        allowed_types: Some(vec!["feat".to_string(), "fix".to_string()]),
        enforce_scope: false,
    };

    assert_eq!(config.allowed_types.as_ref().unwrap().len(), 2);
    assert!(
        config
            .allowed_types
            .as_ref()
            .unwrap()
            .contains(&"feat".to_string())
    );
    assert!(
        config
            .allowed_types
            .as_ref()
            .unwrap()
            .contains(&"fix".to_string())
    );
}

#[test]
fn test_conventional_commits_config_enforce_scope() {
    let config = ConventionalCommitsConfig {
        allowed_types: None,
        enforce_scope: true,
    };

    assert!(config.enforce_scope);
    assert!(config.allowed_types.is_none());
}

#[test]
fn test_hook_definition_with_config() {
    let config = ConventionalCommitsConfig {
        allowed_types: Some(vec!["custom".to_string()]),
        enforce_scope: true,
    };

    let hook_def = create_hook_def(Some(config.clone()));

    assert!(hook_def.conventional_commits.is_some());
    let conv_config = hook_def.conventional_commits.as_ref().unwrap();
    assert_eq!(conv_config.allowed_types.as_ref().unwrap()[0], "custom");
    assert!(conv_config.enforce_scope);
}

#[test]
fn test_hook_definition_without_config() {
    let hook_def = create_hook_def(None);
    assert!(hook_def.conventional_commits.is_none());
}

#[test]
fn test_commit_message_file_creation() {
    let (_temp_dir, file_path) = create_commit_msg_file("feat(api): test message");

    assert!(file_path.exists());
    let content = fs::read_to_string(&file_path).unwrap();
    assert_eq!(content, "feat(api): test message");
}

#[test]
fn test_commit_message_with_breaking_change() {
    let (_temp_dir, file_path) = create_commit_msg_file("feat(api)!: breaking change");

    let content = fs::read_to_string(&file_path).unwrap();
    assert!(content.contains("!"));
    assert!(content.starts_with("feat(api)!:"));
}

#[test]
fn test_commit_message_without_scope() {
    let (_temp_dir, file_path) = create_commit_msg_file("docs: update README");

    let content = fs::read_to_string(&file_path).unwrap();
    assert!(content.starts_with("docs:"));
    assert!(!content.contains("("));
}

#[test]
fn test_commit_message_with_comments() {
    let msg = "feat(api): test message\n# This is a comment\n# Another comment";
    let (_temp_dir, file_path) = create_commit_msg_file(msg);

    let content = fs::read_to_string(&file_path).unwrap();
    assert!(content.contains("# This is a comment"));
    assert!(content.contains("feat(api): test message"));
}

#[test]
fn test_multiple_hook_configs() {
    // Test that different configurations can coexist
    let config1 = ConventionalCommitsConfig {
        allowed_types: Some(vec!["feat".to_string()]),
        enforce_scope: false,
    };

    let config2 = ConventionalCommitsConfig {
        allowed_types: Some(vec!["fix".to_string(), "chore".to_string()]),
        enforce_scope: true,
    };

    let hook1 = create_hook_def(Some(config1));
    let hook2 = create_hook_def(Some(config2));

    assert_ne!(
        hook1.conventional_commits.as_ref().unwrap().allowed_types,
        hook2.conventional_commits.as_ref().unwrap().allowed_types
    );
    assert_ne!(
        hook1.conventional_commits.as_ref().unwrap().enforce_scope,
        hook2.conventional_commits.as_ref().unwrap().enforce_scope
    );
}

#[test]
fn test_config_serialization() {
    use serde_yaml_bw as serde_yaml;

    let config = ConventionalCommitsConfig {
        allowed_types: Some(vec!["feat".to_string(), "fix".to_string()]),
        enforce_scope: true,
    };

    let yaml = serde_yaml::to_string(&config).unwrap();
    assert!(yaml.contains("allowed-types")); // kebab-case
    assert!(yaml.contains("enforce-scope"));
    assert!(yaml.contains("feat"));
    assert!(yaml.contains("fix"));
}

#[test]
fn test_config_deserialization() {
    use serde_yaml_bw as serde_yaml;

    let yaml = r#"
allowed-types:
  - feat
  - fix
  - custom
enforce-scope: true
"#;

    let config: ConventionalCommitsConfig = serde_yaml::from_str(yaml).unwrap();
    assert_eq!(config.allowed_types.as_ref().unwrap().len(), 3);
    assert!(config.enforce_scope);
    assert!(
        config
            .allowed_types
            .as_ref()
            .unwrap()
            .contains(&"custom".to_string())
    );
}

#[test]
fn test_partial_config_deserialization() {
    use serde_yaml_bw as serde_yaml;

    // Only allowed-types specified
    let yaml1 = r#"
allowed-types:
  - feat
  - fix
"#;

    let config1: ConventionalCommitsConfig = serde_yaml::from_str(yaml1).unwrap();
    assert!(config1.allowed_types.is_some());
    assert!(!config1.enforce_scope); // default

    // Only enforce-scope specified
    let yaml2 = r#"
enforce-scope: true
"#;

    let config2: ConventionalCommitsConfig = serde_yaml::from_str(yaml2).unwrap();
    assert!(config2.allowed_types.is_none()); // default
    assert!(config2.enforce_scope);
}

#[test]
fn test_empty_config_deserialization() {
    use serde_yaml_bw as serde_yaml;

    let yaml = "{}";

    let config: ConventionalCommitsConfig = serde_yaml::from_str(yaml).unwrap();
    assert!(config.allowed_types.is_none());
    assert!(!config.enforce_scope);
}

#[test]
fn test_hook_definition_full_config() {
    use serde_yaml_bw as serde_yaml;

    let yaml = r#"
builtin: ["conventional_commits"]
conventional-commits:
  allowed-types:
    - feat
    - fix
    - custom
  enforce-scope: true
"#;

    let hook_def: HookDefinition = serde_yaml::from_str(yaml).unwrap();
    assert_eq!(hook_def.builtin.len(), 1);
    assert_eq!(hook_def.builtin[0], "conventional_commits");

    let config = hook_def.conventional_commits.as_ref().unwrap();
    assert_eq!(config.allowed_types.as_ref().unwrap().len(), 3);
    assert!(config.enforce_scope);
}
