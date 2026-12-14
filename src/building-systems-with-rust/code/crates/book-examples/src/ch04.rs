//! Chapter 4: Types, Expressions and Control Flow.
//!
//! Arithmetic needs both numbers to have the same type:
//!
//! ```compile_fail,E0277
//! let file_size: u64 = 5_000_000_000;
//! let lines: u32 = 40_000_000;
//! file_size / lines;
//! ```
//!
//! `from` exists only where every value fits, whatever the platform:
//!
//! ```compile_fail,E0277
//! let length: usize = 5;
//! u64::from(length);
//! ```
//!
//! A literal must fit its type:
//!
//! ```compile_fail
//! let n: u8 = 256;
//! ```
//!
//! `parse` can return many types, so something has to say which one:
//!
//! ```compile_fail,E0284
//! let limit = "80".parse().unwrap();
//! println!("{limit}");
//! ```
//!
//! A variable has one type, however many places use it:
//!
//! ```compile_fail,E0308
//! let limit = 80;
//! let short: u32 = limit;
//! let long: u64 = limit;
//! ```
//!
//! A function's signature can't leave a type out:
//!
//! ```compile_fail,E0121
//! fn limit() -> _ {
//!     80
//! }
//! ```
//!
//! Neither can a constant:
//!
//! ```compile_fail
//! const LIMIT = 80;
//! ```
//!
//! An array's length is part of its type:
//!
//! ```compile_fail,E0308
//! let header: [u8; 4] = [1, 2, 3];
//! ```
//!
//! Every element of an array has the same type:
//!
//! ```compile_fail,E0308
//! let mixed = [1, "two"];
//! ```
//!
//! An index known during the build is checked then:
//!
//! ```compile_fail
//! let days = ["Mon", "Tue", "Wed"];
//! println!("{}", days[3]);
//! ```

/// Returns the index of the last line, but overflows if the text is empty.
pub fn last_line_index(text: &str) -> usize {
    text.lines().count() - 1
}

/// Returns the index of the last line, or `None` if the text is empty.
pub fn checked_last_line_index(text: &str) -> Option<usize> {
    text.lines().count().checked_sub(1)
}

/// Says whether a line is longer than a limit, in bytes.
pub fn is_too_long(line: &str, limit: usize) -> bool {
    line.len() > limit
}

/// Adds up three file sizes, but overflows because `total` is an `i32`.
pub fn total_size() -> String {
    let mut total = 0;
    for _ in 0..3 {
        total += 1_000_000_000;
    }
    total.to_string()
}

/// Counts the lines and bytes in a text, in that order.
pub fn count(text: &str) -> (usize, usize) {
    (text.lines().count(), text.len())
}

