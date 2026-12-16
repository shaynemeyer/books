//! Section 13.2: Raw pointer operations.
//!
//! Creating a raw pointer is safe, but reading through it requires `unsafe`:
//!
//! ```compile_fail,E0133
//! use std::ptr;
//!
//! let number = 7_u32;
//! let raw = ptr::from_ref(&number);
//! let _copy = ptr::read(raw);
//! ```

#![warn(clippy::undocumented_unsafe_blocks)]

use std::ptr::{self, NonNull};

/// A packed C-layout header from Section 12.4.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct PackedHeader {
    pub deleted: bool,
    pub timestamp: u64,
    pub key_length: u16,
}

/// Reads the unaligned `timestamp` field from `PackedHeader` without creating
/// an intermediate misaligned reference.
pub fn read_packed_timestamp(header: &PackedHeader) -> u64 {
    let raw: *const u64 = &raw const header.timestamp;
    // SAFETY: `raw` points to the initialized `timestamp` field of a live
    // `PackedHeader`. `read_unaligned` does not require 8-byte alignment.
    unsafe { ptr::read_unaligned(raw) }
}

/// Reads a little-endian `u64` starting at `offset` in `bytes` via raw
/// pointer arithmetic (`byte_add` + `read_unaligned`).
pub fn read_le_u64_at(bytes: &[u8], offset: usize) -> Option<u64> {
    let end = offset.checked_add(std::mem::size_of::<u64>())?;
    if end > bytes.len() {
        return None;
    }
    // SAFETY: `offset + 8 <= bytes.len()`, so `bytes.as_ptr().byte_add(offset)`
    // stays within the slice's allocation and points to 8 initialized bytes.
    // `read_unaligned` handles any alignment of `offset`.
    let raw = unsafe {
        let field_ptr = bytes.as_ptr().byte_add(offset).cast::<u64>();
        ptr::read_unaligned(field_ptr)
    };
    Some(u64::from_le(raw))
}

/// Copies `src` into `dst` using `ptr::copy_nonoverlapping` after checking lengths.
pub fn copy_bytes(src: &[u8], dst: &mut [u8]) -> Option<usize> {
    if dst.len() < src.len() {
        return None;
    }
    // SAFETY: `src` and `dst` are valid for reads and writes of `src.len()` bytes,
    // `u8` has alignment 1, and Rust's aliasing rules guarantee `&[u8]` and
    // `&mut [u8]` do not overlap.
    unsafe {
        ptr::copy_nonoverlapping(src.as_ptr(), dst.as_mut_ptr(), src.len());
    }
    Some(src.len())
}

/// Demonstrates `NonNull::new` and niche size preservation.
pub fn non_null_from_mut(value: &mut u32) -> NonNull<u32> {
    NonNull::from(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn raw_borrow_reads_packed_field_safely() {
        let header = PackedHeader {
            deleted: false,
            timestamp: 1_700_000_000,
            key_length: 12,
        };
        assert_eq!(read_packed_timestamp(&header), 1_700_000_000);
    }

    #[test]
    fn byte_add_vs_typed_add_steps_by_different_strides() {
        let numbers = [10_u32, 20, 30, 40];
        let base: *const u32 = numbers.as_ptr();

        // SAFETY: `numbers` has 4 elements (16 bytes), so stepping by 2 elements
        // (8 bytes) stays inside the array.
        let via_add = unsafe { *base.add(2) };
        // SAFETY: 8 bytes into `numbers` is the aligned start of `numbers[2]`.
        let via_byte_add = unsafe { *base.byte_add(8) };

        assert_eq!(via_add, 30);
        assert_eq!(via_byte_add, 30);
        assert!(base.is_aligned());
        assert!(!base.wrapping_byte_add(1).is_aligned());
    }

    #[test]
    fn read_le_u64_at_works_at_unaligned_offsets() {
        let mut buf = [0_u8; 16];
        let expected = 0x0102_0304_0506_0708_u64;
        buf[3..11].copy_from_slice(&expected.to_le_bytes());

        assert_eq!(read_le_u64_at(&buf, 3), Some(expected));
        assert_eq!(read_le_u64_at(&buf, 9), None);
        assert_eq!(read_le_u64_at(&buf, usize::MAX), None);
    }

    #[test]
    fn copy_nonoverlapping_and_ptr_write_work() {
        let mut dst = [0_u8; 8];
        assert_eq!(copy_bytes(b"rust", &mut dst), Some(4));
        assert_eq!(&dst[..4], b"rust");
        assert_eq!(copy_bytes(b"too long for dst", &mut dst), None);

        let mut slot = 0_u32;
        let ptr = ptr::from_mut(&mut slot);
        // SAFETY: `ptr` points to a live, aligned, writable `u32`.
        unsafe { ptr::write(ptr, 99) };
        assert_eq!(slot, 99);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn non_null_has_niche_optimization() {
        let mut value = 7_u32;
        let nn = non_null_from_mut(&mut value);
        // SAFETY: `nn` points to live `value`, and no other reference is active.
        assert_eq!(unsafe { *nn.as_ptr() }, 7);
        assert!(NonNull::new(ptr::null_mut::<u32>()).is_none());
        assert_eq!(size_of::<NonNull<u32>>(), 8);
        assert_eq!(size_of::<Option<NonNull<u32>>>(), 8);
        assert_eq!(size_of::<Option<*mut u32>>(), 16);
    }
}
