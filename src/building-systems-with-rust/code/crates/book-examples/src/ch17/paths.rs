//! Section 17.1: Path types and cross-platform paths.

use std::path::{Component, Path, PathBuf};

/// Joins a untrusted relative sub-path onto `base`, refusing absolute paths,
/// Windows drive prefixes, and parent-directory (`..`) escapes.
///
/// Unlike `Path::join`, which silently replaces `base` when `rel` is absolute,
/// this returns `None` if `rel` tries to leave `base`.
pub fn join_confined(base: &Path, rel: &Path) -> Option<PathBuf> {
    let mut out = base.to_path_buf();
    for comp in rel.components() {
        match comp {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(out)
}

/// Replaces the file extension while keeping the directory and stem intact.
pub fn sidecar_path(path: &Path, new_ext: &str) -> PathBuf {
    path.with_extension(new_ext)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_join_replaces_base_when_rhs_is_absolute() {
        let base = Path::new("/var/lib/kvstore");
        // Footgun: joining an absolute path discards `base` completely
        // (Clippy even flags string literals via `clippy::join_absolute_paths`,
        // though runtime user input still slips past the lint).
        #[allow(clippy::join_absolute_paths)]
        let joined = base.join("/etc/passwd");
        assert_eq!(joined, Path::new("/etc/passwd"));

        // `join_confined` rejects absolute paths and `..` traversal.
        assert_eq!(join_confined(base, Path::new("/etc/passwd")), None);
        assert_eq!(join_confined(base, Path::new("../secret")), None);
        assert_eq!(
            join_confined(base, Path::new("./segments/0001.log")),
            Some(base.join("segments").join("0001.log"))
        );
    }

    #[test]
    fn sidecar_and_absolute_work_without_touching_disk() {
        let log = Path::new("data/segment.log");
        assert_eq!(log.file_stem().and_then(|s| s.to_str()), Some("segment"));
        assert_eq!(log.extension().and_then(|s| s.to_str()), Some("log"));
        assert_eq!(sidecar_path(log, "idx"), Path::new("data/segment.idx"));

        // `std::path::absolute` (stabilized in Rust 1.79) works even when the
        // path does not exist on disk, unlike `fs::canonicalize`.
        let abs = std::path::absolute(Path::new("nonexistent-ch17-demo.log")).unwrap();
        assert!(abs.is_absolute());
        assert!(abs.ends_with("nonexistent-ch17-demo.log"));
    }
}
