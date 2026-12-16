//! Section 16.4: Environment variables and command-line arguments.
//!
//! In Rust 2024, `std::env::set_var` and `std::env::remove_var` are `unsafe`
//! because mutating the POSIX `environ` array concurrently with another thread
//! reading it is undefined behavior (E0133):
//!
//! ```compile_fail,E0133
//! std::env::set_var("KVSTORE_SYNC", "full");
//! ```

use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

/// Configuration parsed cleanly from raw OS arguments and environment lookups,
/// without mutating the process environment during tests.
#[derive(Debug, PartialEq, Eq)]
pub struct RuntimeConfig {
    pub data_dir: PathBuf,
    pub strict_sync: bool,
}

impl RuntimeConfig {
    /// Parses `RuntimeConfig` from an argument iterator and an environment
    /// lookup function (such as `std::env::var_os`).
    ///
    /// Precedence: explicit `--data-dir <PATH>` flag > `KVSTORE_DATA_DIR` env
    /// variable > default `./data`.
    pub fn parse<I, F>(args: I, env_lookup: F) -> Result<Self, String>
    where
        I: IntoIterator<Item = OsString>,
        F: Fn(&OsStr) -> Option<OsString>,
    {
        let mut iter = args.into_iter();
        let _program = iter.next();

        let mut data_dir: Option<PathBuf> = None;
        let mut strict_sync = true;

        while let Some(arg) = iter.next() {
            if arg == OsStr::new("--data-dir") {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing path after --data-dir".to_owned())?;
                data_dir = Some(PathBuf::from(value));
            } else if arg == OsStr::new("--fast-sync") {
                strict_sync = false;
            } else {
                return Err(format!("unknown argument: {}", arg.to_string_lossy()));
            }
        }

        let data_dir = data_dir
            .or_else(|| env_lookup(OsStr::new("KVSTORE_DATA_DIR")).map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("data"));

        Ok(Self {
            data_dir,
            strict_sync,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::process::{Command, Stdio};

    #[test]
    fn cli_flag_overrides_env_without_mutating_process_env() {
        let mut env_map: HashMap<OsString, OsString> = HashMap::new();
        env_map.insert(
            OsString::from("KVSTORE_DATA_DIR"),
            OsString::from("/var/lib/kvstore"),
        );

        let from_env =
            RuntimeConfig::parse([OsString::from("kvstore")], |k| env_map.get(k).cloned()).unwrap();
        assert_eq!(from_env.data_dir, PathBuf::from("/var/lib/kvstore"));
        assert!(from_env.strict_sync);

        let from_cli = RuntimeConfig::parse(
            [
                OsString::from("kvstore"),
                OsString::from("--data-dir"),
                OsString::from("/tmp/custom"),
                OsString::from("--fast-sync"),
            ],
            |k| env_map.get(k).cloned(),
        )
        .unwrap();
        assert_eq!(from_cli.data_dir, PathBuf::from("/tmp/custom"));
        assert!(!from_cli.strict_sync);
    }

    #[cfg(unix)]
    #[test]
    fn command_env_sets_child_env_safely_without_unsafe() {
        // Passing environment variables to a child via `Command::env` never
        // mutates the parent process's `environ` array and needs zero `unsafe`.
        let out = Command::new("/bin/sh")
            .args(["-c", "printf '%s' \"$BSWR_DEMO\""])
            .env("BSWR_DEMO", "safe-in-child")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(out.status.success());
        assert_eq!(out.stdout, b"safe-in-child");
    }

    #[cfg(not(unix))]
    #[test]
    fn command_env_compiles_portably() {
        let mut cmd = Command::new("rustc");
        cmd.arg("--version")
            .env("BSWR_DEMO", "safe-in-child")
            .stdin(Stdio::null());
        let out = cmd.output().unwrap();
        assert!(out.status.success());
    }
}
