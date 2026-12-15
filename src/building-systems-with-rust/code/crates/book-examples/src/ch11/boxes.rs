//! Section 11.1: Box and heap allocation.
//!
//! Without a `Box`, a type that contains itself has no size:
//!
//! ```compile_fail,E0072
//! enum Filter {
//!     Word(String),
//!     Not(Filter),
//!     And(Filter, Filter),
//! }
//! ```

/// A test that a log line passes or fails.
pub enum Filter {
    Word(String),
    Not(Box<Filter>),
    And(Box<Filter>, Box<Filter>),
}

impl Filter {
    /// Says whether `line` passes the test.
    pub fn matches(&self, line: &str) -> bool {
        match self {
            Filter::Word(word) => line.contains(word.as_str()),
            Filter::Not(inner) => !inner.matches(line),
            Filter::And(left, right) => left.matches(line) && right.matches(line),
        }
    }
}

/// The filter `error and not timeout`.
pub fn errors_without_timeouts() -> Filter {
    Filter::And(
        Box::new(Filter::Word(String::from("error"))),
        Box::new(Filter::Not(Box::new(Filter::Word(String::from("timeout"))))),
    )
}

/// An entry with a large variant, which Clippy warns about.
#[expect(clippy::large_enum_variant)]
pub enum Entry {
    Line(String),
    Dump([u8; 1000]),
}

/// The same entry, with the large variant on the heap.
pub enum SmallEntry {
    Line(String),
    Dump(Box<[u8; 1000]>),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn a_box_is_used_like_its_value() {
        let limit = Box::new(4096_u64);
        let doubled = *limit * 2;
        assert_eq!(
            format!("{limit} doubled is {doubled}"),
            "4096 doubled is 8192"
        );
    }

    #[test]
    fn the_filter_needs_both_parts() {
        let filter = errors_without_timeouts();
        assert!(filter.matches("error: disk full"));
        assert!(!filter.matches("error: timeout after 30 s"));
        assert!(!filter.matches("info: started"));
    }

    #[test]
    fn moving_out_of_a_box() {
        let boxed = Box::new(String::from("error"));
        let word: String = *boxed;
        assert_eq!(word, "error");
    }

    #[test]
    fn entries_hold_their_data() {
        let entries = [Entry::Line(String::from("ok")), Entry::Dump([7; 1000])];
        let small = [
            SmallEntry::Line(String::from("ok")),
            SmallEntry::Dump(Box::new([7; 1000])),
        ];
        let sum = |bytes: &[u8]| bytes.iter().map(|&b| usize::from(b)).sum::<usize>();
        for (big, small) in entries.iter().zip(&small) {
            match (big, small) {
                (Entry::Line(a), SmallEntry::Line(b)) => assert_eq!(a, b),
                (Entry::Dump(a), SmallEntry::Dump(b)) => assert_eq!(sum(a), sum(&b[..])),
                _ => panic!("the variants differ"),
            }
        }
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn sizes_on_64_bit_targets() {
        assert_eq!(size_of::<Box<u64>>(), 8);
        assert_eq!(size_of::<Box<[u8; 1000]>>(), 8);
        assert_eq!(size_of::<Box<dyn std::fmt::Display>>(), 16);
        assert_eq!(size_of::<Filter>(), 24);
        assert_eq!(size_of::<Entry>(), 1008);
        assert_eq!(size_of::<SmallEntry>(), 24);
    }
}
