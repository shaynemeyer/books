//! The settings for one run of `textkit`.

use std::path::PathBuf;

use crate::source::{Source, StandardInput};

/// What the user asked for.
///
/// ```
/// assert_eq!(textkit::Config::default().file, None);
/// ```
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Config {
    /// The file to read, or `None` for standard input.
    pub file: Option<PathBuf>,
}

impl Config {
    /// Returns the place to read the input from.
    pub fn source(&self) -> &dyn Source {
        match &self.file {
            Some(path) => path,
            None => &StandardInput,
        }
    }
}
