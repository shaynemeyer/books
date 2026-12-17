//! Path-traversal and symlink confinement hardening for Project C (`diskmap`).
//!
//! Added in Chapter 28 (Security Engineering in Rust):
//! - [`ConfinedRoot`] pins a canonical workspace/scan root directory once and
//!   resolves untrusted relative paths strictly inside that root.
//! - Rejects NUL bytes, absolute/prefix paths (defending against `Path::join`
//!   silently replacing the base), lexical `..` escapes, any intermediate or
//!   final symbolic link component, and sibling-prefix collisions via
//!   component-wise `Path::starts_with`.
//! - Exposes [`ConfinedRoot::walk_dir`] and [`ConfinedRoot::move_to_trash_dir`]
//!   so higher layers (including Project F's MCP server in Chapter 33) can
//!   expose `diskmap` safely to untrusted callers.

#![forbid(unsafe_code)]

use crate::trash::{TrashRecord, move_to_trash_dir};
use crate::walk::{WalkReport, walk_dir};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

/// Reason a path operation was rejected by [`ConfinedRoot`].
#[derive(Debug)]
pub enum PathViolation {
    NotADirectory(PathBuf),
    EmptyPath,
    InteriorNul,
    AbsoluteOrPrefix,
    TraversalEscape,
    SymlinkDisallowed(PathBuf),
    OutsideRoot,
    CannotTargetRoot,
    Io(io::Error),
}

impl std::fmt::Display for PathViolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotADirectory(p) => {
                write!(f, "confined root `{}` is not a directory", p.display())
            }
            Self::EmptyPath => write!(f, "path must not be empty"),
            Self::InteriorNul => write!(f, "path contains a NUL byte"),
            Self::AbsoluteOrPrefix => write!(f, "absolute or prefixed paths are not allowed"),
            Self::TraversalEscape => write!(f, "path traversal (`..`) escapes confined root"),
            Self::SymlinkDisallowed(p) => {
                write!(
                    f,
                    "symbolic link `{}` is not allowed inside confined root",
                    p.display()
                )
            }
            Self::OutsideRoot => write!(f, "resolved path lies outside confined root"),
            Self::CannotTargetRoot => {
                write!(f, "refusing to trash the confined root directory itself")
            }
            Self::Io(err) => write!(f, "I/O error: {err}"),
        }
    }
}

impl std::error::Error for PathViolation {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for PathViolation {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

/// A canonicalized base directory that confines all relative path lookups,
/// scans, and Trash moves strictly inside its subtree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfinedRoot {
    canonical_root: PathBuf,
}

impl ConfinedRoot {
    /// Pins `root` as a confined root directory.
    ///
    /// Canonicalizes `root` once (resolving OS-level mount symlinks such as
    /// macOS `/var -> /private/var`) and verifies that it is a real directory.
    pub fn new(root: impl AsRef<Path>) -> Result<Self, PathViolation> {
        let canonical_root = fs::canonicalize(root.as_ref())?;
        if !fs::metadata(&canonical_root)?.is_dir() {
            return Err(PathViolation::NotADirectory(canonical_root));
        }
        Ok(Self { canonical_root })
    }

    /// Returns the canonical root path.
    pub fn root(&self) -> &Path {
        &self.canonical_root
    }

    /// Normalizes a relative candidate path lexically inside `self` without
    /// touching the filesystem.
    pub fn normalize_relative(
        &self,
        candidate: impl AsRef<Path>,
    ) -> Result<PathBuf, PathViolation> {
        let candidate = candidate.as_ref();
        if candidate.as_os_str().is_empty() {
            return Err(PathViolation::EmptyPath);
        }
        if candidate.to_string_lossy().contains('\0') {
            return Err(PathViolation::InteriorNul);
        }

        let mut rel = PathBuf::new();
        for comp in candidate.components() {
            match comp {
                Component::Prefix(_) | Component::RootDir => {
                    return Err(PathViolation::AbsoluteOrPrefix);
                }
                Component::CurDir => {}
                Component::ParentDir => {
                    if !rel.pop() {
                        return Err(PathViolation::TraversalEscape);
                    }
                }
                Component::Normal(part) => rel.push(part),
            }
        }
        Ok(rel)
    }

    /// Resolves an existing relative path inside `self`, rejecting any symlink
    /// component along the path and confirming component-wise containment.
    pub fn resolve_existing(&self, candidate: impl AsRef<Path>) -> Result<PathBuf, PathViolation> {
        let rel = self.normalize_relative(candidate)?;
        let mut cur = self.canonical_root.clone();

        for comp in rel.components() {
            cur.push(comp.as_os_str());
            let meta = fs::symlink_metadata(&cur)?;
            if meta.file_type().is_symlink() {
                return Err(PathViolation::SymlinkDisallowed(cur));
            }
        }

        let canonical_target = fs::canonicalize(&cur)?;
        if !canonical_target.starts_with(&self.canonical_root) {
            return Err(PathViolation::OutsideRoot);
        }
        Ok(canonical_target)
    }

