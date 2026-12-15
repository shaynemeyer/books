//! Section 10.4: the `Error` trait, sources and context.

use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;

use super::propagation::read_setting;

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
            Self::Read { path, .. } => write!(f, "can't read {path}"),
            Self::NotANumber { path, .. } => write!(f, "{path} should hold a number"),
        }
    }
}

impl Error for SettingError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Read { source, .. } => Some(source),
            Self::NotANumber { source, .. } => Some(source),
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

/// Writes an error and its causes on one line, separated by colons.
pub fn report(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(error) = cause {
        text += &format!(": {error}");
        cause = error.source();
    }
    text
}

/// Reads the number of retries, and the seconds to wait between them.
pub fn settings(retries_path: &str, wait_path: &str) -> Result<(u32, u32), Box<dyn Error>> {
    let count = retries(retries_path)?;
    let wait: u32 = fs::read_to_string(wait_path)?.trim().parse()?;
    if wait == 0 {
        return Err("the wait can't be 0 seconds".into());
    }
    Ok((count, wait))
}

/// Whether an error from `settings` means that the file holds no number.
pub fn no_number(error: &(dyn Error + 'static)) -> bool {
    matches!(
        error.downcast_ref::<SettingError>(),
        Some(SettingError::NotANumber { .. })
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn setting(name: &str, text: &str) -> String {
        let path: PathBuf = std::env::temp_dir().join(name);
        fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    }

    #[test]
    fn display_leaves_the_cause_to_source() {
        let path = setting("book-examples-sources-five.txt", "five");
        let error = retries(&path).unwrap_err();
        assert_eq!(error.to_string(), format!("{path} should hold a number"));
        let source = error.source().unwrap();
        assert_eq!(source.to_string(), "invalid digit found in string");
        assert!(source.source().is_none());
    }

    #[test]
    fn report_follows_the_chain() {
        let path = setting("book-examples-sources-word.txt", "five");
        let error = retries(&path).unwrap_err();
        assert_eq!(
            report(&error),
            format!("{path} should hold a number: invalid digit found in string")
        );
        let error = retries(env!("CARGO_MANIFEST_DIR")).unwrap_err();
        let expected = format!("can't read {}: ", env!("CARGO_MANIFEST_DIR"));
        assert!(report(&error).starts_with(&expected));
    }

    #[test]
    fn any_error_fits_in_a_box() {
        let retries = setting("book-examples-sources-r.txt", "5");
        let wait = setting("book-examples-sources-w.txt", "2\n");
        assert_eq!(settings(&retries, &wait).unwrap(), (5, 2));

        let error = settings(&retries, "no such folder/wait.txt").unwrap_err();
        assert!(error.is::<io::Error>());

        let bad = setting("book-examples-sources-bad.txt", "two");
        let error = settings(&retries, &bad).unwrap_err();
        assert!(error.is::<ParseIntError>());
        assert!(!no_number(error.as_ref()));

        let zero = setting("book-examples-sources-zero.txt", "0");
        let error = settings(&retries, &zero).unwrap_err();
        assert_eq!(error.to_string(), "the wait can't be 0 seconds");
    }

    #[test]
    fn downcasting_gets_the_type_back() {
        let wait = setting("book-examples-sources-w2.txt", "2");
        let error = settings(&setting("book-examples-sources-r2.txt", "x"), &wait).unwrap_err();
        assert!(no_number(error.as_ref()));
        assert!(error.downcast_ref::<io::Error>().is_none());
        assert!(
            report(error.as_ref()).ends_with("should hold a number: invalid digit found in string")
        );
    }
}
