use std::{
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

use anyhow::Result;
use criterion::{Criterion, criterion_group, criterion_main};
use tempfile::TempDir;

// Current implementation using external git commands
mod command_impl {
    use super::*;

    pub fn get_staged_files_command(repo_path: &Path) -> Result<Vec<PathBuf>> {
        let output = Command::new("git")
            .args(["diff", "--cached", "--name-only"])
            .current_dir(repo_path)
            .output()?;

        if !output.status.success() {
            return Ok(Vec::new());
        }

        let stdout = String::from_utf8(output.stdout)?;
        Ok(stdout
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| repo_path.join(line.trim()))
            .collect())
    }

    pub fn get_all_files_command(repo_path: &Path) -> Result<Vec<PathBuf>> {
        let output = Command::new("git")
            .args(["ls-files"])
            .current_dir(repo_path)
            .output()?;

        if !output.status.success() {
            return Ok(Vec::new());
        }

        let stdout = String::from_utf8(output.stdout)?;
        Ok(stdout
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| repo_path.join(line.trim()))
            .collect())
    }

    pub fn discover_repo_command() -> Result<PathBuf> {
        let output = Command::new("git")
            .args(["rev-parse", "--show-toplevel"])
            .output()?;

        if !output.status.success() {
            anyhow::bail!("Not in a git repository");
        }

        let stdout = String::from_utf8(output.stdout)?;
        Ok(PathBuf::from(stdout.trim()))
    }
}

// libgit2 implementation
mod libgit2_impl {
    use git2::{Repository, StatusOptions, StatusShow};

    use super::*;

    pub fn get_staged_files_libgit2(repo: &Repository) -> Result<Vec<PathBuf>> {
        let mut opts = StatusOptions::new();
        opts.show(StatusShow::Index)
            .include_untracked(false)
            .include_ignored(false);

        let statuses = repo.statuses(Some(&mut opts))?;
        let workdir = repo.workdir().unwrap();

        let mut files = Vec::new();
        for entry in statuses.iter() {
            let status = entry.status();

            if (status.contains(git2::Status::INDEX_NEW)
                || status.contains(git2::Status::INDEX_MODIFIED)
                || status.contains(git2::Status::INDEX_DELETED)
                || status.contains(git2::Status::INDEX_RENAMED)
                || status.contains(git2::Status::INDEX_TYPECHANGE))
                && let Some(path) = entry.path()
            {
                files.push(workdir.join(path));
            }
        }

        Ok(files)
    }

    pub fn get_all_files_libgit2(repo: &Repository) -> Result<Vec<PathBuf>> {
        let index = repo.index()?;
        let workdir = repo.workdir().unwrap();

        let mut files = Vec::with_capacity(index.len());
        for entry in index.iter() {
            let path = std::str::from_utf8(&entry.path)?;
            files.push(workdir.join(path));
        }

        Ok(files)
    }

    pub fn discover_repo_libgit2() -> Result<Repository> {
        Ok(Repository::discover(".")?)
    }
}

// gix (gitoxide) implementation
mod gix_impl {
    use gix::{Repository, bstr::ByteSlice};

    use super::*;

    pub fn get_staged_files_gix(repo: &Repository) -> Result<Vec<PathBuf>> {
        let index = repo.index()?;
        let workdir = repo.workdir().unwrap();

        let mut files = Vec::new();
        for entry in index.entries() {
            let path = entry.path(&index);
            files.push(workdir.join(path.to_path_lossy().as_ref()));
        }

        // Note: This is simplified - proper implementation would check status
        Ok(files)
    }

    pub fn get_all_files_gix(repo: &Repository) -> Result<Vec<PathBuf>> {
        let index = repo.index()?;
        let workdir = repo.workdir().unwrap();

        let mut files = Vec::new();
        for entry in index.entries() {
            let path = entry.path(&index);
            files.push(workdir.join(path.to_path_lossy().as_ref()));
        }

        Ok(files)
    }

