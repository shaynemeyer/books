//! RAII file-handle and lock-file guards for `kvstore`.
//!
//! Chapter 15 introduces two safe resource guards with zero `unsafe` code:
//! - [`LockFile`]: an exclusive lock held by the operating system on a small
//!   file. The lock goes away when the file is closed, even if the process is
//!   killed. (Until Chapter 33, the existence of the file was the lock, so a
//!   killed process left its database locked forever.)
//! - [`DataFileGuard`]: a buffered append-only file handle. Calling
//!   [`DataFileGuard::close`] flushes the buffer, calls `sync_all`, and
//!   returns any `io::Error`; `Drop` is only a best-effort fallback.
//!
//! `DataFileGuard::close` consumes `self` by value, so using the guard after
//! closing it is rejected at compile time (E0382):
//!
//! ```compile_fail,E0382
//! use kvstore::DataFileGuard;
//!
//! let mut guard = DataFileGuard::open_append("demo.log").unwrap();
//! guard.close().unwrap();
//! guard.append_bytes(b"too late").unwrap();
//! ```
//!
//! Ignoring a newly acquired [`LockFile`] triggers the `unused_must_use` lint:
//!
//! ```compile_fail
//! #![deny(unused_must_use)]
//! use kvstore::LockFile;
//!
//! fn check(path: &std::path::Path) -> std::io::Result<()> {
//!     LockFile::acquire(path)?;
//!     Ok(())
//! }
//! ```

#![forbid(unsafe_code)]

use crate::sync::{SyncMode, sync_file, sync_parent_dir};
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

/// Exclusive database lock, held by the operating system on an open file.
///
/// The file stays on disk after the lock is released. Removing it would be a race:
/// another process may have just opened it, and would then lock a file that a third
/// process can no longer see.
///
/// Intentionally does not implement `Clone` or `Copy`, ensuring only one owner
/// holds the lock at a time.
#[must_use = "dropping LockFile immediately unlocks the database"]
pub struct LockFile {
    path: PathBuf,
    file: File,
}

impl LockFile {
    /// Locks `path`, creating it if needed, and writes the process ID into it.
    ///
    /// Fails with `io::ErrorKind::AlreadyExists` if another process (or handle)
    /// already holds the lock.
    pub fn acquire(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)?;
        file.try_lock().map_err(|error| match error {
            TryLockError::WouldBlock => io::Error::new(
                io::ErrorKind::AlreadyExists,
                "the database is in use by another process",
            ),
            TryLockError::Error(error) => error,
        })?;
        file.set_len(0)?;
        writeln!(file, "{}", std::process::id())?;
        Ok(Self { path, file })
    }

    /// Returns the path of the lock file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Unlocks the database, reporting any I/O error. Dropping the guard also unlocks it.
    pub fn release(self) -> io::Result<()> {
        self.file.unlock()
    }
}

/// RAII guard around an append-only `kvstore` data file.
///
/// Always prefer calling [`DataFileGuard::close`] when finished: `Drop`
/// attempts a best-effort flush and sync, but cannot return errors to the
/// caller.
#[must_use = "call close() to flush, sync and check for I/O errors"]
pub struct DataFileGuard {
    path: PathBuf,
    writer: Option<BufWriter<File>>,
}

impl DataFileGuard {
    /// Opens (or creates) `path` for buffered appending.
    pub fn open_append(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        Ok(Self {
            path,
            writer: Some(BufWriter::new(file)),
        })
    }

    /// Returns the path of the underlying data file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Appends encoded bytes into the internal `BufWriter`.
    pub fn append_bytes(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.writer
            .as_mut()
            .expect("DataFileGuard is open until close()")
            .write_all(bytes)
    }

    /// Flushes buffered bytes from userspace into the OS page cache without
    /// issuing an `fsync`.
    pub fn flush(&mut self) -> io::Result<()> {
        self.writer
            .as_mut()
            .expect("DataFileGuard is open until close()")
            .flush()
    }

    /// Flushes buffered bytes and syncs the underlying file using
    /// [`SyncMode::Full`] without closing the guard.
    pub fn flush_and_sync(&mut self) -> io::Result<()> {
        self.flush_and_sync_with(SyncMode::Full)
    }

    /// Flushes buffered bytes and syncs the underlying file with `mode`
    /// without closing the guard.
    pub fn flush_and_sync_with(&mut self, mode: SyncMode) -> io::Result<()> {
        let writer = self
            .writer
            .as_mut()
            .expect("DataFileGuard is open until close()");
        writer.flush()?;
        sync_file(writer.get_ref(), mode)
    }

