use std::{fs, path::PathBuf};

use anyhow::Result;
use tempfile::TempDir;

/// Test helper to create a temporary git repository
/// Returns the temp directory and the path to the repo
async fn create_test_git_repo() -> Result<(TempDir, PathBuf)> {
    let temp_dir = TempDir::new()?;
    let repo_path = temp_dir.path().to_path_buf();

    // Initialize git repo
    std::process::Command::new("git")
        .args(["init"])
        .current_dir(&repo_path)
        .output()?;

    // Set up basic git config to avoid warnings
    std::process::Command::new("git")
        .args(["config", "user.name", "Test User"])
        .current_dir(&repo_path)
        .output()?;

    std::process::Command::new("git")
        .args(["config", "user.email", "test@example.com"])
        .current_dir(&repo_path)
        .output()?;

    Ok((temp_dir, repo_path))
}

#[tokio::test]
async fn test_install_all_hooks() -> Result<()> {
    let (_temp_dir, repo_path) = create_test_git_repo().await?;

    // Run install with specific path
    let result = guardy::hooks::install::install_hooks_at(false, None, Some(&repo_path)).await;

    assert!(result.is_ok(), "Install should succeed: {result:?}");

    // Verify hooks were created
    let hooks_dir = repo_path.join(".git/hooks");
    assert!(hooks_dir.join("pre-commit").exists());
    assert!(hooks_dir.join("commit-msg").exists());
    assert!(hooks_dir.join("post-checkout").exists());
    assert!(hooks_dir.join("pre-push").exists());

    // Verify hook content
    let pre_commit_content = fs::read_to_string(hooks_dir.join("pre-commit"))?;
    assert!(pre_commit_content.contains("guardy hooks run pre-commit"));

    println!("✅ All hooks installed successfully");
    Ok(())
}

#[tokio::test]
async fn test_install_specific_hooks() -> Result<()> {
    let (_temp_dir, repo_path) = create_test_git_repo().await?;

    // Install only pre-commit and commit-msg
    let result = guardy::hooks::install::install_hooks_at(
        false,
        Some(vec!["pre-commit".to_string(), "commit-msg".to_string()]),
        Some(&repo_path),
    )
    .await;

    assert!(result.is_ok());

    // Verify only specified hooks were created
    let hooks_dir = repo_path.join(".git/hooks");
    assert!(hooks_dir.join("pre-commit").exists());
    assert!(hooks_dir.join("commit-msg").exists());
    assert!(!hooks_dir.join("post-checkout").exists());
    assert!(!hooks_dir.join("pre-push").exists());

    println!("✅ Specific hooks installed successfully");
    Ok(())
}

#[tokio::test]
async fn test_install_force_overwrite() -> Result<()> {
    let (_temp_dir, repo_path) = create_test_git_repo().await?;
    let hooks_dir = repo_path.join(".git/hooks");
    fs::create_dir_all(&hooks_dir)?;

    // Create an existing hook
    let existing_hook = hooks_dir.join("pre-commit");
    fs::write(&existing_hook, "#!/bin/sh\necho 'existing hook'")?;

    // Try install without force (should skip)
    let result = guardy::hooks::install::install_hooks_at(false, None, Some(&repo_path)).await;

    assert!(result.is_ok());
    let content = fs::read_to_string(&existing_hook)?;
    assert!(content.contains("existing hook")); // Should not be overwritten

    // Now install with force
    let result = guardy::hooks::install::install_hooks_at(true, None, Some(&repo_path)).await;

    assert!(result.is_ok());
    let content = fs::read_to_string(&existing_hook)?;
    assert!(content.contains("guardy hooks run")); // Should be overwritten

    println!("✅ Force overwrite works correctly");
    Ok(())
}

#[tokio::test]
async fn test_install_creates_hooks_directory() -> Result<()> {
    let (_temp_dir, repo_path) = create_test_git_repo().await?;

    // Remove hooks directory if it exists
    let hooks_dir = repo_path.join(".git/hooks");
    if hooks_dir.exists() {
        fs::remove_dir_all(&hooks_dir)?;
    }

    // Install should create the directory
    let result = guardy::hooks::install::install_hooks_at(false, None, Some(&repo_path)).await;

    assert!(result.is_ok());
    assert!(hooks_dir.exists());

    println!("✅ Hooks directory created successfully");
    Ok(())
}

#[tokio::test]
async fn test_uninstall_all_guardy_hooks() -> Result<()> {
    let (_temp_dir, repo_path) = create_test_git_repo().await?;

    // First install hooks
    guardy::hooks::install::install_hooks_at(false, None, Some(&repo_path)).await?;

    // Now uninstall all (force=true to skip prompts in tests)
    let result = guardy::hooks::uninstall::uninstall_hooks_at(None, true, Some(&repo_path)).await;

    assert!(result.is_ok());

    // Verify hooks were removed
    let hooks_dir = repo_path.join(".git/hooks");
    assert!(!hooks_dir.join("pre-commit").exists());
    assert!(!hooks_dir.join("commit-msg").exists());
    assert!(!hooks_dir.join("post-checkout").exists());
    assert!(!hooks_dir.join("pre-push").exists());

    println!("✅ All guardy hooks uninstalled successfully");
    Ok(())
}

#[tokio::test]
async fn test_uninstall_specific_hooks() -> Result<()> {
    let (_temp_dir, repo_path) = create_test_git_repo().await?;

    // First install all hooks
    guardy::hooks::install::install_hooks_at(false, None, Some(&repo_path)).await?;

    // Uninstall only pre-commit and commit-msg (force=true to skip prompts in tests)
    let result = guardy::hooks::uninstall::uninstall_hooks_at(
        Some(vec!["pre-commit".to_string(), "commit-msg".to_string()]),
        true,
        Some(&repo_path),
    )
    .await;

    assert!(result.is_ok());

    // Verify only specified hooks were removed
    let hooks_dir = repo_path.join(".git/hooks");
    assert!(!hooks_dir.join("pre-commit").exists());
    assert!(!hooks_dir.join("commit-msg").exists());
    assert!(hooks_dir.join("post-checkout").exists());
    assert!(hooks_dir.join("pre-push").exists());

    println!("✅ Specific hooks uninstalled successfully");
    Ok(())
}

#[tokio::test]
async fn test_uninstall_ignores_non_guardy_hooks() -> Result<()> {
    let (_temp_dir, repo_path) = create_test_git_repo().await?;
    let hooks_dir = repo_path.join(".git/hooks");
    fs::create_dir_all(&hooks_dir)?;

    // Create a non-guardy hook
    let custom_hook = hooks_dir.join("pre-commit");
    fs::write(&custom_hook, "#!/bin/sh\necho 'custom hook'")?;

    // Create a guardy hook
    let guardy_hook = hooks_dir.join("post-checkout");
    fs::write(
        &guardy_hook,
        "#!/bin/sh\n# Auto-generated by guardy\nguardy hooks run post-checkout",
    )?;

    // Uninstall should only remove guardy hooks (force=true to skip prompts in tests)
    let result = guardy::hooks::uninstall::uninstall_hooks_at(None, true, Some(&repo_path)).await;

    assert!(result.is_ok());

    // Verify custom hook still exists
    assert!(custom_hook.exists());
    let content = fs::read_to_string(&custom_hook)?;
    assert!(content.contains("custom hook"));

    // Verify guardy hook was removed
    assert!(!guardy_hook.exists());

    println!("✅ Non-guardy hooks preserved during uninstall");
    Ok(())
}
