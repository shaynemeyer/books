//! What can go wrong in a run of `textkit`.

use std::io;
use std::num::ParseIntError;
use std::path::PathBuf;

/// An error that stops `textkit`.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The arguments don't make sense.
    #[error("the arguments don't make sense")]
    Usage,
    /// There's no format with this name.
    #[error("there's no format called {name:?}")]
    UnknownFormat {
        /// The name that the user typed.
        name: String,
    },
    /// The number after `--top` isn't a whole number.
    #[error("--top should be followed by a whole number, not {value:?}")]
    Top {
        /// What the user typed after `--top`.
        value: String,
        /// Why it isn't a number.
        source: ParseIntError,
    },
    /// The file can't be read.
    #[error("can't read {}", path.display())]
    Read {
        /// The file.
        path: PathBuf,
        /// Why it can't be read.
        source: io::Error,
    },
    /// Standard input can't be read.
    #[error("can't read standard input")]
    StandardInput(#[source] io::Error),
    /// The result can't be written to standard output.
    #[error("can't write the result")]
    Write(#[source] io::Error),
    /// The terminal can't be set up or used for the screen.
    #[error("can't use the terminal")]
    Terminal(#[source] io::Error),
}

impl Error {
    /// Returns the exit code for the error: 2 for wrong arguments, and 1 for
    /// everything else.
    ///
    /// ```
    /// assert_eq!(textkit::Error::Usage.exit_code(), 2);
    /// ```
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Usage | Self::UnknownFormat { .. } | Self::Top { .. } => 2,
            Self::Read { .. } | Self::StandardInput(_) | Self::Write(_) | Self::Terminal(_) => 1,
        }
    }
}
