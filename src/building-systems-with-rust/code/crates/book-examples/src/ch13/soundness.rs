//! Section 13.4: Soundness and undefined behavior.
//!
//! Demonstrates the aliasing assumptions that let the compiler optimize safe
//! Rust, checked conversions that replace `mem::transmute`, and why interior
//! mutability goes through `UnsafeCell`.

#![warn(clippy::undocumented_unsafe_blocks)]

use std::cell::UnsafeCell;

/// Because `&u32` and `&mut u32` cannot alias, the compiler may load `*input`
/// once into a register and fold the two writes to `*output`.
pub fn compute(input: &u32, output: &mut u32) {
    if *input > 10 {
        *output = 1;
    }
    if *input > 5 {
        *output *= 2;
    }
}

/// Checked enum decoding — the sound alternative to `std::mem::transmute`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    Put = 1,
    Delete = 2,
}

impl TryFrom<u8> for Tag {
    type Error = u8;

    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        match byte {
            1 => Ok(Tag::Put),
            2 => Ok(Tag::Delete),
            other => Err(other),
        }
    }
}

/// A minimal single-threaded counter using `UnsafeCell` so mutation through
/// `&Self` is permitted by Rust's aliasing model.
pub struct TinyCounter {
    value: UnsafeCell<u32>,
}

impl TinyCounter {
    pub fn new(start: u32) -> Self {
        Self {
            value: UnsafeCell::new(start),
        }
    }

    pub fn increment(&self) -> u32 {
        // SAFETY: `TinyCounter` is `!Sync` (because of `UnsafeCell`), so no
        // other thread can access `self.value`, and this method never creates
        // overlapping references to the inner `u32`.
        unsafe {
            let slot = self.value.get();
            let next = *slot + 1;
            *slot = next;
            next
        }
    }

    pub fn get(&self) -> u32 {
        // SAFETY: Single-threaded access; no mutable reference is live.
        unsafe { *self.value.get() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_relies_on_non_aliasing_references() {
        let input = 12;
        let mut output = 0;
        compute(&input, &mut output);
        assert_eq!(output, 2);

        let small = 7;
        let mut out2 = 3;
        compute(&small, &mut out2);
        assert_eq!(out2, 6);
    }

    #[test]
    fn checked_decoding_rejects_invalid_discriminants() {
        assert_eq!(Tag::try_from(1), Ok(Tag::Put));
        assert_eq!(Tag::try_from(2), Ok(Tag::Delete));
        assert_eq!(Tag::try_from(99), Err(99));
    }

    #[test]
    fn unsafe_cell_allows_mutation_through_shared_reference() {
        let counter = TinyCounter::new(10);
        assert_eq!(counter.increment(), 11);
        assert_eq!(counter.increment(), 12);
        assert_eq!(counter.get(), 12);
    }
}
