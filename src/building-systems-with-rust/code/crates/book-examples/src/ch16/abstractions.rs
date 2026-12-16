//! Section 16.2: Platform abstraction strategies.
//!
//! Demonstrates the module-swap (`mod imp`) pattern used by `std::sys`:
//! callers use one portable API while platform-specific calls stay isolated
//! behind `#[cfg(...)]` boundaries.

use std::io;
use std::path::Path;

/// Portable summary of a file's logical and allocated byte sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskBlockInfo {
    pub logical_bytes: u64,
    pub allocated_bytes: u64,
    pub block_size: u64,
}

#[cfg(target_os = "macos")]
mod imp {
    use super::DiskBlockInfo;
    use std::fs;
    use std::io;
    use std::os::macos::fs::MetadataExt;
    use std::path::Path;

    pub(super) fn disk_block_info(path: &Path) -> io::Result<DiskBlockInfo> {
        let meta = fs::symlink_metadata(path)?;
        Ok(DiskBlockInfo {
            logical_bytes: meta.st_size(),
            // POSIX and Darwin `st_blocks` is always counted in 512-byte units.
            allocated_bytes: meta.st_blocks().saturating_mul(512),
            block_size: meta.st_blksize(),
        })
    }

    pub(super) const SYNC_MECHANISM: &str = "fcntl(F_FULLFSYNC)";
}

#[cfg(all(unix, not(target_os = "macos")))]
mod imp {
    use super::DiskBlockInfo;
    use std::fs;
    use std::io;
    use std::os::unix::fs::MetadataExt;
    use std::path::Path;

    pub(super) fn disk_block_info(path: &Path) -> io::Result<DiskBlockInfo> {
        let meta = fs::symlink_metadata(path)?;
        Ok(DiskBlockInfo {
            logical_bytes: meta.size(),
            allocated_bytes: meta.blocks().saturating_mul(512),
            block_size: meta.blksize(),
        })
    }

    pub(super) const SYNC_MECHANISM: &str = "fsync(2) / fdatasync(2)";
}

#[cfg(not(unix))]
mod imp {
    use super::DiskBlockInfo;
    use std::fs;
    use std::io;
    use std::path::Path;

    pub(super) fn disk_block_info(path: &Path) -> io::Result<DiskBlockInfo> {
        let meta = fs::symlink_metadata(path)?;
        Ok(DiskBlockInfo {
            logical_bytes: meta.len(),
            allocated_bytes: meta.len(),
            block_size: 4096,
        })
    }

    pub(super) const SYNC_MECHANISM: &str = "FlushFileBuffers";
}

/// Inspects a file's logical and on-disk block sizes using the active platform backend.
pub fn disk_block_info(path: &Path) -> io::Result<DiskBlockInfo> {
    imp::disk_block_info(path)
}

/// Reports the durability syscall `std::fs::File::sync_all` uses on this target.
pub fn sync_mechanism_name() -> &'static str {
    imp::SYNC_MECHANISM
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn disk_block_info_reads_temp_file() {
        let path = std::env::temp_dir().join(format!("ch16-abs-{}.bin", std::process::id()));
        fs::write(&path, vec![0xAB_u8; 8_192]).unwrap();

        let info = disk_block_info(&path).unwrap();
        assert_eq!(info.logical_bytes, 8_192);
        assert!(info.allocated_bytes >= 8_192);
        assert!(info.block_size >= 512);
        assert!(!sync_mechanism_name().is_empty());

        fs::remove_file(&path).unwrap();
    }
}
