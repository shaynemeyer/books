//! Works out what the user asked for from the arguments.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::config::Config;
use crate::error::Error;

/// How many words `freq` shows without `--top`.
const DEFAULT_TOP: usize = 10;

/// Something that `textkit` can do.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Count what is in a text.
    Stats(Config),
    /// Show the lines that contain a text.
    Search {
        /// The text to look for.
        text: String,
        /// Where to look.
        config: Config,
    },
    /// Show the most common words.
    Freq {
        /// How many words to show.
        top: usize,
        /// Where to look.
        config: Config,
    },
    /// Show the program's name and version.
    Version,
}

impl Command {
    /// Returns the command that the arguments ask for.
    ///
    /// ```
    /// use textkit::Command;
    /// assert_eq!(Command::from_args(&["--version".into()]).ok(), Some(Command::Version));
    /// ```
    pub fn from_args(args: &[OsString]) -> Result<Self, Error> {
        let (name, rest) = args.split_first().ok_or(Error::Usage)?;
        match (name.to_str().ok_or(Error::Usage)?, rest) {
            ("stats", files) => Ok(Self::Stats(config(files)?)),
            ("search", [text, files @ ..]) => Ok(Self::Search {
                text: String::from(text.to_str().ok_or(Error::Usage)?),
                config: config(files)?,
            }),
            ("freq", [files @ .., option, top]) if option == "--top" => Ok(Self::Freq {
                top: top_number(top)?,
                config: config(files)?,
            }),
            ("freq", [option]) if option == "--top" => Err(Error::Usage),
            ("freq", files) => Ok(Self::Freq {
                top: DEFAULT_TOP,
                config: config(files)?,
            }),
            ("--version", []) => Ok(Self::Version),
            _ => Err(Error::Usage),
        }
    }
}

/// Returns the settings for one file or none, or an error if there are more.
fn config(files: &[OsString]) -> Result<Config, Error> {
    match files {
        [] => Ok(Config { file: None }),
        [file] => Ok(Config {
            file: Some(PathBuf::from(file)),
        }),
        _ => Err(Error::Usage),
    }
}

/// Returns the number after `--top`, or an error that says why it isn't one.
fn top_number(top: &OsString) -> Result<usize, Error> {
    let value = top.to_string_lossy();
    value.parse().map_err(|source| Error::Top {
        value: value.into_owned(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_takes_an_optional_file() {
        let file = Some(PathBuf::from("app.log"));
        assert_eq!(
            Command::from_args(&["stats".into(), "app.log".into()]).ok(),
            Some(Command::Stats(Config { file }))
        );
        assert_eq!(
            Command::from_args(&["stats".into()]).ok(),
            Some(Command::Stats(Config { file: None }))
        );
    }

    #[test]
    fn search_takes_a_text_and_an_optional_file() {
        let text = String::from("disk full");
        let file = Some(PathBuf::from("app.log"));
        assert_eq!(
            Command::from_args(&["search".into(), "disk full".into(), "app.log".into()]).ok(),
            Some(Command::Search {
                text: text.clone(),
                config: Config { file }
            })
        );
        assert_eq!(
            Command::from_args(&["search".into(), "disk full".into()]).ok(),
            Some(Command::Search {
                text,
                config: Config { file: None }
            })
        );
    }

    #[test]
    fn freq_takes_an_optional_file_and_number() {
        let parse = |args: &[&str]| {
            let args: Vec<OsString> = args.iter().map(OsString::from).collect();
            Command::from_args(&args).ok()
        };
        let freq = |top, file: Option<&str>| {
            let file = file.map(PathBuf::from);
            let config = Config { file };
            Some(Command::Freq { top, config })
        };
        assert_eq!(parse(&["freq"]), freq(10, None));
        assert_eq!(parse(&["freq", "app.log"]), freq(10, Some("app.log")));
        assert_eq!(parse(&["freq", "--top", "3"]), freq(3, None));
        assert_eq!(
            parse(&["freq", "app.log", "--top", "3"]),
            freq(3, Some("app.log"))
        );
        assert_eq!(parse(&["freq", "--top"]), None);
        assert_eq!(parse(&["freq", "app.log", "--top"]), None);
        assert_eq!(parse(&["freq", "--top", "many"]), None);
        assert!(matches!(
            Command::from_args(&["freq".into(), "--top".into(), "many".into()]),
            Err(Error::Top { value, .. }) if value == "many"
        ));
        assert_eq!(parse(&["freq", "--top", "-1"]), None);
        assert_eq!(parse(&["freq", "--top", "3", "app.log"]), None);
    }

    #[test]
    fn wrong_arguments_give_none() {
        assert_eq!(Command::from_args(&[]).ok(), None);
        assert_eq!(Command::from_args(&["count".into()]).ok(), None);
        assert_eq!(Command::from_args(&["search".into()]).ok(), None);
        assert_eq!(
            Command::from_args(&["stats".into(), "a".into(), "b".into()]).ok(),
            None
        );
    }
}
