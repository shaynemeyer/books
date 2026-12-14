//! Section 8.4: associated types and type aliases.
//!
//! An implementation has to choose the associated type:
//!
//! ```compile_fail,E0046
//! use book_examples::ch08::associated::LineFormat;
//! struct Ports;
//! impl LineFormat for Ports {
//!     fn parse(&self, line: &str) -> Option<u16> { None }
//! }
//! ```
//!
//! It can choose only once for each type:
//!
//! ```compile_fail,E0119
//! trait LineFormat { type Record; }
//! struct Sizes;
//! impl LineFormat for Sizes { type Record = u64; }
//! impl LineFormat for Sizes { type Record = String; }
//! ```
//!
//! A bound can ask for a particular associated type:
//!
//! ```compile_fail,E0271
//! use book_examples::ch08::associated::{Levels, total};
//! total(&Levels, "INFO ready");
//! ```
//!
//! Nothing is known about the associated type unless a bound says so:
//!
//! ```compile_fail,E0277
//! use book_examples::ch08::associated::{LineFormat, parse_all};
//! fn show_all<F: LineFormat>(format: &F, log: &str) {
//!     for record in parse_all(format, log) {
//!         println!("{record}");
//!     }
//! }
//! ```
//!
//! With a type parameter instead, the call is ambiguous:
//!
//! ```compile_fail,E0283
//! trait Parse<R> {
//!     fn parse(&self, line: &str) -> Option<R>;
//! }
//! struct Sizes;
//! impl Parse<u64> for Sizes {
//!     fn parse(&self, line: &str) -> Option<u64> { line.parse().ok() }
//! }
//! impl Parse<String> for Sizes {
//!     fn parse(&self, line: &str) -> Option<String> { Some(String::from(line)) }
//! }
//! let size = Sizes.parse("48");
//! ```

use std::fmt::Display;

/// A way to read the lines of a log.
pub trait LineFormat {
    /// What one line holds.
    type Record;

    /// Reads one line, or returns `None` if it doesn't fit the format.
    fn parse(&self, line: &str) -> Option<Self::Record>;
}

/// A log with one number on each line.
pub struct Sizes;

impl LineFormat for Sizes {
    type Record = u64;

    fn parse(&self, line: &str) -> Option<u64> {
        line.trim().parse().ok()
    }
}

/// A log where each line starts with a level.
pub struct Levels;

impl LineFormat for Levels {
    type Record = String;

    fn parse(&self, line: &str) -> Option<String> {
        line.split_whitespace().next().map(String::from)
    }
}

/// Reads every line that fits the format.
pub fn parse_all<F: LineFormat>(format: &F, log: &str) -> Vec<F::Record> {
    let mut records = Vec::new();
    for line in log.lines() {
        if let Some(record) = format.parse(line) {
            records.push(record);
        }
    }
    records
}

/// Adds up all the numbers in a log.
pub fn total(format: &impl LineFormat<Record = u64>, log: &str) -> u64 {
    let mut total = 0;
    for size in parse_all(format, log) {
        total += size;
    }
    total
}

/// Prints every record.
pub fn show_all<F>(format: &F, log: &str)
where
    F: LineFormat,
    F::Record: Display,
{
    for record in parse_all(format, log) {
        println!("{record}");
    }
}

/// Prints every record, with the bound in its short form.
pub fn show_all_short<F: LineFormat<Record: Display>>(format: &F, log: &str) {
    show_all(format, log);
}

/// Lines with their numbers, counting from 1.
pub type NumberedLines<'a> = Vec<(usize, &'a str)>;

/// Finds the lines that contain `word`.
pub fn lines_with<'a>(log: &'a str, word: &str) -> NumberedLines<'a> {
    let mut found = Vec::new();
    for (index, line) in log.lines().enumerate() {
        if line.contains(word) {
            found.push((index + 1, line));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: &str = "120\n48\n-\n305";

    #[test]
    fn each_format_has_its_own_record_type() {
        let sizes: Vec<u64> = parse_all(&Sizes, SIZES);
        assert_eq!(sizes, [120, 48, 305]);
        let levels: Vec<String> = parse_all(&Levels, "INFO ready\n\nERROR disk full");
        assert_eq!(levels, ["INFO", "ERROR"]);
    }

    #[test]
    fn a_bound_can_name_the_record_type() {
        assert_eq!(total(&Sizes, SIZES), 473);
    }

    #[test]
    fn an_alias_is_the_same_type() {
        let found: Vec<(usize, &str)> = lines_with("one\ntwo\nnone", "one");
        assert_eq!(found, [(1, "one"), (3, "none")]);
    }

    #[test]
    fn two_aliases_for_one_type_can_be_mixed_up() {
        type LineIndex = usize;
        type ByteOffset = usize;

        fn line_at(log: &str, line: LineIndex) -> Option<&str> {
            log.lines().nth(line)
        }

        let offset: ByteOffset = 1;
        assert_eq!(line_at("one\ntwo", offset), Some("two"));
    }
}
