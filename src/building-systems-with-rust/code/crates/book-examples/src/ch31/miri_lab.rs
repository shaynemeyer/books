//! Section 31.4: Miri for Undefined Behavior detection.
//!
//! Contains sound `unsafe` patterns that pass cleanly under both Miri's
//! default Stacked Borrows model and `-Zmiri-tree-borrows`, plus `#[ignore]`
//! demos that one or both models reject, used to capture real diagnostics.

use core::ptr::NonNull;
use core::slice;

/// Splits a mutable slice into two disjoint mutable halves using raw pointers
/// while preserving provenance and never creating overlapping `&mut` references.
pub fn split_at_mut_raw<T>(values: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = values.len();
    assert!(mid <= len, "mid {mid} out of bounds for len {len}");

    let base = NonNull::from(values).cast::<T>();
    // SAFETY: `mid <= len`, so both `[0, mid)` and `[mid, len)` stay within
    // the same allocation derived from `base`, and the two ranges are disjoint.
    unsafe {
        let left = slice::from_raw_parts_mut(base.as_ptr(), mid);
        let right = slice::from_raw_parts_mut(base.add(mid).as_ptr(), len - mid);
        (left, right)
    }
}

/// Reads a little-endian `u64` from an arbitrary byte offset without assuming
/// 8-byte alignment (sound under Miri and strict-alignment architectures).
pub fn read_u64_le_unaligned(bytes: &[u8], offset: usize) -> Option<u64> {
    let end = offset.checked_add(8)?;
    if end > bytes.len() {
        return None;
    }
    // SAFETY: `offset + 8 <= bytes.len()`, so `ptr` points to 8 initialized
    // bytes within `bytes`; `read_unaligned` imposes no alignment requirement.
    let val = unsafe { bytes.as_ptr().add(offset).cast::<u64>().read_unaligned() };
    Some(u64::from_le(val))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_raw_split_and_unaligned_read_pass_miri() {
        let mut data = [10u32, 20, 30, 40, 50];
        let (left, right) = split_at_mut_raw(&mut data, 2);
        left[0] += 1;
        right[2] += 5;
        assert_eq!(data, [11, 20, 30, 40, 55]);

        let raw = [0x99u8, 1, 0, 0, 0, 0, 0, 0, 0, 0xAA];
        assert_eq!(read_u64_le_unaligned(&raw, 1), Some(1));
        assert_eq!(read_u64_le_unaligned(&raw, 3), None);
    }

    #[test]
    fn kvstore_buffer_view_passes_miri_with_zero_ub() {
        use kvstore::{BufferView, RecordKind, encode_record};

        let mut log = encode_record(RecordKind::Put, 7, b"user:1", b"alice").unwrap();
        log.extend_from_slice(&encode_record(RecordKind::Put, 8, b"user:2", b"bob").unwrap());

        let view = BufferView::from_slice(&log);
        let records: Vec<_> = view.scan().map(|r| r.unwrap()).collect();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].1.key, b"user:1");
        assert_eq!(records[1].1.value, b"bob");
    }

    /// Stacked Borrows violation that Tree Borrows accepts (`p1` is `x`'s own tag).
    /// Skipped during normal `cargo test`; run explicitly with:
    /// `cargo +nightly miri test -p book-examples ch31::miri_lab::tests::intentional_aliasing_ub -- --ignored`
    #[test]
    #[ignore = "intentional UB demo: run explicitly under Miri"]
    fn intentional_aliasing_ub() {
        let mut x = 42u32;
        let p1: *mut u32 = &raw mut x;
        let r2: &mut u32 = &mut x; // Creating `&mut x` invalidates `p1`'s tag!
        *r2 = 99;
        // Stacked Borrows: UB, because `&mut x` popped `p1` off the stack.
        unsafe {
            *p1 = 7;
        }
        assert_eq!(x, 7);
    }

    /// A second pattern that Stacked Borrows rejects and Tree Borrows accepts:
    /// stepping from element 0 to element 1 with a pointer made from
    /// `&raw mut arr[0]`. `arr.as_mut_ptr()` is the version both models accept.
    #[test]
    #[ignore = "intentional Stacked Borrows demo: run explicitly under Miri"]
    fn stacked_vs_tree_borrows_two_element_slice() {
        let mut arr = [1u32, 2u32];
        let p: *mut u32 = &raw mut arr[0];
        // Stacked Borrows: UB, because `p` is only tagged for the first 4 bytes.
        unsafe {
            *p.add(1) = 99;
        }
        assert_eq!(arr[1], 99);
    }

    /// UB under both models: two live `&mut` siblings made from one pointer.
    #[test]
    #[ignore = "intentional UB demo: run explicitly under Miri"]
    fn sibling_mut_references_ub() {
        let mut x = 42u32;
        let p: *mut u32 = &mut x;
        let r1 = unsafe { &mut *p };
        let r2 = unsafe { &mut *p };
        *r2 = 99; // A write by the sibling `r2` disables `r1`.
        *r1 = 7; // UB under Stacked Borrows and Tree Borrows.
        assert_eq!(x, 7);
    }
}
