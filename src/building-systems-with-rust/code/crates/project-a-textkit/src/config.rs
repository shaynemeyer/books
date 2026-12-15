//! The settings for one run of `textkit`.

use std::path::PathBuf;

use crate::error::Error;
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

    /// Reads the input, from the file or from standard input.
    pub fn read(&self) -> Result<String, Error> {
        self.source().read().map_err(|source| match &self.file {
            Some(path) => Error::Read {
                path: path.clone(),
                source,
            },
            None => Error::StandardInput(source),
        })
    }
}
