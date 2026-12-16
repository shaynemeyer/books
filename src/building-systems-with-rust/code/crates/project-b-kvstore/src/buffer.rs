//! Uninitialized reusable read buffer for `kvstore`'s I/O path.
//!
//! Chapter 14 adds `ReadBuffer` so the storage engine can allocate read buffers
//! without pre-zeroing every byte up front, track how much of the buffer is
//! initialized vs filled, and expose the filled prefix safely as `&[u8]` or as
//! Chapter 13's [`BufferView`].
//!
//! Calling `advance` requires an `unsafe` block because the caller must prove
//! that the newly exposed bytes were actually initialized:
//!
//! ```compile_fail,E0133
//! use kvstore::ReadBuffer;
//!
//! let mut buf = ReadBuffer::with_capacity(64);
//! buf.advance(16);
//! ```

#![warn(clippy::undocumented_unsafe_blocks)]

use std::io::{self, Read};
use std::mem::MaybeUninit;

use crate::view::BufferView;

/// A reusable heap byte buffer backed by `Box<[MaybeUninit<u8>]>`.
///
/// Memory is partitioned into three contiguous zones, modeled on the standard
/// library's `BorrowedBuf` design:
///
/// ```text
/// [ 0 .. filled | filled .. initialized | initialized .. capacity ]
///   filled data    initialized spare       uninitialized spare
/// ```
pub struct ReadBuffer {
    // Type invariants:
    // 1. `filled <= initialized <= storage.len()`.
    // 2. Every byte in `storage[..initialized]` is initialized.
    // 3. Bytes in `storage[initialized..]` may be uninitialized.
    storage: Box<[MaybeUninit<u8>]>,
    filled: usize,
    initialized: usize,
}

