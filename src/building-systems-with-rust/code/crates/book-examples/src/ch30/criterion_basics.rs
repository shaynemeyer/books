//! Section 30.1: Benchmarking with Criterion — statistical concepts,
//! outlier classification, linear-regression iteration slope, and why
//! stable Rust uses Criterion instead of nightly `#[bench]`.
//!
//! Attempting to use the built-in `#[bench]` attribute on stable Rust fails
//! with `E0554` because the `test` crate's benchmarking harness is unstable:
//!
//! ```compile_fail,E0554
//! #![feature(test)]
//! extern crate test;
//!
//! #[bench]
//! fn bench_sum(b: &mut test::Bencher) {
//!     b.iter(|| (0..100_u64).sum::<u64>());
//! }
//! ```

#![forbid(unsafe_code)]

/// Summary statistics over a sorted sample of benchmark timings (in nanoseconds).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SampleSummary {
    pub count: usize,
    pub mean_ns: f64,
    pub median_ns: f64,
    pub q1_ns: f64,
    pub q3_ns: f64,
    pub iqr_ns: f64,
    pub mild_outliers: usize,
    pub severe_outliers: usize,
}

/// Computes Tukey quartile fences (1.5x IQR mild, 3.0x IQR severe) matching
/// Criterion's outlier classification model.
pub fn summarize_samples(samples_ns: &[f64]) -> Option<SampleSummary> {
    if samples_ns.is_empty() {
        return None;
    }
    let mut sorted = samples_ns.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let n = sorted.len();

    let mean_ns = sorted.iter().sum::<f64>() / (n as f64);
    let median_ns = percentile(&sorted, 0.50);
    let q1_ns = percentile(&sorted, 0.25);
    let q3_ns = percentile(&sorted, 0.75);
    let iqr_ns = q3_ns - q1_ns;

    let mild_lo = q1_ns - 1.5 * iqr_ns;
    let mild_hi = q3_ns + 1.5 * iqr_ns;
    let severe_lo = q1_ns - 3.0 * iqr_ns;
    let severe_hi = q3_ns + 3.0 * iqr_ns;

    let mut mild_outliers = 0_usize;
    let mut severe_outliers = 0_usize;
    for &x in &sorted {
        if x < severe_lo || x > severe_hi {
            severe_outliers += 1;
        } else if x < mild_lo || x > mild_hi {
            mild_outliers += 1;
        }
    }

    Some(SampleSummary {
        count: n,
        mean_ns,
        median_ns,
        q1_ns,
        q3_ns,
        iqr_ns,
        mild_outliers,
        severe_outliers,
    })
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    let n = sorted.len();
    if n == 1 {
        return sorted[0];
    }
    let pos = p * ((n - 1) as f64);
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let frac = pos - (lo as f64);
    sorted[lo] + frac * (sorted[hi] - sorted[lo])
}

/// Estimates time per iteration via ordinary least squares through the origin:
/// `slope = sum(iters_i * time_i) / sum(iters_i^2)`.
///
/// Criterion uses this linear-sampling estimator so fixed timer overhead cancels
/// out when measuring fast functions over increasing iteration counts `1k, 2k, ..., Nk`.
pub fn ols_slope_ns_per_iter(samples: &[(u64, f64)]) -> Option<f64> {
    let mut num = 0.0_f64;
    let mut den = 0.0_f64;
    for &(iters, total_ns) in samples {
        let x = iters as f64;
        num += x * total_ns;
        den += x * x;
    }
    if den == 0.0 { None } else { Some(num / den) }
}

/// Converts per-iteration latency (in nanoseconds) and bytes processed per
/// iteration into throughput in MiB/s (1 MiB = 1,048,576 bytes).
pub fn throughput_mib_per_sec(bytes_per_iter: u64, ns_per_iter: f64) -> f64 {
    if ns_per_iter <= 0.0 {
        return 0.0;
    }
    let bytes_per_sec = (bytes_per_iter as f64) * 1e9 / ns_per_iter;
    bytes_per_sec / (1024.0 * 1024.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_mild_and_severe_tukey_outliers() {
        // Stable ~100 ns cluster with one mild outlier (106) and one severe outlier (140).
        let data = [
            98.0, 99.0, 99.5, 100.0, 100.0, 100.5, 101.0, 101.5, 102.0, 106.0, 140.0,
        ];
        let s = summarize_samples(&data).unwrap();
        assert_eq!(s.count, 11);
        assert!((s.median_ns - 100.5).abs() < 1e-6);
        assert_eq!(s.mild_outliers, 1);
        assert_eq!(s.severe_outliers, 1);
        assert!(s.mean_ns > s.median_ns);
    }

    #[test]
    fn ols_slope_recovers_exact_per_iter_cost() {
        // True cost = 12.5 ns/iter over linear sample schedule 100..=1000.
        let samples: Vec<(u64, f64)> = (1..=10)
            .map(|k| (k * 100, (k * 100) as f64 * 12.5))
            .collect();
        let slope = ols_slope_ns_per_iter(&samples).unwrap();
        assert!((slope - 12.5).abs() < 1e-9);
    }

    #[test]
    fn throughput_conversion_matches_mib_per_sec() {
        // 1 MiB in 1 ms (1,000,000 ns) == 1,000 MiB/s.
        let mib_s = throughput_mib_per_sec(1_048_576, 1_000_000.0);
        assert!((mib_s - 1_000.0).abs() < 1e-6);
    }
}
