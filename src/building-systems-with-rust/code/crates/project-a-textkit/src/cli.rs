//! The command-line front end: turns arguments into a command, and its result into text.

use std::ffi::OsString;
use std::path::PathBuf;
use std::{fs, io};

use crate::config::Config;
use crate::stats;

/// How to use the command, shown when the arguments don't make sense.
pub const USAGE: &str = "usage: textkit stats [FILE]
       textkit --version";

/// Runs a command and returns what to print, or `None` if the arguments are wrong.
pub fn run(args: Vec<OsString>) -> Option<String> {
    if args.is_empty() {
        return None;
    }
    let command = args[0].to_str().unwrap_or_default();
    match (command, args.len()) {
        ("stats", 1 | 2) => {
            let file = args.get(1).map(PathBuf::from);
            Some(report(&Config { file }))
        }
        ("--version", 1) => Some(version()),
        _ => None,
    }
}

/// Returns the program's name and version.
///
/// ```
/// assert!(textkit::version().starts_with("textkit "));
/// ```
pub fn version() -> String {
    format!("textkit {}", env!("CARGO_PKG_VERSION"))
}

fn report(config: &Config) -> String {
    let counts = stats::count(&read_input(config));
    format!("{} lines, {} bytes", counts.lines, counts.bytes)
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

    #[test]
    fn wrong_arguments_give_none() {
        assert_eq!(run(vec![]), None);
        assert_eq!(run(vec!["count".into()]), None);
        assert_eq!(run(vec!["stats".into(), "a".into(), "b".into()]), None);
    }
}
