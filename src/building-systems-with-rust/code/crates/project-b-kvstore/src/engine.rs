//! Embedded key-value storage engine core (`KvEngine`) for Project B.
//!
//! Completes the Part II storage-engine core milestone (Chapters 12–18) by
//! uniting:
//! - Checksummed little-endian records (`record.rs`, `crc.rs`)
//! - Zero-copy raw-pointer validation (`view.rs`) and uninitialized I/O
//!   buffers (`buffer.rs`)
//! - Exclusive process locking (`LockFile`, `guard.rs`) and platform-aware
//!   durability (`SyncMode`, `sync.rs`)
//! - Write-ahead logging (`wal.rs`), automatic crash recovery (truncating torn
//!   or corrupted tail bytes and replaying committed WAL records missing from
//!   `data.log`), and atomic log compaction (`fs::rename` + parent-dir sync).

#![forbid(unsafe_code)]

use crate::buffer::ReadBuffer;
use crate::guard::LockFile;
use crate::record::{HEADER_SIZE, Header, RecordKind, decode_record, encode_record};
use crate::security::{OpenLimits, check_log_file_metadata};
use crate::sync::{SyncMode, sync_file, sync_parent_dir};
use crate::wal::{AppendLog, LogError};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// Summary of crash-recovery actions performed when opening a [`KvEngine`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RecoveryReport {
    pub valid_data_records: usize,
    pub truncated_data_bytes: u64,
    pub truncated_wal_bytes: u64,
    pub replayed_wal_records: usize,
}

/// Summary returned by [`KvEngine::compact`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompactionReport {
    pub live_records: usize,
    pub bytes_before: u64,
    pub bytes_after: u64,
}

/// Stack buffer size for zero-allocation record reads in [`KvEngine::get`] and
/// [`KvEngine::get_into`]. Records up to 512 bytes skip heap allocation for the
/// raw decode buffer entirely.
const INLINE_READ_BUF: usize = 512;

/// Compact in-memory index entry storing both the byte offset and exact encoded
/// byte length of a live record so point reads complete in a single positional
/// `pread` syscall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct IndexEntry {
    offset: u64,
    total_len: u32,
}

/// Complete embedded log-structured key-value engine.
#[must_use = "call close() to flush, sync and release the database lock cleanly"]
pub struct KvEngine {
    dir: PathBuf,
    data_path: PathBuf,
    wal_path: PathBuf,
    lock: Option<LockFile>,
    sync_mode: SyncMode,
    wal: Option<AppendLog>,
    data: Option<AppendLog>,
    reader: Option<File>,
    index: HashMap<Vec<u8>, IndexEntry>,
    next_timestamp: u64,
    recovery: RecoveryReport,
}

struct OwnedRecord {
    kind: RecordKind,
    timestamp: u64,
    total_len: u32,
    key: Vec<u8>,
    value: Vec<u8>,
}

struct ScanOutcome {
    records: Vec<(u64, OwnedRecord)>,
    truncated_bytes: u64,
    max_timestamp: u64,
}

impl KvEngine {
    /// Opens or creates a `KvEngine` inside `dir`, acquiring `kvstore.lock`,
    /// recovering from any torn/corrupted tails or uncommitted data-file writes,
    /// and rebuilding the live in-memory index under [`OpenLimits::default`].
    pub fn open(dir: impl AsRef<Path>, sync_mode: SyncMode) -> Result<Self, LogError> {
        Self::open_with_limits(dir, sync_mode, OpenLimits::default())
    }

