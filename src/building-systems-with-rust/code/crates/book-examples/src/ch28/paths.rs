//! Section 28.4: Path traversal, symlink escapes, and TOCTOU filesystem defenses.

#![forbid(unsafe_code)]

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Component, Path, PathBuf};

/// Reason a candidate path was rejected by confinement checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathSecurityError {
    EmptyPath,
    InteriorNul,
    AbsoluteOrPrefix,
    TraversalEscape,
    SymlinkComponent(PathBuf),
    OutsideRoot,
    Io(String),
}

/// Lexically resolves a user-supplied relative path under `root` without
/// touching the filesystem.
///
/// Rejects NUL bytes, absolute/prefix paths (which `Path::join` would silently
/// use to replace `root`!), and `..` traversals that climb above `root`.
pub fn lexical_resolve_under_root(
    root: &Path,
    candidate: &Path,
) -> Result<PathBuf, PathSecurityError> {
    if candidate.as_os_str().is_empty() {
        return Err(PathSecurityError::EmptyPath);
    }
    if candidate.to_string_lossy().contains('\0') {
        return Err(PathSecurityError::InteriorNul);
    }

    let mut normalized = PathBuf::new();
    for comp in candidate.components() {
        match comp {
            Component::Prefix(_) | Component::RootDir => {
                return Err(PathSecurityError::AbsoluteOrPrefix);
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if !normalized.pop() {
                    return Err(PathSecurityError::TraversalEscape);
                }
            }
            Component::Normal(part) => normalized.push(part),
        }
    }

    Ok(root.join(normalized))
}

/// Resolves an existing path inside `root` while rejecting every symlink
/// component along the way and confirming component-wise `Path::starts_with`
/// on the canonicalized paths.
pub fn resolve_confined_no_symlinks(
    root: &Path,
    candidate: &Path,
) -> Result<PathBuf, PathSecurityError> {
    let canonical_root =
        fs::canonicalize(root).map_err(|e| PathSecurityError::Io(e.to_string()))?;
    let lexical = lexical_resolve_under_root(&canonical_root, candidate)?;
    let rel = lexical
        .strip_prefix(&canonical_root)
        .map_err(|_| PathSecurityError::OutsideRoot)?;

    let mut cur = canonical_root.clone();
    for comp in rel.components() {
        cur.push(comp.as_os_str());
        let meta = fs::symlink_metadata(&cur).map_err(|e| PathSecurityError::Io(e.to_string()))?;
        if meta.file_type().is_symlink() {
            return Err(PathSecurityError::SymlinkComponent(cur));
        }
    }

    let canonical_target =
        fs::canonicalize(&cur).map_err(|e| PathSecurityError::Io(e.to_string()))?;
    if !canonical_target.starts_with(&canonical_root) {
        return Err(PathSecurityError::OutsideRoot);
    }
    Ok(canonical_target)
}

/// Opens a regular file without following a final-component symbolic link.
///
/// On Unix, passes `libc::O_NOFOLLOW` via `OpenOptionsExt::custom_flags` so the
/// kernel enforces the check atomically at `open(2)` time (eliminating the
/// final-component TOCTOU race).
pub fn open_regular_no_follow(path: &Path) -> io::Result<File> {
    let mut opts = OpenOptions::new();
    opts.read(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(libc::O_NOFOLLOW);
    }

    #[cfg(not(unix))]
    {
        let meta = fs::symlink_metadata(path)?;
        if meta.file_type().is_symlink() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "refusing to follow symbolic link",
            ));
        }
    }

    let file = opts.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "target is not a regular file",
        ));
    }
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("ch28-paths-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn demonstrates_join_replacement_and_component_starts_with() {
        // Trap 1: Path::join silently replaces the base when given an absolute path!
        let base = Path::new("/srv/uploads");
        let untrusted = Path::new("/etc/passwd");
        assert_eq!(base.join(untrusted), Path::new("/etc/passwd"));

        // Trap 2: String prefix check is fooled by sibling directories; Path::starts_with is not!
        let sibling = Path::new("/srv/uploads-secret/token.txt");
        assert!(sibling.to_string_lossy().starts_with("/srv/uploads"));
        assert!(!sibling.starts_with(base));
    }

    #[test]
    fn lexical_resolution_blocks_absolute_and_parent_escapes() {
        let root = Path::new("/srv/uploads");
        assert_eq!(
            lexical_resolve_under_root(root, Path::new("reports/2026/../q4.txt")),
            Ok(PathBuf::from("/srv/uploads/reports/q4.txt"))
        );
        assert_eq!(
            lexical_resolve_under_root(root, Path::new("/etc/passwd")),
            Err(PathSecurityError::AbsoluteOrPrefix)
        );
        assert_eq!(
            lexical_resolve_under_root(root, Path::new("a/../../etc/passwd")),
            Err(PathSecurityError::TraversalEscape)
        );
        assert_eq!(
            lexical_resolve_under_root(root, Path::new("bad\0name")),
            Err(PathSecurityError::InteriorNul)
        );
    }

    #[cfg(unix)]
    #[test]
    fn symlink_escape_and_o_nofollow_are_blocked() {
        use std::os::unix::fs::symlink;

        let base = temp_dir("symlink");
        let root = base.join("root");
        let outside = base.join("outside.txt");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(root.join("sub")).unwrap();
        fs::write(&outside, b"top secret").unwrap();
        fs::write(root.join("sub/ok.txt"), b"public").unwrap();

        let escape_link = root.join("sub/escape.txt");
        symlink(&outside, &escape_link).unwrap();

        let ok = resolve_confined_no_symlinks(&root, Path::new("sub/ok.txt")).unwrap();
        assert!(open_regular_no_follow(&ok).is_ok());

        let err = resolve_confined_no_symlinks(&root, Path::new("sub/escape.txt")).unwrap_err();
        assert!(matches!(err, PathSecurityError::SymlinkComponent(_)));

        // Direct open with O_NOFOLLOW also fails at the kernel level (ELOOP).
        assert!(open_regular_no_follow(&escape_link).is_err());

        fs::remove_dir_all(&base).unwrap();
    }
}
