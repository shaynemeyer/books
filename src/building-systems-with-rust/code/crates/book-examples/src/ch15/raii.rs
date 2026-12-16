//! Section 15.2: The RAII pattern in Rust.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

/// A portable RAII temporary file that removes itself on `Drop` unless
/// persisted explicitly.
pub struct TempFile {
    path: PathBuf,
    file: Option<File>,
    keep: bool,
}

impl TempFile {
    /// Creates a uniquely named temporary file in `std::env::temp_dir()`.
    pub fn create(prefix: &str) -> io::Result<Self> {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("{prefix}-{pid}-{id}.tmp"));
        let file = OpenOptions::new()
            .write(true)
            .read(true)
            .create_new(true)
            .open(&path)?;
        Ok(Self {
            path,
            file: Some(file),
            keep: false,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.file
            .as_mut()
            .expect("TempFile still holds its open handle")
            .write_all(bytes)
    }

    /// Flushes and closes the file, then disables automatic removal and
    /// returns the path so the caller keeps the file on disk.
    pub fn persist(mut self) -> io::Result<PathBuf> {
        if let Some(mut file) = self.file.take() {
            file.flush()?;
        }
        self.keep = true;
        Ok(self.path.clone())
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        // Close the file handle before unlinking (required on Windows).
        let _ = self.file.take();
        if !self.keep {
            let _ = fs::remove_file(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{self, AssertUnwindSafe};

    #[test]
    fn temp_file_is_removed_on_normal_exit_and_panic() {
        let normal_path;
        {
            let mut tmp = TempFile::create("ch15-normal").unwrap();
            tmp.write_all(b"hello").unwrap();
            normal_path = tmp.path().to_path_buf();
            assert!(normal_path.exists());
        }
        assert!(!normal_path.exists());

        let mut panic_path = PathBuf::new();
        let res = panic::catch_unwind(AssertUnwindSafe(|| {
            let mut tmp = TempFile::create("ch15-panic").unwrap();
            tmp.write_all(b"partial").unwrap();
            panic_path = tmp.path().to_path_buf();
            assert!(panic_path.exists());
            panic!("abort mid-write");
        }));
        assert!(res.is_err());
        assert!(!panic_path.exists());
    }

    #[test]
    fn persist_keeps_the_file_on_disk() {
        let mut tmp = TempFile::create("ch15-persist").unwrap();
        tmp.write_all(b"kept").unwrap();
        let kept_path = tmp.persist().unwrap();
        assert!(kept_path.exists());
        assert_eq!(fs::read(&kept_path).unwrap(), b"kept");
        fs::remove_file(&kept_path).unwrap();
    }
}
