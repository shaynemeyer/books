//! Section 11.6: a smart pointer of our own, with `Deref`, `DerefMut` and `Drop`.
//!
//! `drop` can't be called as a method:
//!
//! ```compile_fail,E0040
//! use book_examples::ch11::custom::Tracked;
//! let words = Tracked::new(vec![String::from("error")]);
//! words.drop();
//! ```
//!
//! `*` on a `Deref` type gives a place behind a reference, which can't be moved out of:
//!
//! ```compile_fail,E0507
//! use book_examples::ch11::custom::Tracked;
//! let words = Tracked::new(vec![String::from("error")]);
//! let inner: Vec<String> = *words;
//! ```
//!
//! And a field can't be moved out of a type that implements `Drop`:
//!
//! ```compile_fail,E0509
//! struct Tracked<T> {
//!     value: T,
//!     changed: bool,
//! }
//!
//! impl<T> Drop for Tracked<T> {
//!     fn drop(&mut self) {}
//! }
//!
//! impl<T> Tracked<T> {
//!     fn into_inner(this: Tracked<T>) -> T {
//!         this.value
//!     }
//! }
//! ```

use std::ops::{Deref, DerefMut};

/// Owns a value, and remembers whether it was changed.
pub struct Tracked<T> {
    value: T,
    changed: bool,
}

impl<T> Tracked<T> {
    /// Wraps a value that hasn't been changed yet.
    pub fn new(value: T) -> Tracked<T> {
        Tracked {
            value,
            changed: false,
        }
    }

    /// Says whether the value was borrowed mutably since it was last saved.
    pub fn is_changed(this: &Tracked<T>) -> bool {
        this.changed
    }

    /// Records that the changes were saved.
    pub fn mark_saved(this: &mut Tracked<T>) {
        this.changed = false;
    }
}

impl<T> Deref for Tracked<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> DerefMut for Tracked<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.changed = true;
        &mut self.value
    }
}

impl<T> Drop for Tracked<T> {
    fn drop(&mut self) {
        if self.changed {
            println!("dropping changes that were never saved");
        }
    }
}

/// Prints a list of words.
pub fn show(words: &[String]) -> String {
    format!("words: {}", words.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn reading_goes_through_deref() {
        let words = Tracked::new(vec![String::from("error")]);
        assert_eq!(words.len(), 1);
        assert_eq!(show(&words), "words: error");
        assert_eq!(*words, ["error"]);
        assert!(!Tracked::is_changed(&words));
    }

    #[test]
    fn changing_goes_through_deref_mut() {
        let mut words = Tracked::new(vec![String::from("error")]);
        words.push(String::from("timeout"));
        assert!(Tracked::is_changed(&words));
        assert_eq!(show(&words), "words: error, timeout");
        Tracked::mark_saved(&mut words);
        assert!(!Tracked::is_changed(&words));
    }

    #[test]
    fn a_mutable_borrow_counts_even_without_a_change() {
        let mut sorted = Tracked::new(vec![1, 2, 3]);
        sorted.sort();
        assert_eq!(*sorted, [1, 2, 3]);
        assert!(Tracked::is_changed(&sorted));
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn no_extra_cost_beyond_the_flag() {
        assert_eq!(size_of::<Tracked<u64>>(), 16);
        assert_eq!(
            size_of::<Tracked<Vec<String>>>(),
            size_of::<Vec<String>>() + size_of::<usize>()
        );
    }
}
