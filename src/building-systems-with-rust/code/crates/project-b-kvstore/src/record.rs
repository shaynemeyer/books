//! On-disk record layout for `kvstore`.
//!
//! Each record is a 24-byte little-endian header followed immediately by the
//! key bytes and value bytes:
//!
//! ```text
//!  0..4   checksum   (u32, little-endian IEEE CRC32 over bytes 4..total)
//!  4..12  timestamp  (u64, little-endian)
//! 12..16  key_len    (u32, little-endian)
//! 16..20  value_len  (u32, little-endian; must be 0 for Delete)
//! 20      kind       (u8: 1 = Put, 2 = Delete)
//! 21..24  reserved   ([u8; 3], must be [0, 0, 0])
//! ```

#[cfg(feature = "alloc")]
use alloc::vec::Vec;
use core::error::Error;
use core::fmt;
use core::mem::size_of;

use crate::crc::crc32;

/// Size of an encoded record header on disk, in bytes.
pub const HEADER_SIZE: usize = 24;

/// Hard upper bound on key length (64 KiB) to defend against untrusted-input OOM.
pub const MAX_KEY_LEN: usize = 64 * 1024;

/// Hard upper bound on value length (16 MiB) to defend against untrusted-input OOM.
pub const MAX_VALUE_LEN: usize = 16 * 1024 * 1024;

/// What a record in the log does.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordKind {
    Put = 1,
    Delete = 2,
}

impl TryFrom<u8> for RecordKind {
    type Error = LayoutError;

    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        match byte {
            1 => Ok(RecordKind::Put),
            2 => Ok(RecordKind::Delete),
            other => Err(LayoutError::InvalidKind(other)),
        }
    }
}

/// The fixed-size header that starts every record on disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub checksum: u32,
    pub timestamp: u64,
    pub key_len: u32,
    pub value_len: u32,
    pub kind: RecordKind,
}

// Keep the in-memory header compact as well.
const _: () = assert!(size_of::<Header>() == HEADER_SIZE);

impl Header {
    /// Encodes the header into 24 little-endian bytes, field by field.
    pub fn encode(&self) -> [u8; HEADER_SIZE] {
        let mut out = [0_u8; HEADER_SIZE];
        out[0..4].copy_from_slice(&self.checksum.to_le_bytes());
        out[4..12].copy_from_slice(&self.timestamp.to_le_bytes());
        out[12..16].copy_from_slice(&self.key_len.to_le_bytes());
        out[16..20].copy_from_slice(&self.value_len.to_le_bytes());
        out[20] = self.kind as u8;
        // Bytes 21..24 stay 0 (reserved).
        out
    }

    /// Decodes a 24-byte header from the front of `bytes`.
    pub fn decode(bytes: &[u8]) -> Result<Self, LayoutError> {
        if bytes.len() < HEADER_SIZE {
            return Err(LayoutError::TruncatedHeader { found: bytes.len() });
        }
        let checksum = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
        let timestamp = u64::from_le_bytes(bytes[4..12].try_into().unwrap());
        let key_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap());
        let value_len = u32::from_le_bytes(bytes[16..20].try_into().unwrap());
        let kind = RecordKind::try_from(bytes[20])?;
        let reserved = [bytes[21], bytes[22], bytes[23]];
        if reserved != [0, 0, 0] {
            return Err(LayoutError::NonZeroReserved(reserved));
        }
        if kind == RecordKind::Delete && value_len != 0 {
            return Err(LayoutError::DeleteWithValue { value_len });
        }
        let key_len_usize = usize::try_from(key_len).map_err(|_| LayoutError::FieldTooLarge)?;
        if key_len_usize > MAX_KEY_LEN {
            return Err(LayoutError::KeyTooLarge {
                len: key_len_usize,
                max: MAX_KEY_LEN,
            });
        }
        let value_len_usize = usize::try_from(value_len).map_err(|_| LayoutError::FieldTooLarge)?;
        if value_len_usize > MAX_VALUE_LEN {
            return Err(LayoutError::ValueTooLarge {
                len: value_len_usize,
                max: MAX_VALUE_LEN,
            });
        }
        Ok(Header {
            checksum,
            timestamp,
            key_len,
            value_len,
            kind,
        })
    }

    /// Returns the total byte length of the record (header + key + value),
    /// or `None` if the sum doesn't fit in `usize`.
    pub fn record_size(&self) -> Option<usize> {
        let key_len = usize::try_from(self.key_len).ok()?;
        let value_len = usize::try_from(self.value_len).ok()?;
        HEADER_SIZE.checked_add(key_len)?.checked_add(value_len)
    }
}

