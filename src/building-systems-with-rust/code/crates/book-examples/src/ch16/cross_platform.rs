//! Section 16.6: Cross-platform system programming.

use std::env;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// Describes the compile-time target environment via `std::env::consts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetSummary {
    pub os: &'static str,
    pub arch: &'static str,
    pub family: &'static str,
    pub exe_suffix: &'static str,
}

pub fn current_target() -> TargetSummary {
    TargetSummary {
        os: env::consts::OS,
        arch: env::consts::ARCH,
        family: env::consts::FAMILY,
        exe_suffix: env::consts::EXE_SUFFIX,
    }
}

/// Appends the platform's executable suffix (`.exe` on Windows, empty on Unix).
pub fn binary_name(stem: &str) -> String {
    format!("{stem}{}", env::consts::EXE_SUFFIX)
}

/// Prepends `dir` to a `PATH`-style list using platform separators (`:` on Unix,
/// `;` on Windows) without hand-parsing string delimiters.
pub fn prepend_to_path_list(
    dir: &Path,
    existing: Option<&OsStr>,
) -> Result<OsString, env::JoinPathsError> {
    let mut entries: Vec<PathBuf> = vec![dir.to_path_buf()];
    if let Some(raw) = existing {
        entries.extend(env::split_paths(raw));
    }
    env::join_paths(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_summary_matches_cfg_family() {
        let info = current_target();
        assert!(!info.os.is_empty());
        assert!(!info.arch.is_empty());
        if cfg!(unix) {
            assert_eq!(info.family, "unix");
            assert_eq!(binary_name("kvstore"), "kvstore");
        } else if cfg!(windows) {
            assert_eq!(info.family, "windows");
            assert_eq!(binary_name("kvstore"), "kvstore.exe");
        }
    }

    #[test]
    fn join_and_split_paths_round_trip_portably() {
        let first = Path::new("bin-a");
        let second = Path::new("bin-b");
        let joined = env::join_paths([second]).unwrap();
        let combined = prepend_to_path_list(first, Some(&joined)).unwrap();
        let parts: Vec<PathBuf> = env::split_paths(&combined).collect();
        assert_eq!(parts, vec![first.to_path_buf(), second.to_path_buf()]);
    }
}
