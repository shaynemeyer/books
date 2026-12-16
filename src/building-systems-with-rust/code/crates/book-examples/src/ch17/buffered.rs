//! Section 17.3: Buffered and raw I/O.

use std::io::{self, BufRead, BufReader, Read, Write};

/// Wraps any `Write` and counts how many underlying `write()` calls occur.
#[derive(Debug)]
pub struct CountingWriter<W> {
    inner: W,
    write_calls: usize,
    bytes_written: usize,
}

impl<W> CountingWriter<W> {
    pub fn new(inner: W) -> Self {
        Self {
            inner,
            write_calls: 0,
            bytes_written: 0,
        }
    }

    pub fn write_calls(&self) -> usize {
        self.write_calls
    }

    pub fn bytes_written(&self) -> usize {
        self.bytes_written
    }

    pub fn into_inner(self) -> W {
        self.inner
    }
}

impl<W: Write> Write for CountingWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.write_calls += 1;
        let n = self.inner.write(buf)?;
        self.bytes_written += n;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// Wraps any `Read` and counts how many underlying `read()` calls occur.
pub struct CountingReader<R> {
    inner: R,
    read_calls: usize,
}

impl<R> CountingReader<R> {
    pub fn new(inner: R) -> Self {
        Self {
            inner,
            read_calls: 0,
        }
    }

    pub fn read_calls(&self) -> usize {
        self.read_calls
    }
}

impl<R: Read> Read for CountingReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.read_calls += 1;
        self.inner.read(buf)
    }
}

/// Counts lines using a single reused `String` buffer via `BufRead::read_line`,
/// avoiding per-line heap allocations (keeping Chapter 7.4's promise).
pub fn count_lines_reusing_buffer<R: Read>(reader: R) -> io::Result<(usize, usize)> {
    let mut buf_reader = BufReader::new(reader);
    let mut line = String::new();
    let mut lines = 0;
    let mut total_bytes = 0;
    loop {
        line.clear();
        let n = buf_reader.read_line(&mut line)?;
        if n == 0 {
            break;
        }
        lines += 1;
        total_bytes += n;
    }
    Ok((lines, total_bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufWriter;

    #[test]
    fn buf_writer_collapses_4096_small_writes_into_8_calls() {
        let record = b"0123456789abcde\n"; // 16 bytes
        let count = 4_096;

        // Unbuffered: 4,096 writes -> 4,096 calls.
        let mut raw = CountingWriter::new(Vec::new());
        for _ in 0..count {
            raw.write_all(record).unwrap();
        }
        assert_eq!(raw.write_calls(), 4_096);
        assert_eq!(raw.bytes_written(), 65_536);

        // Buffered (8 KiB default capacity): 65,536 / 8,192 = 8 underlying writes.
        let mut buffered = BufWriter::with_capacity(8_192, CountingWriter::new(Vec::new()));
        for _ in 0..count {
            buffered.write_all(record).unwrap();
        }
        let inner = buffered.into_inner().unwrap();
        assert_eq!(inner.write_calls(), 8);
        assert_eq!(inner.bytes_written(), 65_536);
    }

    #[test]
    fn buf_reader_reads_64kib_in_a_handful_of_calls() {
        let payload = "0123456789abcde\n".repeat(4_096);
        let mut reader = CountingReader::new(payload.as_bytes());
        let (lines, bytes) = count_lines_reusing_buffer(&mut reader).unwrap();
        assert_eq!(lines, 4_096);
        assert_eq!(bytes, 65_536);
        // 8 chunks of 8 KiB + 1 final EOF read = 9 underlying reads.
        assert_eq!(reader.read_calls(), 9);
    }
}