/// A decoded record borrowing its key and value from an underlying byte slice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record<'a> {
    pub header: Header,
    pub key: &'a [u8],
    pub value: &'a [u8],
}

/// Errors produced when encoding or decoding a record.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LayoutError {
    TruncatedHeader { found: usize },
    InvalidKind(u8),
    NonZeroReserved([u8; 3]),
    DeleteWithValue { value_len: u32 },
    FieldTooLarge,
    KeyTooLarge { len: usize, max: usize },
    ValueTooLarge { len: usize, max: usize },
    TruncatedPayload { expected: usize, found: usize },
    ChecksumMismatch { expected: u32, actual: u32 },
    BufferTooSmall { needed: usize, available: usize },
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LayoutError::TruncatedHeader { found } => {
                write!(f, "record header needs {HEADER_SIZE} bytes, found {found}")
            }
            LayoutError::InvalidKind(byte) => write!(f, "unknown record kind {byte}"),
            LayoutError::NonZeroReserved(bytes) => {
                write!(f, "reserved header bytes must be zero, found {bytes:?}")
            }
            LayoutError::DeleteWithValue { value_len } => {
                write!(f, "delete record cannot carry a {value_len}-byte value")
            }
            LayoutError::FieldTooLarge => write!(f, "record field exceeds 4 GiB limit"),
            LayoutError::KeyTooLarge { len, max } => {
                write!(f, "key length {len} exceeds maximum {max} bytes")
            }
            LayoutError::ValueTooLarge { len, max } => {
                write!(f, "value length {len} exceeds maximum {max} bytes")
            }
            LayoutError::TruncatedPayload { expected, found } => {
                write!(f, "record needs {expected} bytes, found {found}")
            }
            LayoutError::ChecksumMismatch { expected, actual } => {
                write!(
                    f,
                    "record CRC32 mismatch: header recorded {expected:#010x}, computed {actual:#010x}"
                )
            }
            LayoutError::BufferTooSmall { needed, available } => {
                write!(f, "output buffer needs {needed} bytes, found {available}")
            }
        }
    }
}

impl Error for LayoutError {}

fn validate_and_build_header(
    kind: RecordKind,
    timestamp: u64,
    key: &[u8],
    value: &[u8],
) -> Result<(Header, usize), LayoutError> {
    if key.len() > MAX_KEY_LEN {
        return Err(LayoutError::KeyTooLarge {
            len: key.len(),
            max: MAX_KEY_LEN,
        });
    }
    if value.len() > MAX_VALUE_LEN {
        return Err(LayoutError::ValueTooLarge {
            len: value.len(),
            max: MAX_VALUE_LEN,
        });
    }
    let key_len = u32::try_from(key.len()).map_err(|_| LayoutError::FieldTooLarge)?;
    let value_len = u32::try_from(value.len()).map_err(|_| LayoutError::FieldTooLarge)?;
    if kind == RecordKind::Delete && value_len != 0 {
        return Err(LayoutError::DeleteWithValue { value_len });
    }
    let header = Header {
        checksum: 0,
        timestamp,
        key_len,
        value_len,
        kind,
    };
    let total = header.record_size().ok_or(LayoutError::FieldTooLarge)?;
    Ok((header, total))
}

