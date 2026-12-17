//! Section 30.3: Memory profiling — tracking allocation counts, total churn,
//! live bytes, and peak live heap bytes.
//!
//! See `crates/book-examples/tests/ch30_alloc_profile.rs` for the full
//! integration test binary that installs a `#[global_allocator]` wrapper over
//! `std::alloc::System` to measure real allocations in Projects B and D.

#![forbid(unsafe_code)]

/// Point-in-time allocation counters captured from a counting `GlobalAlloc`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AllocSnapshot {
    pub alloc_calls: u64,
    pub dealloc_calls: u64,
    pub realloc_calls: u64,
    pub bytes_allocated: u64,
    pub bytes_deallocated: u64,
    pub peak_live_bytes: u64,
}

/// Difference between two snapshots, isolating allocations caused by one region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllocDelta {
    pub alloc_calls: u64,
    pub dealloc_calls: u64,
    pub realloc_calls: u64,
    pub total_bytes_allocated: u64,
    pub net_live_bytes: i64,
    pub peak_live_bytes: u64,
}

impl AllocSnapshot {
    /// Returns the currently live bytes tracked by the allocator.
    pub fn live_bytes(&self) -> u64 {
        self.bytes_allocated.saturating_sub(self.bytes_deallocated)
    }

    /// Computes allocation churn between `before` and `self`.
    pub fn delta_since(&self, before: Self) -> AllocDelta {
        let alloc_bytes = self.bytes_allocated.saturating_sub(before.bytes_allocated);
        let dealloc_bytes = self
            .bytes_deallocated
            .saturating_sub(before.bytes_deallocated);
        let net_live_bytes = (alloc_bytes as i64) - (dealloc_bytes as i64);
        AllocDelta {
            alloc_calls: self.alloc_calls.saturating_sub(before.alloc_calls),
            dealloc_calls: self.dealloc_calls.saturating_sub(before.dealloc_calls),
            realloc_calls: self.realloc_calls.saturating_sub(before.realloc_calls),
            total_bytes_allocated: alloc_bytes,
            net_live_bytes,
            peak_live_bytes: self.peak_live_bytes,
        }
    }
}

/// Classifies a memory profile into its dominant optimization opportunity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeapProfileDiagnosis {
    /// Zero or near-zero allocations on the hot path.
    ZeroChurn,
    /// Many short-lived allocations freed quickly (`net_live_bytes` small, `total_bytes_allocated` huge).
    HighChurnShortLived,
    /// Growing retained memory (`net_live_bytes` remains elevated after work finishes).
    RetainedGrowth,
}

/// Diagnoses whether a measured delta exhibits zero churn, high temporary churn,
/// or retained memory growth.
pub fn diagnose_heap_delta(delta: AllocDelta) -> HeapProfileDiagnosis {
    if delta.alloc_calls == 0 && delta.realloc_calls == 0 {
        HeapProfileDiagnosis::ZeroChurn
    } else if delta.net_live_bytes > 0
        && (delta.net_live_bytes as u64) * 2 >= delta.total_bytes_allocated
    {
        HeapProfileDiagnosis::RetainedGrowth
    } else {
        HeapProfileDiagnosis::HighChurnShortLived
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_zero_churn_short_lived_churn_and_retained_growth() {
        let base = AllocSnapshot {
            alloc_calls: 10,
            dealloc_calls: 8,
            realloc_calls: 0,
            bytes_allocated: 1_024,
            bytes_deallocated: 512,
            peak_live_bytes: 512,
        };
        assert_eq!(base.live_bytes(), 512);

        // Zero allocations during hot path (e.g. KvEngine::get_into).
        let zero = base.delta_since(base);
        assert_eq!(diagnose_heap_delta(zero), HeapProfileDiagnosis::ZeroChurn);

        // High short-lived churn (allocated 100 KB, freed all 100 KB).
        let churn_after = AllocSnapshot {
            alloc_calls: 1_010,
            dealloc_calls: 1_008,
            realloc_calls: 0,
            bytes_allocated: 101_024,
            bytes_deallocated: 100_512,
            peak_live_bytes: 1_536,
        };
        assert_eq!(
            diagnose_heap_delta(churn_after.delta_since(base)),
            HeapProfileDiagnosis::HighChurnShortLived
        );

        // Retained memory growth (e.g. unbounded cache or leak).
        let retained_after = AllocSnapshot {
            alloc_calls: 110,
            dealloc_calls: 8,
            realloc_calls: 0,
            bytes_allocated: 101_024,
            bytes_deallocated: 512,
            peak_live_bytes: 100_512,
        };
        assert_eq!(
            diagnose_heap_delta(retained_after.delta_since(base)),
            HeapProfileDiagnosis::RetainedGrowth
        );
    }
}
