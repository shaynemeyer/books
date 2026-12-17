#![forbid(unsafe_code)]
//! The command line of `mcp-server` (Chapter 33).

use std::ffi::OsString;
use std::path::PathBuf;

pub const USAGE: &str = "usage: mcp-server [--root DIR] [--data DIR]

  --root DIR  let clients measure and import files in DIR
  --data DIR  let clients read and change the key-value store in DIR";

/// What the server may touch. Without any options, it's nothing.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Config {
    pub root: Option<PathBuf>,
    pub data: Option<PathBuf>,
}

impl Config {
    pub fn from_args(args: impl IntoIterator<Item = OsString>) -> Result<Self, String> {
        let mut config = Self::default();
        let mut args = args.into_iter();
        while let Some(option) = args.next() {
            let slot = match option.to_str() {
                Some("--root") => &mut config.root,
                Some("--data") => &mut config.data,
                _ => return Err(format!("unknown option {option:?}")),
            };
            let dir = args
                .next()
                .ok_or_else(|| format!("{option:?} needs a directory"))?;
            *slot = Some(dir.into());
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Config, String> {
        Config::from_args(args.iter().map(OsString::from))
    }

    #[test]
    fn nothing_is_shared_unless_asked() {
        assert_eq!(parse(&[]), Ok(Config::default()));
        let config = parse(&["--data", "store", "--root", "files"]).unwrap();
        assert_eq!(config.root, Some("files".into()));
        assert_eq!(config.data, Some("store".into()));
        assert!(parse(&["--root"]).is_err());
        assert!(parse(&["--everything"]).is_err());
    }
}
