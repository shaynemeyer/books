//! Section 30.4: Hardware performance counters — IPC, cache & branch miss rates,
//! Top-Down Microarchitecture Analysis (TMAM), and Roofline arithmetic intensity.

#![forbid(unsafe_code)]

/// Raw hardware Performance Monitoring Unit (PMU) event counts, such as those
/// reported by Linux `perf stat` or Apple Instruments CPU Counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PmuCounters {
    pub cycles: u64,
    pub instructions: u64,
    pub branches: u64,
    pub branch_misses: u64,
    pub l1d_loads: u64,
    pub l1d_load_misses: u64,
    pub llc_loads: u64,
    pub llc_load_misses: u64,
}

impl PmuCounters {
    /// Instructions Per Cycle (IPC). Modern wide out-of-order cores (Apple M4,
    /// Zen 5, Lion Cove) can retire 4–8 instructions per cycle on well-fed code;
    /// IPC < 1.0 usually signals cache misses or branch mispredictions.
    pub fn ipc(&self) -> f64 {
        if self.cycles == 0 {
            0.0
        } else {
            (self.instructions as f64) / (self.cycles as f64)
        }
    }

    /// Branch misprediction percentage (0.0..=100.0).
    pub fn branch_miss_pct(&self) -> f64 {
        if self.branches == 0 {
            0.0
        } else {
            (self.branch_misses as f64) * 100.0 / (self.branches as f64)
        }
    }

    /// L1 data cache miss percentage (0.0..=100.0).
    pub fn l1d_miss_pct(&self) -> f64 {
        if self.l1d_loads == 0 {
            0.0
        } else {
            (self.l1d_load_misses as f64) * 100.0 / (self.l1d_loads as f64)
        }
    }

    /// Last-Level Cache (LLC) miss percentage (0.0..=100.0).
    pub fn llc_miss_pct(&self) -> f64 {
        if self.llc_loads == 0 {
            0.0
        } else {
            (self.llc_load_misses as f64) * 100.0 / (self.llc_loads as f64)
        }
    }
}

/// Top-Down Microarchitecture Analysis (Yasin, ISPASS 2014) Level-1 bottleneck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopDownBottleneck {
    Retiring,
    BadSpeculation,
    FrontendBound,
    BackendBound,
}

/// Level-1 TMAM slot breakdown (percentages summing to ~100%).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TopDownLevel1 {
    pub retiring_pct: f64,
    pub bad_speculation_pct: f64,
    pub frontend_bound_pct: f64,
    pub backend_bound_pct: f64,
}

impl TopDownLevel1 {
    /// Returns the dominant pipeline-slot category.
    pub fn dominant(&self) -> TopDownBottleneck {
        let pairs = [
            (self.retiring_pct, TopDownBottleneck::Retiring),
            (self.bad_speculation_pct, TopDownBottleneck::BadSpeculation),
            (self.frontend_bound_pct, TopDownBottleneck::FrontendBound),
            (self.backend_bound_pct, TopDownBottleneck::BackendBound),
        ];
        pairs
            .into_iter()
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, kind)| kind)
            .unwrap_or(TopDownBottleneck::Retiring)
    }
}

/// Simple Roofline model classification comparing arithmetic intensity
/// (`ops_per_byte`) against a machine's ridge point (`peak_gops / peak_gb_s`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RooflineRegime {
    MemoryBandwidthBound,
    ComputeBound,
}

pub fn classify_roofline(
    ops_per_element: f64,
    bytes_transferred_per_element: f64,
    peak_gops_per_sec: f64,
    peak_mem_gb_per_sec: f64,
) -> (f64, RooflineRegime) {
    let intensity = ops_per_element / bytes_transferred_per_element;
    let ridge_point = peak_gops_per_sec / peak_mem_gb_per_sec;
    let regime = if intensity < ridge_point {
        RooflineRegime::MemoryBandwidthBound
    } else {
        RooflineRegime::ComputeBound
    };
    (intensity, regime)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_ipc_and_miss_rates() {
        let branchy = PmuCounters {
            cycles: 10_000_000,
            instructions: 8_000_000,
            branches: 2_000_000,
            branch_misses: 500_000,
            l1d_loads: 2_000_000,
            l1d_load_misses: 40_000,
            llc_loads: 40_000,
            llc_load_misses: 2_000,
        };
        assert!((branchy.ipc() - 0.8).abs() < 1e-6);
        assert!((branchy.branch_miss_pct() - 25.0).abs() < 1e-6);
        assert!((branchy.l1d_miss_pct() - 2.0).abs() < 1e-6);
        assert!((branchy.llc_miss_pct() - 5.0).abs() < 1e-6);
    }

    #[test]
    fn identifies_top_down_and_roofline_regimes() {
        let aos_scan = TopDownLevel1 {
            retiring_pct: 14.0,
            bad_speculation_pct: 4.0,
            frontend_bound_pct: 6.0,
            backend_bound_pct: 76.0,
        };
        assert_eq!(aos_scan.dominant(), TopDownBottleneck::BackendBound);

        // Dot product: 2 FLOPs per 8 bytes = 0.25 FLOP/B vs ridge point 1000 / 200 = 5.0 FLOP/B.
        let (ai, regime) = classify_roofline(2.0, 8.0, 1_000.0, 200.0);
        assert!((ai - 0.25).abs() < 1e-9);
        assert_eq!(regime, RooflineRegime::MemoryBandwidthBound);

        // Dense compute kernel: 64 FLOPs per 4 bytes = 16.0 FLOP/B > 5.0.
        let (ai_compute, regime_compute) = classify_roofline(64.0, 4.0, 1_000.0, 200.0);
        assert!((ai_compute - 16.0).abs() < 1e-9);
        assert_eq!(regime_compute, RooflineRegime::ComputeBound);
    }
}
