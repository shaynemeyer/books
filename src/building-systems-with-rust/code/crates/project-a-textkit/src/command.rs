//! Works out what the user asked for from the arguments.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::config::Config;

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
    /// Returns the command that the arguments ask for, or `None` if they are wrong.
    ///
    /// ```
    /// use textkit::Command;
    /// assert_eq!(Command::from_args(&["--version".into()]), Some(Command::Version));
    /// ```
    pub fn from_args(args: &[OsString]) -> Option<Self> {
        let (name, rest) = args.split_first()?;
        match (name.to_str()?, rest) {
            ("stats", files) => Some(Self::Stats(config(files)?)),
            ("search", [text, files @ ..]) => Some(Self::Search {
                text: String::from(text.to_str()?),
                config: config(files)?,
            }),
            ("freq", [files @ .., option, top]) if option == "--top" => Some(Self::Freq {
                top: top.to_str()?.parse().ok()?,
                config: config(files)?,
            }),
            ("freq", [option]) if option == "--top" => None,
            ("freq", files) => Some(Self::Freq {
                top: DEFAULT_TOP,
                config: config(files)?,
            }),
            ("--version", []) => Some(Self::Version),
            _ => None,
        }
    }
}

/// Returns the settings for one file or none, or `None` if there are more.
fn config(files: &[OsString]) -> Option<Config> {
    match files {
        [] => Some(Config { file: None }),
        [file] => Some(Config {
            file: Some(PathBuf::from(file)),
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_takes_an_optional_file() {
        let file = Some(PathBuf::from("app.log"));
        assert_eq!(
            Command::from_args(&["stats".into(), "app.log".into()]),
            Some(Command::Stats(Config { file }))
        );
        assert_eq!(
            Command::from_args(&["stats".into()]),
            Some(Command::Stats(Config { file: None }))
        );
    }

    #[test]
    fn search_takes_a_text_and_an_optional_file() {
        let text = String::from("disk full");
        let file = Some(PathBuf::from("app.log"));
        assert_eq!(
            Command::from_args(&["search".into(), "disk full".into(), "app.log".into()]),
            Some(Command::Search {
                text: text.clone(),
                config: Config { file }
            })
        );
        assert_eq!(
            Command::from_args(&["search".into(), "disk full".into()]),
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
            Command::from_args(&args)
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
        assert_eq!(parse(&["freq", "--top", "-1"]), None);
        assert_eq!(parse(&["freq", "--top", "3", "app.log"]), None);
    }

    #[test]
    fn wrong_arguments_give_none() {
        assert_eq!(Command::from_args(&[]), None);
        assert_eq!(Command::from_args(&["count".into()]), None);
        assert_eq!(Command::from_args(&["search".into()]), None);
        assert_eq!(
            Command::from_args(&["stats".into(), "a".into(), "b".into()]),
            None
        );
    }
}
