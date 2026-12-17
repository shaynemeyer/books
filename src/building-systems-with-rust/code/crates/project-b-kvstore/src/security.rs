//! Untrusted data-file hardening and streaming log auditing for Project B (`kvstore`).
//!
//! Added in Chapter 28 (Security Engineering in Rust):
//! - [`OpenLimits`] caps log file byte size, record count, symlink following,
//!   and tail-truncation policy so hostile or corrupted data files cannot
//!   trigger unbounded memory allocation (OOM) or silent symlink swaps.
//! - [`audit_log_file`] streams a `data.log` or `wal.log` record by record
//!   without ever allocating a whole-file buffer, verifying every header,
//!   length bound, and IEEE CRC32 checksum.

#![forbid(unsafe_code)]

use crate::record::{HEADER_SIZE, Header, LayoutError, decode_record};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

/// Default maximum log file size accepted when opening a store (256 MiB).
pub const DEFAULT_MAX_LOG_BYTES: u64 = 256 * 1024 * 1024;

/// Default maximum number of records loaded during recovery (1,000,000).
pub const DEFAULT_MAX_RECORDS: usize = 1_000_000;

/// Security and resource limits enforced when opening or auditing a `kvstore` log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenLimits {
    /// Reject any log file larger than this many bytes before allocating.
    pub max_log_bytes: u64,
    /// Reject any log containing more than this many records.
    pub max_records: usize,
    /// Refuse to open symbolic links or non-regular files (FIFOs, devices).
    pub reject_symlinks: bool,
    /// When `true` (normal crash recovery), truncate torn/corrupt tail bytes.
    /// When `false` (strict untrusted-file mode), return an error on any
    /// corruption instead of mutating the file.
    pub allow_tail_truncation: bool,
}

impl Default for OpenLimits {
    fn default() -> Self {
        Self {
            max_log_bytes: DEFAULT_MAX_LOG_BYTES,
            max_records: DEFAULT_MAX_RECORDS,
            reject_symlinks: true,
            allow_tail_truncation: true,
        }
    }
}

impl OpenLimits {
    /// Strict limits for inspecting or opening untrusted data directories:
    /// refuses symlinks and returns an error on any corrupt byte rather than
    /// silently truncating the file.
    pub fn strict(max_log_bytes: u64, max_records: usize) -> Self {
        Self {
            max_log_bytes,
            max_records,
            reject_symlinks: true,
            allow_tail_truncation: false,
        }
    }
}

/// Reason an untrusted log file failed [`audit_log_file`].
#[derive(Debug)]
pub enum AuditError {
    Io(io::Error),
    SymlinkNotAllowed,
    NotRegularFile,
    FileTooLarge { size: u64, max: u64 },
    TooManyRecords { max: usize },
    CorruptRecord { offset: u64, error: LayoutError },
}

impl std::fmt::Display for AuditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::SymlinkNotAllowed => write!(f, "refusing to open symbolic link as log file"),
            Self::NotRegularFile => write!(f, "log path is not a regular file"),
            Self::FileTooLarge { size, max } => {
                write!(f, "log file size {size} bytes exceeds limit {max}")
            }
            Self::TooManyRecords { max } => {
                write!(f, "log file exceeds maximum allowed {max} records")
            }
            Self::CorruptRecord { offset, error } => {
                write!(f, "corrupt record at byte offset {offset}: {error}")
            }
        }
    }
}

impl std::error::Error for AuditError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::CorruptRecord { error, .. } => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for AuditError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

/// Summary returned by [`audit_log_file`] when every record in a log file is valid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AuditReport {
    pub file_bytes: u64,
    pub valid_records: usize,
    pub max_timestamp: u64,
}

/// Validates that `path` (if it exists) is a regular non-symlink file within
/// `limits.max_log_bytes`, returning its byte length.
pub(crate) fn check_log_file_metadata(path: &Path, limits: OpenLimits) -> io::Result<u64> {
    let meta = fs::symlink_metadata(path)?;
    if limits.reject_symlinks && meta.file_type().is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "refusing to open symbolic link as kvstore log file",
        ));
    }
    if !meta.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "kvstore log path must be a regular file",
        ));
    }
    let len = meta.len();
    if len > limits.max_log_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "log file length {len} exceeds maximum allowed {} bytes",
                limits.max_log_bytes
            ),
        ));
    }
    Ok(len)
}

