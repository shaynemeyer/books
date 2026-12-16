//! Append-only data log and write-ahead log (`WAL`) for `kvstore`.
//!
//! Chapter 17 layers two persistent log structures on top of `DataFileGuard`
//! (Ch 15), `SyncMode` (Ch 16), `ReadBuffer` (Ch 14) and `BufferView` (Ch 13):
//! - [`AppendLog`]: a single append-only record file tracking its current byte
//!   write offset and flushing with a chosen [`SyncMode`].
//! - [`WriteAheadLog`]: pairs a durable WAL file (`wal.log`) with an append-only
//!   data file (`data.log`) and an in-memory key-to-offset index, supporting
//!   replay after restart and clean explicit shutdown.

#![forbid(unsafe_code)]

use crate::buffer::ReadBuffer;
use crate::guard::DataFileGuard;
use crate::record::{LayoutError, RecordKind, encode_record};
use crate::sync::SyncMode;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

/// Error returned when opening, appending to, or replaying a `kvstore` log.
#[derive(Debug)]
pub enum LogError {
    Io(io::Error),
    Layout(LayoutError),
}

impl std::fmt::Display for LogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::Layout(err) => write!(f, "record layout error: {err}"),
        }
    }
}

impl std::error::Error for LogError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::Layout(err) => Some(err),
        }
    }
}

impl From<io::Error> for LogError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<LayoutError> for LogError {
    fn from(err: LayoutError) -> Self {
        Self::Layout(err)
    }
}

/// Append-only record log built over [`DataFileGuard`].
#[must_use = "call close() to flush, sync and check for I/O errors"]
pub struct AppendLog {
    guard: DataFileGuard,
    write_offset: u64,
    sync_mode: SyncMode,
}

impl AppendLog {
    /// Opens or creates an append-only log at `path`, initializing
    /// `write_offset` to the file's existing length.
    pub fn open(path: impl AsRef<Path>, sync_mode: SyncMode) -> io::Result<Self> {
        let path = path.as_ref();
        let guard = DataFileGuard::open_append(path)?;
        let write_offset = fs::metadata(path)?.len();
        Ok(Self {
            guard,
            write_offset,
            sync_mode,
        })
    }

    /// Returns the path of this log file.
    pub fn path(&self) -> &Path {
        self.guard.path()
    }

    /// Returns the next byte offset that will be written.
    pub fn write_offset(&self) -> u64 {
        self.write_offset
    }

    /// Encodes and appends a `Put` record, returning its starting byte offset.
    pub fn append_put(
        &mut self,
        timestamp: u64,
        key: &[u8],
        value: &[u8],
    ) -> Result<u64, LogError> {
        let bytes = encode_record(RecordKind::Put, timestamp, key, value)?;
        let offset = self.write_offset;
        self.guard.append_bytes(&bytes)?;
        self.write_offset += bytes.len() as u64;
        Ok(offset)
    }

    /// Encodes and appends a `Delete` tombstone, returning its starting byte offset.
    pub fn append_delete(&mut self, timestamp: u64, key: &[u8]) -> Result<u64, LogError> {
        let bytes = encode_record(RecordKind::Delete, timestamp, key, b"")?;
        let offset = self.write_offset;
        self.guard.append_bytes(&bytes)?;
        self.write_offset += bytes.len() as u64;
        Ok(offset)
    }

    /// Flushes buffered writes into the OS page cache without calling `fsync`.
    pub fn flush(&mut self) -> io::Result<()> {
        self.guard.flush()
    }

    /// Flushes userspace buffers and syncs the file according to `sync_mode`.
    pub fn sync(&mut self) -> io::Result<()> {
        self.guard.flush_and_sync_with(self.sync_mode)
    }

    /// Consumes the log, flushing and syncing durably with `sync_mode`.
    pub fn close(self) -> io::Result<()> {
        self.guard.close_with_sync(self.sync_mode)
    }
}

/// Write-ahead log + append-only data log with an in-memory key-to-offset index.
///
/// Every write first appends and syncs to `wal.log`, then appends to `data.log`
/// and updates the in-memory offset map. Reopening replays `data.log` through
/// [`ReadBuffer`] and [`crate::BufferView`] to reconstruct the live index.
#[must_use = "call close() to flush and sync both WAL and data logs"]
pub struct WriteAheadLog {
    wal: AppendLog,
    data: AppendLog,
    index: HashMap<Vec<u8>, u64>,
    dir: PathBuf,
}