/// Encodes one record directly into a caller-provided byte slice with zero heap
/// allocation, returning the total encoded byte count.
///
/// Works in pure `#![no_std]` builds without `alloc`.
///
/// ```
/// use kvstore::{RecordKind, decode_record, encode_record_into};
///
/// let mut buf = [0_u8; 64];
/// let len = encode_record_into(RecordKind::Put, 1_700_000_000, b"host", b"alpha", &mut buf).unwrap();
/// let (record, rest) = decode_record(&buf[..len]).unwrap();
/// assert_eq!(record.key, b"host");
/// assert_eq!(record.value, b"alpha");
/// assert!(rest.is_empty());
/// ```
pub fn encode_record_into(
    kind: RecordKind,
    timestamp: u64,
    key: &[u8],
    value: &[u8],
    dst: &mut [u8],
) -> Result<usize, LayoutError> {
    let (header, total) = validate_and_build_header(kind, timestamp, key, value)?;
    if dst.len() < total {
        return Err(LayoutError::BufferTooSmall {
            needed: total,
            available: dst.len(),
        });
    }
    let key_end = HEADER_SIZE + key.len();
    dst[0..HEADER_SIZE].copy_from_slice(&header.encode());
    dst[HEADER_SIZE..key_end].copy_from_slice(key);
    dst[key_end..total].copy_from_slice(value);
    let checksum = crc32(&dst[4..total]);
    dst[0..4].copy_from_slice(&checksum.to_le_bytes());
    Ok(total)
}

/// Encodes one record into a newly allocated buffer with exact capacity.
///
/// ```
/// use kvstore::{RecordKind, decode_record, encode_record};
///
/// let bytes = encode_record(RecordKind::Put, 1_700_000_000, b"host", b"alpha").unwrap();
/// let (record, rest) = decode_record(&bytes).unwrap();
/// assert_eq!(record.key, b"host");
/// assert_eq!(record.value, b"alpha");
/// assert!(rest.is_empty());
/// ```
#[cfg(feature = "alloc")]
pub fn encode_record(
    kind: RecordKind,
    timestamp: u64,
    key: &[u8],
    value: &[u8],
) -> Result<Vec<u8>, LayoutError> {
    let (header, total) = validate_and_build_header(kind, timestamp, key, value)?;
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(&header.encode());
    out.extend_from_slice(key);
    out.extend_from_slice(value);
    let checksum = crc32(&out[4..total]);
    out[0..4].copy_from_slice(&checksum.to_le_bytes());
    Ok(out)
}

