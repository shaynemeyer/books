//! The command-line front end: reads the input, and runs a command on it.

use std::ffi::OsString;

use crate::command::Command;
use crate::format::{Format, Text, format_named};
use crate::freq;
use crate::report::Report;
use crate::search;
use crate::stats;

/// How to use the command, shown when the arguments don't make sense.
pub const USAGE: &str = "usage: textkit [--format text|json|csv] COMMAND

commands:
       stats [FILE]
       search TEXT [FILE]
       freq [FILE] [--top N]
       --version";

/// Returns the format and the command that the arguments ask for, or `None` if
/// they are wrong.
pub fn parse_args(args: &[OsString]) -> Option<(&'static dyn Format, Command)> {
    match args {
        [option, name, rest @ ..] if option == "--format" => {
            let format = format_named(name.to_str()?)?;
            Some((format, Command::from_args(rest)?))
        }
        _ => Some((&Text, Command::from_args(args)?)),
    }
}

/// Reads the text that a command works on, which is empty if it needs none.
pub fn read_input(command: &Command) -> String {
    match command {
        Command::Stats(config) | Command::Search { config, .. } | Command::Freq { config, .. } => {
            config.source().read()
        }
        Command::Version => String::new(),
    }
}

/// Runs a command on its input and returns the result.
pub fn run<'a>(command: &Command, input: &'a str) -> Report<'a> {
    match command {
        Command::Stats(_) => Report::Stats(stats::count(input)),
        Command::Search { text, .. } => Report::Search(search::search(input, text)),
        Command::Freq { top, .. } => Report::Freq(freq::freq(input, *top)),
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

    #[test]
    fn the_format_comes_before_the_command() {
        let (format, command) =
            parse_args(&["--format".into(), "csv".into(), "--version".into()]).unwrap();
        assert_eq!(command, Command::Version);
        assert_eq!(format.version("1.0"), "version\n1.0\n");
    }

    #[test]
    fn wrong_formats_are_refused() {
        assert!(parse_args(&["--format".into()]).is_none());
        assert!(parse_args(&["--format".into(), "json".into()]).is_none());
        assert!(parse_args(&["--format".into(), "xml".into(), "stats".into()]).is_none());
    }
}
