//! Section 11.3: interior mutability with `Cell`, `RefCell` and `OnceCell`.
//!
//! A plain field can't change through `&self`:
//!
//! ```compile_fail,E0594
//! struct Counted {
//!     hits: u32,
//! }
//!
//! impl Counted {
//!     fn hit(&self) {
//!         self.hits += 1;
//!     }
//! }
//! ```
//!
//! `Cell::get` needs a type that can be copied:
//!
//! ```compile_fail,E0599
//! use std::cell::Cell;
//! let name = Cell::new(String::from("error"));
//! let copy = name.get();
//! ```

use super::shared::Filter;
use std::cell::{Cell, OnceCell, RefCell};

/// Describes a filter in words, such as `error and not timeout`.
pub fn describe(filter: &Filter) -> String {
    match filter {
        Filter::Word(word) => word.clone(),
        Filter::Not(inner) => format!("not {}", describe(inner)),
        Filter::And(left, right) => format!("{} and {}", describe(left), describe(right)),
    }
}

/// A filter that counts the lines it lets through, and keeps a few of them.
pub struct Counted {
    filter: Filter,
    hits: Cell<u32>,
    examples: RefCell<Vec<String>>,
    label: OnceCell<String>,
}

impl Counted {
    /// Wraps a filter, with no hits yet.
    pub fn new(filter: Filter) -> Counted {
        Counted {
            filter,
            hits: Cell::new(0),
            examples: RefCell::new(Vec::new()),
            label: OnceCell::new(),
        }
    }

    /// Says whether `line` passes, and counts it if it does.
    ///
    /// # Panics
    ///
    /// Panics if the examples are borrowed at the time.
    pub fn matches(&self, line: &str) -> bool {
        let passed = self.filter.matches(line);
        if passed {
            self.hits.set(self.hits.get() + 1);
            let mut examples = self.examples.borrow_mut();
            if examples.len() < 2 {
                examples.push(String::from(line));
            }
        }
        passed
    }

    /// The number of lines that passed so far.
    pub fn hits(&self) -> u32 {
        self.hits.get()
    }

    /// The first two lines that passed.
    pub fn examples(&self) -> &RefCell<Vec<String>> {
        &self.examples
    }

    /// Describes the filter, working it out only the first time.
    pub fn label(&self) -> &str {
        self.label.get_or_init(|| describe(&self.filter))
    }
}

#[cfg(test)]
mod tests {
    use super::super::shared::word;
    use super::*;
    use std::mem::size_of;
    use std::rc::Rc;

    fn errors() -> Rc<Counted> {
        Rc::new(Counted::new(Filter::And(
            word("error"),
            Rc::new(Filter::Not(word("timeout"))),
        )))
    }

    const LINES: [&str; 4] = [
        "error: disk full",
        "error: timeout",
        "error: out of memory",
        "error: no route",
    ];

    #[test]
    fn every_owner_counts_into_the_same_cell() {
        let errors = errors();
        let alerts = Rc::clone(&errors);
        for line in LINES {
            alerts.matches(line);
        }
        assert_eq!(errors.hits(), 3);
        assert_eq!(
            *errors.examples().borrow(),
            ["error: disk full", "error: out of memory"]
        );
        assert_eq!(errors.label(), "error and not timeout");
    }

    #[test]
    #[should_panic(expected = "RefCell already borrowed")]
    fn matching_while_the_examples_are_borrowed_panics() {
        let errors = errors();
        errors.matches("error: disk full");
        for line in errors.examples().borrow().iter() {
            errors.matches(line);
        }
    }

    #[test]
    fn copying_the_examples_first_works() {
        let errors = errors();
        errors.matches("error: disk full");
        let examples = errors.examples().borrow().clone();
        for line in &examples {
            assert!(errors.matches(line));
        }
        assert_eq!(errors.hits(), 2);
    }

    #[test]
    fn try_borrow_mut_reports_instead_of_panicking() {
        let notes = RefCell::new(vec![1]);
        let reader = notes.borrow();
        assert!(notes.try_borrow_mut().is_err());
        drop(reader);
        notes.try_borrow_mut().unwrap().push(2);
        assert_eq!(*notes.borrow(), [1, 2]);
    }

    #[test]
    fn cell_moves_values_in_and_out() {
        let name = Cell::new(String::from("error"));
        assert_eq!(name.replace(String::from("warning")), "error");
        assert_eq!(name.take(), "warning");
        assert_eq!(name.into_inner(), "");
    }

    #[test]
    fn the_label_is_worked_out_once() {
        let errors = errors();
        let first: *const str = errors.label();
        let second: *const str = errors.label();
        assert!(std::ptr::eq(first, second));
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn sizes_on_64_bit_targets() {
        assert_eq!(size_of::<Cell<u32>>(), 4);
        assert_eq!(size_of::<Vec<String>>(), 24);
        assert_eq!(size_of::<RefCell<Vec<String>>>(), 32);
    }
}
