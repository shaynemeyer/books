//! Section 17.4: Directory operations, iterative traversal, and atomic replace.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Summary produced by an iterative, symlink-safe directory walk.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct TreeSummary {
    pub files: usize,
    pub dirs: usize,
    pub symlinks: usize,
}

/// Walks `root` iteratively using an explicit `Vec<PathBuf>` stack so deep
/// trees cannot overflow the call stack, and skips symlinked directories so
/// symlink cycles cannot loop forever.
pub fn walk_tree_iterative(root: &Path) -> io::Result<TreeSummary> {
    let mut summary = TreeSummary::default();
    let mut stack = vec![root.to_path_buf()];

    while let Some(dir) = stack.pop() {
        let mut children: Vec<PathBuf> = Vec::new();
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let ft = entry.file_type()?;
            if ft.is_symlink() {
                summary.symlinks += 1;
            } else if ft.is_dir() {
                summary.dirs += 1;
                children.push(entry.path());
            } else if ft.is_file() {
                summary.files += 1;
            }
        }
        // Sort so traversal order is reproducible across filesystems.
        children.sort();
        stack.extend(children.into_iter().rev());
    }
    Ok(summary)
}

/// Atomically replaces `target` by writing a sibling temporary file, syncing
/// it, and renaming it into place (`rename(2)` is atomic within one mount).
pub fn atomic_write_file(target: &Path, contents: &[u8]) -> io::Result<()> {
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let file_name = target
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "target has no file name"))?;
    let tmp = parent.join(format!(
        ".{}.{}.tmp",
        file_name.to_string_lossy(),
        std::process::id()
    ));

    let mut file = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
    file.write_all(contents)?;
    file.sync_all()?;
    drop(file);

    fs::rename(&tmp, target)?;
    #[cfg(unix)]
    {
        File::open(parent)?.sync_all()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("ch17-dirs-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn iterative_walk_counts_tree_and_ignores_symlink_cycles() {
        let root = temp_dir("walk");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("sub/deep")).unwrap();
        fs::write(root.join("a.txt"), b"hello").unwrap();
        fs::write(root.join("sub/deep/b.txt"), b"world").unwrap();

        #[cfg(unix)]
        std::os::unix::fs::symlink(&root, root.join("sub/loop")).unwrap();

        let summary = walk_tree_iterative(&root).unwrap();
        assert_eq!(summary.files, 2);
        assert_eq!(summary.dirs, 2);
        if cfg!(unix) {
            assert_eq!(summary.symlinks, 1);
        }

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn atomic_write_replaces_target_cleanly() {
        let dir = temp_dir("atomic");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let target = dir.join("manifest.dat");
        atomic_write_file(&target, b"version=1").unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"version=1");

        atomic_write_file(&target, b"version=2").unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"version=2");

        fs::remove_dir_all(&dir).unwrap();
    }
}
