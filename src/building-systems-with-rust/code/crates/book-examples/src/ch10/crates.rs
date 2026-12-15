//! Section 10.5: thiserror and anyhow.

use std::fs;
use std::io;
use std::num::ParseIntError;

use anyhow::{Context, bail};
use thiserror::Error;

use super::propagation::read_setting;

/// What can go wrong when reading the number of retries.
#[derive(Debug, Error)]
pub enum SettingError {
    /// The file exists, but can't be read.
    #[error("can't read {path}")]
    Read { path: String, source: io::Error },
    /// The file doesn't hold a number.
    #[error("{path} should hold a number")]
    NotANumber { path: String, source: ParseIntError },
}

/// The version from 10.3 that converts with `From`, written with `#[from]`.
#[derive(Debug, Error)]
pub enum PlainError {
    /// The file exists, but can't be read.
    #[error("can't read the setting")]
    Read(#[from] io::Error),
    /// The file doesn't hold a number.
    #[error("the setting should hold a number")]
    NotANumber(#[from] ParseIntError),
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

/// Reads the number of retries with `From`, so the path is lost.
pub fn plain_retries(path: &str) -> Result<u32, PlainError> {
    let text = read_setting(path)?;
    Ok(text.trim().parse()?)
}

/// Reads the number of retries, and the seconds to wait between them.
pub fn settings(retries_path: &str, wait_path: &str) -> anyhow::Result<(u32, u32)> {
    let count = retries(retries_path)?;
    let text = fs::read_to_string(wait_path).with_context(|| format!("can't read {wait_path}"))?;
    let wait: u32 = text
        .trim()
        .parse()
        .with_context(|| format!("{wait_path} should hold a number, not {text:?}"))?;
    if wait == 0 {
        bail!("the wait can't be 0 seconds");
    }
    Ok((count, wait))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as _;

    fn setting(name: &str, text: &str) -> String {
        let path = std::env::temp_dir().join(name);
        fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    }

    #[test]
    fn the_derive_writes_display_and_source() {
        let path = setting("book-examples-crates-five.txt", "five");
        let error = retries(&path).unwrap_err();
        assert_eq!(error.to_string(), format!("{path} should hold a number"));
        assert_eq!(
            error.source().unwrap().to_string(),
            "invalid digit found in string"
        );
        assert_eq!(
            super::super::sources::report(&error),
            format!("{path} should hold a number: invalid digit found in string")
        );
    }

    #[test]
    fn from_converts_and_is_the_source() {
        let path = setting("book-examples-crates-plain.txt", "x");
        let error = plain_retries(&path).unwrap_err();
        assert!(matches!(error, PlainError::NotANumber(_)));
        assert!(error.source().is_some());
        assert!(matches!(
            plain_retries(env!("CARGO_MANIFEST_DIR")),
            Err(PlainError::Read(_))
        ));
    }

    #[test]
    fn anyhow_formats() {
        let retries = setting("book-examples-crates-r.txt", "5");
        let wait = setting("book-examples-crates-w.txt", "two\n");
        let error = settings(&retries, &wait).unwrap_err();
        let top = format!("{wait} should hold a number, not \"two\\n\"");
        assert_eq!(format!("{error}"), top);
        assert_eq!(
            format!("{error:#}"),
            format!("{top}: invalid digit found in string")
        );
        assert!(format!("{error:?}").contains("Caused by:\n    invalid digit found in string"));
        assert_eq!(error.chain().count(), 2);
        assert!(error.root_cause().is::<ParseIntError>());
    }

    #[test]
    fn anyhow_keeps_the_type_for_downcasting() {
        let retries = setting("book-examples-crates-r2.txt", "x");
        let wait = setting("book-examples-crates-w2.txt", "2");
        let error = settings(&retries, &wait).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<SettingError>(),
            Some(SettingError::NotANumber { .. })
        ));
    }

    #[test]
    fn bail_and_success() {
        let retries = setting("book-examples-crates-r3.txt", "4");
        let zero = setting("book-examples-crates-zero.txt", "0");
        let error = settings(&retries, &zero).unwrap_err();
        assert_eq!(error.to_string(), "the wait can't be 0 seconds");
        assert_eq!(error.chain().count(), 1);
        let two = setting("book-examples-crates-two.txt", "2");
        assert_eq!(settings(&retries, &two).unwrap(), (4, 2));
    }

    #[test]
    fn a_missing_wait_file_says_which() {
        let retries = setting("book-examples-crates-r4.txt", "4");
        let error = settings(&retries, "no such folder/wait.txt").unwrap_err();
        assert_eq!(error.to_string(), "can't read no such folder/wait.txt");
        assert!(error.root_cause().is::<io::Error>());
    }
}
