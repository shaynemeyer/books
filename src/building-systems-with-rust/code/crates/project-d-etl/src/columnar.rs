//! Data-Oriented Design (Structure-of-Arrays) columnar ETL batch for Project D.
//!
//! Added in Chapter 29 to demonstrate cache locality, branchless filtering,
//! and LLVM auto-vectorization over hot numeric telemetry columns without
//! pulling cold metadata strings into L1/L2 CPU caches.

use crate::record::Record;
use std::hint::select_unpredictable;

/// Array-of-Structs (AoS) telemetry row mixing hot numeric metrics with cold
/// service/endpoint bytes (128 bytes per row = two 64-byte cache lines).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetricRow {
    pub timestamp: u64,
    pub latency_us: u64,
    pub status: u32,
    pub bytes: u32,
    pub service: [u8; 64],
    pub endpoint: [u8; 40],
}

impl MetricRow {
    pub fn sample(i: usize) -> Self {
        let mut service = [b'a'; 64];
        let mut endpoint = [b'/'; 40];
        service[0] = b'a' + (i % 26) as u8;
        endpoint[1] = b'0' + (i % 10) as u8;
        Self {
            timestamp: 1_700_000_000 + i as u64,
            latency_us: ((i as u64).wrapping_mul(53) % 5_000) + 5,
            status: if i.is_multiple_of(8) { 503 } else { 200 },
            bytes: ((i % 4_096) * 16) as u32,
            service,
            endpoint,
        }
    }
}

/// Structure-of-Arrays (SoA) columnar batch holding each metric column in its
/// own contiguous `Vec`.
///
/// Scanning `status` and `latency_us` reads only 12 bytes per row instead of
/// striding across 128-byte AoS structs, keeping L1/L2 caches packed with hot
/// numbers and enabling LLVM SIMD auto-vectorization.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ColumnarBatch {
    pub timestamps: Vec<u64>,
    pub latency_us: Vec<u64>,
    pub status: Vec<u32>,
    pub bytes: Vec<u32>,
    pub services: Vec<String>,
}

impl ColumnarBatch {
    pub fn with_capacity(cap: usize) -> Self {
        Self {
            timestamps: Vec::with_capacity(cap),
            latency_us: Vec::with_capacity(cap),
            status: Vec::with_capacity(cap),
            bytes: Vec::with_capacity(cap),
            services: Vec::with_capacity(cap),
        }
    }

    pub fn push(
        &mut self,
        timestamp: u64,
        latency_us: u64,
        status: u32,
        bytes: u32,
        service: String,
    ) {
        self.timestamps.push(timestamp);
        self.latency_us.push(latency_us);
        self.status.push(status);
        self.bytes.push(bytes);
        self.services.push(service);
    }

    /// Converts row-oriented [`MetricRow`] records into a columnar SoA batch.
    pub fn from_metric_rows(rows: &[MetricRow]) -> Self {
        let mut batch = Self::with_capacity(rows.len());
        for row in rows {
            let svc_len = row
                .service
                .iter()
                .position(|&b| b == 0)
                .unwrap_or(row.service.len());
            let svc = String::from_utf8_lossy(&row.service[..svc_len]).into_owned();
            batch.push(row.timestamp, row.latency_us, row.status, row.bytes, svc);
        }
        batch
    }

    /// Projects standard Project D [`Record`] rows into a compact columnar batch.
    pub fn from_records(records: &[Record]) -> Self {
        let mut batch = Self::with_capacity(records.len());
        for rec in records {
            let ts = rec.get_int("timestamp").unwrap_or(0).max(0) as u64;
            let lat = rec.get_int("latency_us").unwrap_or(0).max(0) as u64;
            let st = rec
                .get_int("status")
                .unwrap_or(0)
                .clamp(0, i64::from(u32::MAX)) as u32;
            let bytes = rec
                .get_int("bytes")
                .unwrap_or(0)
                .clamp(0, i64::from(u32::MAX)) as u32;
            let svc = rec.get_str("service").unwrap_or("").to_owned();
            batch.push(ts, lat, st, bytes, svc);
        }
        batch
    }

    pub fn len(&self) -> usize {
        self.latency_us.len()
    }

