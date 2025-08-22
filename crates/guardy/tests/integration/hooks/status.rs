use std::fs;

use anyhow::Result;
use guardy::hooks::{install, status};
use tempfile::TempDir;

/// Test helper to create a temporary git repository
async fn create_test_git_repo() -> Result<(TempDir, std::path::PathBuf)> {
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
async fn test_hooks_status_no_hooks_installed() -> Result<()> {
    let (_temp_dir, repo_path) = create_test_git_repo().await?;

    // Test status when no hooks are installed
    let result = status::hooks_status_at(Some(&repo_path)).await;

    assert!(result.is_ok(), "Hooks status should succeed: {result:?}");

    Ok(())
}

#[tokio::test]
async fn test_hooks_status_with_all_hooks_installed() -> Result<()> {
    let (_temp_dir, repo_path) = create_test_git_repo().await?;

    // First install all hooks
    let install_result = install::install_hooks_at(false, None, Some(&repo_path)).await;
    assert!(install_result.is_ok(), "Install should succeed");

    // Now check status
    let result = status::hooks_status_at(Some(&repo_path)).await;

    assert!(result.is_ok(), "Hooks status should succeed: {result:?}");

    Ok(())
}

#[tokio::test]
async fn test_hooks_status_with_partial_hooks_installed() -> Result<()> {
    let (_temp_dir, repo_path) = create_test_git_repo().await?;

    // Install only specific hooks
    let hooks_to_install = vec!["pre-commit".to_string(), "commit-msg".to_string()];
    let install_result =
        install::install_hooks_at(false, Some(hooks_to_install), Some(&repo_path)).await;
    assert!(install_result.is_ok(), "Install should succeed");

    // Now check status
    let result = status::hooks_status_at(Some(&repo_path)).await;

    assert!(result.is_ok(), "Hooks status should succeed: {result:?}");

    Ok(())
}

#[tokio::test]
async fn test_hooks_status_with_conflicting_hooks() -> Result<()> {
    let (_temp_dir, repo_path) = create_test_git_repo().await?;

    let hooks_dir = repo_path.join(".git/hooks");
    fs::create_dir_all(&hooks_dir)?;

    // Create non-guardy hook (simulating conflict)
    let non_guardy_hook = hooks_dir.join("pre-commit");
    fs::write(
        &non_guardy_hook,
        "#!/bin/sh\n# Non-guardy hook\necho 'other tool'\n",
    )?;

    // Create guardy hook
    let guardy_hook = hooks_dir.join("commit-msg");
    fs::write(
        &guardy_hook,
        "#!/bin/sh\n# Guardy hook: commit-msg\nexec guardy hooks run commit-msg\n",
    )?;

    // Now check status (should detect conflict and one installed hook)
    let result = status::hooks_status_at(Some(&repo_path)).await;

    assert!(result.is_ok(), "Hooks status should succeed: {result:?}");

    Ok(())
}

#[tokio::test]
async fn test_hooks_status_outside_git_repo() -> Result<()> {
    let temp_dir = TempDir::new()?;

    // Test status outside git repo (should handle gracefully)
    let result = status::hooks_status_at(Some(temp_dir.path())).await;

    assert!(
        result.is_ok(),
        "Hooks status should succeed even outside git repo: {result:?}"
    );

    Ok(())
}

#[tokio::test]
async fn test_hooks_status_with_unreadable_hook() -> Result<()> {
    let (_temp_dir, repo_path) = create_test_git_repo().await?;

    let hooks_dir = repo_path.join(".git/hooks");
    fs::create_dir_all(&hooks_dir)?;

    // Create hook file that exists but might have permission issues
    let hook_path = hooks_dir.join("pre-commit");
    fs::write(&hook_path, "#!/bin/sh\necho 'test'\n")?;

    // Note: On most systems we can't easily create truly unreadable files in tests
    // but this tests the code path for when hooks exist but have unexpected content

    // Now check status
    let result = status::hooks_status_at(Some(&repo_path)).await;

    assert!(
        result.is_ok(),
        "Hooks status should succeed with non-guardy hooks: {result:?}"
    );

    Ok(())
}
