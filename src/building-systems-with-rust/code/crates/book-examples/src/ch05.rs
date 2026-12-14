//! Chapter 5: Structs, Enums and Pattern Matching.
//!
//! Every field needs a value:
//!
//! ```compile_fail,E0063
//! use book_examples::ch05::Rules;
//! let rules = Rules { min_length: 1, max_length: 80 };
//! ```
//!
//! A field can't be changed unless the whole variable is marked `mut`:
//!
//! ```compile_fail,E0594
//! use book_examples::ch05::Rules;
//! let rules = Rules { min_length: 1, max_length: 80, skip_comments: true };
//! rules.max_length = 120;
//! ```
//!
//! Two structs are different types, even if their fields match:
//!
//! ```compile_fail,E0308
//! use book_examples::ch05::{ByteOffset, line_at};
//! line_at("INFO started", ByteOffset(13));
//! ```
//!
//! A tuple struct doesn't inherit the abilities of the type inside it:
//!
//! ```compile_fail,E0369
//! use book_examples::ch05::LineIndex;
//! let next = LineIndex(1) + 1;
//! ```
//!
//! A struct can't hold a reference without a lifetime:
//!
//! ```compile_fail,E0106
//! struct Rules {
//!     comment_prefix: &str,
//! }
//! ```
//!
//! Update syntax moves a `String` out of the old value:
//!
//! ```compile_fail,E0382
//! #[derive(Debug)]
//! struct Rules {
//!     comment_prefix: String,
//!     max_length: usize,
//! }
//! let normal = Rules { comment_prefix: String::from("#"), max_length: 80 };
//! let wide = Rules { max_length: 200, ..normal };
//! println!("{normal:?}");
//! ```

pub mod absence;
pub mod events;
pub mod methods;
pub mod patterns;
pub mod states;

/// Which lines of a log to keep.
#[derive(Debug, Default, PartialEq)]
pub struct Rules {
    pub min_length: usize,
    pub max_length: usize,
    pub skip_comments: bool,
}

/// Says whether a line passes the rules.
pub fn keeps(rules: &Rules, line: &str) -> bool {
    if rules.skip_comments && line.starts_with('#') {
        return false;
    }
    line.len() >= rules.min_length && line.len() <= rules.max_length
}

/// Makes rules that limit only the longest line.
pub fn up_to(max_length: usize) -> Rules {
    Rules {
        min_length: 0,
        max_length,
        skip_comments: false,
    }
}

/// The position of a line in a text, counting from 0.
pub struct LineIndex(pub usize);

/// The position of a byte in a text, counting from 0.
pub struct ByteOffset(pub usize);

/// Returns one line of a log, or `None` if it has too few.
pub fn line_at(log: &str, line: LineIndex) -> Option<&str> {
    log.lines().nth(line.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normal() -> Rules {
        Rules {
            min_length: 1,
            max_length: 80,
            skip_comments: true,
        }
    }

    #[test]
    fn rules_choose_lines() {
        assert!(!keeps(&normal(), "# a comment"));
        assert!(keeps(&normal(), "INFO started"));
        assert!(!keeps(&normal(), ""));
    }

    #[test]
    fn a_field_can_change_if_the_variable_can() {
        let mut rules = normal();
        rules.max_length = 120;
        assert_eq!(rules.max_length, 120);
    }

    #[test]
    fn shorthand_uses_the_variable_with_the_same_name() {
        assert_eq!(up_to(80).max_length, 80);
    }

    #[test]
    fn update_syntax_copies_the_other_fields() {
        let normal = normal();
        let wide = Rules {
            max_length: 200,
            ..normal
        };
        assert_eq!((wide.min_length, wide.max_length), (1, 200));
        assert!(wide.skip_comments);
        assert_eq!(normal.max_length, 80);
    }

    #[test]
    fn derived_default_rejects_every_line_with_text() {
        let rules = Rules {
            skip_comments: true,
            ..Rules::default()
        };
        assert_eq!(rules.max_length, 0);
        assert!(!keeps(&rules, "INFO started"));
    }

    #[test]
    fn line_at_counts_from_zero() {
        let log = "INFO started\nERROR disk full";
        assert_eq!(line_at(log, LineIndex(1)), Some("ERROR disk full"));
        assert_eq!(line_at(log, LineIndex(2)), None);
    }

    #[test]
    fn wrapping_a_number_takes_no_extra_space() {
        assert_eq!(size_of::<LineIndex>(), size_of::<usize>());
    }
}