    /// Opens or creates a `KvEngine` inside `dir` while enforcing explicit
    /// untrusted-file security limits ([`OpenLimits`]).
    pub fn open_with_limits(
        dir: impl AsRef<Path>,
        sync_mode: SyncMode,
        limits: OpenLimits,
    ) -> Result<Self, LogError> {
        let dir = dir.as_ref().to_path_buf();
        fs::create_dir_all(&dir)?;

        let lock = LockFile::acquire(dir.join("kvstore.lock"))?;
        let data_path = dir.join("data.log");
        let wal_path = dir.join("wal.log");

        // 1. Recover `data.log` by verifying every record's CRC32 and enforcing
        //    file-size, symlink, and record-count bounds before allocating.
        let data_scan = scan_and_truncate_tail(&data_path, sync_mode, limits)?;
        let mut index = HashMap::with_capacity(data_scan.records.len());
        for (offset, rec) in &data_scan.records {
            match rec.kind {
                RecordKind::Put => {
                    index.insert(
                        rec.key.clone(),
                        IndexEntry {
                            offset: *offset,
                            total_len: rec.total_len,
                        },
                    );
                }
                RecordKind::Delete => {
                    index.remove(&rec.key);
                }
            }
        }

        // 2. Recover `wal.log` and replay any committed records newer than the
        //    last durable record in `data.log`.
        let wal_scan = scan_and_truncate_tail(&wal_path, sync_mode, limits)?;
        let mut data = AppendLog::open(&data_path, sync_mode)?;
        let mut replayed_wal_records = 0;
        let mut max_ts = data_scan.max_timestamp;

        for (_, rec) in wal_scan.records {
            if rec.timestamp > data_scan.max_timestamp {
                let offset = match rec.kind {
                    RecordKind::Put => {
                        let off = data.append_put(rec.timestamp, &rec.key, &rec.value)?;
                        index.insert(
                            rec.key,
                            IndexEntry {
                                offset: off,
                                total_len: rec.total_len,
                            },
                        );
                        off
                    }
                    RecordKind::Delete => {
                        let off = data.append_delete(rec.timestamp, &rec.key)?;
                        index.remove(&rec.key);
                        off
                    }
                };
                let _ = offset;
                replayed_wal_records += 1;
                max_ts = max_ts.max(rec.timestamp);
            }
        }
        if replayed_wal_records > 0 {
            data.sync()?;
        }

        let reader = File::open(&data_path)?;
        let wal = AppendLog::open(&wal_path, sync_mode)?;
        let recovery = RecoveryReport {
            valid_data_records: data_scan.records.len(),
            truncated_data_bytes: data_scan.truncated_bytes,
            truncated_wal_bytes: wal_scan.truncated_bytes,
            replayed_wal_records,
        };

        Ok(Self {
            dir,
            data_path,
            wal_path,
            lock: Some(lock),
            sync_mode,
            wal: Some(wal),
            data: Some(data),
            reader: Some(reader),
            index,
            next_timestamp: max_ts.saturating_add(1).max(1),
            recovery,
        })
    }

    /// Returns the recovery report captured when this engine was opened.
    pub fn recovery_report(&self) -> RecoveryReport {
        self.recovery
    }

    /// Returns the path of the active data log (`data.log`).
    pub fn data_path(&self) -> &Path {
        &self.data_path
    }

    /// Returns the path of the write-ahead log (`wal.log`).
    pub fn wal_path(&self) -> &Path {
        &self.wal_path
    }

    /// Returns the number of live keys currently stored.
    pub fn len(&self) -> usize {
        self.index.len()
    }

    /// Returns `true` if the store contains no live keys.
    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    /// Inserts or updates `key` with `value`, writing and syncing the WAL first
    /// before appending to `data.log` and updating the index.
    pub fn put(&mut self, key: &[u8], value: &[u8]) -> Result<u64, LogError> {
        let ts = self.next_timestamp;
        self.next_timestamp = self.next_timestamp.saturating_add(1);

        let wal = self.wal.as_mut().expect("engine open");
        wal.append_put(ts, key, value)?;
        wal.sync()?;

        let data = self.data.as_mut().expect("engine open");
        let offset = data.append_put(ts, key, value)?;
        data.flush()?;
        let total_len = u32::try_from(HEADER_SIZE + key.len() + value.len())
            .map_err(|_| crate::record::LayoutError::FieldTooLarge)?;
        self.index
            .insert(key.to_vec(), IndexEntry { offset, total_len });
        Ok(offset)
    }

    /// Writes many records with a single sync of the write-ahead log.
    ///
    /// After a crash, the store contains all of the batch or only its first records, in
    /// order. Nothing is guaranteed until this returns.
    pub fn put_batch(&mut self, records: &[(Vec<u8>, Vec<u8>)]) -> Result<(), LogError> {
        let first_ts = self.next_timestamp;
        self.next_timestamp += records.len() as u64;
        let wal = self.wal.as_mut().expect("engine open");
        for (ts, (key, value)) in (first_ts..).zip(records) {
            wal.append_put(ts, key, value)?;
        }
        wal.sync()?;

        let data = self.data.as_mut().expect("engine open");
        for (ts, (key, value)) in (first_ts..).zip(records) {
            let offset = data.append_put(ts, key, value)?;
            let total_len = u32::try_from(HEADER_SIZE + key.len() + value.len())
                .map_err(|_| crate::record::LayoutError::FieldTooLarge)?;
            self.index
                .insert(key.clone(), IndexEntry { offset, total_len });
        }
        data.flush()?;
        Ok(())
    }

