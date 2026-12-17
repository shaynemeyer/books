//! Section 29.4: Branch prediction, branchless selection, and `cold_path`.

use std::hint::{cold_path, select_unpredictable};

/// Deterministic xorshift64 pseudo-random generator for reproducible branch
/// benchmarks across runs and machines.
pub fn generate_random_u32(len: usize, seed: u64) -> Vec<u32> {
    let mut state = if seed == 0 {
        0x9E37_79B9_7F4A_7C15
    } else {
        seed
    };
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        out.push((state & 0xFF) as u32);
    }
    out
}

/// Classic data-dependent conditional branch: fast on sorted inputs (~0%
/// mispredictions) and slow on uniform random inputs near the midpoint (~50%
/// mispredictions).
#[inline(never)]
pub fn sum_above_branchy(data: &[u32], threshold: u32) -> u64 {
    let mut total = 0_u64;
    for &x in data {
        if x >= threshold {
            // `black_box`-free simple body; on some CPUs LLVM may still
            // if-convert this unless kept nontrivial, so see `count_and_sum_branchy`.
            total = total.wrapping_add(u64::from(x));
        }
    }
    total
}

/// Branchy conditional loop with a tiny non-trivial body (`if` stays a real
/// hardware branch rather than being collapsed into `csel`/`cmov`).
/// Fast on sorted inputs (~0% mispredictions), slow on unsorted inputs (~50%
/// mispredictions).
#[inline(never)]
pub fn count_and_sum_branchy(data: &[u32], threshold: u32) -> (u64, u64) {
    let mut sum = 0_u64;
    let mut count = 0_u64;
    for &x in data {
        if x >= threshold {
            // Two dependent updates + a cold branch keep LLVM emitting a true
            // conditional branch on both AArch64 and x86-64.
            let v = u64::from(x);
            sum = sum.wrapping_add(v.wrapping_mul(v));
            count = count.wrapping_add(1);
            if count == u64::MAX {
                cold_path();
                sum = 0;
            }
        }
    }
    (count, sum)
}

/// Branchless equivalent using Rust 1.88+'s `std::hint::select_unpredictable`,
/// which lowers to conditional-select instructions (`csel` on AArch64, `cmov`
/// on x86-64) with zero branch misprediction penalty on unsorted inputs.
#[inline(never)]
pub fn count_and_sum_branchless(data: &[u32], threshold: u32) -> (u64, u64) {
    let mut sum = 0_u64;
    let mut count = 0_u64;
    for &x in data {
        let keep = x >= threshold;
        let v = u64::from(x);
        let add_sum = select_unpredictable(keep, v.wrapping_mul(v), 0_u64);
        let add_cnt = select_unpredictable(keep, 1_u64, 0_u64);
        sum = sum.wrapping_add(add_sum);
        count = count.wrapping_add(add_cnt);
    }
    (count, sum)
}

/// Pure arithmetic branchless selection using `bool as u64`.
#[inline(never)]
pub fn sum_above_branchless_mask(data: &[u32], threshold: u32) -> u64 {
    let mut total = 0_u64;
    for &x in data {
        let mask = u64::from(x >= threshold);
        total = total.wrapping_add(mask * u64::from(x));
    }
    total
}

/// Uses Rust 1.95+'s `std::hint::cold_path()` to hint that HTTP 5xx responses
/// are rare so the compiler keeps the 2xx path straight-line in the instruction
/// cache.
pub fn classify_http_status(status: u16) -> &'static str {
    if (200..300).contains(&status) {
        "ok"
    } else if (400..500).contains(&status) {
        cold_path();
        "client_error"
    } else {
        cold_path();
        "server_error"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn branchy_and_branchless_implementations_agree_exactly() {
        let unsorted = generate_random_u32(4_096, 42);
        let mut sorted = unsorted.clone();
        sorted.sort_unstable();

        let threshold = 128;
        assert_eq!(
            sum_above_branchy(&unsorted, threshold),
            sum_above_branchless_mask(&unsorted, threshold)
        );
        assert_eq!(
            sum_above_branchy(&sorted, threshold),
            sum_above_branchless_mask(&unsorted, threshold)
        );

        assert_eq!(
            count_and_sum_branchy(&unsorted, threshold),
            count_and_sum_branchless(&unsorted, threshold)
        );
        assert_eq!(
            count_and_sum_branchy(&sorted, threshold),
            count_and_sum_branchless(&sorted, threshold)
        );
    }

    #[test]
    fn cold_path_classifier_handles_all_classes() {
        assert_eq!(classify_http_status(200), "ok");
        assert_eq!(classify_http_status(404), "client_error");
        assert_eq!(classify_http_status(503), "server_error");
    }
}