/// Streams through a log file record by record without allocating a whole-file
/// buffer, verifying every header bound and IEEE CRC32 checksum.
///
/// Suitable for verifying untrusted `data.log` or `wal.log` files before
/// opening them with [`crate::KvEngine`].
pub fn audit_log_file(
    path: impl AsRef<Path>,
    limits: OpenLimits,
) -> Result<AuditReport, AuditError> {
    let path = path.as_ref();
    let meta = fs::symlink_metadata(path)?;
    if limits.reject_symlinks && meta.file_type().is_symlink() {
        return Err(AuditError::SymlinkNotAllowed);
    }
    if !meta.file_type().is_file() {
        return Err(AuditError::NotRegularFile);
    }
    let file_bytes = meta.len();
    if file_bytes > limits.max_log_bytes {
        return Err(AuditError::FileTooLarge {
            size: file_bytes,
            max: limits.max_log_bytes,
        });
    }

    let mut file = File::open(path)?;
    let mut offset: u64 = 0;
    let mut valid_records: usize = 0;
    let mut max_timestamp: u64 = 0;
    let mut hdr_buf = [0_u8; HEADER_SIZE];

    while offset < file_bytes {
        if valid_records >= limits.max_records {
            return Err(AuditError::TooManyRecords {
                max: limits.max_records,
            });
        }

        let remaining = file_bytes - offset;
        if remaining < HEADER_SIZE as u64 {
            return Err(AuditError::CorruptRecord {
                offset,
                error: LayoutError::TruncatedHeader {
                    found: remaining as usize,
                },
            });
        }

        file.read_exact(&mut hdr_buf)?;
        let header = Header::decode(&hdr_buf)
            .map_err(|error| AuditError::CorruptRecord { offset, error })?;
        let total = header.record_size().ok_or(AuditError::CorruptRecord {
            offset,
            error: LayoutError::FieldTooLarge,
        })?;

        if (total as u64) > remaining {
            return Err(AuditError::CorruptRecord {
                offset,
                error: LayoutError::TruncatedPayload {
                    expected: total,
                    found: remaining as usize,
                },
            });
        }

        let mut raw = vec![0_u8; total];
        raw[..HEADER_SIZE].copy_from_slice(&hdr_buf);
        file.read_exact(&mut raw[HEADER_SIZE..])?;

        let (rec, _) =
            decode_record(&raw).map_err(|error| AuditError::CorruptRecord { offset, error })?;

        valid_records += 1;
        max_timestamp = max_timestamp.max(rec.header.timestamp);
        offset = offset
            .checked_add(total as u64)
            .ok_or(AuditError::CorruptRecord {
                offset,
                error: LayoutError::FieldTooLarge,
            })?;
    }

    Ok(AuditReport {
        file_bytes,
        valid_records,
        max_timestamp,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::KvEngine;
    use crate::record::{RecordKind, encode_record};
    use crate::sync::SyncMode;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("kvstore-sec-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn audit_log_file_accepts_valid_log_and_rejects_oversized_or_corrupt_files() {
        let dir = temp_dir("audit");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let log_path = dir.join("data.log");
        let mut bytes = encode_record(RecordKind::Put, 1, b"k1", b"v1").unwrap();
        bytes.extend_from_slice(&encode_record(RecordKind::Put, 2, b"k2", b"v2").unwrap());
        fs::write(&log_path, &bytes).unwrap();

        let rep = audit_log_file(&log_path, OpenLimits::default()).unwrap();
        assert_eq!(rep.valid_records, 2);
        assert_eq!(rep.max_timestamp, 2);
        assert_eq!(rep.file_bytes, bytes.len() as u64);

        // Enforce file-size cap before reading.
        let err = audit_log_file(&log_path, OpenLimits::strict(10, 100)).unwrap_err();
        assert!(matches!(err, AuditError::FileTooLarge { .. }));

        // Enforce record-count cap.
        let err = audit_log_file(&log_path, OpenLimits::strict(10_000, 1)).unwrap_err();
        assert!(matches!(err, AuditError::TooManyRecords { max: 1 }));

        // Flip one bit in the second record -> caught with exact byte offset.
        let mut corrupted = bytes.clone();
        let last = corrupted.len() - 1;
        corrupted[last] ^= 0x80;
        fs::write(&log_path, &corrupted).unwrap();
        let err = audit_log_file(&log_path, OpenLimits::default()).unwrap_err();
        assert!(matches!(
            err,
            AuditError::CorruptRecord {
                error: LayoutError::ChecksumMismatch { .. },
                ..
            }
        ));

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn engine_open_with_limits_blocks_oversized_and_strict_corruption() {
        let dir = temp_dir("limits");
        let _ = fs::remove_dir_all(&dir);

        let mut engine = KvEngine::open(&dir, SyncMode::Full).unwrap();
        engine.put(b"a", b"1").unwrap();
        engine.put(b"b", b"2").unwrap();
        let data_path = engine.data_path().to_path_buf();
        engine.close().unwrap();

        // File size cap rejects opening before allocating a buffer.
        assert!(
            KvEngine::open_with_limits(&dir, SyncMode::Full, OpenLimits::strict(16, 100)).is_err()
        );
        // Record count cap rejects opening cleanly.
        assert!(
            KvEngine::open_with_limits(&dir, SyncMode::Full, OpenLimits::strict(10_000, 1))
                .is_err()
        );

        // Append trailing garbage and verify strict mode refuses to silently truncate.
        let mut raw = fs::read(&data_path).unwrap();
        raw.extend_from_slice(&[0xFF, 0xFE, 0xFD]);
        fs::write(&data_path, &raw).unwrap();
        assert!(
            KvEngine::open_with_limits(&dir, SyncMode::Full, OpenLimits::strict(10_000, 100))
                .is_err()
        );

        fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn engine_and_audit_reject_symlinked_data_log() {
        use std::os::unix::fs::symlink;

        let dir = temp_dir("symlink");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let outside = dir.join("decoy.log");
        fs::write(&outside, b"").unwrap();
        let data_link = dir.join("data.log");
        symlink(&outside, &data_link).unwrap();

        assert!(matches!(
            audit_log_file(&data_link, OpenLimits::default()),
            Err(AuditError::SymlinkNotAllowed)
        ));
        assert!(KvEngine::open(&dir, SyncMode::Full).is_err());

        fs::remove_dir_all(&dir).unwrap();
    }
}
