//! Where PDF bytes come from.
//!
//! The parser never opens files itself. It asks a `ByteSource` for bytes at
//! an offset. A file on disk, a buffer in memory and (later) a buffer handed
//! over by a desktop or WebAssembly host all look the same to the parser.

use std::fs::File;
use std::io;
use std::path::Path;
use std::sync::Arc;

/// Random-access, read-only bytes.
///
/// `read_at` takes `&self`, so one source can be shared by several readers.
pub trait ByteSource {
    /// Total length in bytes.
    fn len(&self) -> u64;

    /// Read up to `buf.len()` bytes starting at `offset`.
    /// Returns how many bytes were read; 0 means `offset` is at or past the end.
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize>;

    /// True when the source holds no bytes.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Read exactly `len` bytes at `offset`, or fewer if the source ends first.
    fn read_vec(&self, offset: u64, len: usize) -> io::Result<Vec<u8>> {
        let mut out = vec![0u8; len];
        let mut filled = 0;
        while filled < len {
            let n = self.read_at(offset + filled as u64, &mut out[filled..])?;
            if n == 0 {
                break;
            }
            filled += n;
        }
        out.truncate(filled);
        Ok(out)
    }
}

/// Bytes already in memory.
#[derive(Clone)]
pub struct MemSource {
    bytes: Arc<[u8]>,
}

impl MemSource {
    pub fn new(bytes: impl Into<Arc<[u8]>>) -> Self {
        Self { bytes: bytes.into() }
    }
}

impl ByteSource for MemSource {
    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        let len = self.bytes.len() as u64;
        if offset >= len {
            return Ok(0);
        }
        let start = offset as usize;
        let n = buf.len().min(self.bytes.len() - start);
        buf[..n].copy_from_slice(&self.bytes[start..start + n]);
        Ok(n)
    }
}

/// A file on disk, read with positioned reads.
pub struct FileSource {
    file: File,
    len: u64,
}

impl FileSource {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let file = File::open(path)?;
        let len = file.metadata()?.len();
        Ok(Self { file, len })
    }
}

impl ByteSource for FileSource {
    fn len(&self) -> u64 {
        self.len
    }

    // Unix: pread-style read that leaves the file cursor alone.
    #[cfg(unix)]
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        use std::os::unix::fs::FileExt;
        self.file.read_at(buf, offset)
    }

    // Windows: seek_read moves the file cursor as a side effect. We never rely
    // on the cursor, so that difference does not matter here.
    #[cfg(windows)]
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        use std::os::windows::fs::FileExt;
        self.file.seek_read(buf, offset)
    }

    // Anything else, such as WebAssembly (Chapter 25): there is no
    // positioned read. On wasm32-unknown-unknown `File::open` already fails,
    // so a FileSource never exists there; this keeps the crate compiling.
    #[cfg(not(any(unix, windows)))]
    fn read_at(&self, _offset: u64, _buf: &mut [u8]) -> io::Result<usize> {
        let _ = &self.file;
        Err(io::Error::new(io::ErrorKind::Unsupported, "positioned reads are not available on this platform"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mem_source_reads_and_stops_at_end() {
        let src = MemSource::new(b"%PDF-2.0".to_vec());
        assert_eq!(src.len(), 8);
        assert_eq!(src.read_vec(1, 3).unwrap(), b"PDF");
        assert_eq!(src.read_vec(6, 10).unwrap(), b".0");
        assert_eq!(src.read_vec(8, 4).unwrap(), b"");
    }
}

/// Chapter 25: wraps another source and counts the reads made through it,
/// so a benchmark can say how often the parser went back to the file.
pub struct CountingSource<S> {
    inner: S,
    reads: std::cell::Cell<u64>,
    bytes: std::cell::Cell<u64>,
}

impl<S: ByteSource> CountingSource<S> {
    pub fn new(inner: S) -> Self {
        Self { inner, reads: 0.into(), bytes: 0.into() }
    }
}

/// A handle on the counters that stays usable after the source has been
/// boxed and handed to a `Document`.
#[derive(Clone)]
pub struct Counters(std::rc::Rc<CountingSource<MemSource>>);

impl Counters {
    /// (reads, bytes) so far.
    pub fn get(&self) -> (u64, u64) {
        (self.0.reads.get(), self.0.bytes.get())
    }
}

impl ByteSource for Counters {
    fn len(&self) -> u64 {
        self.0.len()
    }
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read_at(offset, buf)
    }
}

impl Counters {
    pub fn new(src: MemSource) -> Self {
        Counters(std::rc::Rc::new(CountingSource::new(src)))
    }
}

impl<S: ByteSource> ByteSource for CountingSource<S> {
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read_at(offset, buf)?;
        self.reads.set(self.reads.get() + 1);
        self.bytes.set(self.bytes.get() + n as u64);
        Ok(n)
    }
}