    /// Walks either the confined root itself (`"."`) or a symlink-free
    /// subdirectory strictly inside it.
    pub fn walk_dir(&self, subdir: impl AsRef<Path>) -> Result<WalkReport, PathViolation> {
        let target = self.resolve_existing(subdir)?;
        if !fs::symlink_metadata(&target)?.is_dir() {
            return Err(PathViolation::NotADirectory(target));
        }
        Ok(walk_dir(&target)?)
    }

    /// Moves a strictly confined entry (never the root itself and never via a
    /// symlink) into a non-symlink `trash_dir`.
    pub fn move_to_trash_dir(
        &self,
        target: impl AsRef<Path>,
        trash_dir: impl AsRef<Path>,
    ) -> Result<TrashRecord, PathViolation> {
        let resolved = self.resolve_existing(target)?;
        if resolved == self.canonical_root {
            return Err(PathViolation::CannotTargetRoot);
        }

        let trash_dir = trash_dir.as_ref();
        if let Ok(meta) = fs::symlink_metadata(trash_dir)
            && meta.file_type().is_symlink()
        {
            return Err(PathViolation::SymlinkDisallowed(trash_dir.to_path_buf()));
        }

        Ok(move_to_trash_dir(&resolved, trash_dir)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("diskmap-conf-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn confined_root_blocks_traversal_absolute_and_root_trash() {
        let base = temp_dir("basic");
        let root_path = base.join("workspace");
        let sibling_path = base.join("workspace-secret");
        let trash = base.join("Trash");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(root_path.join("logs")).unwrap();
        fs::create_dir_all(&sibling_path).unwrap();
        fs::write(root_path.join("logs/app.log"), b"ok").unwrap();
        fs::write(sibling_path.join("key.txt"), b"secret").unwrap();

        let confined = ConfinedRoot::new(&root_path).unwrap();

        // Valid relative path + walk work cleanly.
        let ok = confined.resolve_existing("logs/app.log").unwrap();
        assert!(ok.starts_with(confined.root()));
        let report = confined.walk_dir(".").unwrap();
        assert_eq!(report.files, 1);

        // Traversal escapes (including into a sibling directory with matching prefix) fail.
        assert!(matches!(
            confined.resolve_existing("../workspace-secret/key.txt"),
            Err(PathViolation::TraversalEscape)
        ));
        assert!(matches!(
            confined.resolve_existing("/etc/passwd"),
            Err(PathViolation::AbsoluteOrPrefix)
        ));
        assert!(matches!(
            confined.resolve_existing("logs/bad\0.log"),
            Err(PathViolation::InteriorNul)
        ));

        // Refuses to trash the root directory itself.
        assert!(matches!(
            confined.move_to_trash_dir(".", &trash),
            Err(PathViolation::CannotTargetRoot)
        ));

        // Trashing a confined regular file succeeds.
        let rec = confined.move_to_trash_dir("logs/app.log", &trash).unwrap();
        assert!(rec.trashed_to.exists());
        assert!(!root_path.join("logs/app.log").exists());

        fs::remove_dir_all(&base).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn confined_root_rejects_intermediate_and_leaf_symlinks() {
        use std::os::unix::fs::symlink;

        let base = temp_dir("symlinks");
        let root_path = base.join("workspace");
        let outside_dir = base.join("outside");
        let trash = base.join("Trash");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&root_path).unwrap();
        fs::create_dir_all(&outside_dir).unwrap();
        fs::write(outside_dir.join("secret.txt"), b"do not touch").unwrap();

        // Symlinked subdirectory pointing outside the root.
        symlink(&outside_dir, root_path.join("link_dir")).unwrap();
        // Symlinked leaf file pointing outside the root.
        symlink(outside_dir.join("secret.txt"), root_path.join("link_file")).unwrap();

        let confined = ConfinedRoot::new(&root_path).unwrap();

        assert!(matches!(
            confined.resolve_existing("link_dir/secret.txt"),
            Err(PathViolation::SymlinkDisallowed(_))
        ));
        assert!(matches!(
            confined.resolve_existing("link_file"),
            Err(PathViolation::SymlinkDisallowed(_))
        ));
        assert!(matches!(
            confined.move_to_trash_dir("link_file", &trash),
            Err(PathViolation::SymlinkDisallowed(_))
        ));
        // Outside file remains completely untouched.
        assert_eq!(
            fs::read(outside_dir.join("secret.txt")).unwrap(),
            b"do not touch"
        );

        fs::remove_dir_all(&base).unwrap();
    }
}
