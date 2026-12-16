//! Read-only memory-mapped log reader applying Chapter 13's [`BufferView`].
//!
//! Opening a memory-mapped file is `unsafe` because external mutation or
//! truncation of the mapped file can trigger `SIGBUS` or violate `&[u8]`
//! immutability (E0133):
//!
//! ```compile_fail,E0133
//! use kvstore::MappedLog;
//!
//! fn bad() -> std::io::Result<MappedLog> {
//!     MappedLog::open("data.log")
//! }
//! ```

#![warn(clippy::undocumented_unsafe_blocks)]

use crate::record::{LayoutError, Record};
use crate::view::{BufferView, RecordIter};
use std::fs::File;
use std::io;
use std::path::Path;

/// Read-only memory-mapped view of an immutable `kvstore` data log.
///
/// On Unix, backed by `libc::mmap(PROT_READ, MAP_PRIVATE)` and unmapped in
/// `Drop`. On non-Unix targets (such as Windows), backed by a read-only `Vec<u8>`
/// so the crate builds and passes CI everywhere.
pub struct MappedLog {
    #[cfg(unix)]
    ptr: std::ptr::NonNull<u8>,
    #[cfg(unix)]
    len: usize,
    #[cfg(not(unix))]
    bytes: Vec<u8>,
}

impl MappedLog {
    /// Opens `path` and maps its bytes read-only into memory.
    ///
    /// # Safety
    ///
    /// While the returned `MappedLog` is alive, no process or handle may modify
    /// or truncate the underlying file. Concurrent writes violate Rust's shared
    /// slice aliasing invariant (UB), and truncating a mapped file on Unix can
    /// terminate the process with `SIGBUS`.
    pub unsafe fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let file = File::open(path)?;
        // SAFETY: Caller guarantees the file will not be mutated or truncated
        // for the lifetime of the returned `MappedLog`.
        unsafe { Self::from_file(&file) }
    }

    /// Maps an already-open read-only `file` handle.
    ///
    /// # Safety
    ///
    /// Same invariants as [`MappedLog::open`]: the underlying file must remain
    /// unmodified and untruncated for the lifetime of the returned `MappedLog`.
    pub unsafe fn from_file(file: &File) -> io::Result<Self> {
        #[cfg(unix)]
        {
            use std::os::fd::AsRawFd;
            use std::ptr::{self, NonNull};

            let len_u64 = file.metadata()?.len();
            let len = usize::try_from(len_u64)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "file exceeds usize"))?;
            if len == 0 {
                // `mmap(2)` rejects `len == 0` with `EINVAL`.
                return Ok(Self {
                    ptr: NonNull::dangling(),
                    len: 0,
                });
            }

            // SAFETY: `fd` is an open readable descriptor, `len > 0`, `offset`
            // is 0 (page-aligned), and `PROT_READ | MAP_PRIVATE` yields a
            // read-only mapping owned by `Self`.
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

    /// Returns the mapped byte length.
    pub fn len(&self) -> usize {
        #[cfg(unix)]
        {
            self.len
        }
        #[cfg(not(unix))]
        {
            self.bytes.len()
        }
    }

    /// Returns `true` if the mapped file is empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Exposes the mapped region through Chapter 13's [`BufferView`].
    pub fn as_view(&self) -> BufferView<'_> {
        #[cfg(unix)]
        {
            if self.len == 0 {
                return BufferView::from_slice(&[]);
            }
            // SAFETY: `self.ptr` points to `self.len` readable, immutable bytes
            // backed by the active mapping (guaranteed by `MappedLog::from_file`'s
            // safety contract) and stays mapped for at least `'_` (`&self`).
            unsafe {
                BufferView::from_raw_parts(self.ptr.as_ptr(), self.len)
                    .expect("non-empty mmap pointer is non-null and within isize::MAX")
            }
        }
        #[cfg(not(unix))]
        {
            BufferView::from_slice(&self.bytes)
        }
    }

    /// Reads one zero-copy [`Record`] starting at `offset`, returning the
    /// record and the byte offset immediately following it.
    pub fn read_record_at(&self, offset: usize) -> Result<(Record<'_>, usize), LayoutError> {
        self.as_view().read_record_at(offset)
    }

    /// Iterates zero-copy over every record in the mapped log.
    pub fn scan(&self) -> RecordIter<'_> {
        self.as_view().scan()
    }
}

#[cfg(unix)]
impl Drop for MappedLog {
    fn drop(&mut self) {
        if self.len > 0 {
            // SAFETY: `self.ptr` and `self.len` come from a live `libc::mmap`
            // call and are unmapped exactly once when `MappedLog` drops.
            unsafe {
                libc::munmap(self.ptr.as_ptr().cast(), self.len);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guard::DataFileGuard;
    use crate::record::{RecordKind, encode_record};
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_path(label: &str) -> std::path::PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("kvstore-mmap-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn mapped_log_reads_records_and_handles_empty_file() {
        let empty_path = temp_path("empty");
        fs::write(&empty_path, b"").unwrap();
        // SAFETY: File is owned exclusively by this test and never mutated.
        let empty = unsafe { MappedLog::open(&empty_path).unwrap() };
        assert!(empty.is_empty());
        assert_eq!(empty.scan().count(), 0);
        drop(empty);
        fs::remove_file(&empty_path).unwrap();

        let path = temp_path("records");
        let _ = fs::remove_file(&path);
        let r1 = encode_record(RecordKind::Put, 10, b"k1", b"hello").unwrap();
        let r2 = encode_record(RecordKind::Put, 20, b"k2", b"world").unwrap();
        let mut guard = DataFileGuard::open_append(&path).unwrap();
        guard.append_bytes(&r1).unwrap();
        guard.append_bytes(&r2).unwrap();
        guard.close().unwrap();

        // SAFETY: All writers are closed and the test owns `path` exclusively.
        let mapped = unsafe { MappedLog::open(&path).unwrap() };
        assert_eq!(mapped.len(), r1.len() + r2.len());
        let rows: Vec<_> = mapped.scan().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].1.key, b"k1");
        assert_eq!(rows[1].1.value, b"world");
        drop(mapped);
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn mapped_log_reads_wal_data_file_by_indexed_offset() {
        use crate::sync::SyncMode;
        use crate::wal::WriteAheadLog;

        let dir = temp_path("wal-dir");
        let _ = fs::remove_dir_all(&dir);

        let mut store = WriteAheadLog::open(&dir, SyncMode::Full).unwrap();
        store.put(1, b"alpha", b"first").unwrap();
        store.put(2, b"beta", b"second").unwrap();
        let off_a2 = store.put(3, b"alpha", b"updated").unwrap();
        store.delete(4, b"beta").unwrap();
        let data_path = store.data_path().to_path_buf();
        store.close().unwrap();

        // SAFETY: All writers are closed and the test owns `data_path` exclusively.
        let mapped = unsafe { MappedLog::open(&data_path).unwrap() };
        let (rec, _next) = mapped.read_record_at(off_a2 as usize).unwrap();
        assert_eq!(rec.key, b"alpha");
        assert_eq!(rec.value, b"updated");
        assert_eq!(mapped.scan().count(), 4);
        drop(mapped);

        fs::remove_dir_all(&dir).unwrap();
    }
}
