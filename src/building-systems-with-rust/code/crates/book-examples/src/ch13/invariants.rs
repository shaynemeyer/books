//! Section 13.6: Establishing and maintaining invariants.
//!
//! Because `ByteCursor<'a>` ties its lifetime to the backing slice through
//! `PhantomData<&'a [u8]>`, the borrow checker rejects a cursor that outlives
//! its buffer (E0597):
//!
//! ```compile_fail,E0597
//! use book_examples::ch13::invariants::ByteCursor;
//!
//! let cursor = {
//!     let bytes = vec![1_u8, 2, 3, 4];
//!     ByteCursor::from_slice(&bytes)
//! };
//! let _ = cursor.remaining();
//! ```

#![warn(clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::{self, NonNull};
use std::slice;

/// A safe cursor over an immutable byte region backed by raw pointers.
///
/// The safety boundary is this module: all fields are private, and every method
/// maintains the type's invariants on every return path (including panics).
pub struct ByteCursor<'a> {
    // Type invariants:
    // 1. `ptr` is non-null and has read provenance over `[ptr, ptr + len)`.
    // 2. `len <= isize::MAX as usize`.
    // 3. All `len` bytes starting at `ptr` are initialized and remain immutable
    //    for at least the lifetime `'a`.
    ptr: NonNull<u8>,
    len: usize,
    _marker: PhantomData<&'a [u8]>,
}

impl<'a> ByteCursor<'a> {
    /// Creates a cursor borrowing all bytes of `bytes`.
    pub fn from_slice(bytes: &'a [u8]) -> Self {
        // Every valid Rust slice has a non-null pointer and length <= isize::MAX.
        let ptr = NonNull::from(bytes).cast::<u8>();
        Self {
            ptr,
            len: bytes.len(),
            _marker: PhantomData,
        }
    }

    /// Number of unread bytes remaining.
    pub fn remaining(&self) -> usize {
        self.len
    }

    /// Reads the next little-endian `u32` and advances by 4 bytes, returning
    /// `None` if fewer than 4 bytes remain.
    pub fn read_u32_le(&mut self) -> Option<u32> {
        if self.len < 4 {
            return None;
        }
        // SAFETY: By type invariant, `self.ptr` is valid for reading `self.len`
        // initialized bytes, and `self.len >= 4`. `read_unaligned` does not
        // require 4-byte alignment. Advancing by 4 stays within the allocation
        // (or reaches one-past-the-end when `self.len == 4`).
        let raw = unsafe {
            let value = ptr::read_unaligned(self.ptr.as_ptr().cast::<u32>());
            self.ptr = self.ptr.byte_add(4);
            self.len -= 4;
            value
        };
        Some(u32::from_le(raw))
    }

    /// Takes the next `count` bytes as a borrowed slice and advances past them.
    pub fn read_bytes(&mut self, count: usize) -> Option<&'a [u8]> {
        if count > self.len {
            return None;
        }
        // SAFETY: By type invariant, `[self.ptr, self.ptr + count)` is within a
        // single live, initialized, immutable allocation for `'a`, and
        // `count <= self.len <= isize::MAX`.
        unsafe {
            let chunk = slice::from_raw_parts(self.ptr.as_ptr(), count);
            self.ptr = self.ptr.byte_add(count);
            self.len -= count;
            Some(chunk)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_reads_u32_and_slices_safely() {
        let mut buf = Vec::new();
        buf.extend_from_slice(&42_u32.to_le_bytes());
        buf.extend_from_slice(b"hello");

        let mut cursor = ByteCursor::from_slice(&buf);
        assert_eq!(cursor.remaining(), 9);
        assert_eq!(cursor.read_u32_le(), Some(42));
        assert_eq!(cursor.read_bytes(5), Some(&b"hello"[..]));
        assert_eq!(cursor.remaining(), 0);
        assert_eq!(cursor.read_u32_le(), None);
        assert_eq!(cursor.read_bytes(1), None);
        assert_eq!(cursor.read_bytes(0), Some(&b""[..]));
    }
}
