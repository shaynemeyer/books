//! Single-threaded iterative directory walk with logical vs physical size
//! accounting, hard-link deduplication, sparse-file detection, and APFS clone
//! accounting.

use crate::inspect_file;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Aggregated space-accounting report produced by [`walk_dir`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WalkReport {
    /// Regular files inspected.
    pub files: u64,
    /// Subdirectories traversed (excluding the root itself).
    pub dirs: u64,
    /// Symbolic links observed (never followed into directories).
    pub symlinks: u64,
    /// Entries skipped because of permission or transient I/O errors.
    pub errors: u64,
    /// Sum of logical file sizes (`st_size` / `len()`).
    pub logical_bytes: u64,
    /// Sum of physical allocations (`st_blocks * 512`) *before* deduplicating
    /// hard links or APFS clones.
    pub apparent_physical_bytes: u64,
    /// Unique on-disk bytes after counting each `(device_id, inode)` and each
    /// pure APFS `(device_id, clone_id)` stream at most once.
    pub deduplicated_physical_bytes: u64,
    /// Additional hard-link directory entries skipped from `deduplicated_physical_bytes`.
    pub hard_linked_duplicates: u64,
    /// Pure APFS clone entries deduplicated by `(device_id, clone_id)`.
    pub cloned_files: u64,
    /// Files whose physical allocation is smaller than their logical length.
    pub sparse_or_compressed_files: u64,
}

/// Walks `root` iteratively (using an explicit stack so deep directory trees
/// cannot overflow the call stack) without following symbolic links.
pub fn walk_dir(root: impl AsRef<Path>) -> io::Result<WalkReport> {
    let root = root.as_ref();
    let mut report = WalkReport::default();
    let mut stack = vec![root.to_path_buf()];
    let mut seen_inodes: HashSet<(u64, u64)> = HashSet::new();
    let mut seen_clones: HashSet<(u64, u64)> = HashSet::new();

    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(rd) => rd,
            Err(_) if dir != root => {
                report.errors += 1;
                continue;
            }
            Err(err) => return Err(err),
        };

        let mut subdirs: Vec<PathBuf> = Vec::new();
        for entry_res in entries {
            let entry = match entry_res {
                Ok(e) => e,
                Err(_) => {
                    report.errors += 1;
                    continue;
                }
            };
            let ft = match entry.file_type() {
                Ok(ft) => ft,
                Err(_) => {
                    report.errors += 1;
                    continue;
                }
            };

            let path = entry.path();
            if ft.is_symlink() {
                report.symlinks += 1;
            } else if ft.is_dir() {
                report.dirs += 1;
                subdirs.push(path);
            } else if ft.is_file() {
                let meta = match inspect_file(&path) {
                    Ok(m) => m,
                    Err(_) => {
                        report.errors += 1;
                        continue;
                    }
                };
                report.files += 1;
                report.logical_bytes = report.logical_bytes.saturating_add(meta.logical_bytes);
                report.apparent_physical_bytes = report
                    .apparent_physical_bytes
                    .saturating_add(meta.physical_bytes);
                if meta.uses_less_than_logical() || meta.clone.is_sparse_extent {
                    report.sparse_or_compressed_files += 1;
                }

                // 1. Deduplicate hard links sharing `(device_id, inode)`.
                if meta.is_hard_linked()
                    && let (Some(dev), Some(ino)) = (meta.device_id, meta.inode)
                    && !seen_inodes.insert((dev, ino))
                {
                    report.hard_linked_duplicates += 1;
                    continue;
                }

                // 2. Deduplicate pure APFS clones sharing `(device_id, clone_id)`.
                if let (Some(dev), Some(cid)) = (meta.device_id, meta.clone.clone_id)
                    && !seen_clones.insert((dev, cid))
                {
                    report.cloned_files += 1;
                    continue;
                }

                report.deduplicated_physical_bytes = report
                    .deduplicated_physical_bytes
                    .saturating_add(meta.physical_bytes);
            }
        }

        // Deterministic traversal order across filesystems.
        subdirs.sort();
        stack.extend(subdirs.into_iter().rev());
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("diskmap-walk-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn walk_dir_deduplicates_hard_links_and_avoids_symlink_loops() {
        let root = temp_dir("hardlink");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("nested")).unwrap();

        let original = root.join("original.bin");
        fs::write(&original, vec![0xCD_u8; 32_768]).unwrap();
        let linked = root.join("nested/linked.bin");
        fs::hard_link(&original, &linked).unwrap();

        #[cfg(unix)]
        std::os::unix::fs::symlink(&root, root.join("nested/cycle")).unwrap();

        let report = walk_dir(&root).unwrap();
        assert_eq!(report.files, 2);
        assert_eq!(report.dirs, 1);
        assert_eq!(report.logical_bytes, 65_536);

        if cfg!(unix) {
            assert_eq!(report.symlinks, 1);
            assert_eq!(report.hard_linked_duplicates, 1);
            assert!(report.deduplicated_physical_bytes < report.apparent_physical_bytes);
        }

        fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn walk_dir_detects_and_deduplicates_real_apfs_clones() {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;

        let root = temp_dir("apfs-clone");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();

        let src = root.join("orig.bin");
        let dst = root.join("cloned.bin");
        fs::write(&src, vec![0x42_u8; 65_536]).unwrap();

        let c_src = CString::new(src.as_os_str().as_bytes()).unwrap();
        let c_dst = CString::new(dst.as_os_str().as_bytes()).unwrap();
        // SAFETY: Both paths are valid NUL-terminated C strings; `flags = 0`
        // performs a standard APFS copy-on-write `clonefile(2)`.
        let rc = unsafe { libc::clonefile(c_src.as_ptr(), c_dst.as_ptr(), 0) };
        if rc != 0 {
            // Skip cleanly only if the temp filesystem does not support clones.
            let err = io::Error::last_os_error();
            fs::remove_dir_all(&root).unwrap();
            assert_eq!(
                err.raw_os_error(),
                Some(libc::ENOTSUP),
                "unexpected clonefile error: {err}"
            );
            return;
        }

        let m_src = inspect_file(&src).unwrap();
        let m_dst = inspect_file(&dst).unwrap();
        assert_ne!(m_src.inode, m_dst.inode, "clones have distinct inodes");
        assert_eq!(m_src.hard_links, 1);
        assert_eq!(m_dst.hard_links, 1);
        assert!(m_src.clone.clone_id.is_some());
        assert_eq!(
            m_src.clone.clone_id, m_dst.clone.clone_id,
            "pure APFS clones share the same ATTR_CMNEXT_CLONEID"
        );
        assert!(m_src.clone.may_share_blocks);
        assert!(m_dst.clone.may_share_blocks);

        let report = walk_dir(&root).unwrap();
        assert_eq!(report.files, 2);
        assert_eq!(report.logical_bytes, 131_072);
        assert_eq!(report.hard_linked_duplicates, 0);
        assert_eq!(report.cloned_files, 1);
        assert!(report.deduplicated_physical_bytes < report.apparent_physical_bytes);

        fs::remove_dir_all(&root).unwrap();
    }
}
