//! Deleting orphaned Git lock files (finding #61, ADR-049 amendment).
//!
//! A crashed Git process leaves `index.lock`, `HEAD.lock` or a ref lock
//! behind, and every later write fails until the file is gone. Gitloom
//! deletes such a file only on the user's click and only if all hard rules
//! hold:
//!
//! - the path has no `..` segment and is absolute;
//! - after resolving symbolic links it lies inside the repository's Git
//!   directory (for linked worktrees: its own Git directory or the common
//!   one);
//! - the file name ends with `.lock` and the file is a regular file (no
//!   symbolic link, no directory);
//! - no Git process runs on the machine (process list, checked again right
//!   before deleting).

use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use crate::{Error, Result};

/// A running process that counts as Git.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitProcess {
    pub pid: u32,
    pub name: String,
}

/// What [`remove`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoveOutcome {
    Removed,
    /// The file was already gone (counts as success).
    AlreadyGone,
}

/// What the lock dialog shows before the user decides (see [`check`]).
#[derive(Debug, Clone)]
pub struct LockCheck {
    /// The lock path passes the rules of [`validate`]; `Ok(false)` when the
    /// file no longer exists (nothing to delete, retrying is enough).
    pub deletable: Result<bool>,
    /// Age of the file (from its modification time), if known.
    pub age: Option<Duration>,
    /// Running Git processes; an error when the list could not be read.
    pub processes: Result<Vec<GitProcess>>,
}

/// Process name counts as Git: `git` or `git.exe` (any case), or a helper
/// whose name starts with `git-` (e.g. `git-remote-https`).
pub fn is_git_process(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let name = name.strip_suffix(".exe").unwrap_or(&name);
    name == "git" || name.starts_with("git-")
}

/// Git processes among `(pid, name)` pairs.
pub fn git_processes(all: impl IntoIterator<Item = (u32, String)>) -> Vec<GitProcess> {
    let mut found: Vec<GitProcess> = all
        .into_iter()
        .filter(|(_, name)| is_git_process(name))
        .map(|(pid, name)| GitProcess { pid, name })
        .collect();
    found.sort_by_key(|p| p.pid);
    found
}

/// Git processes running on this machine. An error when the process list
/// cannot be read (it does not even contain this process): callers must
/// then refuse to delete anything.
pub fn running_git_processes() -> Result<Vec<GitProcess>> {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

    let unreadable = || Error::Backend("Running Git processes could not be checked".into());
    if !sysinfo::IS_SUPPORTED_SYSTEM {
        return Err(unreadable());
    }
    let own = sysinfo::get_current_pid().map_err(|_| unreadable())?;
    let mut system = System::new();
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    let processes = system.processes();
    if !processes.contains_key(&own) {
        return Err(unreadable());
    }
    Ok(git_processes(processes.iter().map(|(pid, process)| {
        (pid.as_u32(), process.name().to_string_lossy().into_owned())
    })))
}

/// Git directory of the repository whose working tree is `workdir`.
pub fn git_dir_of(workdir: &Path) -> Result<PathBuf> {
    let repo =
        gix::open(workdir).map_err(|_| Error::NotARepository(workdir.display().to_string()))?;
    std::path::absolute(repo.git_dir()).map_err(|e| Error::Unreadable {
        path: repo.git_dir().display().to_string(),
        reason: e.to_string(),
    })
}

/// Checks `lock` against the rules (see the module documentation, process
/// list aside) and returns its resolved path. Nothing is deleted.
pub fn validate(git_dir: &Path, lock: &Path) -> Result<PathBuf> {
    let path = resolve_inside(git_dir, lock)?;
    let meta = std::fs::symlink_metadata(&path).map_err(|e| refused(lock, &e.to_string()))?;
    if meta.file_type().is_symlink() {
        return Err(refused(lock, "it is a symbolic link"));
    }
    if !meta.is_file() {
        return Err(refused(lock, "it is not a regular file"));
    }
    Ok(path)
}

/// Age of `lock` from its modification time; `None` if unknown.
pub fn age(lock: &Path) -> Option<Duration> {
    std::fs::symlink_metadata(lock)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|time| time.elapsed().ok())
}

/// Everything the lock dialog needs, read in the background.
pub fn check(git_dir: &Path, lock: &Path) -> LockCheck {
    check_with(git_dir, lock, running_git_processes)
}

