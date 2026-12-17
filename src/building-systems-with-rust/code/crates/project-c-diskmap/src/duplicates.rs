//! Content-based duplicate file detection for Project C (`diskmap`).
//!
//! Uses a three-stage filter to avoid unnecessary disk I/O:
//! 1. Group non-empty regular files by logical byte size (skipping hard links
//!    sharing `(device_id, inode)` and pure APFS clones sharing `(device_id, clone_id)`,
//!    since those already share physical disk blocks).
//! 2. Hash the first 4 KiB of every same-size candidate in parallel.
//! 3. Stream full FIPS 180-4 SHA-256 digests in parallel across candidates whose
//!    size and 4 KiB prefix both match, polling [`ScanControl::is_cancelled`]
//!    between every 64 KiB read chunk.

#![forbid(unsafe_code)]

use crate::inspect_file;
use crate::progress::ScanControl;
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::thread;

const PREFIX_LEN: usize = 4_096;
const HASH_CHUNK_LEN: usize = 65_536;

// FIPS 180-4 initial hash values (first 32 bits of fractional parts of square roots of first 8 primes).
const H0: [u32; 8] = [
    0x6a09_e667,
    0xbb67_ae85,
    0x3c6e_f372,
    0xa54f_f53a,
    0x510e_527f,
    0x9b05_688c,
    0x1f83_d9ab,
    0x5be0_cd19,
];

// FIPS 180-4 round constants (first 32 bits of fractional parts of cube roots of first 64 primes).
const K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// Streaming pure-Rust FIPS 180-4 SHA-256 hasher (zero external dependencies).
#[derive(Debug, Clone)]
pub struct Sha256 {
    state: [u32; 8],
    buf: [u8; 64],
    buf_len: usize,
    total_bytes: u64,
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha256 {
    pub const fn new() -> Self {
        Self {
            state: H0,
            buf: [0; 64],
            buf_len: 0,
            total_bytes: 0,
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.total_bytes = self.total_bytes.wrapping_add(data.len() as u64);

        if self.buf_len > 0 {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                self.compress(&block);
                self.buf_len = 0;
            }
        }

        let (chunks, remainder) = data.as_chunks::<64>();
        for chunk in chunks {
            self.compress(chunk);
        }

        if !remainder.is_empty() {
            self.buf[..remainder.len()].copy_from_slice(remainder);
            self.buf_len = remainder.len();
        }
    }

    pub fn finalize(mut self) -> [u8; 32] {
        let total_bits = self.total_bytes.wrapping_mul(8);
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;

        if self.buf_len > 56 {
            self.buf[self.buf_len..64].fill(0);
            let block = self.buf;
            self.compress(&block);
            self.buf_len = 0;
        }

        self.buf[self.buf_len..56].fill(0);
        self.buf[56..64].copy_from_slice(&total_bits.to_be_bytes());
        let block = self.buf;
        self.compress(&block);

        let mut out = [0_u8; 32];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 4..(i + 1) * 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0_u32; 64];
        let (words, _) = block.as_chunks::<4>();
        for (slot, chunk) in w[..16].iter_mut().zip(words) {
            *slot = u32::from_be_bytes(*chunk);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
        self.state[5] = self.state[5].wrapping_add(f);
        self.state[6] = self.state[6].wrapping_add(g);
        self.state[7] = self.state[7].wrapping_add(h);
    }
}

/// Computes the SHA-256 digest of an in-memory byte slice.
pub fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize()
}

