//! Section 6.1: when a value is dropped.
//!
//! A variable can't be used after its scope ends:
//!
//! ```compile_fail,E0425
//! {
//!     let name = String::from("app.log");
//!     println!("{name}");
//! }
//! println!("{name}");
//! ```
//!
//! A value can't be used after it has been passed to `drop`:
//!
//! ```compile_fail,E0382
//! let name = String::from("app.log");
//! drop(name);
//! println!("{name}");
//! ```

use std::cell::RefCell;

/// A list of what has happened, in order.
pub type Log = RefCell<Vec<String>>;

/// A note that records when it is dropped. The book's version prints instead.
pub struct Note<'a> {
    text: String,
    log: &'a Log,
}

impl<'a> Note<'a> {
    /// Makes a note that reports to `log`.
    pub fn new(text: &str, log: &'a Log) -> Self {
        Self {
            text: String::from(text),
            log,
        }
    }
}

impl Drop for Note<'_> {
    fn drop(&mut self) {
        self.log
            .borrow_mut()
            .push(format!("dropping {}", self.text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn say(log: &Log, text: &str) {
        log.borrow_mut().push(String::from(text));
    }

    #[test]
    fn values_are_dropped_in_reverse_at_the_end_of_their_scope() {
        let log = Log::default();
        {
            let _first = Note::new("first", &log);
            let _second = Note::new("second", &log);
            {
                let _inner = Note::new("inner", &log);
                say(&log, "end of the block");
            }
            say(&log, "end of main");
        }
        assert_eq!(
            log.into_inner(),
            [
                "end of the block",
                "dropping inner",
                "end of main",
                "dropping second",
                "dropping first"
            ]
        );
    }

    #[test]
    fn a_new_value_drops_the_old_one() {
        let log = Log::default();
        let mut note = Note::new("old", &log);
        assert_eq!(note.text, "old");
        note = Note::new("new", &log);
        assert_eq!(*log.borrow(), ["dropping old"]);
        drop(note);
        assert_eq!(*log.borrow(), ["dropping old", "dropping new"]);
    }

    #[test]
    fn fields_are_dropped_in_order() {
        struct Pair<'a> {
            _one: Note<'a>,
            _two: Note<'a>,
        }
        let log = Log::default();
        drop(Pair {
            _one: Note::new("one", &log),
            _two: Note::new("two", &log),
        });
        assert_eq!(*log.borrow(), ["dropping one", "dropping two"]);
    }

    #[test]
    fn an_underscore_does_not_keep_the_value() {
        let log = Log::default();
        let _ = Note::new("gone", &log);
        let _kept = Note::new("kept", &log);
        assert_eq!(*log.borrow(), ["dropping gone"]);
    }

    #[test]
    fn a_string_is_three_numbers() {
        assert_eq!(size_of::<String>(), 3 * size_of::<usize>());
    }
}
