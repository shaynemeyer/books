//! Chapter 26 integration: O(1) Zstandard archive sizing powered by Project E (`archive`).
//!
//! Reads only the leading 18-byte Zstandard frame header (RFC 8878) to report
//! compressed vs. declared uncompressed bytes without decompressing a single byte.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use archive::{ContentSize, inspect_frame_header};

/// Maximum size of a Zstandard frame header in bytes (RFC 8878 §3.1.1.1).
const ZSTD_MAX_HEADER_BYTES: usize = 18;

/// Compressed and header-declared uncompressed sizes for one `.zst` archive file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveEntrySize {
    pub path: PathBuf,
    pub compressed_bytes: u64,
    pub uncompressed_bytes: Option<u64>,
}

impl ArchiveEntrySize {
    /// Expansion factor (`uncompressed / compressed`), or `None` if unknown or empty.
    pub fn expansion_ratio(&self) -> Option<f64> {
        let uncompressed = self.uncompressed_bytes?;
        if self.compressed_bytes == 0 {
            return None;
        }
        Some(uncompressed as f64 / self.compressed_bytes as f64)
    }
}

/// Aggregated archive-sizing report across all `.zst` files under a directory tree.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArchiveSizeSummary {
    pub archives: Vec<ArchiveEntrySize>,
    pub total_compressed_bytes: u64,
    pub total_known_uncompressed_bytes: u64,
    pub unknown_size_count: usize,
}

/// Inspects a single `.zst` file in O(1) time by reading at most 18 header bytes.
pub fn inspect_zstd_archive(path: impl AsRef<Path>) -> io::Result<ArchiveEntrySize> {
    let path = path.as_ref();
    let mut file = File::open(path)?;
    let compressed_bytes = file.metadata()?.len();

    let mut header = [0u8; ZSTD_MAX_HEADER_BYTES];
    let mut read_len = 0usize;
    while read_len < header.len() {
        let n = file.read(&mut header[read_len..])?;
        if n == 0 {
            break;
        }
        read_len += n;
    }

    let content = inspect_frame_header(&header[..read_len])
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;

    let uncompressed_bytes = match content {
        ContentSize::Known(sz) => Some(sz),
        ContentSize::Unknown => None,
    };

    Ok(ArchiveEntrySize {
        path: path.to_path_buf(),
        compressed_bytes,
        uncompressed_bytes,
    })
}

/// Recursively finds `.zst` files under `root` and summarizes their compressed vs.
/// header-declared uncompressed footprints using Project E.
pub fn summarize_zstd_dir(root: impl AsRef<Path>) -> io::Result<ArchiveSizeSummary> {
    let mut summary = ArchiveSizeSummary::default();
    let mut stack = vec![root.as_ref().to_path_buf()];

    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            let path = entry.path();
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                stack.push(path);
            } else if file_type.is_file()
                && path.extension().and_then(|e| e.to_str()) == Some("zst")
            {
                let info = inspect_zstd_archive(&path)?;
                summary.total_compressed_bytes += info.compressed_bytes;
                match info.uncompressed_bytes {
                    Some(sz) => summary.total_known_uncompressed_bytes += sz,
                    None => summary.unknown_size_count += 1,
                }
                summary.archives.push(info);
            }
        }
    }

    summary.archives.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("diskmap-arch-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn summarizes_known_and_streaming_zstd_archives_via_project_e() {
        let root = temp_dir("zst");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("nested")).unwrap();

        // 1. One-shot frame with known header content size.
        let payload = b"diskmap archive sizing test line\n".repeat(512);
        let known_bytes = archive::compress_bytes(&payload, 3).unwrap();
        fs::write(root.join("known.log.zst"), &known_bytes).unwrap();

        // 2. Streaming frame without pledged size (ContentSize::Unknown).
        let mut enc = archive::Encoder::new(Vec::new(), 3).unwrap();
        enc.write_all(b"streaming payload without pledged size\n")
            .unwrap();
        let unknown_bytes = enc.finish().unwrap();
        fs::write(root.join("nested/stream.zst"), &unknown_bytes).unwrap();

        // 3. Non-.zst file ignored cleanly.
        fs::write(root.join("notes.txt"), b"ignored").unwrap();

        let summary = summarize_zstd_dir(&root).unwrap();
        assert_eq!(summary.archives.len(), 2);
        assert_eq!(
            summary.total_compressed_bytes,
            (known_bytes.len() + unknown_bytes.len()) as u64
        );
        assert_eq!(summary.total_known_uncompressed_bytes, payload.len() as u64);
        assert_eq!(summary.unknown_size_count, 1);

        let known = summary
            .archives
            .iter()
            .find(|a| a.path.ends_with("known.log.zst"))
            .unwrap();
        assert_eq!(known.uncompressed_bytes, Some(payload.len() as u64));
        assert!(known.expansion_ratio().unwrap() > 10.0);

        fs::remove_dir_all(&root).unwrap();
    }
}
