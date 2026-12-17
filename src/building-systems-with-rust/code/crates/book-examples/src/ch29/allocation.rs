//! Section 29.3: Eliminating heap allocation overhead.

use std::borrow::Cow;
use std::fmt::Write as _;
use std::sync::Arc;

/// Naive loop allocating a fresh `String` on every iteration via `format!`.
pub fn format_lines_naive(values: &[u64]) -> usize {
    let mut total_bytes = 0_usize;
    for &v in values {
        let line = format!("latency_us={v}\n");
        total_bytes += line.len();
    }
    total_bytes
}

/// Optimized loop reusing one pre-allocated `String` scratch buffer via
/// `clear()`, performing exactly 1 heap allocation regardless of `values.len()`.
pub fn format_lines_reused(values: &[u64]) -> usize {
    let mut buf = String::with_capacity(32);
    let mut total_bytes = 0_usize;
    for &v in values {
        buf.clear();
        let _ = writeln!(&mut buf, "latency_us={v}");
        total_bytes += buf.len();
    }
    total_bytes
}

/// Normalizes an HTTP header name with zero allocation when it is already
/// lowercase and free of surrounding whitespace.
pub fn normalize_header(raw: &str) -> Cow<'_, str> {
    let trimmed = raw.trim();
    if trimmed.bytes().all(|b| !b.is_ascii_uppercase()) {
        Cow::Borrowed(trimmed)
    } else {
        Cow::Owned(trimmed.to_ascii_lowercase())
    }
}

/// Small-buffer optimization (stack fast path with heap spill), illustrating
/// the core principle behind `SmallVec` and `CompactString` in pure safe Rust.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InlineBytes<const N: usize> {
    Inline { len: usize, buf: [u8; N] },
    Heap(Vec<u8>),
}

impl<const N: usize> InlineBytes<N> {
    pub fn from_slice(src: &[u8]) -> Self {
        if src.len() <= N {
            let mut buf = [0_u8; N];
            buf[..src.len()].copy_from_slice(src);
            Self::Inline {
                len: src.len(),
                buf,
            }
        } else {
            Self::Heap(src.to_vec())
        }
    }

    pub fn as_slice(&self) -> &[u8] {
        match self {
            Self::Inline { len, buf } => &buf[..*len],
            Self::Heap(v) => v.as_slice(),
        }
    }

    pub fn is_inline(&self) -> bool {
        matches!(self, Self::Inline { .. })
    }
}

/// Interns repeated schema column names into shared immutable `Arc<str>` handles
/// so cloning a schema across thousands of rows copies only an 8-byte pointer +
/// atomic increment instead of heap-allocating fresh `String`s.
pub fn intern_schema(columns: &[&str]) -> Vec<Arc<str>> {
    columns.iter().map(|&c| Arc::from(c)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reused_scratch_buffer_matches_naive_output_size() {
        let values: Vec<u64> = (0..500).collect();
        assert_eq!(format_lines_naive(&values), format_lines_reused(&values));
    }

    #[test]
    fn cow_borrows_clean_headers_and_allocates_only_when_needed() {
        let clean = normalize_header("content-type");
        assert!(matches!(clean, Cow::Borrowed("content-type")));

        let dirty = normalize_header("  X-Request-ID ");
        assert!(matches!(dirty, Cow::Owned(ref s) if s == "x-request-id"));
    }

    #[test]
    fn inline_bytes_uses_stack_up_to_n_and_spills_above_n() {
        let small = InlineBytes::<64>::from_slice(b"short-key");
        assert!(small.is_inline());
        assert_eq!(small.as_slice(), b"short-key");

        let large_src = vec![b'a'; 100];
        let large = InlineBytes::<64>::from_slice(&large_src);
        assert!(!large.is_inline());
        assert_eq!(large.as_slice(), large_src.as_slice());
    }

    #[test]
    fn interned_schema_shares_allocations() {
        let schema = intern_schema(&["service", "status", "latency_ms"]);
        let clone = Arc::clone(&schema[0]);
        assert!(Arc::ptr_eq(&schema[0], &clone));
    }
}
