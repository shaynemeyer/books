//! Section 11.5: self-referential types, and `Pin`.
//!
//! A struct can't hold a reference into its own field:
//!
//! ```compile_fail,E0515
//! struct Entry<'a> {
//!     line: String,
//!     level: &'a str,
//! }
//!
//! fn parse<'a>(line: String) -> Entry<'a> {
//!     let level = line.split(':').next().unwrap_or("");
//!     Entry { line, level }
//! }
//! ```
//!
//! A method that takes `self: Pin<&Self>` can't be called on a plain value:
//!
//! ```compile_fail,E0599
//! use book_examples::ch11::pinning::Watched;
//! let watched = Watched::new();
//! watched.same_place();
//! ```
//!
//! A pinned value can't be moved out:
//!
//! ```compile_fail,E0507
//! use book_examples::ch11::pinning::Watched;
//! let pinned = Box::pin(Watched::new());
//! let out: Watched = *pinned;
//! ```
//!
//! Or swapped with another:
//!
//! ```compile_fail,E0596
//! use book_examples::ch11::pinning::Watched;
//! let mut first = Box::pin(Watched::new());
//! let mut second = Box::pin(Watched::new());
//! std::mem::swap(&mut *first, &mut *second);
//! ```
//!
//! Or given back as a box:
//!
//! ```compile_fail,E0277
//! use book_examples::ch11::pinning::Watched;
//! use std::pin::Pin;
//! let pinned = Box::pin(Watched::new());
//! let boxed = Pin::into_inner(pinned);
//! ```
//!
//! Even for an `Unpin` type, `*` can't move the value out of a `Pin`:
//!
//! ```compile_fail,E0507
//! let pinned = Box::pin(String::from("error"));
//! let out: String = *pinned;
//! ```
//!
//! And `Pin::new` only takes a pointer to an `Unpin` type:
//!
//! ```compile_fail,E0277
//! use book_examples::ch11::pinning::Watched;
//! use std::pin::Pin;
//! let mut watched = Watched::new();
//! let pinned = Pin::new(&mut watched);
//! ```

use std::cell::Cell;
use std::marker::PhantomPinned;
use std::ops::Range;
use std::pin::Pin;
use std::ptr;

/// A log line, and where its level is in it.
pub struct Entry {
    line: String,
    level: Range<usize>,
}

impl Entry {
    /// Splits off the level, the text before the first `:`.
    pub fn parse(line: String) -> Entry {
        let end = line.find(':').unwrap_or(0);
        Entry {
            line,
            level: 0..end,
        }
    }

    /// The level, such as `error`.
    pub fn level(&self) -> &str {
        &self.line[self.level.clone()]
    }
}

/// Remembers where it was first checked, without asking to be pinned.
pub struct Plain {
    first: Cell<Option<usize>>,
}

impl Plain {
    /// Makes a value that hasn't been checked yet.
    pub fn new() -> Plain {
        Plain {
            first: Cell::new(None),
        }
    }

    /// Says whether the value is where it was the first time this was called.
    pub fn same_place(&self) -> bool {
        check(&self.first, ptr::from_ref(self).addr())
    }
}

impl Default for Plain {
    fn default() -> Self {
        Plain::new()
    }
}

/// Remembers where it was first checked, and must be pinned to be checked.
pub struct Watched {
    first: Cell<Option<usize>>,
    _pinned: PhantomPinned,
}

impl Watched {
    /// Makes a value that hasn't been checked yet.
    pub fn new() -> Watched {
        Watched {
            first: Cell::new(None),
            _pinned: PhantomPinned,
        }
    }

    /// Says whether the value is where it was the first time this was called.
    pub fn same_place(self: Pin<&Self>) -> bool {
        check(&self.first, ptr::from_ref(self.get_ref()).addr())
    }
}

impl Default for Watched {
    fn default() -> Self {
        Watched::new()
    }
}

fn check(first: &Cell<Option<usize>>, here: usize) -> bool {
    match first.get() {
        None => {
            first.set(Some(here));
            true
        }
        Some(first) => first == here,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::pin::pin;

    #[test]
    fn a_range_moves_with_the_value() {
        let entries = vec![Entry::parse(String::from("error: disk full"))];
        let moved = entries;
        assert_eq!(moved[0].level(), "error");
        assert_eq!(Entry::parse(String::from("no level")).level(), "");
    }

    #[test]
    fn a_plain_value_moves() {
        let plain = Plain::new();
        assert!(plain.same_place());
        let boxed = Box::new(plain);
        assert!(!boxed.same_place());
    }

    #[test]
    fn a_pinned_box_keeps_its_value_in_place() {
        let pinned = Box::pin(Watched::new());
        assert!(pinned.as_ref().same_place());
        let moved = pinned;
        assert!(moved.as_ref().same_place());
        let mut list = vec![moved];
        assert!(list[0].as_ref().same_place());
        assert!(list.pop().unwrap().as_ref().same_place());
    }

    #[test]
    fn pin_on_the_stack() {
        let on_stack = pin!(Watched::new());
        assert!(on_stack.as_ref().same_place());
        assert!(on_stack.as_ref().same_place());
    }

    #[test]
    fn pin_changes_nothing_for_unpin_types() {
        let mut first = Box::pin(String::from("error"));
        let mut second = Box::pin(String::from("warning"));
        std::mem::swap(&mut *first, &mut *second);
        assert_eq!(*first, "warning");

        let mut text = String::from("error");
        let mut pinned = Pin::new(&mut text);
        pinned.push_str(": disk full");
        let plain: &mut String = Pin::get_mut(pinned);
        assert_eq!(std::mem::take(plain), "error: disk full");

        let pinned = Box::pin(String::from("error"));
        let out: String = *Pin::into_inner(pinned);
        assert_eq!(out, "error");
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn sizes_on_64_bit_targets() {
        use std::mem::size_of;
        assert_eq!(size_of::<Pin<Box<Watched>>>(), size_of::<Box<Watched>>());
        assert_eq!(size_of::<Pin<&mut String>>(), 8);
        assert_eq!(size_of::<Entry>(), 40);
        assert_eq!(size_of::<PhantomPinned>(), 0);
    }
}
