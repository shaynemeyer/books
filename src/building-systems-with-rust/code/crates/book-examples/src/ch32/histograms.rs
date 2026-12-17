//! Section 32.5: why averages hide slow requests, and how buckets find them.

/// Upper bounds in milliseconds. A last bucket holds everything slower.
pub const BOUNDS_MS: [f64; 8] = [1.0, 5.0, 10.0, 50.0, 100.0, 500.0, 1_000.0, 5_000.0];

#[derive(Debug, Clone, Default)]
pub struct Buckets([u64; BOUNDS_MS.len() + 1]);

impl Buckets {
    pub fn of(samples_ms: &[f64]) -> Self {
        let mut buckets = Self::default();
        for &sample in samples_ms {
            buckets.0[BOUNDS_MS.partition_point(|&bound| bound < sample)] += 1;
        }
        buckets
    }

    /// Histograms with the same bounds add up, bucket by bucket.
    pub fn merge(&self, other: &Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] + other.0[i]))
    }

    /// The bucket `(lower, upper]` that holds quantile `q`. The exact value is gone.
    pub fn quantile(&self, q: f64) -> (f64, f64) {
        let rank = (q * self.0.iter().sum::<u64>() as f64).ceil() as u64;
        let mut seen = 0;
        let bucket = self
            .0
            .iter()
            .position(|count| {
                seen += count;
                seen >= rank
            })
            .expect("q is at most 1");
        let lower = if bucket == 0 {
            0.0
        } else {
            BOUNDS_MS[bucket - 1]
        };
        let upper = BOUNDS_MS.get(bucket).copied().unwrap_or(f64::INFINITY);
        (lower, upper)
    }
}

pub fn mean(samples: &[f64]) -> f64 {
    samples.iter().sum::<f64>() / samples.len() as f64
}

/// The exact quantile, by the nearest-rank rule. It needs every sample.
pub fn exact_quantile(samples: &[f64], q: f64) -> f64 {
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted[(q * sorted.len() as f64).ceil() as usize - 1]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 980 requests take 2 ms, and 20 take 2 seconds.
    fn two_percent_slow() -> Vec<f64> {
        [vec![2.0; 980], vec![2_000.0; 20]].concat()
    }

    #[test]
    fn the_mean_describes_no_request_at_all() {
        let samples = two_percent_slow();
        assert!((mean(&samples) - 41.96).abs() < 1e-9);
        assert_eq!(exact_quantile(&samples, 0.5), 2.0);
        assert_eq!(exact_quantile(&samples, 0.99), 2_000.0);

        let buckets = Buckets::of(&samples);
        assert_eq!(buckets.quantile(0.5), (1.0, 5.0));
        assert_eq!(buckets.quantile(0.99), (1_000.0, 5_000.0));
    }

    #[test]
    fn percentiles_cannot_be_averaged_but_buckets_can_be_added() {
        let busy = vec![2.0; 9_900];
        let sick = vec![2_000.0; 100];
        let averaged = (exact_quantile(&busy, 0.99) + exact_quantile(&sick, 0.99)) / 2.0;
        assert_eq!(averaged, 1_001.0);

        let everyone = [busy.clone(), sick.clone()].concat();
        assert_eq!(exact_quantile(&everyone, 0.99), 2.0);
        let merged = Buckets::of(&busy).merge(&Buckets::of(&sick));
        assert_eq!(merged.quantile(0.99), (1.0, 5.0));
    }
}
