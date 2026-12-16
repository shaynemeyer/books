//! Section 14.2: `MaybeUninit` — safe uninitialized buffers.
//!
//! Repeating `[MaybeUninit::uninit(); N]` without `const { ... }` fails for
//! non-`Copy` element types like `String`:
//!
//! ```compile_fail,E0277
//! use std::mem::MaybeUninit;
//!
//! let _arr: [MaybeUninit<String>; 4] = [MaybeUninit::uninit(); 4];
//! ```

#![warn(clippy::undocumented_unsafe_blocks)]

use std::array;
use std::mem::{self, MaybeUninit};

/// Initializes a single value through `MaybeUninit::write` and `assume_init`.
pub fn init_single_label(prefix: &str, id: u32) -> String {
    let mut slot = MaybeUninit::<String>::uninit();
    slot.write(format!("{prefix}-{id}"));
    // SAFETY: `slot.write(...)` just initialized `slot`.
    unsafe { slot.assume_init() }
}

/// Initializes a fixed-size stack array of non-`Copy` `String`s using an
/// inline `const` block (`[const { MaybeUninit::uninit() }; N]`).
pub fn init_string_array() -> [String; 4] {
    let mut slots: [MaybeUninit<String>; 4] = [const { MaybeUninit::uninit() }; 4];
    for (i, slot) in slots.iter_mut().enumerate() {
        slot.write(format!("shard-{i}"));
    }
    // SAFETY: The loop wrote every element `0..4`, and `MaybeUninit<String>`
    // has the same size, alignment, and ABI as `String`, so `[MaybeUninit<String>; 4]`
    // has the same layout as `[String; 4]`.
    unsafe { mem::transmute::<[MaybeUninit<String>; 4], [String; 4]>(slots) }
}

/// Safe standard-library alternative for stack arrays when no custom buffer
/// control is needed.
pub fn init_string_array_safe() -> [String; 4] {
    array::from_fn(|i| format!("shard-{i}"))
}

/// Allocates an uninitialized heap slice with `Box::new_uninit_slice` (stable
/// since Rust 1.82), fills it without pre-zeroing via `write_copy_of_slice`
/// (stable since Rust 1.93), and converts it into a `Box<[u8]>`.
pub fn copy_into_boxed_slice(src: &[u8]) -> Box<[u8]> {
    let mut buf = Box::<[u8]>::new_uninit_slice(src.len());
    buf.write_copy_of_slice(src);
    // SAFETY: `write_copy_of_slice` initialized all `src.len()` bytes of `buf`.
    unsafe { buf.assume_init() }
}

/// Appends bytes directly into a `Vec`'s uninitialized spare capacity using
/// `spare_capacity_mut`, `write_copy_of_slice`, and `set_len`.
pub fn append_via_spare_capacity(dst: &mut Vec<u8>, src: &[u8]) {
    dst.reserve(src.len());
    let spare = dst.spare_capacity_mut();
    spare[..src.len()].write_copy_of_slice(src);
    let new_len = dst.len() + src.len();
    // SAFETY: `reserve(src.len())` guaranteed `new_len <= dst.capacity()`, and
    // `write_copy_of_slice` initialized all `src.len()` newly exposed bytes.
    unsafe { dst.set_len(new_len) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_guarantees_and_niche_loss() {
        assert_eq!(size_of::<MaybeUninit<u64>>(), size_of::<u64>());
        assert_eq!(align_of::<MaybeUninit<u64>>(), align_of::<u64>());
        assert_eq!(size_of::<MaybeUninit<String>>(), size_of::<String>());
        assert_eq!(align_of::<MaybeUninit<String>>(), align_of::<String>());

        // `MaybeUninit<T>` can hold any bit pattern, so `Option` loses `T`'s niches.
        assert_eq!(size_of::<Option<bool>>(), 1);
        assert_eq!(size_of::<Option<MaybeUninit<bool>>>(), 2);

        #[cfg(target_pointer_width = "64")]
        {
            assert_eq!(size_of::<Option<&u32>>(), 8);
            assert_eq!(size_of::<Option<MaybeUninit<&u32>>>(), 16);
        }
    }

    #[test]
    fn single_and_array_initialization() {
        assert_eq!(init_single_label("node", 7), "node-7");
        let a = init_string_array();
        let b = init_string_array_safe();
        assert_eq!(a, b);
        assert_eq!(a, ["shard-0", "shard-1", "shard-2", "shard-3"]);
    }

    #[test]
    fn heap_slice_and_vec_spare_capacity() {
        let boxed = copy_into_boxed_slice(b"kvstore");
        assert_eq!(&*boxed, b"kvstore");

        let mut vec = b"hdr:".to_vec();
        append_via_spare_capacity(&mut vec, b"payload");
        assert_eq!(vec, b"hdr:payload");
    }
}
