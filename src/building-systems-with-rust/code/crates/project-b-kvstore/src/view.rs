//! Safe raw-pointer view over a byte buffer of `kvstore` records.
//!
//! Chapter 13 builds this abstraction over an ordinary byte slice (`&[u8]`)
//! and provides an `unsafe` constructor (`BufferView::from_raw_parts`) that
//! Chapter 17 reuses directly over a memory-mapped log file.
//!
//! A `BufferView<'a>` cannot outlive the backing buffer it borrows from:
//!
//! ```compile_fail,E0597
//! use kvstore::BufferView;
//!
//! let view = {
//!     let bytes = vec![0_u8; 24];
//!     BufferView::from_slice(&bytes)
//! };
//! let _ = view.len();
//! ```

#![warn(clippy::undocumented_unsafe_blocks)]

use core::marker::PhantomData;
use core::ptr::{self, NonNull};
use core::slice;

use crate::crc::crc32;
use crate::record::{
    HEADER_SIZE, Header, LayoutError, MAX_KEY_LEN, MAX_VALUE_LEN, Record, RecordKind,
};

/// A safe, read-only view over a contiguous byte region containing encoded
/// `kvstore` records.
///
/// The safety boundary is this module: every field is private, so external code
/// cannot forge or mutate `base` or `len`.
#[derive(Clone, Copy)]
pub struct BufferView<'a> {
    // Type invariants:
    // 1. `base` is non-null and has read provenance over `[base, base + len)`.
    // 2. `len <= isize::MAX as usize`, so byte offsets within `0..=len` cannot
    //    overflow `isize` or wrap the address space.
    // 3. All `len` bytes starting at `base` are initialized and remain immutable
    //    for at least the lifetime `'a`.
    base: NonNull<u8>,
    len: usize,
    _marker: PhantomData<&'a [u8]>,
}

impl<'a> BufferView<'a> {
    /// Creates a view over an ordinary Rust byte slice.
    pub fn from_slice(bytes: &'a [u8]) -> Self {
        // Every valid Rust slice is non-null, initialized, immutable for `'a`,
        // and has byte length `<= isize::MAX`.
        let base = NonNull::from(bytes).cast::<u8>();
        Self {
            base,
            len: bytes.len(),
            _marker: PhantomData,
        }
    }

    /// Creates a view from a raw pointer and byte length, returning `None` if
    /// `ptr` is null or `len` exceeds `isize::MAX`.
    ///
    /// Chapter 17 calls this constructor to wrap a memory-mapped log file.
    ///
    /// # Safety
    ///
    /// If `ptr` is non-null and `len <= isize::MAX as usize`, the caller must
    /// guarantee that:
    /// - `ptr` has read provenance over a single live allocation of at least
    ///   `len` bytes (when `len > 0`).
    /// - All `len` bytes starting at `ptr` are initialized.
    /// - Those bytes are not mutated (by this process or, for a mapped file,
    ///   by any external writer) for the entire lifetime `'a`.
    pub unsafe fn from_raw_parts(ptr: *const u8, len: usize) -> Option<Self> {
        if len > isize::MAX as usize {
            return None;
        }
        let base = NonNull::new(ptr.cast_mut())?;
        Some(Self {
            base,
            len,
            _marker: PhantomData,
        })
    }

