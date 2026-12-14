//! The command-line front end: runs a command and reports the result.

use std::{fs, io};

use crate::command::Command;
use crate::config::Config;
use crate::report::Report;
use crate::stats;

/// How to use the command, shown when the arguments don't make sense.
pub const USAGE: &str = "usage: textkit stats [FILE]
       textkit --version";

/// Runs a command and returns its result.
pub fn run(command: &Command) -> Report {
    match command {
        Command::Stats(config) => Report::Stats(stats::count(&read_input(config))),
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

fn read_input(config: &Config) -> String {
    match &config.file {
        Some(path) => fs::read_to_string(path).expect("could not read the file"),
        None => io::read_to_string(io::stdin()).expect("could not read standard input"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_comes_from_cargo_toml() {
        assert!(version().ends_with(env!("CARGO_PKG_VERSION")));
    }
}
