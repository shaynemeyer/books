//! Chapter 3: Modules, Crates and Visibility.
//!
//! Another crate can call a public function in a public module:
//!
//! ```
//! assert_eq!(book_examples::ch03::stats::summary("one\ntwo"), "2 lines");
//! ```
//!
//! It can't call a private one:
//!
//! ```compile_fail,E0603
//! book_examples::ch03::stats::count_lines("one\ntwo");
//! ```
//!
//! `crate` means the crate being compiled, so it doesn't reach a library's modules:
//!
//! ```compile_fail,E0433
//! crate::ch03::stats::summary("one\ntwo");
//! ```
//!
//! Types declared in two places are different types, even if their code is identical:
//!
//! ```compile_fail,E0308
//! mod library {
//!     pub struct Counts;
//!     pub fn report(_counts: &Counts) {}
//! }
//! mod program {
//!     pub struct Counts;
//! }
//! library::report(&program::Counts);
//! ```
//!
//! A `pub(crate)` module is private to other crates, even if its contents are public:
//!
//! ```compile_fail,E0603
//! book_examples::ch03::stats_in_files::words::count("one\ntwo");
//! ```
//!
//! Other code can read a public field, and call a public method:
//!
//! ```
//! let counts = book_examples::ch03::counts::count("one\ntwo");
//! assert_eq!((counts.lines, counts.words()), (2, 2));
//! ```
//!
//! It can't read a private field:
//!
//! ```compile_fail,E0616
//! let counts = book_examples::ch03::counts::count("one\ntwo");
//! println!("{}", counts.words);
//! ```
//!
//! Nor can it build a struct that has one:
//!
//! ```compile_fail,E0451
//! book_examples::ch03::counts::Counts { lines: 2, words: 2 };
//! ```
//!
//! A child module doesn't inherit its parent's `use` lines:
//!
//! ```compile_fail,E0433
//! mod report {
//!     use std::collections::HashMap;
//!     mod tests {
//!         fn counts() {
//!             HashMap::<u32, u32>::new();
//!         }
//!     }
//! }
//! ```
//!
//! One module can't have two names that are the same:
//!
//! ```compile_fail,E0252
//! use std::fmt::Result;
//! use std::io::Result;
//! ```
//!
//! A method from a trait needs the trait in scope:
//!
//! ```compile_fail,E0599
//! std::io::stdout().write_all(b"hi").unwrap();
//! ```
//!
//! `pub use` gives a public item a second path, even if its module is private:
//!
//! ```
//! assert_eq!(book_examples::ch03::facade::summary("one\ntwo"), "2 lines");
//! ```
//!
//! The path through the private module still doesn't work:
//!
//! ```compile_fail,E0603
//! book_examples::ch03::facade::stats::summary("one\ntwo");
//! ```
//!
//! A struct can't be printed for debugging until it implements `Debug`:
//!
//! ```compile_fail,E0277
//! struct Counts {
//!     lines: usize,
//! }
//! println!("{:?}", Counts { lines: 2 });
//! ```
//!
//! A type can derive a trait only if its fields have that trait too:
//!
//! ```compile_fail,E0277
//! struct Source;
//!
//! #[derive(Debug)]
//! struct Report {
//!     source: Source,
//! }
//! ```
//!
//! `cfg!` doesn't remove code, so both branches must compile on every platform:
//!
//! ```compile_fail,E0425
//! #[cfg(false)]
//! fn only_elsewhere() {}
//!
//! if cfg!(false) {
//!     only_elsewhere();
//! }
//! ```

pub mod derived;
pub mod platform;
pub mod report;
pub mod stats_in_files;

/// A public struct with one public field and one private one.
pub mod counts {
    /// How much text there is.
    pub struct Counts {
        /// The number of lines.
        pub lines: usize,
        words: usize,
    }

    impl Counts {
        /// Returns the number of words.
        pub fn words(&self) -> usize {
            self.words
        }
    }

    /// Counts the lines and words in a text.
    pub fn count(text: &str) -> Counts {
        Counts {
            lines: text.lines().count(),
            words: text.split_whitespace().count(),
        }
    }
}

/// A module with one public function and one private one.
pub mod stats {
    /// Describes a text in a few words.
    pub fn summary(text: &str) -> String {
        format!("{} lines", count_lines(text))
    }

    fn count_lines(text: &str) -> usize {
        text.lines().count()
    }
}

/// A module that hides how it is divided and re-exports what it offers.
pub mod facade {
    mod stats {
        /// Describes a text in a few words.
        pub fn summary(text: &str) -> String {
            format!("{} lines", text.lines().count())
        }
    }

    pub use stats::summary;
}

/// Uses `odd`, which uses this module in turn.
pub mod even {
    /// Says whether a number is even.
    pub fn is_even(n: u32) -> bool {
        n == 0 || super::odd::is_odd(n - 1)
    }
}

/// Uses `even`, which uses this module in turn.
pub mod odd {
    /// Says whether a number is odd.
    pub fn is_odd(n: u32) -> bool {
        n != 0 && super::even::is_even(n - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn child_module_is_loaded_from_its_own_file() {
        assert_eq!(stats_in_files::summary("one\ntwo"), "2 lines, 2 words");
    }

    #[test]
    fn pub_crate_module_is_usable_elsewhere_in_the_crate() {
        assert_eq!(report::title("one\ntwo"), "Report on 2 words");
    }

    #[test]
    fn modules_can_use_each_other() {
        assert!(even::is_even(10));
        assert!(odd::is_odd(7));
    }
}