    /// Returns the total byte length of the underlying region.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the underlying region contains zero bytes.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Reads and validates a 24-byte `Header` starting at byte `offset`.
    ///
    /// Works at any byte offset, whether or not `offset` is 8-byte aligned.
    pub fn read_header_at(&self, offset: usize) -> Result<Header, LayoutError> {
        if offset > self.len {
            return Err(LayoutError::TruncatedHeader { found: 0 });
        }
        let available = self.len - offset;
        if available < HEADER_SIZE {
            return Err(LayoutError::TruncatedHeader { found: available });
        }

        // SAFETY: By type invariant, `[self.base, self.base + self.len)` is a
        // single live, initialized, immutable allocation with `self.len <= isize::MAX`.
        // The check above guarantees `offset + HEADER_SIZE <= self.len`, so every
        // `byte_add` stays strictly inside the allocation and every `read_unaligned`
        // reads initialized bytes without requiring alignment.
        let (checksum, timestamp, key_len, value_len, kind_byte, reserved) = unsafe {
            let start = self.base.as_ptr().cast_const().byte_add(offset);
            let checksum = u32::from_le(ptr::read_unaligned(start.cast::<u32>()));
            let timestamp = u64::from_le(ptr::read_unaligned(start.byte_add(4).cast::<u64>()));
            let key_len = u32::from_le(ptr::read_unaligned(start.byte_add(12).cast::<u32>()));
            let value_len = u32::from_le(ptr::read_unaligned(start.byte_add(16).cast::<u32>()));
            let kind_byte = *start.byte_add(20);
            let reserved = ptr::read_unaligned(start.byte_add(21).cast::<[u8; 3]>());
            (checksum, timestamp, key_len, value_len, kind_byte, reserved)
        };

        let kind = RecordKind::try_from(kind_byte)?;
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

    /// Reads one complete record starting at byte `offset`, returning the
    /// borrowed `Record<'a>` and the byte offset of the next record.
    pub fn read_record_at(&self, offset: usize) -> Result<(Record<'a>, usize), LayoutError> {
        let header = self.read_header_at(offset)?;
        let total = header.record_size().ok_or(LayoutError::FieldTooLarge)?;
        let available = self.len - offset;
        if available < total {
            return Err(LayoutError::TruncatedPayload {
                expected: total,
                found: available,
            });
        }

        let key_len = header.key_len as usize;
        let value_len = header.value_len as usize;
        let key_offset = offset + HEADER_SIZE;
        let value_offset = key_offset + key_len;
        let next_offset = offset + total;

        // SAFETY: `offset + total <= self.len <= isize::MAX`, and
        // `offset + 4 <= key_offset <= value_offset <= next_offset <= self.len`.
        // By type invariant, `self.base` is non-null (and `u8` has alignment 1),
        // so `checked_region`, `key`, and `value` stay within the live,
        // initialized, immutable allocation for `'a` — even when key or value
        // length is 0.
        let (checked_region, key, value) = unsafe {
            let base = self.base.as_ptr().cast_const();
            let checked_region = slice::from_raw_parts(base.byte_add(offset + 4), total - 4);
            let key = slice::from_raw_parts(base.byte_add(key_offset), key_len);
            let value = slice::from_raw_parts(base.byte_add(value_offset), value_len);
            (checked_region, key, value)
        };

        let actual = crc32(checked_region);
        if actual != header.checksum {
            return Err(LayoutError::ChecksumMismatch {
                expected: header.checksum,
                actual,
            });
        }

        Ok((Record { header, key, value }, next_offset))
    }

    /// Returns an iterator that walks every record in the buffer from offset 0,
    /// yielding `(byte_offset, record)` pairs.
    pub fn scan(&self) -> RecordIter<'a> {
        RecordIter {
            view: *self,
            offset: 0,
        }
    }
}

/// Iterator over the records in a [`BufferView`].
pub struct RecordIter<'a> {
    view: BufferView<'a>,
    offset: usize,
}

