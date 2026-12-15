//! Section 11.2: shared ownership with `Rc`.
//!
//! A value in an `Rc` can't be changed through it:
//!
//! ```compile_fail,E0596
//! use std::rc::Rc;
//! let shared = Rc::new(String::from("error"));
//! shared.push_str(": disk full");
//! ```
//!
//! And an `Rc` can't go to another thread:
//!
//! ```compile_fail,E0277
//! use book_examples::ch11::shared::{Filter, word};
//! let warnings = Filter::And(word("warning"), word("timeout"));
//! std::thread::spawn(move || warnings.matches("warning: disk full"));
//! ```

use std::rc::Rc;

/// A test that a log line passes or fails, whose parts can be shared.
pub enum Filter {
    Word(String),
    Not(Rc<Filter>),
    And(Rc<Filter>, Rc<Filter>),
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

/// Makes a shared filter for one word.
pub fn word(text: &str) -> Rc<Filter> {
    Rc::new(Filter::Word(String::from(text)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn two_filters_share_a_part() {
        let no_timeouts = Rc::new(Filter::Not(word("timeout")));
        assert_eq!(Rc::strong_count(&no_timeouts), 1);

        let errors = Filter::And(word("error"), Rc::clone(&no_timeouts));
        let warnings = Filter::And(word("warning"), Rc::clone(&no_timeouts));
        assert_eq!(Rc::strong_count(&no_timeouts), 3);

        assert!(errors.matches("error: disk full"));
        assert!(!warnings.matches("error: disk full"));
        assert!(!errors.matches("warning: timeout after 30 s"));
        assert!(!warnings.matches("warning: timeout after 30 s"));

        drop(errors);
        assert_eq!(Rc::strong_count(&no_timeouts), 2);
    }

    #[test]
    fn get_mut_and_make_mut() {
        let mut level = Rc::new(String::from("error"));
        Rc::get_mut(&mut level).unwrap().push_str(": disk");
        let other = Rc::clone(&level);
        assert!(Rc::get_mut(&mut level).is_none());
        Rc::make_mut(&mut level).push_str(" full");
        assert_eq!(*level, "error: disk full");
        assert_eq!(*other, "error: disk");
        assert!(!Rc::ptr_eq(&level, &other));
    }

    #[test]
    fn the_value_is_dropped_with_the_last_owner() {
        let first = Rc::new(String::from("error"));
        let second = Rc::clone(&first);
        drop(first);
        assert_eq!(Rc::try_unwrap(second).unwrap(), "error");
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn an_rc_is_one_address() {
        assert_eq!(size_of::<Rc<Filter>>(), 8);
        let text: Rc<str> = Rc::from("timeout");
        assert_eq!(size_of_val(&text), 16);
        assert_eq!(&*Rc::clone(&text), "timeout");
    }
}