    /// Iterates over the live keys, in no particular order.
    pub fn keys(&self) -> impl Iterator<Item = &[u8]> {
        self.index.keys().map(Vec::as_slice)
    }

    /// Reads the live value for `key` directly into the caller's reusable `out`
    /// buffer using a single positional read (`pread` on Unix, `seek_read` on
    /// Windows) over the persistent read handle and a 512-byte stack fast path.
    ///
    /// Returns `Ok(true)` if `key` was found (`out` holds its CRC32-verified
    /// value) or `Ok(false)` if absent (`out` is cleared). Reusing `out` across
    /// calls achieves zero heap allocations per read for records up to 512 bytes.
    pub fn get_into(&self, key: &[u8], out: &mut Vec<u8>) -> Result<bool, LogError> {
        out.clear();
        let Some(&entry) = self.index.get(key) else {
            return Ok(false);
        };
        let reader = self.reader.as_ref().expect("engine open");
        let total = entry.total_len as usize;

        if total <= INLINE_READ_BUF {
            let mut stack_buf = [0_u8; INLINE_READ_BUF];
            let slice = &mut stack_buf[..total];
            read_exact_at(reader, entry.offset, slice)?;
            let (record, rem) = decode_record(slice)?;
            if !rem.is_empty() || record.header.kind != RecordKind::Put || record.key != key {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "on-disk record at indexed offset does not match requested key",
                )
                .into());
            }
            out.extend_from_slice(record.value);
        } else {
            let mut raw = vec![0_u8; total];
            read_exact_at(reader, entry.offset, &mut raw)?;
            let (record, rem) = decode_record(&raw)?;
            if !rem.is_empty() || record.header.kind != RecordKind::Put || record.key != key {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "on-disk record at indexed offset does not match requested key",
                )
                .into());
            }
            out.extend_from_slice(record.value);
        }
        Ok(true)
    }

    /// Reads the live value for `key` directly from its indexed byte offset in
    /// `data.log`, verifying the record's CRC32 checksum and key match before
    /// returning it.
    pub fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>, LogError> {
        let mut out = Vec::new();
        if self.get_into(key, &mut out)? {
            Ok(Some(out))
        } else {
            Ok(None)
        }
    }

    /// Appends a `Delete` tombstone for `key`, returning `true` if the key
    /// existed prior to deletion.
    pub fn delete(&mut self, key: &[u8]) -> Result<bool, LogError> {
        let ts = self.next_timestamp;
        self.next_timestamp = self.next_timestamp.saturating_add(1);

        let wal = self.wal.as_mut().expect("engine open");
        wal.append_delete(ts, key)?;
        wal.sync()?;

        let data = self.data.as_mut().expect("engine open");
        data.append_delete(ts, key)?;
        data.flush()?;
        Ok(self.index.remove(key).is_some())
    }

    /// Rewrites only the currently live keys into a sibling temporary file,
    /// syncs it, atomically replaces `data.log` via `fs::rename`, syncs the
    /// parent directory, and clears `wal.log`.
    pub fn compact(&mut self) -> Result<CompactionReport, LogError> {
        let bytes_before = fs::metadata(&self.data_path).map(|m| m.len()).unwrap_or(0);

        // Sort live entries by key so compacted files are deterministic.
        let mut live_entries: Vec<(Vec<u8>, IndexEntry)> = self
            .index
            .iter()
            .map(|(k, &entry)| (k.clone(), entry))
            .collect();
        live_entries.sort_by(|a, b| a.0.cmp(&b.0));

        // Read every live record cleanly before closing the active logs.
        let mut compacted_records = Vec::with_capacity(live_entries.len());
        let mut reader = File::open(&self.data_path)?;
        for (key, entry) in live_entries {
            reader.seek(SeekFrom::Start(entry.offset))?;
            let mut hdr_buf = [0_u8; HEADER_SIZE];
            reader.read_exact(&mut hdr_buf)?;
            let header = Header::decode(&hdr_buf)?;
            let total = header
                .record_size()
                .ok_or(crate::record::LayoutError::FieldTooLarge)?;
            let mut raw = vec![0_u8; total];
            raw[..HEADER_SIZE].copy_from_slice(&hdr_buf);
            reader.read_exact(&mut raw[HEADER_SIZE..])?;
            let (record, _) = decode_record(&raw)?;
            let encoded =
                encode_record(RecordKind::Put, record.header.timestamp, &key, record.value)?;
            compacted_records.push((key, encoded));
        }
        drop(reader);

        // Write and durably sync the sibling temporary file in the same directory.
        let tmp_path = self.dir.join("data.log.compact.tmp");
        let _ = fs::remove_file(&tmp_path);
        let mut new_index = HashMap::with_capacity(compacted_records.len());
        let mut bytes_after: u64 = 0;
        {
            let mut tmp = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp_path)?;
            for (key, encoded) in &compacted_records {
                let total_len = u32::try_from(encoded.len())
                    .map_err(|_| crate::record::LayoutError::FieldTooLarge)?;
                new_index.insert(
                    key.clone(),
                    IndexEntry {
                        offset: bytes_after,
                        total_len,
                    },
                );
                tmp.write_all(encoded)?;
                bytes_after += encoded.len() as u64;
            }
            tmp.flush()?;
            sync_file(&tmp, self.sync_mode)?;
        }

        // Close active handles before renaming/truncating (required on Windows).
        self.reader.take();
        if let Some(data) = self.data.take() {
            data.close()?;
        }
        if let Some(wal) = self.wal.take() {
            wal.close()?;
        }

        // Atomically swap `data.log.compact.tmp` -> `data.log` and sync directory.
        fs::rename(&tmp_path, &self.data_path)?;
        sync_parent_dir(&self.data_path)?;

        // Truncate `wal.log` now that `data.log` holds every live record durably.
        {
            let wal_file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&self.wal_path)?;
            sync_file(&wal_file, self.sync_mode)?;
        }

        self.data = Some(AppendLog::open(&self.data_path, self.sync_mode)?);
        self.reader = Some(File::open(&self.data_path)?);
        self.wal = Some(AppendLog::open(&self.wal_path, self.sync_mode)?);
        self.index = new_index;

        Ok(CompactionReport {
            live_records: compacted_records.len(),
            bytes_before,
            bytes_after,
        })
    }

    /// Explicitly flushes and syncs both logs and releases `kvstore.lock`.
    pub fn close(mut self) -> Result<(), LogError> {
        self.reader.take();
        if let Some(data) = self.data.take() {
            data.close()?;
        }
        if let Some(wal) = self.wal.take() {
            wal.close()?;
        }
        if let Some(lock) = self.lock.take() {
            lock.release()?;
        }
        Ok(())
    }
}

