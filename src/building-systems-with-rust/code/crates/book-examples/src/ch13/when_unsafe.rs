//! Section 13.1: When unsafe is necessary.
//!
//! Dereferencing a raw pointer outside an `unsafe` block fails with E0133:
//!
//! ```compile_fail,E0133
//! let value = 42_u32;
//! let ptr: *const u32 = &value;
//! let _read = *ptr;
//! ```
//!
//! Safe Rust cannot express splitting one `&mut [T]` into two non-overlapping
//! mutable slices by indexing twice (E0499):
//!
//! ```compile_fail,E0499
//! fn split_halves<T>(slice: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
//!     (&mut slice[..mid], &mut slice[mid..])
//! }
//! ```
//!
//! A crate with `#![forbid(unsafe_code)]` refuses `unsafe` blocks completely:
//!
//! ```compile_fail
//! #![forbid(unsafe_code)]
//!
//! fn main() {
//!     let value = 42_u32;
//!     let ptr: *const u32 = &value;
//!     let _ = unsafe { *ptr };
//! }
//! ```

#![warn(clippy::undocumented_unsafe_blocks)]

use std::slice;

/// Safe version using the standard library's already-audited abstraction.
pub fn split_halves_safe<T>(values: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    values.split_at_mut(mid)
}

/// Hand-written equivalent showing how `split_at_mut` encapsulates `unsafe`.
pub fn split_halves_raw<T>(values: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = values.len();
    assert!(mid <= len, "mid ({mid}) out of bounds for length {len}");

    let ptr = values.as_mut_ptr();
    // SAFETY: `ptr` comes from a live `&mut [T]` of length `len`, and `mid <= len`.
    // The two ranges `[0, mid)` and `[mid, len)` are disjoint, properly aligned,
    // initialized, and live for the duration of the input borrow.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_and_raw_splits_produce_identical_halves() {
        let mut a = [10, 20, 30, 40, 50];
        let (left, right) = split_halves_safe(&mut a, 2);
        left[0] += 1;
        right[2] += 5;
        assert_eq!(a, [11, 20, 30, 40, 55]);

        let mut b = [10, 20, 30, 40, 50];
        let (left, right) = split_halves_raw(&mut b, 2);
        left[0] += 1;
        right[2] += 5;
        assert_eq!(b, [11, 20, 30, 40, 55]);
    }

    #[test]
    fn raw_split_handles_boundary_positions() {
        let mut data = [1, 2, 3];
        let (left, right) = split_halves_raw(&mut data, 0);
        assert!(left.is_empty());
        assert_eq!(right, &[1, 2, 3]);

        let (left, right) = split_halves_raw(&mut data, 3);
        assert_eq!(left, &[1, 2, 3]);
        assert!(right.is_empty());
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn raw_split_panics_when_mid_exceeds_len() {
        let mut data = [1, 2, 3];
        let _ = split_halves_raw(&mut data, 4);
    }
}