impl WriteAheadLog {
    /// Opens or creates `wal.log` and `data.log` inside `dir`, replaying any
    /// existing `data.log` records to rebuild the in-memory index.
    pub fn open(dir: impl AsRef<Path>, sync_mode: SyncMode) -> Result<Self, LogError> {
        let dir = dir.as_ref().to_path_buf();
        fs::create_dir_all(&dir)?;

        let wal_path = dir.join("wal.log");
        let data_path = dir.join("data.log");

        let index = rebuild_index(&data_path)?;
        let wal = AppendLog::open(&wal_path, sync_mode)?;
        let data = AppendLog::open(&data_path, sync_mode)?;

        Ok(Self {
            wal,
            data,
            index,
            dir,
        })
    }

    /// Returns the storage directory containing `wal.log` and `data.log`.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Returns the path of the append-only data file (`data.log`).
    pub fn data_path(&self) -> &Path {
        self.data.path()
    }

    /// Returns the path of the write-ahead log (`wal.log`).
    pub fn wal_path(&self) -> &Path {
        self.wal.path()
    }

    /// Writes a `Put` record to the WAL first, syncs the WAL, then appends to
    /// `data.log` and updates the key index with the record's data-file offset.
    pub fn put(&mut self, timestamp: u64, key: &[u8], value: &[u8]) -> Result<u64, LogError> {
        self.wal.append_put(timestamp, key, value)?;
        self.wal.sync()?;
        let data_offset = self.data.append_put(timestamp, key, value)?;
        self.index.insert(key.to_vec(), data_offset);
        Ok(data_offset)
    }

    /// Writes a `Delete` tombstone to the WAL first, syncs the WAL, appends to
    /// `data.log`, and removes `key` from the live index.
    pub fn delete(&mut self, timestamp: u64, key: &[u8]) -> Result<u64, LogError> {
        self.wal.append_delete(timestamp, key)?;
        self.wal.sync()?;
        let data_offset = self.data.append_delete(timestamp, key)?;
        self.index.remove(key);
        Ok(data_offset)
    }

    /// Looks up the latest byte offset of `key` in `data.log`, if live.
    pub fn lookup_offset(&self, key: &[u8]) -> Option<u64> {
        self.index.get(key).copied()
    }

    /// Returns the number of live keys currently indexed.
    pub fn len(&self) -> usize {
        self.index.len()
    }

    /// Returns `true` if there are no live keys.
    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    /// Flushes and syncs both `data.log` and `wal.log` explicitly.
    pub fn close(self) -> io::Result<()> {
        self.data.close()?;
        self.wal.close()
    }
}

fn rebuild_index(data_path: &Path) -> Result<HashMap<Vec<u8>, u64>, LogError> {
    let mut index = HashMap::new();
    if !data_path.exists() {
        return Ok(index);
    }

    let len = fs::metadata(data_path)?.len();
    if len == 0 {
        return Ok(index);
    }
    let cap = usize::try_from(len)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "data log exceeds usize"))?;

    let mut file = File::open(data_path)?;
    let mut buf = ReadBuffer::with_capacity(cap);
    while buf.read_from(&mut file, 8_192)? > 0 {}

    for item in buf.as_view().scan() {
        let (offset, record) = item?;
        match record.header.kind {
            RecordKind::Put => {
                index.insert(record.key.to_vec(), offset as u64);
            }
            RecordKind::Delete => {
                index.remove(record.key);
            }
        }
    }
    Ok(index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("kvstore-wal-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn wal_appends_and_replays_index_after_reopen() {
        let dir = temp_dir("roundtrip");
        let _ = fs::remove_dir_all(&dir);

        let mut store = WriteAheadLog::open(&dir, SyncMode::Full).unwrap();
        let off_a = store.put(1, b"alpha", b"first").unwrap();
        let off_b = store.put(2, b"beta", b"second").unwrap();
        let off_a2 = store.put(3, b"alpha", b"updated").unwrap();
        store.delete(4, b"beta").unwrap();
        assert_eq!(store.len(), 1);
        assert_eq!(store.lookup_offset(b"alpha"), Some(off_a2));
        assert_eq!(store.lookup_offset(b"beta"), None);
        assert!(off_a2 > off_b && off_b > off_a);
        store.close().unwrap();

        // Reopen: `rebuild_index` replays `data.log` cleanly.
        let reopened = WriteAheadLog::open(&dir, SyncMode::Full).unwrap();
        assert_eq!(reopened.len(), 1);
        assert_eq!(reopened.lookup_offset(b"alpha"), Some(off_a2));
        assert_eq!(reopened.lookup_offset(b"beta"), None);
        reopened.close().unwrap();

        fs::remove_dir_all(&dir).unwrap();
    }
}