/// Decodes one record from the front of `bytes`, verifying its IEEE CRC32
/// checksum, and returns the record along with the remaining unread bytes.
pub fn decode_record(bytes: &[u8]) -> Result<(Record<'_>, &[u8]), LayoutError> {
    let header = Header::decode(bytes)?;
    let total = header.record_size().ok_or(LayoutError::FieldTooLarge)?;
    if bytes.len() < total {
        return Err(LayoutError::TruncatedPayload {
            expected: total,
            found: bytes.len(),
        });
    }
    let actual = crc32(&bytes[4..total]);
    if actual != header.checksum {
        return Err(LayoutError::ChecksumMismatch {
            expected: header.checksum,
            actual,
        });
    }
    let key_end = HEADER_SIZE + header.key_len as usize;
    let record = Record {
        header,
        key: &bytes[HEADER_SIZE..key_end],
        value: &bytes[key_end..total],
    };
    Ok((record, &bytes[total..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_bytes_match_the_documented_offsets() {
        let header = Header {
            checksum: 0x0102_0304,
            timestamp: 1_700_000_000,
            key_len: 4,
            value_len: 5,
            kind: RecordKind::Put,
        };
        let bytes = header.encode();
        assert_eq!(&bytes[0..4], &0x0102_0304_u32.to_le_bytes());
        assert_eq!(&bytes[4..12], &1_700_000_000_u64.to_le_bytes());
        assert_eq!(&bytes[12..16], &4_u32.to_le_bytes());
        assert_eq!(&bytes[16..20], &5_u32.to_le_bytes());
        assert_eq!(bytes[20], 1);
        assert_eq!(&bytes[21..24], &[0, 0, 0]);
        assert_eq!(Header::decode(&bytes), Ok(header));
    }

    #[test]
    fn encode_record_into_round_trips_without_allocating() {
        let mut buf = [0_u8; 128];
        let first_len =
            encode_record_into(RecordKind::Put, 10, b"user:1", b"alice", &mut buf).unwrap();
        let second_len = encode_record_into(
            RecordKind::Delete,
            20,
            b"user:1",
            b"",
            &mut buf[first_len..],
        )
        .unwrap();

        let (first, rest) = decode_record(&buf[..first_len + second_len]).unwrap();
        assert_eq!(first.header.kind, RecordKind::Put);
        assert_eq!(first.key, b"user:1");
        assert_eq!(first.value, b"alice");

        let (second, rest) = decode_record(rest).unwrap();
        assert_eq!(second.header.kind, RecordKind::Delete);
        assert_eq!(second.key, b"user:1");
        assert!(second.value.is_empty());
        assert!(rest.is_empty());

        let mut tiny = [0_u8; 12];
        assert_eq!(
            encode_record_into(RecordKind::Put, 1, b"k", b"v", &mut tiny),
            Err(LayoutError::BufferTooSmall {
                needed: HEADER_SIZE + 2,
                available: 12,
            })
        );
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn back_to_back_records_round_trip() {
        let mut log = encode_record(RecordKind::Put, 10, b"user:1", b"alice").unwrap();
        log.extend_from_slice(&encode_record(RecordKind::Delete, 20, b"user:1", b"").unwrap());

        let (first, rest) = decode_record(&log).unwrap();
        assert_eq!(first.header.kind, RecordKind::Put);
        assert_eq!(first.header.timestamp, 10);
        assert_eq!(first.key, b"user:1");
        assert_eq!(first.value, b"alice");

        let (second, rest) = decode_record(rest).unwrap();
        assert_eq!(second.header.kind, RecordKind::Delete);
        assert_eq!(second.header.timestamp, 20);
        assert_eq!(second.key, b"user:1");
        assert!(second.value.is_empty());
        assert!(rest.is_empty());
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn malformed_headers_and_payloads_are_rejected() {
        assert_eq!(
            Header::decode(&[0_u8; 10]),
            Err(LayoutError::TruncatedHeader { found: 10 })
        );

        let mut bad_kind = encode_record(RecordKind::Put, 1, b"k", b"v").unwrap();
        bad_kind[20] = 9;
        assert_eq!(decode_record(&bad_kind), Err(LayoutError::InvalidKind(9)));

        let mut bad_reserved = encode_record(RecordKind::Put, 1, b"k", b"v").unwrap();
        bad_reserved[22] = 1;
        assert_eq!(
            decode_record(&bad_reserved),
            Err(LayoutError::NonZeroReserved([0, 1, 0]))
        );

        assert_eq!(
            encode_record(RecordKind::Delete, 1, b"k", b"v"),
            Err(LayoutError::DeleteWithValue { value_len: 1 })
        );

        let full = encode_record(RecordKind::Put, 1, b"host", b"alpha").unwrap();
        assert_eq!(
            decode_record(&full[..full.len() - 2]),
            Err(LayoutError::TruncatedPayload {
                expected: full.len(),
                found: full.len() - 2,
            })
        );
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn checksum_catches_single_bit_corruption_and_caps_reject_oversized_fields() {
        let mut raw = encode_record(RecordKind::Put, 42, b"host", b"alpha").unwrap();
        let (decoded, _) = decode_record(&raw).unwrap();
        assert_ne!(decoded.header.checksum, 0);

        // Flip one bit in the value payload.
        let last = raw.len() - 1;
        raw[last] ^= 0x01;
        assert!(matches!(
            decode_record(&raw),
            Err(LayoutError::ChecksumMismatch { .. })
        ));

        // Header claiming a key larger than MAX_KEY_LEN is rejected immediately.
        let bogus = Header {
            checksum: 0,
            timestamp: 1,
            key_len: (MAX_KEY_LEN as u32) + 1,
            value_len: 0,
            kind: RecordKind::Put,
        }
        .encode();
        assert_eq!(
            Header::decode(&bogus),
            Err(LayoutError::KeyTooLarge {
                len: MAX_KEY_LEN + 1,
                max: MAX_KEY_LEN,
            })
        );
    }
}
