//! Section 17.5: Memory-mapped files.
//!
//! Mapping a file into memory is `unsafe` because external modification or
//! truncation of the underlying file can violate Rust's `&[u8]` immutability
//! invariant or deliver `SIGBUS` (E0133):
//!
//! ```compile_fail,E0133
//! use std::fs::File;
//! use book_examples::ch17::mmap::ReadOnlyMap;
//!
//! fn bad(file: &File) -> std::io::Result<ReadOnlyMap> {
//!     ReadOnlyMap::map(file)
//! }
//! ```

use std::fs::File;
use std::io;
use std::ops::Deref;

/// Minimal audited read-only memory mapping over `libc::mmap` on Unix, with a
/// portable `Vec<u8>` fallback on non-Unix targets.
pub struct ReadOnlyMap {
    #[cfg(unix)]
    ptr: std::ptr::NonNull<u8>,
    #[cfg(unix)]
    len: usize,
    #[cfg(not(unix))]
    bytes: Vec<u8>,
}

impl ReadOnlyMap {
    /// Maps the entire contents of `file` read-only into this process's address
    /// space.
    ///
    /// # Safety
    ///
    /// While the returned `ReadOnlyMap` is alive, no other process or file
    /// handle may mutate or truncate the underlying file. Concurrent writes
    /// violate `&[u8]` immutability (UB), and truncating a mapped file on Unix
    /// triggers `SIGBUS` when faulted pages vanish.
    pub unsafe fn map(file: &File) -> io::Result<Self> {
        #[cfg(unix)]
        {
            use std::os::fd::AsRawFd;
            use std::ptr::{self, NonNull};

            let len_u64 = file.metadata()?.len();
            let len = usize::try_from(len_u64)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "file exceeds usize"))?;
            if len == 0 {
                // `mmap(2)` fails with `EINVAL` when `len == 0`.
                return Ok(Self {
                    ptr: NonNull::dangling(),
                    len: 0,
                });
            }

            // SAFETY: `fd` is open for reading, `len > 0`, `offset == 0` is
            // page-aligned, and `PROT_READ | MAP_PRIVATE` creates a read-only
            // mapping owned by `Self`.
            let raw = unsafe {
                libc::mmap(
                    ptr::null_mut(),
                    len,
                    libc::PROT_READ,
                    libc::MAP_PRIVATE,
                    file.as_raw_fd(),
                    0,
                )
            };
            if raw == libc::MAP_FAILED {
                return Err(io::Error::last_os_error());
            }
            let ptr = NonNull::new(raw.cast::<u8>())
                .ok_or_else(|| io::Error::other("mmap returned null"))?;
            Ok(Self { ptr, len })
        }

        #[cfg(not(unix))]
        {
            use std::io::{Read, Seek, SeekFrom};
            let mut clone = file.try_clone()?;
            clone.seek(SeekFrom::Start(0))?;
            let mut bytes = Vec::new();
            clone.read_to_end(&mut bytes)?;
            Ok(Self { bytes })
        }
    }

    pub fn as_slice(&self) -> &[u8] {
        #[cfg(unix)]
        {
            // SAFETY: `self.ptr` is non-null (dangling only when `len == 0`)
            // and points to `self.len` readable bytes backed by the mapping,
            // guaranteed immutable for `&self` by `ReadOnlyMap::map`'s safety
            // contract.
            unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
        }
        #[cfg(not(unix))]
        {
            &self.bytes
        }
    }
}

impl Deref for ReadOnlyMap {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.as_slice()
    }
}

#[cfg(unix)]
impl Drop for ReadOnlyMap {
    fn drop(&mut self) {
        if self.len > 0 {
            // SAFETY: `self.ptr` and `self.len` came from a successful `mmap`
            // and have not been unmapped before.
            unsafe {
                libc::munmap(self.ptr.as_ptr().cast(), self.len);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_path(label: &str) -> std::path::PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("ch17-mmap-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn maps_regular_and_empty_files_cleanly() {
        let path = temp_path("data");
        fs::write(&path, b"mapped page contents").unwrap();

        let file = File::open(&path).unwrap();
        // SAFETY: Test owns `path` exclusively and does not modify it while mapped.
        let map = unsafe { ReadOnlyMap::map(&file).unwrap() };
        assert_eq!(&*map, b"mapped page contents");
        drop(map);
        drop(file);
        fs::remove_file(&path).unwrap();

        let empty_path = temp_path("empty");
        fs::write(&empty_path, b"").unwrap();
        let empty_file = File::open(&empty_path).unwrap();
        // SAFETY: Empty file is not modified while mapped.
        let empty_map = unsafe { ReadOnlyMap::map(&empty_file).unwrap() };
        assert!(empty_map.is_empty());
        drop(empty_map);
        drop(empty_file);
        fs::remove_file(&empty_path).unwrap();
    }
}
