//! Section 29.2: Cache locality and Data-Oriented Design (AoS vs. SoA).

/// Array-of-Structs (AoS) telemetry record mixing hot numeric fields with cold
/// diagnostic metadata. Each record spans two 64-byte cache lines (128 bytes).
#[derive(Clone, Debug)]
pub struct TelemetryRowAoS {
    pub latency_us: u64,
    pub status: u32,
    pub retries: u32,
    /// Cold diagnostic text rarely inspected during latency aggregation.
    pub trace_note: [u8; 112],
}

impl TelemetryRowAoS {
    pub fn sample(i: usize) -> Self {
        let mut trace_note = [b'x'; 112];
        trace_note[0] = (i & 0xFF) as u8;
        Self {
            latency_us: ((i as u64).wrapping_mul(37) % 10_000) + 10,
            status: if i.is_multiple_of(10) { 503 } else { 200 },
            retries: (i % 4) as u32,
            trace_note,
        }
    }
}

/// Structure-of-Arrays (SoA) layout storing each hot field in its own
/// contiguous vector so scanning `status` and `latency_us` pulls zero cold bytes
/// into L1/L2 cache.
#[derive(Clone, Debug, Default)]
pub struct TelemetrySoA {
    pub latency_us: Vec<u64>,
    pub status: Vec<u32>,
    pub retries: Vec<u32>,
    pub trace_notes: Vec<[u8; 112]>,
}

impl TelemetrySoA {
    pub fn from_aos(rows: &[TelemetryRowAoS]) -> Self {
        let n = rows.len();
        let mut latency_us = Vec::with_capacity(n);
        let mut status = Vec::with_capacity(n);
        let mut retries = Vec::with_capacity(n);
        let mut trace_notes = Vec::with_capacity(n);
        for row in rows {
            latency_us.push(row.latency_us);
            status.push(row.status);
            retries.push(row.retries);
            trace_notes.push(row.trace_note);
        }
        Self {
            latency_us,
            status,
            retries,
            trace_notes,
        }
    }

    /// Sums `latency_us` for every error row (`status >= 500`), touching only
    /// 12 bytes per row (`u32` + `u64`) instead of 128 bytes.
    pub fn sum_error_latency(&self) -> u64 {
        let mut total = 0_u64;
        for (&st, &lat) in self.status.iter().zip(self.latency_us.iter()) {
            if st >= 500 {
                total = total.wrapping_add(lat);
            }
        }
        total
    }
}

/// AoS equivalent of [`TelemetrySoA::sum_error_latency`], striding 128 bytes
/// per element across L1/L2 cache lines.
pub fn sum_error_latency_aos(rows: &[TelemetryRowAoS]) -> u64 {
    let mut total = 0_u64;
    for row in rows {
        if row.status >= 500 {
            total = total.wrapping_add(row.latency_us);
        }
    }
    total
}

/// Hot/cold splitting keeps hot fields tightly packed in a 24-byte struct while
/// pushing rare cold metadata behind a `Box`.
#[derive(Clone, Debug)]
pub struct HotRecord {
    pub latency_us: u64,
    pub status: u32,
    pub retries: u32,
    pub cold: Option<Box<[u8; 112]>>,
}

/// Row-major traversal visits contiguous memory (stride 1), letting the
/// hardware prefetcher stream cache lines sequentially.
pub fn sum_row_major(matrix: &[u64], rows: usize, cols: usize) -> u64 {
    assert_eq!(matrix.len(), rows * cols);
    let mut total = 0_u64;
    for r in 0..rows {
        let row = &matrix[r * cols..(r + 1) * cols];
        for &val in row {
            total = total.wrapping_add(val);
        }
    }
    total
}

/// Column-major traversal over a row-major buffer jumps by `cols * 8` bytes on
/// every load, defeating spatial locality.
pub fn sum_col_major(matrix: &[u64], rows: usize, cols: usize) -> u64 {
    assert_eq!(matrix.len(), rows * cols);
    let mut total = 0_u64;
    for c in 0..cols {
        for r in 0..rows {
            total = total.wrapping_add(matrix[r * cols + c]);
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn aos_vs_soa_sizes_and_results_match() {
        assert_eq!(size_of::<TelemetryRowAoS>(), 128);
        assert_eq!(size_of::<HotRecord>(), 24);

        let rows: Vec<_> = (0..1_000).map(TelemetryRowAoS::sample).collect();
        let soa = TelemetrySoA::from_aos(&rows);

        assert_eq!(sum_error_latency_aos(&rows), soa.sum_error_latency());
        assert!(soa.sum_error_latency() > 0);
    }

    #[test]
    fn row_and_column_traversals_return_identical_sums() {
        let rows = 64;
        let cols = 64;
        let matrix: Vec<u64> = (0..(rows * cols) as u64).collect();
        assert_eq!(
            sum_row_major(&matrix, rows, cols),
            sum_col_major(&matrix, rows, cols)
        );
    }
}
