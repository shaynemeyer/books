//! Section 29.1: Understanding Rust's optimization pipeline.
//!
//! `#[inline]` can only be applied to functions or closures, never structs
//! (verified by this `compile_fail` doctest):
//!
//! ```compile_fail
//! #[inline]
//! struct NotAFunction(u64);
//! ```

use std::hint::black_box;

/// Sums every element using explicit indexing inside a `0..data.len()` loop.
#[expect(clippy::needless_range_loop)]
pub fn sum_indexed(data: &[u64]) -> u64 {
    let mut total = 0_u64;
    for i in 0..data.len() {
        total = total.wrapping_add(data[i]);
    }
    total
}

/// Sums every element through a slice iterator so LLVM sees pointer traversal
/// with no per-element bounds checks.
pub fn sum_iter(data: &[u64]) -> u64 {
    data.iter().copied().fold(0_u64, u64::wrapping_add)
}

/// Slicing upfront (`&data[..n]`) proves the bound once before the loop so LLVM
/// can eliminate every bounds check inside the inner loop.
pub fn sum_prefix(data: &[u64], count: usize) -> Option<u64> {
    let prefix = data.get(..count)?;
    let mut total = 0_u64;
    for &value in prefix {
        total = total.wrapping_add(value);
    }
    Some(total)
}

/// Adds `src[i] * scale` into `dst[i]`. Because Rust guarantees `&mut [u64]`
/// cannot alias `&[u64]`, `rustc` attaches LLVM `noalias` metadata to `dst`,
/// allowing vectorization without runtime overlap checks.
pub fn add_scaled_noalias(dst: &mut [u64], src: &[u64], scale: u64) {
    for (d, &s) in dst.iter_mut().zip(src.iter()) {
        *d = d.wrapping_add(s.wrapping_mul(scale));
    }
}

/// Small hot helper marked `#[inline]` so callers in other crates can inline
/// it across crate boundaries without requiring LTO.
#[inline]
pub fn clamp_latency_us(raw_us: u64) -> u64 {
    raw_us.min(60_000_000)
}

/// Rare error formatting path kept out of the hot instruction cache with
/// `#[cold]` and `#[inline(never)]`.
#[cold]
#[inline(never)]
fn format_over_limit(value: u64, limit: u64) -> String {
    format!("latency {value} us exceeds hard ceiling {limit} us")
}

/// Fast-path validator that keeps error-string construction completely out of
/// the hot loop body.
pub fn validate_latency(value: u64, limit: u64) -> Result<u64, String> {
    if value <= limit {
        Ok(clamp_latency_us(value))
    } else {
        Err(format_over_limit(value, limit))
    }
}

/// Demonstrates `std::hint::black_box` preventing constant folding and dead-code
/// elimination during microbenchmarks.
pub fn opaque_work(seed: u64) -> u64 {
    let x = black_box(seed);
    black_box(x.wrapping_mul(6364136223846793005).wrapping_add(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_and_noalias_match_expected_values() {
        let data = [10_u64, 20, 30, 40, 50];
        assert_eq!(sum_indexed(&data), 150);
        assert_eq!(sum_iter(&data), 150);
        assert_eq!(sum_prefix(&data, 3), Some(60));
        assert_eq!(sum_prefix(&data, 99), None);

        let mut dst = [1_u64, 2, 3, 4];
        let src = [5_u64, 6, 7, 8];
        add_scaled_noalias(&mut dst, &src, 10);
        assert_eq!(dst, [51, 62, 73, 84]);
    }

    #[test]
    fn cold_error_path_and_black_box_behave_cleanly() {
        assert_eq!(validate_latency(120, 500), Ok(120));
        let err = validate_latency(900, 500).unwrap_err();
        assert!(err.contains("900"));
        assert!(err.contains("500"));
        assert_ne!(opaque_work(7), 0);
    }
}