/// Formats a 32-byte SHA-256 digest as 64 lowercase hexadecimal ASCII characters.
pub fn format_hex(digest: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in digest {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Hashes at most `max_bytes` from `path` (or the entire file when `max_bytes` is `None`),
/// checking `control.is_cancelled()` between every 64 KiB chunk.
///
/// Returns `Ok(None)` if cancelled mid-file.
pub fn sha256_file_cancellable(
    path: &Path,
    max_bytes: Option<usize>,
    control: Option<&ScanControl>,
) -> io::Result<Option<[u8; 32]>> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0_u8; HASH_CHUNK_LEN];
    let mut remaining = max_bytes;

    loop {
        if control.is_some_and(ScanControl::is_cancelled) {
            return Ok(None);
        }
        let to_read = match remaining {
            Some(0) => break,
            Some(r) => r.min(buf.len()),
            None => buf.len(),
        };
        let n = file.read(&mut buf[..to_read])?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        if let Some(r) = &mut remaining {
            *r -= n;
        }
    }

    Ok(Some(hasher.finalize()))
}

/// A set of two or more distinct files with identical content and size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateGroup {
    pub size_bytes: u64,
    pub sha256: [u8; 32],
    pub paths: Vec<PathBuf>,
}

impl DuplicateGroup {
    /// Bytes reclaimable by keeping one copy and trashing the remaining `len - 1`.
    pub fn reclaimable_bytes(&self) -> u64 {
        self.size_bytes
            .saturating_mul(self.paths.len().saturating_sub(1) as u64)
    }
}

/// Result of a content-based duplicate scan over a directory tree.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DuplicateReport {
    /// Duplicate groups ordered largest `reclaimable_bytes()` first.
    pub groups: Vec<DuplicateGroup>,
    /// Total bytes reclaimable across all groups.
    pub reclaimable_bytes: u64,
    /// Number of full-file SHA-256 hashes actually executed (Stage 3).
    pub full_hashes_computed: u64,
    /// Number of filesystem/read errors skipped during duplicate scanning.
    pub errors: u64,
    /// `true` if `control` requested cooperative cancellation before completion.
    pub cancelled: bool,
}

