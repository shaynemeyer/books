//! Works out what the user asked for from the arguments.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::config::Config;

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
            ("stats", []) => Some(Self::Stats(Config { file: None })),
            ("stats", [file]) => {
                let file = Some(PathBuf::from(file));
                Some(Self::Stats(Config { file }))
            }
            ("search", [text]) => {
                let text = String::from(text.to_str()?);
                let config = Config { file: None };
                Some(Self::Search { text, config })
            }
            ("search", [text, file]) => {
                let text = String::from(text.to_str()?);
                let file = Some(PathBuf::from(file));
                let config = Config { file };
                Some(Self::Search { text, config })
            }
            ("--version", []) => Some(Self::Version),
            _ => None,
        }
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