impl ReadBuffer {
    /// Allocates a buffer of `capacity` uninitialized bytes without pre-zeroing
    /// them.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            storage: Box::<[u8]>::new_uninit_slice(capacity),
            filled: 0,
            initialized: 0,
        }
    }

    /// Returns the total byte capacity of the buffer.
    pub fn capacity(&self) -> usize {
        self.storage.len()
    }

    /// Returns the number of filled data bytes currently in the buffer.
    pub fn len(&self) -> usize {
        self.filled
    }

    /// Returns `true` if no filled bytes are present.
    pub fn is_empty(&self) -> bool {
        self.filled == 0
    }

    /// Returns the number of unused bytes remaining (`capacity - len`).
    pub fn remaining(&self) -> usize {
        self.storage.len() - self.filled
    }

    /// Returns how many bytes from the front of the buffer have been
    /// initialized at least once (`len() <= initialized_len() <= capacity()`).
    pub fn initialized_len(&self) -> usize {
        self.initialized
    }

    /// Resets the filled length to 0 in O(1) time without zeroing memory.
    ///
    /// Previously initialized bytes remain marked initialized so later
    /// `read_from` calls do not zero them a second time.
    pub fn clear(&mut self) {
        self.filled = 0;
    }

    /// Returns the filled prefix as an ordinary immutable byte slice.
    pub fn as_slice(&self) -> &[u8] {
        // SAFETY: By type invariant, `self.filled <= self.initialized <= self.storage.len()`
        // and every byte in `storage[..self.initialized]` is initialized.
        unsafe { self.storage[..self.filled].assume_init_ref() }
    }

    /// Returns the filled prefix as a mutable byte slice.
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        // SAFETY: By type invariant, `self.filled <= self.initialized <= self.storage.len()`
        // and every byte in `storage[..self.initialized]` is initialized.
        unsafe { self.storage[..self.filled].assume_init_mut() }
    }

    /// Borrows the filled prefix as a [`BufferView`] for zero-copy record
    /// decoding.
    pub fn as_view(&self) -> BufferView<'_> {
        BufferView::from_slice(self.as_slice())
    }

    /// Exposes the unused tail (`storage[filled..]`) as `&mut [MaybeUninit<u8>]`
    /// so raw OS or FFI reads can write directly into uninitialized memory.
    pub fn spare_capacity_mut(&mut self) -> &mut [MaybeUninit<u8>] {
        &mut self.storage[self.filled..]
    }

    /// Marks the next `count` bytes of `spare_capacity_mut()` as filled.
    ///
    /// # Panics
    ///
    /// Panics if `count > self.remaining()`.
    ///
    /// # Safety
    ///
    /// The caller must guarantee that all `count` bytes in
    /// `self.spare_capacity_mut()[..count]` have been initialized before
    /// calling `advance`.
    pub unsafe fn advance(&mut self, count: usize) {
        assert!(
            count <= self.remaining(),
            "advance({count}) exceeds remaining capacity ({})",
            self.remaining()
        );
        self.filled += count;
        if self.filled > self.initialized {
            self.initialized = self.filled;
        }
    }

    /// Safely copies up to `self.remaining()` bytes from `src` into the
    /// uninitialized tail without pre-zeroing, returning how many bytes were
    /// copied.
    pub fn extend_from_slice(&mut self, src: &[u8]) -> usize {
        let count = src.len().min(self.remaining());
        let end = self.filled + count;
        self.storage[self.filled..end].write_copy_of_slice(&src[..count]);
        self.filled = end;
        if self.filled > self.initialized {
            self.initialized = self.filled;
        }
        count
    }

    /// Reads up to `max_bytes` (clamped to `self.remaining()`) from any
    /// `std::io::Read` source into the buffer.
    ///
    /// Because `std::io::Read::read` requires an initialized `&mut [u8]`, this
    /// method zeroes only the portion of `filled..target` that has never been
    /// initialized before, and never re-zeroes bytes on buffer reuse after
    /// `clear()`.
    pub fn read_from<R: Read>(&mut self, reader: &mut R, max_bytes: usize) -> io::Result<usize> {
        let to_read = max_bytes.min(self.remaining());
        if to_read == 0 {
            return Ok(0);
        }
        let target = self.filled + to_read;
        if target > self.initialized {
            self.storage[self.initialized..target].fill(MaybeUninit::new(0));
            self.initialized = target;
        }
        // SAFETY: `self.filled <= target <= self.initialized <= self.storage.len()`,
        // so every byte in `storage[self.filled..target]` is now initialized.
        let dst = unsafe { self.storage[self.filled..target].assume_init_mut() };
        let n = reader.read(dst)?;
        self.filled += n;
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{RecordKind, encode_record};
    use std::io::Cursor;

    #[test]
    fn uninitialized_allocation_tracks_three_zones() {
        let mut buf = ReadBuffer::with_capacity(4_096);
        assert_eq!(buf.capacity(), 4_096);
        assert_eq!(buf.len(), 0);
        assert!(buf.is_empty());
        assert_eq!(buf.remaining(), 4_096);
        assert_eq!(buf.initialized_len(), 0);

        let copied = buf.extend_from_slice(b"hello");
        assert_eq!(copied, 5);
        assert_eq!(buf.len(), 5);
        assert_eq!(buf.initialized_len(), 5);
        assert_eq!(buf.as_slice(), b"hello");

        buf.clear();
        assert_eq!(buf.len(), 0);
        assert!(buf.is_empty());
        // Previously initialized bytes stay initialized across clear().
        assert_eq!(buf.initialized_len(), 5);
    }

    #[test]
    fn spare_capacity_and_advance_feed_buffer_view() {
        let rec1 = encode_record(RecordKind::Put, 100, b"k1", b"val1").unwrap();
        let rec2 = encode_record(RecordKind::Delete, 200, b"k1", b"").unwrap();

        let mut buf = ReadBuffer::with_capacity(512);
        // Simulate an OS/FFI read writing directly into uninitialized memory.
        let spare = buf.spare_capacity_mut();
        spare[..rec1.len()].write_copy_of_slice(&rec1);
        // SAFETY: `write_copy_of_slice` initialized `rec1.len()` bytes.
        unsafe { buf.advance(rec1.len()) };

        buf.extend_from_slice(&rec2);
        assert_eq!(buf.initialized_len(), rec1.len() + rec2.len());

        let records: Vec<_> = buf.as_view().scan().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].1.key, b"k1");
        assert_eq!(records[0].1.value, b"val1");
        assert_eq!(records[1].1.header.kind, RecordKind::Delete);
    }

    #[test]
    fn read_from_initializes_only_requested_chunk_and_reuses_it() {
        let rec = encode_record(RecordKind::Put, 42, b"host", b"beta").unwrap();
        let mut cursor = Cursor::new(rec.clone());
        let mut buf = ReadBuffer::with_capacity(1_024);

        let n1 = buf.read_from(&mut cursor, 24).unwrap();
        assert_eq!(n1, 24);
        assert_eq!(buf.initialized_len(), 24);

        let n2 = buf.read_from(&mut cursor, 64).unwrap();
        assert_eq!(n2, rec.len() - 24);
        // Only up to 24 + 64 = 88 bytes were touched, never the full 1,024.
        assert_eq!(buf.initialized_len(), 88);

        let (decoded, next) = buf.as_view().read_record_at(0).unwrap();
        assert_eq!(decoded.key, b"host");
        assert_eq!(decoded.value, b"beta");
        assert_eq!(next, rec.len());

        buf.clear();
        let mut second = Cursor::new(b"small".as_slice());
        let n3 = buf.read_from(&mut second, 16).unwrap();
        assert_eq!(n3, 5);
        assert_eq!(buf.as_slice(), b"small");
        // Reused already-initialized prefix without growing `initialized_len`.
        assert_eq!(buf.initialized_len(), 88);
    }

    #[test]
    #[should_panic(expected = "exceeds remaining capacity")]
    fn advance_beyond_capacity_panics() {
        let mut buf = ReadBuffer::with_capacity(8);
        // SAFETY: Panics before updating `filled` because `16 > 8`.
        unsafe { buf.advance(16) };
    }
}