/// Scans `root` for duplicate regular files using `workers` threads and optional
/// cooperative [`ScanControl`] cancellation.
///
/// Hard links sharing `(device_id, inode)` and pure APFS clones sharing
/// `(device_id, clone_id)` are excluded from duplicate groups because they
/// already share physical storage extents.
pub fn find_duplicates(
    root: impl AsRef<Path>,
    workers: usize,
    control: Option<&ScanControl>,
) -> io::Result<DuplicateReport> {
    let root = root.as_ref();
    let _ = fs::read_dir(root)?;

    let mut by_size: BTreeMap<u64, Vec<PathBuf>> = BTreeMap::new();
    let mut seen_inodes: HashSet<(u64, u64)> = HashSet::new();
    let mut seen_clones: HashSet<(u64, u64)> = HashSet::new();
    let mut stack = vec![root.to_path_buf()];
    let mut errors = 0_u64;

    // Stage 1: collect non-empty regular files grouped by exact logical size.
    while let Some(dir) = stack.pop() {
        if control.is_some_and(ScanControl::is_cancelled) {
            return Ok(DuplicateReport {
                errors,
                cancelled: true,
                ..DuplicateReport::default()
            });
        }
        let entries = match fs::read_dir(&dir) {
            Ok(rd) => rd,
            Err(_) => {
                errors += 1;
                continue;
            }
        };
        for entry_res in entries {
            if control.is_some_and(ScanControl::is_cancelled) {
                return Ok(DuplicateReport {
                    errors,
                    cancelled: true,
                    ..DuplicateReport::default()
                });
            }
            let entry = match entry_res {
                Ok(e) => e,
                Err(_) => {
                    errors += 1;
                    continue;
                }
            };
            let ft = match entry.file_type() {
                Ok(ft) => ft,
                Err(_) => {
                    errors += 1;
                    continue;
                }
            };
            let path = entry.path();
            if ft.is_symlink() {
                continue;
            } else if ft.is_dir() {
                stack.push(path);
            } else if ft.is_file() {
                let meta = match inspect_file(&path) {
                    Ok(m) => m,
                    Err(_) => {
                        errors += 1;
                        continue;
                    }
                };
                if meta.logical_bytes == 0 {
                    continue;
                }
                if meta.is_hard_linked()
                    && let (Some(dev), Some(ino)) = (meta.device_id, meta.inode)
                    && !seen_inodes.insert((dev, ino))
                {
                    continue;
                }
                if let (Some(dev), Some(cid)) = (meta.device_id, meta.clone.clone_id)
                    && !seen_clones.insert((dev, cid))
                {
                    continue;
                }
                by_size.entry(meta.logical_bytes).or_default().push(path);
            }
        }
    }

    // Keep only size buckets with at least 2 distinct files.
    let size_candidates: Vec<(u64, PathBuf)> = by_size
        .into_iter()
        .filter(|(_, paths)| paths.len() >= 2)
        .flat_map(|(size, paths)| paths.into_iter().map(move |p| (size, p)))
        .collect();

    if size_candidates.is_empty() {
        return Ok(DuplicateReport {
            errors,
            cancelled: control.is_some_and(ScanControl::is_cancelled),
            ..DuplicateReport::default()
        });
    }

    let workers = workers.max(1);
    let atomic_errors = AtomicU64::new(errors);

    type DigestBuckets = BTreeMap<(u64, [u8; 32]), Vec<PathBuf>>;

    // Stage 2: parallel 4 KiB prefix hash over same-size candidates.
    let prefix_buckets: Mutex<DigestBuckets> = Mutex::new(BTreeMap::new());
    let next_idx = AtomicUsize::new(0);
    let size_candidates_ref = &size_candidates;
    let prefix_buckets_ref = &prefix_buckets;
    let next_idx_ref = &next_idx;
    let atomic_errors_ref = &atomic_errors;

    thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(move || {
                loop {
                    if control.is_some_and(ScanControl::is_cancelled) {
                        break;
                    }
                    let idx = next_idx_ref.fetch_add(1, Ordering::Relaxed);
                    let Some((size, path)) = size_candidates_ref.get(idx) else {
                        break;
                    };
                    match sha256_file_cancellable(path, Some(PREFIX_LEN), control) {
                        Ok(Some(digest)) => {
                            let mut guard = prefix_buckets_ref.lock().expect("prefix map poisoned");
                            guard.entry((*size, digest)).or_default().push(path.clone());
                        }
                        Ok(None) => break,
                        Err(_) => {
                            atomic_errors_ref.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                }
            });
        }
    });

    if control.is_some_and(ScanControl::is_cancelled) {
        return Ok(DuplicateReport {
            errors: atomic_errors.into_inner(),
            cancelled: true,
            ..DuplicateReport::default()
        });
    }

    // Stage 3: full SHA-256 only for files that share BOTH size and 4 KiB prefix.
    let full_candidates: Vec<(u64, PathBuf)> = prefix_buckets
        .into_inner()
        .expect("prefix map poisoned")
        .into_iter()
        .filter(|(_, paths)| paths.len() >= 2)
        .flat_map(|((size, _), paths)| paths.into_iter().map(move |p| (size, p)))
        .collect();

    let full_buckets: Mutex<DigestBuckets> = Mutex::new(BTreeMap::new());
    let full_next = AtomicUsize::new(0);
    let full_hashed = AtomicU64::new(0);
    let full_candidates_ref = &full_candidates;
    let full_buckets_ref = &full_buckets;
    let full_next_ref = &full_next;
    let full_hashed_ref = &full_hashed;

    thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(move || {
                loop {
                    if control.is_some_and(ScanControl::is_cancelled) {
                        break;
                    }
                    let idx = full_next_ref.fetch_add(1, Ordering::Relaxed);
                    let Some((size, path)) = full_candidates_ref.get(idx) else {
                        break;
                    };
                    match sha256_file_cancellable(path, None, control) {
                        Ok(Some(digest)) => {
                            full_hashed_ref.fetch_add(1, Ordering::Relaxed);
                            let mut guard = full_buckets_ref.lock().expect("full map poisoned");
                            guard.entry((*size, digest)).or_default().push(path.clone());
                        }
                        Ok(None) => break,
                        Err(_) => {
                            atomic_errors_ref.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                }
            });
        }
    });

    let cancelled = control.is_some_and(ScanControl::is_cancelled);
    let mut groups: Vec<DuplicateGroup> = full_buckets
        .into_inner()
        .expect("full map poisoned")
        .into_iter()
        .filter(|(_, paths)| paths.len() >= 2)
        .map(|((size_bytes, sha256), mut paths)| {
            paths.sort();
            DuplicateGroup {
                size_bytes,
                sha256,
                paths,
            }
        })
        .collect();

    groups.sort_by(|a, b| {
        b.reclaimable_bytes()
            .cmp(&a.reclaimable_bytes())
            .then_with(|| a.sha256.cmp(&b.sha256))
    });

    let reclaimable_bytes: u64 = groups.iter().map(DuplicateGroup::reclaimable_bytes).sum();

    Ok(DuplicateReport {
        groups,
        reclaimable_bytes,
        full_hashes_computed: full_hashed.into_inner(),
        errors: atomic_errors.into_inner(),
        cancelled,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("diskmap-dup-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn sha256_matches_nist_fips_180_4_vectors() {
        assert_eq!(
            format_hex(&sha256_bytes(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            format_hex(&sha256_bytes(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            format_hex(&sha256_bytes(
                b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
            )),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn find_duplicates_uses_prefix_filter_and_skips_hard_links() {
        let root = temp_dir("groups");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("a")).unwrap();
        fs::create_dir_all(root.join("b")).unwrap();

        // Two true duplicates (8 KiB each).
        let payload = vec![0x42_u8; 8_192];
        let dup1 = root.join("a/photo.bin");
        let dup2 = root.join("b/photo-copy.bin");
        fs::write(&dup1, &payload).unwrap();
        fs::write(&dup2, &payload).unwrap();

        // A hard link to `dup1` must NOT be reported as a separate wasteful duplicate.
        fs::hard_link(&dup1, root.join("b/photo-hardlink.bin")).unwrap();

        // Same size (8 KiB), DIFFERENT prefix -> filtered out at Stage 2 without full hash!
        let mut diff_prefix = vec![0x42_u8; 8_192];
        diff_prefix[0] = 0x99;
        fs::write(root.join("a/other-8k.bin"), &diff_prefix).unwrap();

        // Unique size -> filtered out at Stage 1!
        fs::write(root.join("a/unique.bin"), b"just-once").unwrap();

        let report = find_duplicates(&root, 2, None).unwrap();
        assert!(!report.cancelled);
        assert_eq!(report.groups.len(), 1);
        assert_eq!(report.groups[0].size_bytes, 8_192);
        // On Unix, `inspect_file` exposes `(device_id, inode)` and `nlink`, so
        // `photo-hardlink.bin` is skipped as a hard link; on Windows the portable
        // fallback has no stable inode API and treats it as a third path.
        let expected_paths = if cfg!(unix) { 2 } else { 3 };
        assert_eq!(report.groups[0].paths.len(), expected_paths);
        assert_eq!(
            report.reclaimable_bytes,
            8_192 * (expected_paths as u64 - 1)
        );
        // `other-8k.bin` was eliminated at Stage 2 before Stage 3 full hashing.
        assert_eq!(report.full_hashes_computed, expected_paths as u64);

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn find_duplicates_stops_immediately_when_cancelled() {
        let root = temp_dir("cancel");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("x.bin"), vec![1_u8; 4_096]).unwrap();
        fs::write(root.join("y.bin"), vec![1_u8; 4_096]).unwrap();

        let control = ScanControl::new();
        control.cancel();
        let report = find_duplicates(&root, 2, Some(&control)).unwrap();
        assert!(report.cancelled);
        assert!(report.groups.is_empty());
        assert_eq!(report.full_hashes_computed, 0);

        fs::remove_dir_all(&root).unwrap();
    }
}