    pub fn discover_repo_gix() -> Result<Repository> {
        Ok(gix::discover(".")?)
    }
}

// Setup test repository
fn setup_test_repo() -> Result<TempDir> {
    let temp_dir = TempDir::new()?;
    let repo_path = temp_dir.path();

    // Initialize repo
    Command::new("git")
        .args(["init"])
        .current_dir(repo_path)
        .output()?;

    // Configure git
    Command::new("git")
        .args(["config", "user.email", "test@example.com"])
        .current_dir(repo_path)
        .output()?;

    Command::new("git")
        .args(["config", "user.name", "Test User"])
        .current_dir(repo_path)
        .output()?;

    // Create test files
    for i in 0..100 {
        let file_path = repo_path.join(format!("file_{i}.txt"));
        std::fs::write(&file_path, format!("Content of file {i}"))?;
    }

    // Add and commit files
    Command::new("git")
        .args(["add", "."])
        .current_dir(repo_path)
        .output()?;

    Command::new("git")
        .args(["commit", "-m", "Initial commit"])
        .current_dir(repo_path)
        .output()?;

    // Modify some files and stage them
    for i in 0..10 {
        let file_path = repo_path.join(format!("file_{i}.txt"));
        std::fs::write(&file_path, format!("Modified content of file {i}"))?;
    }

    Command::new("git")
        .args(["add", "."])
        .current_dir(repo_path)
        .output()?;

    Ok(temp_dir)
}

fn benchmark_staged_files(c: &mut Criterion) {
    let _test_repo = setup_test_repo().expect("Failed to setup test repo");

    // Use the actual guardy repo for more realistic benchmarking
    let repo_path = std::env::current_dir().unwrap();

    // Pre-open repositories for libgit2 and gix
    let git2_repo = git2::Repository::discover(&repo_path).expect("Failed to open with libgit2");
    let gix_repo = gix::discover(&repo_path).expect("Failed to open with gix");

    let mut group = c.benchmark_group("get_staged_files");
    group.measurement_time(Duration::from_secs(10));

    group.bench_function("command", |b| {
        b.iter(|| command_impl::get_staged_files_command(&repo_path).unwrap())
    });

    group.bench_function("libgit2", |b| {
        b.iter(|| libgit2_impl::get_staged_files_libgit2(&git2_repo).unwrap())
    });

    group.bench_function("gix", |b| {
        b.iter(|| gix_impl::get_staged_files_gix(&gix_repo).unwrap())
    });

    group.finish();
}

fn benchmark_all_files(c: &mut Criterion) {
    let repo_path = std::env::current_dir().unwrap();

    let git2_repo = git2::Repository::discover(&repo_path).expect("Failed to open with libgit2");
    let gix_repo = gix::discover(&repo_path).expect("Failed to open with gix");

    let mut group = c.benchmark_group("get_all_files");
    group.measurement_time(Duration::from_secs(10));

    group.bench_function("command", |b| {
        b.iter(|| command_impl::get_all_files_command(&repo_path).unwrap())
    });

    group.bench_function("libgit2", |b| {
        b.iter(|| libgit2_impl::get_all_files_libgit2(&git2_repo).unwrap())
    });

    group.bench_function("gix", |b| {
        b.iter(|| gix_impl::get_all_files_gix(&gix_repo).unwrap())
    });

    group.finish();
}

fn benchmark_repo_discovery(c: &mut Criterion) {
    let mut group = c.benchmark_group("repo_discovery");
    group.measurement_time(Duration::from_secs(5));

    group.bench_function("command", |b| {
        b.iter(|| command_impl::discover_repo_command().unwrap())
    });

    group.bench_function("libgit2", |b| {
        b.iter(|| libgit2_impl::discover_repo_libgit2().unwrap())
    });

    group.bench_function("gix", |b| b.iter(|| gix_impl::discover_repo_gix().unwrap()));

    group.finish();
}

criterion_group!(
    benches,
    benchmark_staged_files,
    benchmark_all_files,
    benchmark_repo_discovery
);
criterion_main!(benches);