    pub fn is_empty(&self) -> bool {
        self.latency_us.is_empty()
    }

    /// Computes `(matching_count, total_latency_us)` for every row with
    /// `status >= min_status` using branchless `select_unpredictable` over the
    /// two hot contiguous columns (`status` and `latency_us`).
    #[inline(never)]
    pub fn sum_latency_for_status_ge(&self, min_status: u32) -> (u64, u64) {
        let mut count = 0_u64;
        let mut total = 0_u64;
        for (&st, &lat) in self.status.iter().zip(self.latency_us.iter()) {
            let hit = st >= min_status;
            count = count.wrapping_add(select_unpredictable(hit, 1_u64, 0_u64));
            total = total.wrapping_add(select_unpredictable(hit, lat, 0_u64));
        }
        (count, total)
    }

    /// Sums all `latency_us` entries across the contiguous `u64` column
    /// (auto-vectorized by LLVM under `--release`).
    #[inline(never)]
    pub fn sum_all_latency(&self) -> u64 {
        self.latency_us
            .iter()
            .copied()
            .fold(0_u64, u64::wrapping_add)
    }
}

/// AoS reference scan over `&[MetricRow]` returning `(matching_count, total_latency_us)`.
#[inline(never)]
pub fn sum_latency_aos(rows: &[MetricRow], min_status: u32) -> (u64, u64) {
    let mut count = 0_u64;
    let mut total = 0_u64;
    for row in rows {
        if row.status >= min_status {
            count = count.wrapping_add(1);
            total = total.wrapping_add(row.latency_us);
        }
    }
    (count, total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::{PipelineConfig, run_pipeline, run_pipeline_batched};
    use crate::stage::{CountingSink, FilterTransform, VecSource};
    use std::mem::size_of;

    #[test]
    fn columnar_soa_matches_aos_and_records_projection() {
        assert_eq!(size_of::<MetricRow>(), 128);

        let rows: Vec<MetricRow> = (0..1_024).map(MetricRow::sample).collect();
        let batch = ColumnarBatch::from_metric_rows(&rows);
        assert_eq!(batch.len(), 1_024);
        assert_eq!(
            sum_latency_aos(&rows, 500),
            batch.sum_latency_for_status_ge(500)
        );
        assert_eq!(
            batch.sum_all_latency(),
            rows.iter().map(|r| r.latency_us).sum::<u64>()
        );

        let records = vec![
            Record::new()
                .with_int("timestamp", 10)
                .with_int("latency_us", 150)
                .with_int("status", 503)
                .with_int("bytes", 512)
                .with_text("service", "billing"),
            Record::new()
                .with_int("timestamp", 11)
                .with_int("latency_us", 20)
                .with_int("status", 200)
                .with_int("bytes", 64)
                .with_text("service", "auth"),
        ];
        let projected = ColumnarBatch::from_records(&records);
        assert_eq!(projected.sum_latency_for_status_ge(500), (1, 150));
    }

    #[test]
    fn batched_pipeline_matches_unbatched_stats_exactly() {
        let records: Vec<Record> = (0..500)
            .map(|i| {
                Record::new()
                    .with_int("id", i)
                    .with_int("status", if i % 5 == 0 { 503 } else { 200 })
            })
            .collect();

        let (s1, k1) = run_pipeline(
            VecSource::new(records.clone()),
            vec![Box::new(FilterTransform::new(|r| {
                r.get_int("status").unwrap_or(0) >= 500
            }))],
            CountingSink::default(),
            PipelineConfig {
                channel_capacity: 8,
            },
        )
        .unwrap();

        let (s2, k2) = run_pipeline_batched(
            VecSource::new(records),
            vec![Box::new(FilterTransform::new(|r| {
                r.get_int("status").unwrap_or(0) >= 500
            }))],
            CountingSink::default(),
            PipelineConfig {
                channel_capacity: 8,
            },
            64,
        )
        .unwrap();

        assert_eq!(s1.extracted, s2.extracted);
        assert_eq!(s1.transformed, s2.transformed);
        assert_eq!(s1.filtered_out, s2.filtered_out);
        assert_eq!(s1.loaded, s2.loaded);
        assert_eq!(k1.count, k2.count);
        assert!(k2.flushed);
    }
}
