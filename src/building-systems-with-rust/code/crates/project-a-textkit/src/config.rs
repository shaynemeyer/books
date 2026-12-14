//! The settings for one run of `textkit`.

use std::path::PathBuf;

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
