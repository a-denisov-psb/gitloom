// Integration tests are test-only code; helpers outside `#[test]` may panic.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use std::path::Path;

use git_core::lockfile::{self, GitProcess, RemoveOutcome};
use git_core::{locked_file, Result};
use support::TestRepo;

/// No Git process running (the real list would see other tests' `git`).
fn none() -> Result<Vec<GitProcess>> {
    Ok(Vec::new())
}

/// The maintainer's case (finding #61): a crashed process left
/// `HEAD.lock`, the checkout fails; deleting the named lock lets it pass.
#[test]
fn an_orphaned_head_lock_is_deleted_and_the_checkout_then_works() {
    let repo = TestRepo::new();
    repo.commit("a.txt", "a\n", "Base");
    repo.branch("develop");
    let lock = repo.path().join(".git").join("HEAD.lock");
    std::fs::write(&lock, "").unwrap();

    assert!(!repo.try_git(&["checkout", "-q", "develop"]));
    let stderr = repo_checkout_error(repo.path());
    let named = locked_file(&stderr).expect("lock error");
    assert!(named.ends_with("HEAD.lock"), "{named}");

    let git_dir = lockfile::git_dir_of(repo.path()).unwrap();
    let found = lockfile::check_with(&git_dir, Path::new(named), none);
    assert!(matches!(found.deletable, Ok(true)));
    assert!(found.age.is_some());
    assert!(matches!(
        lockfile::remove_with(&git_dir, Path::new(named), none),
        Ok(RemoveOutcome::Removed)
    ));
    assert!(!lock.exists());
    assert!(repo.try_git(&["checkout", "-q", "develop"]));
}

#[test]
fn an_orphaned_ref_lock_is_deleted() {
    let repo = TestRepo::new();
    repo.commit("a.txt", "a\n", "Base");
    repo.branch("x");
    let lock = repo
        .path()
        .join(".git")
        .join("refs")
        .join("heads")
        .join("x.lock");
    std::fs::write(&lock, "").unwrap();
    assert!(!repo.try_git(&["branch", "-f", "x", "HEAD"]));

    let git_dir = lockfile::git_dir_of(repo.path()).unwrap();
    assert!(matches!(
        lockfile::remove_with(&git_dir, &lock, none),
        Ok(RemoveOutcome::Removed)
    ));
    assert!(repo.try_git(&["branch", "-f", "x", "HEAD"]));
}

#[test]
fn files_of_the_working_tree_are_never_deleted() {
    let repo = TestRepo::new();
    repo.commit("a.txt", "a\n", "Base");
    let inside_worktree = repo.path().join("build.lock");
    std::fs::write(&inside_worktree, "").unwrap();
    let git_dir = lockfile::git_dir_of(repo.path()).unwrap();
    assert!(lockfile::remove_with(&git_dir, &inside_worktree, none).is_err());
    let sneaky = repo.path().join(".git").join("..").join("build.lock");
    assert!(lockfile::remove_with(&git_dir, &sneaky, none).is_err());
    assert!(inside_worktree.exists());
}

/// Git's message of a failed `git checkout develop`.
fn repo_checkout_error(dir: &Path) -> String {
    let output = std::process::Command::new("git")
        .args(["checkout", "-q", "develop"])
        .current_dir(dir)
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stderr).into_owned()
}
