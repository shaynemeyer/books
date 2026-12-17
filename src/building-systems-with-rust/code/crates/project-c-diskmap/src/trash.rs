//! Safe, non-clobbering Trash moves for Project C (`diskmap`).
//!
//! Instead of permanently deleting duplicate files with `fs::remove_file`,
//! `diskmap` moves them into a Trash folder with collision-free naming
//! (`photo.jpg` -> `photo (2).jpg` -> `photo (3).jpg`). Regular files on the
//! same filesystem are moved via atomic `fs::hard_link` + `fs::remove_file`
//! so concurrent callers can never silently overwrite an older trashed file;
//! cross-device moves (`EXDEV`) fall back cleanly to copy-then-remove.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Summary returned after moving a path into the Trash directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrashRecord {
    pub original: PathBuf,
    pub trashed_to: PathBuf,
}

/// Returns the user's standard Trash directory on macOS (`~/.Trash`) and
/// Linux (`$XDG_DATA_HOME/Trash/files` or `~/.local/share/Trash/files`).
///
/// On other platforms (such as Windows, which uses the shell Recycle Bin API),
/// returns `io::ErrorKind::Unsupported`; callers can still pass any explicit
/// directory to [`move_to_trash_dir`].
pub fn default_trash_dir() -> io::Result<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME").ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "HOME environment variable is not set",
            )
        })?;
        Ok(PathBuf::from(home).join(".Trash"))
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME")
            && !xdg.is_empty()
        {
            return Ok(PathBuf::from(xdg).join("Trash").join("files"));
        }
        let home = std::env::var_os("HOME").ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "HOME environment variable is not set",
            )
        })?;
        Ok(PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("Trash")
            .join("files"))
    }

    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "default Trash directory is implemented for macOS and Linux; use move_to_trash_dir",
        ))
    }
}

/// Moves `path` into the OS default Trash directory ([`default_trash_dir`]).
pub fn move_to_trash(path: impl AsRef<Path>) -> io::Result<TrashRecord> {
    let trash_dir = default_trash_dir()?;
    move_to_trash_dir(path, trash_dir)
}

/// Builds a candidate file name inside `trash_dir`: attempt `1` keeps the original
/// name (`report.pdf`), while attempts `>= 2` insert a counter before the extension
/// (`report (2).pdf`, `report (3).pdf`).
fn candidate_name(trash_dir: &Path, original_name: &std::ffi::OsStr, attempt: u32) -> PathBuf {
    if attempt <= 1 {
        return trash_dir.join(original_name);
    }
    let name_path = Path::new(original_name);
    let mut built = OsString::new();
    match (name_path.file_stem(), name_path.extension()) {
        (Some(stem), Some(ext)) => {
            built.push(stem);
            built.push(format!(" ({attempt})."));
            built.push(ext);
        }
        _ => {
            built.push(original_name);
            built.push(format!(" ({attempt})"));
        }
    }
    trash_dir.join(built)
}

/// Moves `path` into `trash_dir` without following symlinks and without ever
/// clobbering an existing entry in `trash_dir`.
pub fn move_to_trash_dir(
    path: impl AsRef<Path>,
    trash_dir: impl AsRef<Path>,
) -> io::Result<TrashRecord> {
    let src = path.as_ref();
    let trash_dir = trash_dir.as_ref();

    // Inspect without following symbolic links so trashing a symlink moves the
    // link itself rather than its target.
    let meta = fs::symlink_metadata(src)?;
    let file_name = src.file_name().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "path has no file name component",
        )
    })?;

    fs::create_dir_all(trash_dir)?;

    if meta.is_file() {
        for attempt in 1..=10_000_u32 {
            let dst = candidate_name(trash_dir, file_name, attempt);
            // `hard_link` fails atomically with `AlreadyExists` if `dst` exists,
            // preventing silent overwrites on Unix where `rename` clobbers targets.
            match fs::hard_link(src, &dst) {
                Ok(()) => {
                    fs::remove_file(src)?;
                    return Ok(TrashRecord {
                        original: src.to_path_buf(),
                        trashed_to: dst,
                    });
                }
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(_) => {
                    // Fallback for cross-device moves (`EXDEV`) or filesystems without hard links.
                    if fs::symlink_metadata(&dst).is_ok() {
                        continue;
                    }
                    if fs::rename(src, &dst).is_ok() {
                        return Ok(TrashRecord {
                            original: src.to_path_buf(),
                            trashed_to: dst,
                        });
                    }
                    // Cross-volume fallback: create new file exclusively, copy bytes, remove source.
                    let mut out = fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(&dst)?;
                    let mut input = fs::File::open(src)?;
                    io::copy(&mut input, &mut out)?;
                    out.sync_all()?;
                    drop(out);
                    drop(input);
                    fs::remove_file(src)?;
                    return Ok(TrashRecord {
                        original: src.to_path_buf(),
                        trashed_to: dst,
                    });
                }
            }
        }
    } else {
        // Directories and symbolic links: find an unused slot and rename.
        for attempt in 1..=10_000_u32 {
            let dst = candidate_name(trash_dir, file_name, attempt);
            if fs::symlink_metadata(&dst).is_ok() {
                continue;
            }
            fs::rename(src, &dst)?;
            return Ok(TrashRecord {
                original: src.to_path_buf(),
                trashed_to: dst,
            });
        }
    }

    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not allocate a unique Trash destination name after 10,000 attempts",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("diskmap-trash-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn move_to_trash_dir_disambiguates_collisions_without_overwriting() {
        let root = temp_dir("collide");
        let _ = fs::remove_dir_all(&root);
        let src_a = root.join("dir_a");
        let src_b = root.join("dir_b");
        let trash = root.join("Trash");
        fs::create_dir_all(&src_a).unwrap();
        fs::create_dir_all(&src_b).unwrap();

        let f1 = src_a.join("report.txt");
        let f2 = src_b.join("report.txt");
        fs::write(&f1, b"first version").unwrap();
        fs::write(&f2, b"second version").unwrap();

        let r1 = move_to_trash_dir(&f1, &trash).unwrap();
        let r2 = move_to_trash_dir(&f2, &trash).unwrap();

        assert!(!f1.exists());
        assert!(!f2.exists());
        assert_eq!(r1.trashed_to, trash.join("report.txt"));
        assert_eq!(r2.trashed_to, trash.join("report (2).txt"));
        assert_eq!(fs::read(&r1.trashed_to).unwrap(), b"first version");
        assert_eq!(fs::read(&r2.trashed_to).unwrap(), b"second version");

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn move_to_trash_dir_errors_on_missing_file() {
        let root = temp_dir("missing");
        let err = move_to_trash_dir(root.join("nope.bin"), root.join("Trash")).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }
}