impl<'a> Iterator for RecordIter<'a> {
    type Item = Result<(usize, Record<'a>), LayoutError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.offset >= self.view.len() {
            return None;
        }
        let start = self.offset;
        match self.view.read_record_at(start) {
            Ok((record, next_offset)) => {
                self.offset = next_offset;
                Some(Ok((start, record)))
            }
            Err(err) => {
                // Stop iterating after a corrupt or truncated tail.
                self.offset = self.view.len();
                Some(Err(err))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{decode_record, encode_record_into};

    fn encode_stack(
        kind: RecordKind,
        timestamp: u64,
        key: &[u8],
        value: &[u8],
    ) -> ([u8; 128], usize) {
        let mut buf = [0_u8; 128];
        let len = encode_record_into(kind, timestamp, key, value, &mut buf).unwrap();
        (buf, len)
    }

    #[test]
    fn buffer_view_matches_safe_decoder_at_aligned_and_unaligned_offsets() {
        let mut raw = [0xFF_u8; 128]; // leave 3 prefix bytes to force unaligned offset 3
        let n1 = encode_record_into(
            RecordKind::Put,
            1_700_000_001,
            b"host",
            b"alpha",
            &mut raw[3..],
        )
        .unwrap();
        let n2 = encode_record_into(
            RecordKind::Delete,
            1_700_000_002,
            b"host",
            b"",
            &mut raw[3 + n1..],
        )
        .unwrap();
        let total = 3 + n1 + n2;

        let view = BufferView::from_slice(&raw[..total]);
        assert_eq!(view.len(), total);
        assert!(!view.is_empty());

        let (rec1, next1) = view.read_record_at(3).unwrap();
        let (safe1, rest1) = decode_record(&raw[3..total]).unwrap();
        assert_eq!(rec1, safe1);
        assert_eq!(next1, 3 + n1);

        let (rec2, next2) = view.read_record_at(next1).unwrap();
        let (safe2, rest2) = decode_record(rest1).unwrap();
        assert_eq!(rec2, safe2);
        assert_eq!(next2, total);
        assert!(rest2.is_empty());
    }

    #[test]
    fn scan_walks_all_records_with_their_offsets() {
        let mut log = [0_u8; 256];
        let n1 = encode_record_into(RecordKind::Put, 10, b"a", b"one", &mut log).unwrap();
        let second_offset = n1;
        let n2 = encode_record_into(RecordKind::Put, 20, b"bb", b"two", &mut log[n1..]).unwrap();
        let third_offset = n1 + n2;
        let n3 = encode_record_into(RecordKind::Delete, 30, b"a", b"", &mut log[third_offset..])
            .unwrap();
        let total = third_offset + n3;

        let view = BufferView::from_slice(&log[..total]);
        let mut iter = view.scan();

        let (off0, rec0) = iter.next().unwrap().unwrap();
        assert_eq!(off0, 0);
        assert_eq!(rec0.key, b"a");
        assert_eq!(rec0.value, b"one");

        let (off1, rec1) = iter.next().unwrap().unwrap();
        assert_eq!(off1, second_offset);
        assert_eq!(rec1.key, b"bb");
        assert_eq!(rec1.value, b"two");

        let (off2, rec2) = iter.next().unwrap().unwrap();
        assert_eq!(off2, third_offset);
        assert_eq!(rec2.header.kind, RecordKind::Delete);
        assert!(rec2.value.is_empty());

        assert!(iter.next().is_none());
    }

    #[test]
    fn out_of_bounds_and_malformed_inputs_return_errors() {
        let empty = BufferView::from_slice(&[]);
        assert!(empty.is_empty());
        assert_eq!(
            empty.read_header_at(0),
            Err(LayoutError::TruncatedHeader { found: 0 })
        );
        assert_eq!(
            empty.read_header_at(usize::MAX),
            Err(LayoutError::TruncatedHeader { found: 0 })
        );

        let (full_buf, full_len) = encode_stack(RecordKind::Put, 1, b"k", b"val");
        let truncated = BufferView::from_slice(&full_buf[..full_len - 1]);
        assert_eq!(
            truncated.read_record_at(0),
            Err(LayoutError::TruncatedPayload {
                expected: full_len,
                found: full_len - 1,
            })
        );

        let mut bad_kind = full_buf;
        bad_kind[20] = 7;
        assert_eq!(
            BufferView::from_slice(&bad_kind[..full_len]).read_header_at(0),
            Err(LayoutError::InvalidKind(7))
        );

        let mut bad_reserved = full_buf;
        bad_reserved[23] = 4;
        assert_eq!(
            BufferView::from_slice(&bad_reserved[..full_len]).read_header_at(0),
            Err(LayoutError::NonZeroReserved([0, 0, 4]))
        );
    }

    #[test]
    fn from_raw_parts_validates_null_and_length_and_reads_live_buffer() {
        // SAFETY: Passing null tests the constructor's runtime rejection.
        assert!(unsafe { BufferView::from_raw_parts(ptr::null(), 0) }.is_none());

        let (rec_buf, rec_len) = encode_stack(RecordKind::Put, 99, b"key", b"value");
        let rec = &rec_buf[..rec_len];
        // SAFETY: Passing a length larger than `isize::MAX` is rejected before
        // any pointer use.
        assert!(unsafe { BufferView::from_raw_parts(rec.as_ptr(), usize::MAX) }.is_none());

        // SAFETY: `rec` is live, initialized, and immutable for the scope of `view`.
        let view = unsafe { BufferView::from_raw_parts(rec.as_ptr(), rec.len()) }.unwrap();
        let (decoded, next) = view.read_record_at(0).unwrap();
        assert_eq!(decoded.header.timestamp, 99);
        assert_eq!(decoded.key, b"key");
        assert_eq!(decoded.value, b"value");
        assert_eq!(next, rec.len());
    }

    #[test]
    fn buffer_view_rejects_corrupted_record_checksum() {
        let (mut rec_buf, rec_len) = encode_stack(RecordKind::Put, 55, b"node", b"healthy");
        rec_buf[25] ^= 0x80;
        let view = BufferView::from_slice(&rec_buf[..rec_len]);
        assert!(matches!(
            view.read_record_at(0),
            Err(LayoutError::ChecksumMismatch { .. })
        ));
    }
}
