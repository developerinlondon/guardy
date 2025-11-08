use guardy::git::GitRepo;
use std::fs;
use tempfile::TempDir;

/// Helper to create a temporary git repository
fn create_test_repo() -> (TempDir, GitRepo) {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path();

    // Initialize git repository
    std::process::Command::new("git")
        .args(["init"])
        .current_dir(repo_path)
        .output()
        .unwrap();

    // Configure git user for commits
    std::process::Command::new("git")
        .args(["config", "user.name", "Test User"])
        .current_dir(repo_path)
        .output()
        .unwrap();

    std::process::Command::new("git")
        .args(["config", "user.email", "test@example.com"])
        .current_dir(repo_path)
        .output()
        .unwrap();

    let repo = GitRepo::open(repo_path).unwrap();
    (temp_dir, repo)
}

#[test]
fn test_get_status_clean_repo() {
    let (_temp_dir, repo) = create_test_repo();

    // Add and commit a file to have a valid HEAD
    let test_file = repo.path.join("test.txt");
    fs::write(&test_file, "test content").unwrap();

    std::process::Command::new("git")
        .args(["add", "test.txt"])
        .current_dir(&repo.path)
        .output()
        .unwrap();

    std::process::Command::new("git")
        .args(["commit", "-m", "Initial commit"])
        .current_dir(&repo.path)
        .output()
        .unwrap();

    // Repository should be clean now
    let status = repo.get_status().unwrap();
    assert!(
        status.is_empty(),
        "Expected clean repository, but found: {:?}",
        status
    );
}

#[test]
fn test_get_status_modified_file() {
    let (_temp_dir, repo) = create_test_repo();

    // Add and commit a file
    let test_file = repo.path.join("test.txt");
    fs::write(&test_file, "original content").unwrap();

    std::process::Command::new("git")
        .args(["add", "test.txt"])
        .current_dir(&repo.path)
        .output()
        .unwrap();

    std::process::Command::new("git")
        .args(["commit", "-m", "Initial commit"])
        .current_dir(&repo.path)
        .output()
        .unwrap();

    // Modify the file
    fs::write(&test_file, "modified content").unwrap();

    // Should detect the modification
    let status = repo.get_status().unwrap();
    assert_eq!(status.len(), 1);
    assert!(
        status[0].contains(" M") && status[0].contains("test.txt"),
        "Expected modified file, got: {:?}",
        status
    );
}

#[test]
fn test_get_status_untracked_file() {
    let (_temp_dir, repo) = create_test_repo();

    // Add and commit a file to have a valid HEAD
    let test_file = repo.path.join("test.txt");
    fs::write(&test_file, "test content").unwrap();

    std::process::Command::new("git")
        .args(["add", "test.txt"])
        .current_dir(&repo.path)
        .output()
        .unwrap();

    std::process::Command::new("git")
        .args(["commit", "-m", "Initial commit"])
        .current_dir(&repo.path)
        .output()
        .unwrap();

    // Create an untracked file
    let untracked_file = repo.path.join("untracked.txt");
    fs::write(&untracked_file, "untracked content").unwrap();

    // Should detect the untracked file
    let status = repo.get_status().unwrap();
    assert_eq!(status.len(), 1);
    assert!(
        status[0].contains("??") && status[0].contains("untracked.txt"),
        "Expected untracked file, got: {:?}",
        status
    );
}

#[test]
fn test_get_status_staged_file() {
    let (_temp_dir, repo) = create_test_repo();

    // Add and commit a file
    let test_file = repo.path.join("test.txt");
    fs::write(&test_file, "original content").unwrap();

    std::process::Command::new("git")
        .args(["add", "test.txt"])
        .current_dir(&repo.path)
        .output()
        .unwrap();

    std::process::Command::new("git")
        .args(["commit", "-m", "Initial commit"])
        .current_dir(&repo.path)
        .output()
        .unwrap();

    // Modify and stage the file
    fs::write(&test_file, "modified content").unwrap();
    std::process::Command::new("git")
        .args(["add", "test.txt"])
        .current_dir(&repo.path)
        .output()
        .unwrap();

    // Note: get_status() checks index vs worktree
    // When a file is staged, index == worktree, so no difference is detected
    // This is expected behavior - staged files don't show up in index-worktree status
    let status = repo.get_status().unwrap();
    assert!(
        status.is_empty(),
        "Expected clean worktree (staged changes are in index), but found: {:?}",
        status
    );
}

#[test]
fn test_get_status_deleted_file() {
    let (_temp_dir, repo) = create_test_repo();

    // Add and commit a file
    let test_file = repo.path.join("test.txt");
    fs::write(&test_file, "test content").unwrap();

    std::process::Command::new("git")
        .args(["add", "test.txt"])
        .current_dir(&repo.path)
        .output()
        .unwrap();

    std::process::Command::new("git")
        .args(["commit", "-m", "Initial commit"])
        .current_dir(&repo.path)
        .output()
        .unwrap();

    // Delete the file
    fs::remove_file(&test_file).unwrap();

    // Should detect the deletion
    let status = repo.get_status().unwrap();
    assert_eq!(status.len(), 1);
    assert!(
        status[0].contains(" D") && status[0].contains("test.txt"),
        "Expected deleted file, got: {:?}",
        status
    );
}

#[test]
fn test_get_status_multiple_changes() {
    let (_temp_dir, repo) = create_test_repo();

    // Add and commit initial files
    let file1 = repo.path.join("file1.txt");
    let file2 = repo.path.join("file2.txt");
    fs::write(&file1, "content1").unwrap();
    fs::write(&file2, "content2").unwrap();

    std::process::Command::new("git")
        .args(["add", "."])
        .current_dir(&repo.path)
        .output()
        .unwrap();

    std::process::Command::new("git")
        .args(["commit", "-m", "Initial commit"])
        .current_dir(&repo.path)
        .output()
        .unwrap();

    // Modify file1
    fs::write(&file1, "modified content1").unwrap();

    // Create untracked file3
    let file3 = repo.path.join("file3.txt");
    fs::write(&file3, "content3").unwrap();

    // Delete file2
    fs::remove_file(&file2).unwrap();

    // Should detect all three changes
    let status = repo.get_status().unwrap();
    assert_eq!(status.len(), 3, "Expected 3 changes, got: {:?}", status);

    // Verify we have modified, deleted, and untracked
    let status_str = status.join("\n");
    assert!(status_str.contains("file1.txt"), "Missing file1.txt");
    assert!(status_str.contains("file2.txt"), "Missing file2.txt");
    assert!(status_str.contains("file3.txt"), "Missing file3.txt");
}
