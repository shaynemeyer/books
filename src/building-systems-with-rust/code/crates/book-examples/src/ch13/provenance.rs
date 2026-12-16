//! Section 13.5: Pointer provenance and validity.
//!
//! Demonstrates Strict Provenance (`addr`, `map_addr`, `without_provenance`)
//! and valid empty-slice construction with `NonNull::dangling()`.

#![warn(clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::{self, NonNull};
use std::slice;

/// A pointer to an aligned `u32` that stores a 2-bit tag in the unused low bits
/// while preserving pointer provenance through Strict Provenance (`map_addr`).
#[derive(Clone, Copy)]
pub struct TaggedU32Ptr<'a> {
    // Invariant: masking off the low 2 bits (`!0b11`) yields a pointer with
    // valid read provenance pointing to a live, 4-byte-aligned `u32` for `'a`.
    raw: *const u32,
    _marker: PhantomData<&'a u32>,
}

impl<'a> TaggedU32Ptr<'a> {
    const TAG_MASK: usize = 0b11;

    /// Packs a 2-bit tag (`0..=3`) into the unused alignment bits of `target`.
    pub fn new(target: &'a u32, tag: u8) -> Self {
        assert!(align_of::<u32>() >= 4);
        assert!((tag as usize) <= Self::TAG_MASK, "tag must fit in 2 bits");

        let base = ptr::from_ref(target);
        debug_assert_eq!(base.addr() & Self::TAG_MASK, 0);
        let tagged = base.map_addr(|addr| addr | (tag as usize));
        Self {
            raw: tagged,
            _marker: PhantomData,
        }
    }

    /// Extracts the 2-bit tag without exposing provenance.
    pub fn tag(self) -> u8 {
        (self.raw.addr() & Self::TAG_MASK) as u8
    }

    /// Recovers the original `&'a u32` reference, keeping its provenance intact.
    pub fn get(self) -> &'a u32 {
        let original = self.raw.map_addr(|addr| addr & !Self::TAG_MASK);
        // SAFETY: `original` restores the exact address of `target` while
        // keeping its original provenance. `target` is live, aligned, and
        // immutable for `'a`.
        unsafe { &*original }
    }
}

/// Builds a valid empty byte slice without needing an allocation.
pub fn empty_slice<'a>() -> &'a [u8] {
    let dangling = NonNull::<u8>::dangling().as_ptr();
    // SAFETY: `dangling` is non-null and aligned for `u8`, and `len` is 0, so
    // no bytes are accessed and `slice::from_raw_parts`'s invariants hold.
    unsafe { slice::from_raw_parts(dangling, 0) }
}

/// Creates a sentinel pointer with no provenance (cannot be dereferenced).
pub fn sentinel_ptr(code: usize) -> *const u8 {
    ptr::without_provenance(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_provenance_tagged_pointer_round_trips() {
        let value = 0xCAFE_BABE_u32;
        for tag in 0..=3_u8 {
            let tagged = TaggedU32Ptr::new(&value, tag);
            assert_eq!(tagged.tag(), tag);
            assert_eq!(*tagged.get(), 0xCAFE_BABE);
        }
    }

    #[test]
    fn dangling_empty_slice_and_without_provenance_sentinel() {
        let empty = empty_slice();
        assert!(empty.is_empty());
        assert_eq!(empty.as_ptr().addr(), align_of::<u8>());

        let sentinel = sentinel_ptr(0xDEAD);
        assert_eq!(sentinel.addr(), 0xDEAD);
    }
}