/// [`check`] with the process list from `processes` (tests).
pub fn check_with(
    git_dir: &Path,
    lock: &Path,
    processes: impl FnOnce() -> Result<Vec<GitProcess>>,
) -> LockCheck {
    let deletable = match resolve_inside(git_dir, lock) {
        Ok(path) if !exists(&path) => Ok(false),
        Ok(_) => validate(git_dir, lock).map(|_| true),
        Err(error) => Err(error),
    };
    LockCheck {
        deletable,
        age: age(lock),
        processes: processes(),
    }
}

/// Deletes the orphaned lock file `lock` of the repository with Git
/// directory `git_dir`, after checking the rules and the process list again.
pub fn remove(git_dir: &Path, lock: &Path) -> Result<RemoveOutcome> {
    remove_with(git_dir, lock, running_git_processes)
}

/// [`remove`] with the process list from `processes` (tests).
pub fn remove_with(
    git_dir: &Path,
    lock: &Path,
    processes: impl FnOnce() -> Result<Vec<GitProcess>>,
) -> Result<RemoveOutcome> {
    let resolved = resolve_inside(git_dir, lock)?;
    if !exists(&resolved) {
        return Ok(RemoveOutcome::AlreadyGone);
    }
    let path = validate(git_dir, lock)?;
    if let Some(process) = processes()?.into_iter().next() {
        return Err(Error::GitRunning {
            name: process.name,
            pid: process.pid,
        });
    }
    let age = age(&path);
    match std::fs::remove_file(&path) {
        Ok(()) => {
            tracing::info!(
                path = %path.display(),
                age_secs = age.map(|a| a.as_secs()),
                "deleted orphaned Git lock file"
            );
            Ok(RemoveOutcome::Removed)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(RemoveOutcome::AlreadyGone),
        Err(e) => Err(Error::LockFile {
            path: lock.display().to_string(),
            reason: e.to_string(),
        }),
    }
}

/// [`check`] for the repository whose working tree is `workdir`.
pub fn check_in(workdir: &Path, lock: &Path) -> LockCheck {
    match git_dir_of(workdir) {
        Ok(git_dir) => check(&git_dir, lock),
        Err(error) => LockCheck {
            deletable: Err(error),
            age: age(lock),
            processes: running_git_processes(),
        },
    }
}

/// [`remove`] for the repository whose working tree is `workdir`.
pub fn remove_in(workdir: &Path, lock: &Path) -> Result<RemoveOutcome> {
    remove(&git_dir_of(workdir)?, lock)
}

/// "created 3 hours ago" style text for an age.
pub fn describe_age(age: Duration) -> String {
    let secs = age.as_secs();
    let (count, unit) = match secs {
        0..60 => return "created just now".into(),
        60..3_600 => (secs / 60, "minute"),
        3_600..86_400 => (secs / 3_600, "hour"),
        _ => (secs / 86_400, "day"),
    };
    let plural = if count == 1 { "" } else { "s" };
    format!("created {count} {unit}{plural} ago")
}

fn refused(lock: &Path, reason: &str) -> Error {
    Error::LockFile {
        path: lock.display().to_string(),
        reason: reason.to_owned(),
    }
}

fn exists(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// Lexical checks, then the resolved path, which must lie inside the Git
/// directory or the common one. The file itself is not resolved (a
/// symbolic link is refused by [`validate`], not followed).
fn resolve_inside(git_dir: &Path, lock: &Path) -> Result<PathBuf> {
    if lock
        .components()
        .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
    {
        return Err(refused(lock, "the path contains \"..\" or \".\""));
    }
    if !lock.is_absolute() {
        return Err(refused(lock, "the path is not absolute"));
    }
    let name = lock
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| n.len() > ".lock".len() && n.ends_with(".lock"))
        .ok_or_else(|| refused(lock, "it is not a Git lock file (*.lock)"))?;
    let parent = lock
        .parent()
        .ok_or_else(|| refused(lock, "it is not inside the Git directory"))?;
    let path = canonical_prefix(parent)
        .ok_or_else(|| refused(lock, "its folder cannot be read"))?
        .join(name);
    let roots = allowed_roots(git_dir);
    if roots.is_empty() {
        return Err(refused(lock, "the Git directory cannot be read"));
    }
    if !roots
        .iter()
        .any(|root| path.starts_with(root) && path != *root)
    {
        return Err(refused(lock, "it is not inside the Git directory"));
    }
    Ok(path)
}

/// `path` with its deepest existing ancestor canonicalized and the missing
/// rest appended (the path has no `..`, so this cannot leave the ancestor).
fn canonical_prefix(path: &Path) -> Option<PathBuf> {
    let mut rest = Vec::new();
    let mut current = path;
    loop {
        match current.canonicalize() {
            Ok(base) => {
                let mut resolved = base;
                resolved.extend(rest.iter().rev());
                return Some(resolved);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                rest.push(current.file_name()?.to_owned());
                current = current.parent()?;
            }
            Err(_) => return None,
        }
    }
}

/// Canonical Git directory and, for a linked worktree, the common one.
fn allowed_roots(git_dir: &Path) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let Ok(dir) = git_dir.canonicalize() else {
        return roots;
    };
    if let Ok(common) = std::fs::read_to_string(dir.join("commondir")) {
        if let Ok(common) = dir.join(common.trim_end()).canonicalize() {
            roots.push(common);
        }
    }
    roots.push(dir);
    roots
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none() -> Result<Vec<GitProcess>> {
        Ok(Vec::new())
    }

    fn git_running() -> Result<Vec<GitProcess>> {
        Ok(vec![GitProcess {
            pid: 42,
            name: "git".into(),
        }])
    }

    /// Temporary folder with `repo/.git/refs/heads` and a file outside.
    fn layout() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let git = dir.path().join("repo").join(".git");
        std::fs::create_dir_all(git.join("refs").join("heads")).unwrap();
        (dir, git)
    }

    #[test]
    fn git_process_names_are_recognized() {
        for name in [
            "git",
            "GIT.EXE",
            "git.exe",
            "Git",
            "git-remote-https",
            "git-remote-http",
            "git-credential-manager.exe",
        ] {
            assert!(is_git_process(name), "{name}");
        }
        for name in ["gitloom", "digit", "gitk", "legit", "git.sh", "", "github"] {
            assert!(!is_git_process(name), "{name}");
        }
        let found = git_processes([
            (7, "gitloom".into()),
            (9, "git-remote-https".into()),
            (3, "git.exe".into()),
        ]);
        assert_eq!(
            found.iter().map(|p| p.pid).collect::<Vec<_>>(),
            vec![3, 9],
            "sorted by pid"
        );
    }

    #[test]
    fn locks_inside_the_git_directory_are_valid() {
        let (_dir, git) = layout();
        for lock in [
            git.join("index.lock"),
            git.join("HEAD.lock"),
            git.join("refs").join("heads").join("x.lock"),
        ] {
            std::fs::write(&lock, "").unwrap();
            let valid = validate(&git, &lock).unwrap();
            assert_eq!(valid, lock.canonicalize().unwrap());
        }
    }

    #[test]
    fn paths_outside_or_not_lock_files_are_refused() {
        let (dir, git) = layout();
        let outside = dir.path().join("repo").join("file.lock");
        std::fs::write(&outside, "").unwrap();
        let plain = git.join("config");
        std::fs::write(&plain, "").unwrap();
        let folder = git.join("folder.lock");
        std::fs::create_dir(&folder).unwrap();
        let dotted = git.join("refs").join("..").join("index.lock");
        std::fs::write(git.join("index.lock"), "").unwrap();
        let bare_name = git.join(".lock");
        std::fs::write(&bare_name, "").unwrap();

        for (lock, reason) in [
            (outside.clone(), "not inside the Git directory"),
            (plain.clone(), "not a Git lock file"),
            (folder.clone(), "not a regular file"),
            (dotted.clone(), "\"..\""),
            (bare_name.clone(), "not a Git lock file"),
            (PathBuf::from("index.lock"), "not absolute"),
        ] {
            let error = validate(&git, &lock).unwrap_err().to_string();
            assert!(error.contains(reason), "{lock:?}: {error}");
            assert!(remove_with(&git, &lock, none).is_err(), "{lock:?}");
        }
        assert!(outside.exists() && plain.exists() && folder.exists());
        assert!(
            git.join("index.lock").exists(),
            "the `..` path deleted nothing"
        );
    }

    #[cfg(unix)]
    #[test]
    fn symbolic_links_are_refused() {
        let (dir, git) = layout();
        let target = dir.path().join("target.lock");
        std::fs::write(&target, "").unwrap();
        let link = git.join("index.lock");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let error = validate(&git, &link).unwrap_err().to_string();
        assert!(error.contains("symbolic link"), "{error}");
        assert!(remove_with(&git, &link, none).is_err());
        assert!(target.exists() && link.exists());

        // A folder link out of the Git directory is resolved and refused.
        let outside = dir.path().join("outside");
        std::fs::create_dir(&outside).unwrap();
        std::fs::write(outside.join("x.lock"), "").unwrap();
        std::os::unix::fs::symlink(&outside, git.join("refs").join("out")).unwrap();
        let through = git.join("refs").join("out").join("x.lock");
        let error = validate(&git, &through).unwrap_err().to_string();
        assert!(error.contains("not inside"), "{error}");
        assert!(outside.join("x.lock").exists());
    }

    #[test]
    fn remove_deletes_and_then_reports_already_gone() {
        let (_dir, git) = layout();
        let lock = git.join("HEAD.lock");
        std::fs::write(&lock, "").unwrap();
        assert!(matches!(
            remove_with(&git, &lock, none),
            Ok(RemoveOutcome::Removed)
        ));
        assert!(!lock.exists());
        assert!(matches!(
            remove_with(&git, &lock, none),
            Ok(RemoveOutcome::AlreadyGone)
        ));
        // A missing folder below the Git directory: nothing to delete either.
        let deep = git.join("refs").join("heads").join("a").join("b.lock");
        assert!(matches!(
            remove_with(&git, &deep, none),
            Ok(RemoveOutcome::AlreadyGone)
        ));
    }

    #[test]
    fn a_running_git_process_blocks_removal() {
        let (_dir, git) = layout();
        let lock = git.join("index.lock");
        std::fs::write(&lock, "").unwrap();
        assert!(matches!(
            remove_with(&git, &lock, git_running),
            Err(Error::GitRunning { ref name, pid: 42 }) if name == "git"
        ));
        let unreadable = || Err(Error::Backend("unreadable".into()));
        assert!(remove_with(&git, &lock, unreadable).is_err());
        assert!(lock.exists(), "nothing deleted");
    }

    #[test]
    fn worktree_locks_may_live_in_the_common_directory() {
        let (_dir, git) = layout();
        let worktree = git.join("worktrees").join("wt");
        std::fs::create_dir_all(&worktree).unwrap();
        std::fs::write(worktree.join("commondir"), "../..\n").unwrap();
        let head = worktree.join("HEAD.lock");
        let branch = git.join("refs").join("heads").join("x.lock");
        std::fs::write(&head, "").unwrap();
        std::fs::write(&branch, "").unwrap();
        assert!(validate(&worktree, &head).is_ok());
        assert!(validate(&worktree, &branch).is_ok());
    }

    #[test]
    fn check_reports_age_processes_and_whether_there_is_something_to_delete() {
        let (dir, git) = layout();
        let lock = git.join("index.lock");
        std::fs::write(&lock, "").unwrap();
        let found = check_with(&git, &lock, git_running);
        assert!(matches!(found.deletable, Ok(true)));
        assert!(found.age.is_some());
        assert!(matches!(found.processes.as_deref(), Ok([p]) if p.pid == 42));

        std::fs::remove_file(&lock).unwrap();
        assert!(matches!(check_with(&git, &lock, none).deletable, Ok(false)));
        let outside = dir.path().join("x.lock");
        assert!(check_with(&git, &outside, none).deletable.is_err());
    }

    #[test]
    fn ages_read_naturally() {
        let secs = Duration::from_secs;
        assert_eq!(describe_age(secs(5)), "created just now");
        assert_eq!(describe_age(secs(60)), "created 1 minute ago");
        assert_eq!(describe_age(secs(3 * 3_600 + 5)), "created 3 hours ago");
        assert_eq!(describe_age(secs(2 * 86_400)), "created 2 days ago");
    }

    #[test]
    fn git_dir_of_finds_the_git_directory() {
        let dir = tempfile::tempdir().unwrap();
        let status = std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(dir.path())
            .status()
            .unwrap();
        assert!(status.success());
        let git = git_dir_of(dir.path()).unwrap();
        assert_eq!(
            git.canonicalize().unwrap(),
            dir.path().join(".git").canonicalize().unwrap()
        );
    }
}