/// Counts how often each of the 256 possible bytes appears in a text.
pub fn byte_counts(text: &str) -> [usize; 256] {
    let mut counts = [0; 256];
    for byte in text.bytes() {
        counts[usize::from(byte)] += 1;
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::any::type_name_of_val;

    #[test]
    fn primitive_types_have_fixed_sizes() {
        assert_eq!(size_of::<u8>(), 1);
        assert_eq!(size_of::<u32>(), 4);
        assert_eq!(size_of::<u128>(), 16);
        assert_eq!(size_of::<f64>(), 8);
        assert_eq!(size_of::<bool>(), 1);
        assert_eq!(size_of::<char>(), 4);
        assert_eq!(size_of::<usize>(), size_of::<&u8>());
    }

    #[test]
    fn from_never_loses_anything() {
        assert_eq!(5_000_000_000 / u64::from(40_000_000_u32), 125);
    }

    #[test]
    fn try_from_reports_a_value_that_does_not_fit() {
        assert_eq!(u8::try_from(200), Ok(200));
        assert!(u8::try_from(300).is_err());
    }

    #[test]
    fn as_changes_a_value_that_does_not_fit() {
        assert_eq!(5_000_000_000_u64 as u32, 705_032_704);
        assert_eq!(300_i32 as u8, 44);
        assert_eq!(-1_i32 as u8, 255);
        assert_eq!(3.9_f64 as u8, 3);
        assert_eq!(1000.0_f64 as u8, 255);
    }

    #[test]
    fn last_line_index_works_if_there_is_a_line() {
        assert_eq!(last_line_index("one\ntwo"), 1);
        assert_eq!(checked_last_line_index("one\ntwo"), Some(1));
        assert_eq!(checked_last_line_index(""), None);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "attempt to subtract with overflow")]
    fn empty_text_panics_in_a_dev_build() {
        last_line_index("");
    }

    #[test]
    #[cfg(not(debug_assertions))]
    fn empty_text_wraps_in_a_release_build() {
        assert_eq!(last_line_index(""), usize::MAX);
    }

    #[test]
    fn each_method_handles_overflow_its_own_way() {
        assert_eq!(250_u8.checked_add(10), None);
        assert_eq!(250_u8.saturating_add(10), 255);
        assert_eq!(250_u8.wrapping_add(10), 4);
    }

    #[test]
    #[should_panic(expected = "attempt to add with overflow")]
    fn strict_add_panics_in_every_build() {
        let _ = 250_u8.strict_add(10);
    }

    #[test]
    fn a_later_use_decides_the_type() {
        let limit = "80".parse().unwrap();
        assert!(!is_too_long("a short line", limit));
        assert_eq!(type_name_of_val(&limit), "usize");
    }

    #[test]
    fn literals_have_default_types() {
        assert_eq!(type_name_of_val(&80), "i32");
        assert_eq!(type_name_of_val(&0.5), "f64");
    }

    #[test]
    fn there_are_several_ways_to_give_a_type() {
        let annotated: u64 = 80;
        let lines: Vec<_> = "one\ntwo".lines().collect();
        assert_eq!(annotated, 80_u64);
        assert_eq!("80".parse::<u64>().unwrap(), annotated);
        assert_eq!(lines, ["one", "two"]);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "attempt to add with overflow")]
    fn i32_total_panics_in_a_dev_build() {
        total_size();
    }

    #[test]
    #[cfg(not(debug_assertions))]
    fn i32_total_wraps_in_a_release_build() {
        assert_eq!(total_size(), "-1294967296");
    }

    #[test]
    fn a_tuple_can_be_read_by_position_or_taken_apart() {
        let counts = count("one\ntwo");
        let (lines, bytes) = counts;
        assert_eq!((counts.0, counts.1), (lines, bytes));
        assert_eq!((lines, bytes), (2, 7));
    }

    #[test]
    fn every_byte_is_a_valid_index_into_256_counts() {
        let counts = byte_counts("hello, world");
        assert_eq!(counts[usize::from(b'l')], 3);
        assert_eq!(counts[usize::from(u8::MAX)], 0);
    }

    #[test]
    fn get_returns_none_outside_the_array() {
        let days = ["Mon", "Tue", "Wed"];
        assert_eq!(days.get(2), Some(&"Wed"));
        assert_eq!(days.get(3), None);
    }

    #[test]
    #[should_panic(expected = "index out of bounds: the len is 3 but the index is 3")]
    fn indexing_outside_the_array_panics_in_every_build() {
        let days = ["Mon", "Tue", "Wed"];
        let day: usize = "3".parse().unwrap();
        let _ = days[day];
    }

    #[test]
    fn array_elements_are_side_by_side() {
        assert_eq!(size_of::<[u32; 4]>(), 16);
        assert_eq!(size_of::<()>(), 0);
    }

    #[test]
    fn integer_division_drops_the_fraction() {
        assert_eq!(7 / 2, 3);
        assert_eq!(7.0 / 2.0, 3.5);
    }

    #[test]
    fn floats_are_approximate() {
        assert_eq!((0.1_f64 + 0.2).to_string(), "0.30000000000000004");
    }

    #[test]
    fn a_char_is_not_a_byte() {
        assert_eq!("é".len(), 2);
        assert_eq!("é".chars().count(), 1);
        assert_eq!(b'A', 65);
    }
}
