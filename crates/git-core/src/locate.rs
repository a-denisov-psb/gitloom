//! Opening a folder that is not a repository (finding #60, ADR-044): find
//! the repository the folder lies in, so the UI can offer to open it.
//!
//! Blocking: reads file metadata. Pure otherwise (no gix, no `git`).

use std::path::{Path, PathBuf};

/// Most folders [`enclosing_repository`] looks at. Real paths are far
/// shorter; the limit only guards against unusual path forms.
pub const MAX_DEPTH: usize = 256;

/// The first of `start` and its parent folders that holds a `.git` entry,
/// a folder or a file (worktree, submodule), as an absolute path.
///
/// The walk is lexical (parents of the absolute path, symlinks are not
/// resolved), so it cannot loop and ends at the root of the drive or share.
/// Bare repositories are not looked for. `None` if `start` is not an
/// existing folder or no folder up to the root holds `.git`.
pub fn enclosing_repository(start: &Path) -> Option<PathBuf> {
    if !start.is_dir() {
        return None;
    }
    let start = std::path::absolute(start).unwrap_or_else(|_| start.to_path_buf());
    start
        .ancestors()
        .take(MAX_DEPTH)
        .find(|dir| has_git_entry(dir))
        .map(Path::to_path_buf)
}

/// `dir/.git` exists as a folder or a file (a symlink counts as well).
fn has_git_entry(dir: &Path) -> bool {
    std::fs::symlink_metadata(dir.join(".git")).is_ok()
}

/// `a` and `b` name the same folder: equal after resolving symlinks (and on
/// Windows the case of the letters); equal as absolute paths if either
/// cannot be resolved.
pub fn same_folder(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => {
            let absolute = |p: &Path| std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
            absolute(a) == absolute(b)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir() -> tempfile::TempDir {
        tempfile::tempdir().unwrap()
    }

    fn mkdir(path: &Path) -> PathBuf {
        std::fs::create_dir_all(path).unwrap();
        path.to_path_buf()
    }

    fn found(start: &Path) -> Option<PathBuf> {
        enclosing_repository(start).map(|p| p.canonicalize().unwrap())
    }

    fn canonical(path: &Path) -> Option<PathBuf> {
        Some(path.canonicalize().unwrap())
    }

    #[test]
    fn direct_parent_is_found() {
        let tmp = dir();
        let repo = mkdir(&tmp.path().join("repo"));
        mkdir(&repo.join(".git"));
        let sub = mkdir(&repo.join("src"));
        assert_eq!(found(&sub), canonical(&repo));
    }

    #[test]
    fn several_levels_up() {
        let tmp = dir();
        let repo = mkdir(&tmp.path().join("repo"));
        mkdir(&repo.join(".git"));
        let deep = mkdir(&repo.join("a/b/c/d"));
        assert_eq!(found(&deep), canonical(&repo));
    }

    #[test]
    fn the_nearest_repository_wins() {
        let tmp = dir();
        let outer = mkdir(&tmp.path().join("outer"));
        mkdir(&outer.join(".git"));
        let inner = mkdir(&outer.join("inner"));
        mkdir(&inner.join(".git"));
        let sub = mkdir(&inner.join("src"));
        assert_eq!(found(&sub), canonical(&inner));
    }

    #[test]
    fn git_file_counts() {
        let tmp = dir();
        let worktree = mkdir(&tmp.path().join("worktree"));
        std::fs::write(
            worktree.join(".git"),
            "gitdir: /elsewhere/.git/worktrees/w\n",
        )
        .unwrap();
        let sub = mkdir(&worktree.join("docs"));
        assert_eq!(found(&sub), canonical(&worktree));
    }

    #[test]
    fn start_folder_that_is_a_repository() {
        let tmp = dir();
        let repo = mkdir(&tmp.path().join("repo"));
        mkdir(&repo.join(".git"));
        assert_eq!(found(&repo), canonical(&repo));
    }

    #[test]
    fn no_repository_up_to_the_root() {
        // The temp folder itself must not lie in a repository for this test.
        let tmp = dir();
        if tmp.path().ancestors().any(has_git_entry) {
            return;
        }
        let sub = mkdir(&tmp.path().join("plain/folder"));
        assert_eq!(enclosing_repository(&sub), None);
    }

    #[test]
    fn missing_folder() {
        let tmp = dir();
        let repo = mkdir(&tmp.path().join("repo"));
        mkdir(&repo.join(".git"));
        assert_eq!(enclosing_repository(&repo.join("missing")), None);
    }

    #[test]
    fn a_file_is_not_a_start_folder() {
        let tmp = dir();
        let repo = mkdir(&tmp.path().join("repo"));
        mkdir(&repo.join(".git"));
        std::fs::write(repo.join("file.txt"), "x").unwrap();
        assert_eq!(enclosing_repository(&repo.join("file.txt")), None);
    }

    #[test]
    fn same_folder_compares_resolved_paths() {
        let tmp = dir();
        let a = mkdir(&tmp.path().join("a"));
        assert!(same_folder(&a, &a.join(".")));
        assert!(!same_folder(&a, tmp.path()));
        assert!(same_folder(
            Path::new("/missing/x"),
            Path::new("/missing/x/")
        ));
    }
}