    /// Consumes the guard, flushes buffered writes, syncs data and metadata to
    /// disk using [`SyncMode::Full`], syncs the parent directory on Unix, and
    /// returns any error encountered.
    pub fn close(self) -> io::Result<()> {
        self.close_with_sync(SyncMode::Full)
    }

    /// Consumes the guard, flushes buffered writes, syncs the file with `mode`,
    /// syncs the parent directory on Unix (when `mode` is `SyncMode::Full`),
    /// and returns any error encountered.
    pub fn close_with_sync(mut self, mode: SyncMode) -> io::Result<()> {
        let writer = self
            .writer
            .take()
            .expect("DataFileGuard is open until close()");
        let file = writer
            .into_inner()
            .map_err(io::IntoInnerError::into_error)?;
        sync_file(&file, mode)?;
        drop(file);
        if mode == SyncMode::Full {
            sync_parent_dir(&self.path)?;
        }
        Ok(())
    }
}

impl Drop for DataFileGuard {
    fn drop(&mut self) {
        if let Some(mut writer) = self.writer.take() {
            // Best-effort fallback: Drop cannot return an io::Result and must
            // not panic (especially during unwinding).
            let _ = writer.flush();
            let _ = writer.get_ref().sync_all();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buffer::ReadBuffer;
    use crate::record::{RecordKind, encode_record};
    use std::fs;
    use std::panic::{self, AssertUnwindSafe};
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn unique_temp_path(label: &str) -> PathBuf {
        let n = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("kvstore-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn lock_file_prevents_second_acquire_and_releases_cleanly() {
        let lock_path = unique_temp_path("lock-release");
        let _ = fs::remove_file(&lock_path);

        let lock = LockFile::acquire(&lock_path).unwrap();
        assert_eq!(lock.path(), lock_path.as_path());
        assert!(lock_path.exists());

        let err = LockFile::acquire(&lock_path).err().unwrap();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);

        lock.release().unwrap();

        // Re-acquiring succeeds after explicit release.
        let lock2 = LockFile::acquire(&lock_path).unwrap();
        lock2.release().unwrap();
    }

    #[test]
    fn dropping_the_lock_unlocks_on_scope_exit_and_panic() {
        let lock_path = unique_temp_path("lock-drop");
        {
            let _lock = LockFile::acquire(&lock_path).unwrap();
            assert!(LockFile::acquire(&lock_path).is_err());
        }
        let res = panic::catch_unwind(AssertUnwindSafe(|| {
            let _lock = LockFile::acquire(&lock_path).unwrap();
            panic!("simulated crash");
        }));
        assert!(res.is_err());
        LockFile::acquire(&lock_path).unwrap().release().unwrap();
        fs::remove_file(&lock_path).unwrap();
    }

    #[test]
    fn a_lock_file_left_behind_does_not_lock_the_database() {
        let lock_path = unique_temp_path("lock-stale");
        fs::write(&lock_path, "12345\n").unwrap();
        LockFile::acquire(&lock_path).unwrap().release().unwrap();
        fs::remove_file(&lock_path).unwrap();
    }

    #[test]
    fn data_file_guard_close_syncs_records_readable_by_read_buffer() {
        let data_path = unique_temp_path("data-close");
        let _ = fs::remove_file(&data_path);

        let rec1 = encode_record(RecordKind::Put, 1_000, b"user:1", b"alice").unwrap();
        let rec2 = encode_record(RecordKind::Delete, 2_000, b"user:1", b"").unwrap();

        let mut guard = DataFileGuard::open_append(&data_path).unwrap();
        assert_eq!(guard.path(), data_path.as_path());
        guard.append_bytes(&rec1).unwrap();
        guard.append_bytes(&rec2).unwrap();
        guard.close().unwrap();

        let mut file = File::open(&data_path).unwrap();
        let mut buf = ReadBuffer::with_capacity(4_096);
        while buf.read_from(&mut file, 256).unwrap() > 0 {}

        let records: Vec<_> = buf.as_view().scan().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].1.key, b"user:1");
        assert_eq!(records[0].1.value, b"alice");
        assert_eq!(records[1].1.header.kind, RecordKind::Delete);

        fs::remove_file(&data_path).unwrap();
    }

    #[test]
    fn data_file_guard_drop_performs_best_effort_flush() {
        let data_path = unique_temp_path("data-drop");
        let _ = fs::remove_file(&data_path);

        let rec = encode_record(RecordKind::Put, 7, b"k", b"v").unwrap();
        {
            let mut guard = DataFileGuard::open_append(&data_path).unwrap();
            guard.append_bytes(&rec).unwrap();
            // Intentionally dropped without calling close().
        }
        assert_eq!(fs::read(&data_path).unwrap(), rec);

        fs::remove_file(&data_path).unwrap();
    }
}
