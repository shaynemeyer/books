//! The command-line front end: reads the input, and runs a command on it.

use std::{fs, io};

use crate::command::Command;
use crate::report::Report;
use crate::search;
use crate::stats;

/// How to use the command, shown when the arguments don't make sense.
pub const USAGE: &str = "usage: textkit stats [FILE]
       textkit search TEXT [FILE]
       textkit --version";

/// Reads the text that a command works on, which is empty if it needs none.
pub fn read_input(command: &Command) -> String {
    let config = match command {
        Command::Stats(config) | Command::Search { config, .. } => config,
        Command::Version => return String::new(),
    };
    match &config.file {
        Some(path) => fs::read_to_string(path).expect("could not read the file"),
        None => io::read_to_string(io::stdin()).expect("could not read standard input"),
    }
}

/// Runs a command on its input and returns the result.
pub fn run<'a>(command: &Command, input: &'a str) -> Report<'a> {
    match command {
        Command::Stats(_) => Report::Stats(stats::count(input)),
        Command::Search { text, .. } => Report::Search(search::search(input, text)),
        Command::Version => Report::Version(version()),
    }
}

/// Returns the program's name and version.
///
/// ```
/// assert!(textkit::version().starts_with("textkit "));
/// ```
pub fn version() -> &'static str {
    concat!("textkit ", env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_comes_from_cargo_toml() {
        assert!(version().ends_with(env!("CARGO_PKG_VERSION")));
    }
}
