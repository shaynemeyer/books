//! The command-line front end: reads the input, and runs a command on it.

use std::ffi::OsString;

use crate::command::Command;
use crate::error::Error;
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
       tui FILE
       --version";

/// Returns the format and the command that the arguments ask for.
pub fn parse_args(args: &[OsString]) -> Result<(&'static dyn Format, Command), Error> {
    match args {
        [option, name, rest @ ..] if option == "--format" => {
            let name = name.to_string_lossy();
            let format = format_named(&name).ok_or_else(|| Error::UnknownFormat {
                name: name.into_owned(),
            })?;
            Ok((format, Command::from_args(rest)?))
        }
        _ => Ok((&Text, Command::from_args(args)?)),
    }
}

/// Reads the text that a command works on, which is empty if it needs none.
pub fn read_input(command: &Command) -> Result<String, Error> {
    match command {
        Command::Stats(config) | Command::Search { config, .. } | Command::Freq { config, .. } => {
            config.read()
        }
        Command::Version => Ok(String::new()),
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
        assert!(matches!(
            parse_args(&["--format".into()]),
            Err(Error::Usage)
        ));
        assert!(matches!(
            parse_args(&["--format".into(), "json".into()]),
            Err(Error::Usage)
        ));
        assert!(matches!(
            parse_args(&["--format".into(), "xml".into(), "stats".into()]),
            Err(Error::UnknownFormat { name }) if name == "xml"
        ));
    }
}
