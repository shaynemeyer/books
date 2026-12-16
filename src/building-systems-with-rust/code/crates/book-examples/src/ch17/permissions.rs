//! Section 17.6: Permissions, ownership, and metadata.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

/// Creates a private file atomically with mode `0o600` on Unix (avoiding the
/// TOCTOU race between `File::create` and `fs::set_permissions`), and creates
/// a normal file on Windows.
pub fn create_private_file(path: &Path, secret: &[u8]) -> io::Result<File> {
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }

    let mut file = opts.open(path)?;
    file.write_all(secret)?;
    file.flush()?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_path(label: &str) -> std::path::PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("ch17-perms-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn create_private_file_sets_0600_on_unix_and_tracks_symlink_metadata() {
        let path = temp_path("secret");
        let _ = fs::remove_file(&path);

        let file = create_private_file(&path, b"token=abc").unwrap();
        drop(file);

        let meta = fs::symlink_metadata(&path).unwrap();
        assert!(meta.is_file());
        assert_eq!(meta.len(), 9);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = meta.permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }

        fs::remove_file(&path).unwrap();
    }
}
