//! Project C: a macOS storage manager (`diskmap`).
//!
//! - **Chapter 16:** Platform boundary (`FileMetadata`, `BsdFlags`, `VolumeInfo`,
//!   `inspect_file`, `inspect_volume`) backed by `macos.rs` and `portable.rs`.
//! - **Chapter 17:** APFS clone detection via `getattrlist(2)` (`ApfsCloneInfo`)
//!   and single-threaded iterative directory walker (`walk_dir`, `WalkReport`)
//!   distinguishing logical, apparent physical, and deduplicated physical bytes.
//! - **Chapter 20:** Parallel scoped worker-pool directory walker and shared
//!   per-directory `RwLock` results map (`walk_dir_parallel`, `ParallelWalkReport`,
//!   `DirSummary`, `SharedDirMap`).
//! - **Chapter 21:** Live scanner-to-TUI progress channel (`events`, `tui`).
//! - **Chapter 22 (Project C complete):** Lock-free atomic progress counters and
//!   instant cooperative cancellation (`progress`), three-stage parallel SHA-256
//!   duplicate detection (`duplicates`), and safe non-clobbering Trash moves (`trash`).

#![warn(clippy::undocumented_unsafe_blocks)]

use std::io;
use std::path::Path;

pub mod archive;
pub mod confined;
pub mod duplicates;
pub mod events;
#[cfg(target_os = "macos")]
mod macos;
pub mod parallel;
#[cfg(not(target_os = "macos"))]
mod portable;
pub mod progress;
pub mod trash;
pub mod tui;
pub mod walk;

#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(not(target_os = "macos"))]
use portable as platform;

pub use archive::{ArchiveEntrySize, ArchiveSizeSummary, inspect_zstd_archive, summarize_zstd_dir};
pub use confined::{ConfinedRoot, PathViolation};
pub use duplicates::{
    DuplicateGroup, DuplicateReport, Sha256, find_duplicates, format_hex, sha256_bytes,
    sha256_file_cancellable,
};
pub use events::{ScanEvent, ScanHandle, spawn_scan, spawn_scan_bounded, spawn_scan_with_control};
pub use parallel::{
    DirSummary, ParallelWalkReport, SharedDirMap, default_workers, walk_dir_parallel,
    walk_dir_parallel_cancellable,
};
pub use progress::{ProgressSnapshot, ScanControl};
pub use trash::{TrashRecord, default_trash_dir, move_to_trash, move_to_trash_dir};
pub use tui::{DiskmapKey, DiskmapView, draw as draw_tui, run_tui};
pub use walk::{WalkReport, walk_dir};

/// Decoded macOS / BSD file flags from `stat.st_flags` (`chflags(2)`).
///
/// On non-macOS targets all fields are `false`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BsdFlags {
    /// File is transparently compressed by the filesystem (`UF_COMPRESSED`).
    pub compressed: bool,
    /// File or directory is hidden from Finder (`UF_HIDDEN`).
    pub hidden: bool,
    /// File cannot be modified without clearing the flag (`UF_IMMUTABLE`).
    pub immutable: bool,
    /// File is an unmaterialized cloud/dataless placeholder (`SF_DATALESS`).
    pub dataless: bool,
}

/// APFS clone and extent-sharing metadata queried via `getattrlist(2)` on macOS.
///
/// On non-APFS volumes and non-macOS targets all fields take their defaults.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ApfsCloneInfo {
    /// Unique data-stream identifier (`ATTR_CMNEXT_CLONEID`). Pure APFS clones
    /// share the exact same `clone_id` even though each has its own inode.
    pub clone_id: Option<u64>,
    /// `EF_MAY_SHARE_BLOCKS`: file may share physical extents with another file.
    pub may_share_blocks: bool,
    /// `EF_SHARES_ALL_BLOCKS`: file shares all of its physical extents with another file.
    pub shares_all_blocks: bool,
    /// `EF_IS_SPARSE`: file has at least one sparse region on APFS.
    pub is_sparse_extent: bool,
    /// Number of full clones sharing all blocks (`ATTR_CMNEXT_CLONE_REFCNT`).
    pub clone_refcount: Option<u32>,
}

/// Portable file metadata reported by `diskmap`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileMetadata {
    /// Logical byte length (`st_size` / `Metadata::len`).
    pub logical_bytes: u64,
    /// Physical on-disk bytes allocated (`st_blocks * 512` on Unix/macOS).
    pub physical_bytes: u64,
    /// Preferred filesystem I/O block size (`st_blksize`).
    pub block_size: u64,
    /// Inode number on Unix/macOS (`st_ino`).
    pub inode: Option<u64>,
    /// Device ID containing the file on Unix/macOS (`st_dev`).
    pub device_id: Option<u64>,
    /// Number of directory entries (hard links) pointing to this inode.
    pub hard_links: u64,
    /// macOS BSD flags (`st_flags`); all `false` on non-macOS platforms.
    pub flags: BsdFlags,
    /// APFS clone and block-sharing metadata (`getattrlist(2)` on macOS).
    pub clone: ApfsCloneInfo,
}

