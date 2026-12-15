//! Section 10.2: `Result`, the `?` operator and error propagation.
//!
//! `?` can't turn a `ParseIntError` into an `io::Error`:
//!
//! ```compile_fail,E0277
//! use std::io;
//! fn retries(text: &str) -> io::Result<u32> {
//!     let count = text.trim().parse()?;
//!     Ok(count)
//! }
//! ```
//!
//! Nor an `Option` into a `Result`:
//!
//! ```compile_fail,E0277
//! fn first_number(text: &str) -> Result<u32, String> {
//!     let word = text.split_whitespace().next()?;
//!     word.parse().map_err(|error| format!("{error}"))
//! }
//! ```
//!
//! An ignored `Result` is a warning, which this crate turns into an error:
//!
//! ```compile_fail
//! #![deny(unused_must_use)]
//! std::fs::remove_file("old.log");
//! ```

use std::fs;
use std::io::{self, ErrorKind};

/// Reads the number of retries, which is 3 if there's no file.
pub fn retries(path: &str) -> Result<u32, String> {
    let text = read_setting(path).map_err(|error| format!("can't read {path}: {error}"))?;
    let count = text
        .trim()
        .parse()
        .map_err(|error| format!("{path} should hold a number: {error}"))?;
    Ok(count)
}

/// Reads the setting, which is 3 if there's no file.
pub fn read_setting(path: &str) -> io::Result<String> {
    match fs::read_to_string(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::from("3")),
        other => other,
    }
}

/// Reads the first number in a text.
pub fn first_number(text: &str) -> Result<u32, String> {
    let word = text.split_whitespace().next().ok_or("the text is empty")?;
    word.parse().map_err(|error| format!("{word}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn setting(name: &str, text: &str) -> PathBuf {
        let path = std::env::temp_dir().join(name);
        fs::write(&path, text).unwrap();
        path
    }

    #[test]
    fn a_missing_file_means_three() {
        assert_eq!(retries("no such folder/retries.txt"), Ok(3));
    }

    #[test]
    fn a_number_is_read() -> Result<(), String> {
        let path = setting("book-examples-retries-7.txt", "7\n");
        assert_eq!(retries(path.to_str().unwrap())?, 7);
        Ok(())
    }

    #[test]
    fn a_word_is_refused_with_the_reason() {
        let path = setting("book-examples-retries-five.txt", "five\n");
        let error = retries(path.to_str().unwrap()).unwrap_err();
        assert!(error.ends_with("should hold a number: invalid digit found in string"));
    }

    #[test]
    fn a_folder_says_what_was_being_read() {
        let error = retries(env!("CARGO_MANIFEST_DIR")).unwrap_err();
        assert!(error.starts_with("can't read "));
    }

    #[test]
    fn an_empty_file_is_not_a_number() {
        let path = setting("book-examples-retries-empty.txt", "");
        let error = retries(path.to_str().unwrap()).unwrap_err();
        assert!(error.ends_with("cannot parse integer from empty string"));
    }

    #[test]
    fn ok_or_turns_none_into_an_error() {
        assert_eq!(first_number("12 48"), Ok(12));
        assert_eq!(first_number("  "), Err(String::from("the text is empty")));
        assert_eq!(
            first_number("x1"),
            Err(String::from("x1: invalid digit found in string"))
        );
    }

    #[test]
    fn methods_on_result() {
        let good: Result<u32, String> = Ok(4);
        let bad: Result<u32, String> = Err(String::from("no"));
        assert_eq!(good.clone().map(|n| n * 2), Ok(8));
        assert_eq!(bad.clone().map_err(|e| e.len()), Err(2));
        assert_eq!(bad.clone().unwrap_or(3), 3);
        assert_eq!(bad.clone().unwrap_or_else(|e| e.len() as u32), 2);
        assert_eq!(good.clone().ok(), Some(4));
        assert_eq!(bad.clone().ok(), None);
        assert_eq!(
            good.and_then(|n| n.checked_sub(5).ok_or(String::from("too small"))),
            Err(String::from("too small"))
        );
        assert!(bad.is_err());
    }
}
