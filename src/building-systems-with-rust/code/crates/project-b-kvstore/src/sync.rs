//! Platform-aware durability and `fsync` semantics for `kvstore`.
//!
//! Chapter 16 exposes three sync modes (`SyncMode::Full`, `SyncMode::Data`, and
//! `SyncMode::Barrier`) and parent-directory syncing (`sync_parent_dir`), making
//! the difference between macOS (`F_FULLFSYNC` / `F_BARRIERFSYNC`), Linux
//! (`fsync` / `fdatasync`), and Windows (`FlushFileBuffers`) explicit.

#![warn(clippy::undocumented_unsafe_blocks)]

use std::fs::File;
use std::io;
use std::path::Path;

/// Durability level requested when syncing a `kvstore` data or WAL file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncMode {
    /// Full durability across sudden power loss: flushes file data, file
    /// metadata, and (on macOS via `F_FULLFSYNC`) the drive's volatile write
    /// cache.
    Full,
    /// Synchronizes file data while allowing non-essential metadata (such as
    /// access timestamps) to skip disk where the OS supports `fdatasync`.
    /// On macOS, `std::fs::File::sync_data` still issues `F_FULLFSYNC`.
    Data,
    /// Orders prior writes ahead of subsequent writes without draining the
    /// entire drive cache on every commit. Uses `fcntl(fd, F_BARRIERFSYNC)` on
    /// macOS (falling back to `sync_all` if unsupported by the volume), and
    /// `File::sync_data` on Linux and Windows.
    Barrier,
}

/// Synchronizes `file` according to `mode`.
pub fn sync_file(file: &File, mode: SyncMode) -> io::Result<()> {
    match mode {
        SyncMode::Full => file.sync_all(),
        SyncMode::Data => file.sync_data(),
        SyncMode::Barrier => sync_barrier(file),
    }
}

#[cfg(target_os = "macos")]
fn sync_barrier(file: &File) -> io::Result<()> {
    use std::os::fd::AsRawFd;

    let fd = file.as_raw_fd();
    loop {
        // SAFETY: `fd` is borrowed from a live `File` for the duration of this
        // call, and `F_BARRIERFSYNC` takes no extra pointer arguments.
        let rc = unsafe { libc::fcntl(fd, libc::F_BARRIERFSYNC) };
        if rc == 0 {
            return Ok(());
        }
        let err = io::Error::last_os_error();
        if err.kind() == io::ErrorKind::Interrupted {
            continue;
        }
        // Some virtual or network volumes do not support `F_BARRIERFSYNC`;
        // fall back safely to full sync rather than dropping durability.
        if matches!(
            err.raw_os_error(),
            Some(libc::ENOTSUP | libc::EINVAL | libc::ENOTTY)
        ) {
            return file.sync_all();
        }
        return Err(err);
    }
}

#[cfg(not(target_os = "macos"))]
fn sync_barrier(file: &File) -> io::Result<()> {
    file.sync_data()
}

/// Syncs the parent directory of `path` on Unix so a newly created or renamed
/// directory entry survives a crash or power loss.
///
/// On non-Unix targets (such as Windows), this is a no-op returning `Ok(())`.
pub fn sync_parent_dir(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        let parent = match path.parent() {
            Some(dir) if !dir.as_os_str().is_empty() => dir,
            _ => Path::new("."),
        };
        let dir = File::open(parent)?;
        dir.sync_all()
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, OpenOptions};
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_path(label: &str) -> std::path::PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("kvstore-sync-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn all_sync_modes_and_parent_dir_succeed() {
        let path = temp_path("modes");
        let _ = fs::remove_file(&path);

        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&path)
            .unwrap();
        file.write_all(b"durable payload").unwrap();

        sync_file(&file, SyncMode::Full).unwrap();
        sync_file(&file, SyncMode::Data).unwrap();
        sync_file(&file, SyncMode::Barrier).unwrap();
        drop(file);

        sync_parent_dir(&path).unwrap();
        fs::remove_file(&path).unwrap();
    }
}