/// Reads exactly `buf.len()` bytes starting at `offset` without reopening the
/// file descriptor (1 `pread` syscall on Unix, `seek_read` loop on Windows).
fn read_exact_at(file: &File, offset: u64, buf: &mut [u8]) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        file.read_exact_at(buf, offset)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        let mut done = 0_usize;
        while done < buf.len() {
            let n = file.seek_read(&mut buf[done..], offset + done as u64)?;
            if n == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "failed to fill whole buffer",
                ));
            }
            done += n;
        }
        Ok(())
    }
    #[cfg(not(any(unix, windows)))]
    {
        let mut clone = file.try_clone()?;
        clone.seek(SeekFrom::Start(offset))?;
        clone.read_exact(buf)
    }
}

fn scan_and_truncate_tail(
    path: &Path,
    sync_mode: SyncMode,
    limits: OpenLimits,
) -> Result<ScanOutcome, LogError> {
    let file_len = match check_log_file_metadata(path, limits) {
        Ok(len) => len,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Ok(ScanOutcome {
                records: Vec::new(),
                truncated_bytes: 0,
                max_timestamp: 0,
            });
        }
        Err(err) => return Err(err.into()),
    };
    if file_len == 0 {
        return Ok(ScanOutcome {
            records: Vec::new(),
            truncated_bytes: 0,
            max_timestamp: 0,
        });
    }

    let cap = usize::try_from(file_len)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "log file exceeds usize"))?;
    let mut buf = ReadBuffer::with_capacity(cap);
    {
        let mut file = File::open(path)?;
        while buf.read_from(&mut file, 8_192)? > 0 {}
    }

    let mut records = Vec::new();
    let mut valid_bytes: u64 = 0;
    let mut max_timestamp: u64 = 0;

    for item in buf.as_view().scan() {
        match item {
            Ok((offset, rec)) => {
                if records.len() >= limits.max_records {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!(
                            "log file exceeds maximum allowed {} records",
                            limits.max_records
                        ),
                    )
                    .into());
                }
                let rec_len = rec
                    .header
                    .record_size()
                    .ok_or(crate::record::LayoutError::FieldTooLarge)?;
                valid_bytes = (offset + rec_len) as u64;
                max_timestamp = max_timestamp.max(rec.header.timestamp);
                let total_len = u32::try_from(rec_len)
                    .map_err(|_| crate::record::LayoutError::FieldTooLarge)?;
                records.push((
                    offset as u64,
                    OwnedRecord {
                        kind: rec.header.kind,
                        timestamp: rec.header.timestamp,
                        total_len,
                        key: rec.key.to_vec(),
                        value: rec.value.to_vec(),
                    },
                ));
            }
            Err(layout_err) => {
                if !limits.allow_tail_truncation {
                    return Err(LogError::Layout(layout_err));
                }
                // Torn write or corrupted CRC32 at the log tail: stop here and
                // truncate back to the last intact record boundary.
                break;
            }
        }
    }

    let truncated_bytes = file_len.saturating_sub(valid_bytes);
    if truncated_bytes > 0 {
        let file = OpenOptions::new().write(true).open(path)?;
        file.set_len(valid_bytes)?;
        sync_file(&file, sync_mode)?;
    }

    Ok(ScanOutcome {
        records,
        truncated_bytes,
        max_timestamp,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("kvstore-engine-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn engine_put_get_delete_and_compact_reclaim_dead_space() {
        let dir = temp_dir("compact");
        let _ = fs::remove_dir_all(&dir);

        let mut engine = KvEngine::open(&dir, SyncMode::Full).unwrap();
        for i in 0..20_u32 {
            let val = format!("version-{i}");
            engine.put(b"hot-key", val.as_bytes()).unwrap();
        }
        engine.put(b"ephemeral", b"gone-soon").unwrap();
        assert!(engine.delete(b"ephemeral").unwrap());
        engine.put(b"keep", b"alive").unwrap();

        assert_eq!(engine.len(), 2);
        assert_eq!(
            engine.get(b"hot-key").unwrap(),
            Some(b"version-19".to_vec())
        );
        assert_eq!(engine.get(b"ephemeral").unwrap(), None);
        assert_eq!(engine.get(b"keep").unwrap(), Some(b"alive".to_vec()));

        let report = engine.compact().unwrap();
        assert_eq!(report.live_records, 2);
        assert!(report.bytes_after < report.bytes_before);
        assert_eq!(fs::metadata(engine.wal_path()).unwrap().len(), 0);

        // Live values remain readable at their freshly compacted offsets.
        assert_eq!(
            engine.get(b"hot-key").unwrap(),
            Some(b"version-19".to_vec())
        );
        assert_eq!(engine.get(b"keep").unwrap(), Some(b"alive".to_vec()));
        engine.close().unwrap();

        // Reopen cleanly after compaction.
        let reopened = KvEngine::open(&dir, SyncMode::Full).unwrap();
        assert_eq!(reopened.len(), 2);
        assert_eq!(
            reopened.get(b"hot-key").unwrap(),
            Some(b"version-19".to_vec())
        );
        assert_eq!(reopened.get(b"keep").unwrap(), Some(b"alive".to_vec()));
        reopened.close().unwrap();

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn engine_recovers_from_torn_tail_and_replays_wal_only_commits() {
        let dir = temp_dir("crash-recovery");
        let _ = fs::remove_dir_all(&dir);

        let mut engine = KvEngine::open(&dir, SyncMode::Full).unwrap();
        engine.put(b"k1", b"one").unwrap();
        engine.put(b"k2", b"two").unwrap();
        let data_path = engine.data_path().to_path_buf();
        let wal_path = engine.wal_path().to_path_buf();
        engine.close().unwrap();

        // Simulate a crash after `wal.sync()` wrote timestamp 3, before
        // `data.log` received it — PLUS a torn 11-byte garbage tail on both!
        let wal_only = encode_record(RecordKind::Put, 3, b"k3", b"from-wal").unwrap();
        {
            let mut wf = OpenOptions::new().append(true).open(&wal_path).unwrap();
            wf.write_all(&wal_only).unwrap();
            wf.write_all(&[0xDE, 0xAD, 0xBE, 0xEF, 1, 2, 3, 4, 5, 6, 7])
                .unwrap();
        }
        {
            let mut df = OpenOptions::new().append(true).open(&data_path).unwrap();
            df.write_all(&[0x01, 0x02, 0x03, 0x04, 0x05]).unwrap();
        }

        let recovered = KvEngine::open(&dir, SyncMode::Full).unwrap();
        let rep = recovered.recovery_report();
        assert_eq!(rep.valid_data_records, 2);
        assert_eq!(rep.truncated_data_bytes, 5);
        assert_eq!(rep.truncated_wal_bytes, 11);
        assert_eq!(rep.replayed_wal_records, 1);

        assert_eq!(recovered.len(), 3);
        assert_eq!(recovered.get(b"k1").unwrap(), Some(b"one".to_vec()));
        assert_eq!(recovered.get(b"k2").unwrap(), Some(b"two".to_vec()));
        assert_eq!(recovered.get(b"k3").unwrap(), Some(b"from-wal".to_vec()));
        recovered.close().unwrap();

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn engine_detects_bit_flip_corruption_on_point_read() {
        let dir = temp_dir("bitflip");
        let _ = fs::remove_dir_all(&dir);

        let mut engine = KvEngine::open(&dir, SyncMode::Full).unwrap();
        engine.put(b"secret", b"integrity").unwrap();
        let data_path = engine.data_path().to_path_buf();

        // Corrupt the last byte of `data.log` on disk (flipping a value bit).
        let mut raw = fs::read(&data_path).unwrap();
        let last = raw.len() - 1;
        raw[last] ^= 0x01;
        fs::write(&data_path, &raw).unwrap();

        let err = engine.get(b"secret").unwrap_err();
        assert!(matches!(
            err,
            LogError::Layout(crate::record::LayoutError::ChecksumMismatch { .. })
        ));
        engine.close().unwrap();

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn get_into_reuses_caller_buffer_for_inline_and_heap_records() {
        let dir = temp_dir("get-into");
        let _ = fs::remove_dir_all(&dir);

        let mut engine = KvEngine::open(&dir, SyncMode::Full).unwrap();
        let small_val = b"inline-fast-path-value";
        let large_val = vec![b'Z'; INLINE_READ_BUF * 3];
        engine.put(b"small", small_val).unwrap();
        engine.put(b"large", &large_val).unwrap();

        let mut scratch = Vec::with_capacity(INLINE_READ_BUF * 4);
        let initial_ptr = scratch.as_ptr();
        let initial_cap = scratch.capacity();

        assert!(engine.get_into(b"small", &mut scratch).unwrap());
        assert_eq!(scratch.as_slice(), small_val);
        assert_eq!(scratch.as_ptr(), initial_ptr);
        assert_eq!(scratch.capacity(), initial_cap);

        assert!(engine.get_into(b"large", &mut scratch).unwrap());
        assert_eq!(scratch.as_slice(), large_val.as_slice());
        assert_eq!(scratch.as_ptr(), initial_ptr);

        assert!(!engine.get_into(b"missing", &mut scratch).unwrap());
        assert!(scratch.is_empty());

        // Compaction reopens the persistent reader cleanly.
        engine.compact().unwrap();
        assert!(engine.get_into(b"small", &mut scratch).unwrap());
        assert_eq!(scratch.as_slice(), small_val);
        assert!(engine.get_into(b"large", &mut scratch).unwrap());
        assert_eq!(scratch.as_slice(), large_val.as_slice());

        engine.close().unwrap();
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn put_batch_survives_reopening_and_lists_its_keys() {
        let dir = temp_dir("batch");
        let records: Vec<_> = (0..100)
            .map(|i| (format!("k{i:03}").into_bytes(), vec![b'x'; i]))
            .collect();
        let mut engine = KvEngine::open(&dir, SyncMode::Data).unwrap();
        engine.put_batch(&records).unwrap();
        engine.put(b"k007", b"newer").unwrap();
        engine.close().unwrap();

        let engine = KvEngine::open(&dir, SyncMode::Data).unwrap();
        assert_eq!(engine.get(b"k007").unwrap().unwrap(), b"newer");
        assert_eq!(engine.get(b"k099").unwrap().unwrap().len(), 99);
        let mut keys: Vec<_> = engine.keys().collect();
        keys.sort();
        assert_eq!((keys.len(), keys[0]), (100, b"k000".as_slice()));
        engine.close().unwrap();
        fs::remove_dir_all(&dir).unwrap();
    }
}
