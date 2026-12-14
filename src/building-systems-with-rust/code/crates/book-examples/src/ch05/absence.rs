//! Section 5.4: `Option`, for a value that may be missing.
//!
//! An `Option<&str>` can't be used as if it were a `&str`:
//!
//! ```compile_fail,E0599
//! use book_examples::ch05::absence::first_error;
//! first_error("ERROR disk full").to_uppercase();
//! ```
//!
//! An `Option<usize>` isn't a number:
//!
//! ```compile_fail,E0369
//! let lines: Option<usize> = Some(5);
//! let next = lines + 1;
//! ```
//!
//! A value has to be wrapped in `Some` to be returned:
//!
//! ```compile_fail,E0308
//! fn first_line(log: &str) -> Option<&str> {
//!     if log.is_empty() {
//!         return None;
//!     }
//!     log
//! }
//! ```
//!
//! `?` needs a function that can return `None`:
//!
//! ```compile_fail,E0277
//! use book_examples::ch05::absence::first_error;
//! fn main() {
//!     let line = first_error("ERROR disk full")?;
//! }
//! ```
//!
//! `unwrap_or_default` takes the `Option` over, so a `String` inside it is moved:
//!
//! ```compile_fail,E0382
//! let name: Option<String> = None;
//! let shown = name.unwrap_or_default();
//! println!("{name:?}");
//! ```

/// Returns the first error in a log, if there is one.
#[expect(
    clippy::manual_find,
    reason = "the loop shows where Some and None come from"
)]
pub fn first_error(log: &str) -> Option<&str> {
    for line in log.lines() {
        if line.starts_with("ERROR") {
            return Some(line);
        }
    }
    None
}

/// Returns the text after the level in the first error.
pub fn first_message(log: &str) -> Option<&str> {
    let line = first_error(log)?;
    let (_, message) = line.split_once(' ')?;
    Some(message)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "INFO started\nERROR disk full";

    #[test]
    fn first_error_is_none_without_errors() {
        assert_eq!(first_error(LOG), Some("ERROR disk full"));
        assert_eq!(first_error("INFO started"), None);
    }

    #[test]
    fn find_does_the_same_as_the_loop() {
        let found = LOG.lines().find(|line| line.starts_with("ERROR"));
        assert_eq!(found, first_error(LOG));
    }

    #[test]
    fn question_mark_stops_at_the_first_none() {
        assert_eq!(first_message(LOG), Some("disk full"));
        assert_eq!(first_message("INFO started"), None);
        assert_eq!(first_message("ERROR"), None);
    }

    #[test]
    fn methods_handle_both_cases() {
        let found = first_error(LOG);
        let missing = first_error("");
        assert_eq!(found.unwrap_or("no errors"), "ERROR disk full");
        assert_eq!(missing.unwrap_or("no errors"), "no errors");
        assert_eq!(found.map(|line| line.len()), Some(15));
        assert_eq!(missing.map(|line| line.len()), None);
        assert_eq!(found.filter(|line| line.contains("timeout")), None);
        assert_eq!(missing.or(Some("INFO started")), Some("INFO started"));
        assert!(found.is_some() && missing.is_none());
    }

    #[test]
    #[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
    fn unwrap_panics_on_none() {
        first_error("INFO started").unwrap();
    }

    #[test]
    fn as_deref_borrows_the_text() {
        let name = Some(String::from("app.log"));
        assert_eq!(name.as_deref().unwrap_or("standard input"), "app.log");
        assert!(name.is_some());
    }

    #[test]
    fn an_optional_reference_takes_no_extra_space() {
        assert_eq!(size_of::<Option<&u64>>(), size_of::<&u64>());
        assert!(size_of::<Option<u64>>() > size_of::<u64>());
    }
}
