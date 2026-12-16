//! Section 13.3: Unsafe functions and blocks.
//!
//! Implementing an `unsafe trait` without the `unsafe` keyword fails with E0200:
//!
//! ```compile_fail,E0200
//! use book_examples::ch13::blocks::ZeroValid;
//!
//! struct Local(u32);
//!
//! impl ZeroValid for Local {}
//! ```

#![warn(clippy::undocumented_unsafe_blocks)]

use std::ptr;

/// Reads a little-endian `u32` from `ptr` without checking buffer bounds.
///
/// # Safety
///
/// `ptr` must be valid for reading 4 initialized bytes (as defined by
/// `std::ptr`'s safety rules). Alignment to 4 bytes is not required.
pub unsafe fn read_le_u32_unchecked(ptr: *const u8) -> u32 {
    // SAFETY: The caller guarantees `ptr` is valid for reading 4 initialized
    // bytes, and `read_unaligned` does not require alignment.
    let raw = unsafe { ptr::read_unaligned(ptr.cast::<u32>()) };
    u32::from_le(raw)
}

/// Safe wrapper that discharges `read_le_u32_unchecked`'s safety precondition
/// via an explicit bounds check.
pub fn read_le_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let end = offset.checked_add(4)?;
    if end > bytes.len() {
        return None;
    }
    // SAFETY: `offset + 4 <= bytes.len()`, so `bytes.as_ptr().byte_add(offset)`
    // stays in-bounds of `bytes` and points to 4 initialized bytes.
    unsafe { Some(read_le_u32_unchecked(bytes.as_ptr().byte_add(offset))) }
}

/// Marker trait for types where an all-zero byte representation is a valid value.
///
/// # Safety
///
/// Every bit pattern consisting solely of zero bytes of size `size_of::<Self>()`
/// must be a valid, initialized value of `Self` (for example, `u8`, `u32`, `u64`,
/// or `#[repr(C)]` structs of `ZeroValid` fields with no references or `NonZero`).
pub unsafe trait ZeroValid: Copy {}

// SAFETY: Zero is a valid value for `u8`, `u32` and `u64`.
unsafe impl ZeroValid for u8 {}
// SAFETY: All-zero bytes represent `0_u32`.
unsafe impl ZeroValid for u32 {}
// SAFETY: All-zero bytes represent `0_u64`.
unsafe impl ZeroValid for u64 {}

/// Returns an all-zero value of any `ZeroValid` type.
pub fn zeroed_value<T: ZeroValid>() -> T {
    // SAFETY: The `ZeroValid` trait contract guarantees that an all-zero byte
    // representation is a valid value of `T`.
    unsafe { std::mem::zeroed() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_wrapper_discharges_unsafe_fn_precondition() {
        let bytes = [0xAA, 0x04, 0x03, 0x02, 0x01];
        assert_eq!(read_le_u32(&bytes, 1), Some(0x0102_0304));
        assert_eq!(read_le_u32(&bytes, 2), None);
    }

    #[test]
    fn zero_valid_produces_zero_for_safe_primitives() {
        assert_eq!(zeroed_value::<u8>(), 0);
        assert_eq!(zeroed_value::<u32>(), 0);
        assert_eq!(zeroed_value::<u64>(), 0);
    }
}
