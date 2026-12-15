//! Section 10.3: designing custom error types.
//!
//! An `io::Error` can't be compared, so neither can an enum that holds one:
//!
//! ```compile_fail,E0369
//! #[derive(Debug, PartialEq)]
//! enum SettingError {
//!     Read(std::io::Error),
//! }
//! ```
//!
//! Without `Display`, `{error}` doesn't compile:
//!
//! ```compile_fail,E0277
//! use book_examples::ch10::custom::plain::SettingError;
//! fn show(error: SettingError) {
//!     println!("{error}");
//! }
//! ```
//!
//! A `match` that forgets a variant doesn't compile either:
//!
//! ```compile_fail,E0004
//! use book_examples::ch10::custom::plain::{SettingError, retries};
//! match retries("retries.txt") {
//!     Ok(count) => println!("{count} retries"),
//!     Err(SettingError::Read(error)) => println!("{error}"),
//! }
//! ```

use std::fmt;
use std::io;
use std::num::ParseIntError;

use super::propagation::read_setting;

/// The first version: one variant for each cause, and `From` for `?`.
pub mod plain {
    use std::io;
    use std::num::ParseIntError;

    use super::read_setting;

    /// What can go wrong when reading the number of retries.
    #[derive(Debug)]
    pub enum SettingError {
        /// The file exists, but can't be read.
        Read(io::Error),
        /// The file doesn't hold a number.
        NotANumber(ParseIntError),
    }

    impl From<io::Error> for SettingError {
        fn from(error: io::Error) -> Self {
            SettingError::Read(error)
        }
    }

    impl From<ParseIntError> for SettingError {
        fn from(error: ParseIntError) -> Self {
            SettingError::NotANumber(error)
        }
    }

    /// Reads the number of retries, which is 3 if there's no file.
    pub fn retries(path: &str) -> Result<u32, SettingError> {
        let text = read_setting(path)?;
        let count = text.trim().parse()?;
        Ok(count)
    }
}

/// What can go wrong when reading the number of retries.
#[derive(Debug)]
pub enum SettingError {
    /// The file exists, but can't be read.
    Read { path: String, source: io::Error },
    /// The file doesn't hold a number.
    NotANumber { path: String, source: ParseIntError },
}

impl fmt::Display for SettingError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Read { path, source } => write!(f, "can't read {path}: {source}"),
            Self::NotANumber { path, source } => {
                write!(f, "{path} should hold a number: {source}")
            }
        }
    }
}

/// Reads the number of retries, which is 3 if there's no file.
pub fn retries(path: &str) -> Result<u32, SettingError> {
    let text = read_setting(path).map_err(|source| SettingError::Read {
        path: path.to_string(),
        source,
    })?;
    text.trim()
        .parse()
        .map_err(|source| SettingError::NotANumber {
            path: path.to_string(),
            source,
        })
}

/// What `main` does with the result: the number, or the exit code to end with.
pub fn decide(result: Result<u32, SettingError>) -> Result<u32, u8> {
    match result {
        Ok(count) => Ok(count),
        Err(SettingError::NotANumber { .. }) => Ok(3),
        Err(SettingError::Read { .. }) => Err(1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn setting(name: &str, text: &str) -> PathBuf {
        let path = std::env::temp_dir().join(name);
        fs::write(&path, text).unwrap();
        path
    }

    #[test]
    fn question_marks_convert_with_from() {
        let path = setting("book-examples-custom-plain.txt", "five");
        let error = plain::retries(path.to_str().unwrap()).unwrap_err();
        assert!(matches!(error, plain::SettingError::NotANumber(_)));
        assert_eq!(
            format!("{error:?}"),
            "NotANumber(ParseIntError { kind: InvalidDigit })"
        );
        let error = plain::retries(env!("CARGO_MANIFEST_DIR")).unwrap_err();
        assert!(matches!(error, plain::SettingError::Read(_)));
    }

    #[test]
    fn each_variant_has_its_message() {
        let path = setting("book-examples-custom-five.txt", "five");
        let path = path.to_str().unwrap();
        let error = retries(path).unwrap_err();
        assert!(matches!(error, SettingError::NotANumber { .. }));
        assert_eq!(
            error.to_string(),
            format!("{path} should hold a number: invalid digit found in string")
        );
        let error = retries(env!("CARGO_MANIFEST_DIR")).unwrap_err();
        assert!(
            matches!(&error, SettingError::Read { path, .. } if path == env!("CARGO_MANIFEST_DIR"))
        );
        assert!(error.to_string().starts_with("can't read "));
    }

    #[test]
    fn main_can_tell_them_apart() {
        let path = setting("book-examples-custom-word.txt", "five");
        assert_eq!(decide(retries(path.to_str().unwrap())), Ok(3));
        assert_eq!(decide(retries(env!("CARGO_MANIFEST_DIR"))), Err(1));
        assert_eq!(decide(retries("no such folder/retries.txt")), Ok(3));
        let path = setting("book-examples-custom-seven.txt", "7");
        assert_eq!(decide(retries(path.to_str().unwrap())), Ok(7));
    }

    /// The sizes may differ on other platforms and in other versions of Rust.
    #[test]
    #[cfg(target_pointer_width = "64")]
    fn sizes() {
        assert_eq!(size_of::<io::Error>(), 8);
        assert_eq!(size_of::<ParseIntError>(), 1);
        assert_eq!(size_of::<SettingError>(), 40);
        assert_eq!(size_of::<Result<u32, SettingError>>(), 40);
    }
}
