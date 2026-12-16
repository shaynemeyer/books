//! Portable fallback backend for Linux and Windows so `diskmap`'s core library
//! builds and passes CI on every platform.

use crate::{ApfsCloneInfo, BsdFlags, FileMetadata, VolumeInfo};
use std::fs;
use std::io;
use std::path::Path;

pub(crate) fn inspect_file(path: &Path) -> io::Result<FileMetadata> {
    let meta = fs::symlink_metadata(path)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok(FileMetadata {
            logical_bytes: meta.size(),
            physical_bytes: meta.blocks().saturating_mul(512),
            block_size: meta.blksize(),
            inode: Some(meta.ino()),
            device_id: Some(meta.dev()),
            hard_links: meta.nlink(),
            flags: BsdFlags::default(),
            clone: ApfsCloneInfo::default(),
        })
    }

    #[cfg(not(unix))]
    {
        Ok(FileMetadata {
            logical_bytes: meta.len(),
            physical_bytes: meta.len(),
            block_size: 4_096,
            inode: None,
            device_id: None,
            hard_links: 1,
            flags: BsdFlags::default(),
            clone: ApfsCloneInfo::default(),
        })
    }
}

pub(crate) fn inspect_volume(_path: &Path) -> io::Result<VolumeInfo> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "volume inspection via statfs is implemented for macOS only",
    ))
}
