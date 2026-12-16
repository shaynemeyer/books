//! Section 14.1: Uninitialized memory and zero-sized types (ZSTs).
//!
//! Safe Rust tracks definite initialization at compile time and rejects reading
//! a local variable before it has been assigned:
//!
//! ```compile_fail,E0381
//! let count: u32;
//! println!("{count}");
//! ```
//!
//! Calling `std::mem::zeroed` on a type whose bit-validity invariant forbids
//! all-zero bytes triggers the `invalid_value` warning (made an error here with
//! `#[deny(invalid_value)]`):
//!
//! ```compile_fail
//! #![deny(invalid_value)]
//! use std::mem;
//!
//! let _bad: &i32 = unsafe { mem::zeroed() };
//! ```

#![warn(clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::mem::{self, MaybeUninit};
use std::ptr::{self, NonNull};

/// A zero-sized unit struct (0 bytes, alignment 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Marker;

/// A zero-sized struct with explicit 64-byte alignment (0 bytes, alignment 64).
#[repr(align(64))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CacheAlignedEmpty;

/// A struct containing only zero-sized fields is itself zero-sized.
pub struct AllEmpty {
    pub marker: Marker,
    pub unit: (),
    pub empty_array: [u64; 0],
    pub phantom: PhantomData<String>,
}

/// Safe Rust allows delayed initialization as long as every path initializes
/// the variable before its first read.
#[expect(clippy::needless_late_init)]
pub fn delayed_init(flag: bool) -> u32 {
    let value: u32;
    if flag {
        value = 10;
    } else {
        value = 20;
    }
    value
}

/// Demonstrates that reading and writing a ZST through a dangling (but non-null
/// and aligned) pointer is a valid zero-byte access.
pub fn read_write_zst() -> Marker {
    let ptr: *mut Marker = NonNull::<Marker>::dangling().as_ptr();
    // SAFETY: `Marker` is a zero-sized type and `NonNull::dangling()` is
    // non-null and aligned to `align_of::<Marker>()`. Zero-sized accesses
    // never touch memory.
    unsafe {
        ptr::write(ptr, Marker);
        ptr::read(ptr)
    }
}

/// Allocates a `u32` initialized to all-zero bytes via `MaybeUninit::zeroed`,
/// which is valid because every bit pattern of `u32` is valid.
pub fn zeroed_u32() -> u32 {
    let slot = MaybeUninit::<u32>::zeroed();
    // SAFETY: All-zero bytes form a valid `u32` (`0`).
    unsafe { slot.assume_init() }
}

/// Allocates a `u32` via `mem::zeroed` for comparison.
pub fn mem_zeroed_u32() -> u32 {
    // SAFETY: All-zero bytes form a valid `u32` (`0`).
    unsafe { mem::zeroed() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zst_sizes_and_alignments() {
        assert_eq!(size_of::<()>(), 0);
        assert_eq!(align_of::<()>(), 1);

        assert_eq!(size_of::<Marker>(), 0);
        assert_eq!(align_of::<Marker>(), 1);

        assert_eq!(size_of::<[u64; 0]>(), 0);
        assert_eq!(align_of::<[u64; 0]>(), 8);

        assert_eq!(size_of::<CacheAlignedEmpty>(), 0);
        assert_eq!(align_of::<CacheAlignedEmpty>(), 64);

        assert_eq!(size_of::<AllEmpty>(), 0);
        assert_eq!(align_of::<AllEmpty>(), 8);
    }

    #[test]
    fn vec_of_zst_never_allocates_and_has_max_capacity() {
        let mut items: Vec<Marker> = Vec::with_capacity(1_000);
        assert_eq!(items.capacity(), usize::MAX);
        assert_eq!(items.as_ptr(), NonNull::<Marker>::dangling().as_ptr());

        for _ in 0..10 {
            items.push(Marker);
        }
        assert_eq!(items.len(), 10);
        assert_eq!(items.capacity(), usize::MAX);
        assert_eq!(items.as_ptr(), NonNull::<Marker>::dangling().as_ptr());
    }

    #[test]
    fn delayed_and_zeroed_initialization() {
        assert_eq!(delayed_init(true), 10);
        assert_eq!(delayed_init(false), 20);
        assert_eq!(read_write_zst(), Marker);
        assert_eq!(zeroed_u32(), 0);
        assert_eq!(mem_zeroed_u32(), 0);
    }
}
