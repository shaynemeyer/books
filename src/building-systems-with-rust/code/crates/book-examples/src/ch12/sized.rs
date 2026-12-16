//! Section 12.5: Sized vs dynamically sized types.
//!
//! A local variable must have a size known at compile time:
//!
//! ```compile_fail,E0277
//! let text: str = *"hello";
//! println!("{}", text.len());
//! ```
//!
//! `size_of` has an implicit `Sized` bound, so it refuses `str`:
//!
//! ```compile_fail,E0277
//! let _ = std::mem::size_of::<str>();
//! ```
//!
//! Without `?Sized`, a generic function that only borrows still refuses `&str`:
//!
//! ```compile_fail,E0277
//! use std::mem::size_of_val;
//!
//! fn measure<T>(value: &T) -> usize {
//!     size_of_val(value)
//! }
//!
//! let _ = measure("hello");
//! ```
//!
//! Only the last field of a struct may be a dynamically sized type:
//!
//! ```compile_fail,E0277
//! struct Bad {
//!     payload: [u8],
//!     timestamp: u64,
//! }
//! ```
//!
//! `Box::new` requires `T: Sized`, so dereferencing a `&str` doesn't work:
//!
//! ```compile_fail,E0277
//! let text: &str = "hello";
//! let _boxed: Box<str> = Box::new(*text);
//! ```

use std::mem::size_of_val;

/// Returns the size of `value` in bytes, whether `T` is sized or not.
pub fn measure<T: ?Sized>(value: &T) -> usize {
    size_of_val(value)
}

/// A struct whose last field may be dynamically sized.
pub struct Record<T: ?Sized> {
    pub timestamp: u64,
    pub payload: T,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Display;
    use std::mem::{align_of, align_of_val, size_of};
    use std::rc::Rc;

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn thin_and_wide_pointer_sizes() {
        assert_eq!(size_of::<&u64>(), 8);
        assert_eq!(size_of::<&[u8; 4]>(), 8);
        assert_eq!(size_of::<Box<u64>>(), 8);
        assert_eq!(size_of::<Rc<String>>(), 8);

        assert_eq!(size_of::<&[u8]>(), 16);
        assert_eq!(size_of::<&str>(), 16);
        assert_eq!(size_of::<&dyn Display>(), 16);
        assert_eq!(size_of::<Box<[u8]>>(), 16);
        assert_eq!(size_of::<Box<str>>(), 16);
        assert_eq!(size_of::<Box<dyn Display>>(), 16);
        assert_eq!(size_of::<Rc<str>>(), 16);

        assert_eq!(size_of::<Vec<u8>>(), 24);
        assert_eq!(size_of::<String>(), 24);
    }

    #[test]
    fn size_and_alignment_follow_the_value() {
        let bytes: &[u8] = &[10, 20, 30, 40, 50];
        let numbers: &[u32] = &[1, 2, 3];
        let small: &dyn Display = &42_u16;
        let owned = String::from("ok");
        let text: &dyn Display = &owned;

        assert_eq!((size_of_val(bytes), align_of_val(bytes)), (5, 1));
        assert_eq!((size_of_val(numbers), align_of_val(numbers)), (12, 4));
        assert_eq!(
            (size_of_val(small), align_of_val(small)),
            (size_of::<u16>(), align_of::<u16>())
        );
        assert_eq!(
            (size_of_val(text), align_of_val(text)),
            (size_of::<String>(), align_of::<String>())
        );
    }

    #[test]
    fn measure_accepts_sized_and_unsized_types() {
        let boxed: Box<[u8]> = vec![1_u8, 2, 3, 4].into_boxed_slice();
        let small: &dyn Display = &42_u16;

        assert_eq!(measure(&42_u64), 8);
        assert_eq!(measure("hello"), 5);
        assert_eq!(measure(&*boxed), 4);
        assert_eq!(measure(small), 2);
    }

    #[test]
    fn boxed_slices_and_strings_drop_spare_capacity() {
        let mut bytes = Vec::with_capacity(100);
        bytes.extend_from_slice(&[1_u8, 2, 3, 4]);
        let boxed_bytes: Box<[u8]> = bytes.into_boxed_slice();
        assert_eq!(boxed_bytes.len(), 4);
        assert_eq!(boxed_bytes.into_vec().capacity(), 4);

        let mut name = String::with_capacity(100);
        name.push_str("hello");
        let boxed_name: Box<str> = name.into_boxed_str();
        assert_eq!(&*boxed_name, "hello");
        assert_eq!(boxed_name.into_string().capacity(), 5);

        let from_slice: Box<str> = Box::from("hello");
        let shared: Rc<str> = Rc::from("hello");
        assert_eq!(&*from_slice, &*shared);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn custom_dst_record_coerces_from_an_array() {
        let fixed = Record {
            timestamp: 1_700_000_000,
            payload: *b"rust",
        };
        let dynamic: &Record<[u8]> = &fixed;

        assert_eq!(size_of::<&Record<[u8; 4]>>(), 8);
        assert_eq!(size_of::<&Record<[u8]>>(), 16);
        assert_eq!(size_of::<Box<Record<[u8]>>>(), 16);
        assert_eq!(size_of_val(dynamic), 16);
        assert_eq!(align_of_val(dynamic), 8);
        assert_eq!(dynamic.timestamp, 1_700_000_000);
        assert_eq!(&dynamic.payload, b"rust");

        let longer = Record {
            timestamp: 1,
            payload: [0_u8; 9],
        };
        let longer_dyn: &Record<[u8]> = &longer;
        assert_eq!(size_of_val(longer_dyn), 24);

        let boxed: Box<Record<[u8]>> = Box::new(fixed);
        assert_eq!(boxed.payload.len(), 4);
    }
}