impl FileMetadata {
    /// Returns `true` when on-disk allocation is smaller than logical size
    /// (for example, sparse files, transparently compressed files, or dataless
    /// cloud placeholders).
    pub fn uses_less_than_logical(&self) -> bool {
        self.physical_bytes < self.logical_bytes
    }

    /// Returns `true` when multiple directory entries share this inode.
    pub fn is_hard_linked(&self) -> bool {
        self.hard_links > 1
    }
}

/// Mounted volume statistics returned by `inspect_volume`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumeInfo {
    /// Filesystem type name (for example, `"apfs"` on macOS).
    pub fs_type: String,
    /// Directory where the volume is mounted (for example, `"/"`).
    pub mount_point: String,
    /// Fundamental filesystem block size in bytes (`f_bsize`).
    pub block_size: u64,
    /// Total capacity of the volume in bytes.
    pub total_bytes: u64,
    /// Bytes available to unprivileged users.
    pub available_bytes: u64,
}

/// Inspects a file or symlink without following symbolic links
/// (`symlink_metadata` / `lstat`), plus APFS clone attributes on macOS.
pub fn inspect_file(path: impl AsRef<Path>) -> io::Result<FileMetadata> {
    platform::inspect_file(path.as_ref())
}

/// Inspects the mounted filesystem containing `path`.
///
/// Implemented via `libc::statfs` on macOS; returns `io::ErrorKind::Unsupported`
/// on non-macOS platforms.
pub fn inspect_volume(path: impl AsRef<Path>) -> io::Result<VolumeInfo> {
    platform::inspect_volume(path.as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_path(label: &str) -> std::path::PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("diskmap-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn inspect_file_reports_logical_and_physical_sizes() {
        let path = temp_path("meta");
        let _ = fs::remove_file(&path);
        fs::write(&path, vec![0x55_u8; 16_384]).unwrap();

        let meta = inspect_file(&path).unwrap();
        assert_eq!(meta.logical_bytes, 16_384);
        assert!(meta.physical_bytes >= 16_384);
        assert!(meta.block_size >= 512);
        assert_eq!(meta.hard_links, 1);
        assert!(!meta.is_hard_linked());

        if cfg!(unix) {
            assert!(meta.inode.is_some());
            assert!(meta.device_id.is_some());
        }

        fs::remove_file(&path).unwrap();
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn inspect_volume_on_macos_returns_valid_filesystem_stats() {
        let vol = inspect_volume(std::env::temp_dir()).unwrap();
        assert!(!vol.fs_type.is_empty());
        assert!(!vol.mount_point.is_empty());
        assert!(vol.block_size > 0);
        assert!(vol.total_bytes > 0);
        assert!(vol.available_bytes <= vol.total_bytes);
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn inspect_volume_returns_unsupported_off_macos() {
        let err = inspect_volume(std::env::temp_dir()).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::Unsupported);
    }

    #[test]
    fn end_to_end_scan_find_duplicates_and_trash_reclaims_space() {
        let root = temp_path("e2e");
        let trash = temp_path("e2e-trash");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&trash);
        fs::create_dir_all(root.join("photos")).unwrap();
        fs::create_dir_all(root.join("backup")).unwrap();

        let original = root.join("photos/img.bin");
        let duplicate = root.join("backup/img.bin");
        fs::write(&original, vec![0x5A_u8; 16_384]).unwrap();
        fs::write(&duplicate, vec![0x5A_u8; 16_384]).unwrap();

        // 1. Parallel scan with atomic progress counters.
        let control = ScanControl::new();
        let scan = walk_dir_parallel_cancellable(&root, 2, &control).unwrap();
        assert_eq!(scan.report.files, 2);
        assert_eq!(control.snapshot().files_scanned, 2);

        // 2. Find content duplicates via 3-stage parallel SHA-256 pipeline.
        let dups = find_duplicates(&root, 2, Some(&control)).unwrap();
        assert_eq!(dups.groups.len(), 1);
        assert_eq!(dups.reclaimable_bytes, 16_384);

        // 3. Keep the first copy and move redundant copies safely to Trash.
        for redundant in &dups.groups[0].paths[1..] {
            let rec = move_to_trash_dir(redundant, &trash).unwrap();
            assert!(rec.trashed_to.exists());
            assert!(!redundant.exists());
        }

        // 4. Re-scanning finds zero remaining duplicates and keeps the original intact.
        let after = find_duplicates(&root, 2, None).unwrap();
        assert!(after.groups.is_empty());
        assert_eq!(after.reclaimable_bytes, 0);

        fs::remove_dir_all(&root).unwrap();
        fs::remove_dir_all(&trash).unwrap();
    }
}
