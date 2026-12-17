//! Chapter 29 benchmark for Project D (`etl`):
//! 1. Unbatched `run_pipeline` (1 record/send) vs `run_pipeline_batched(64)`.
//! 2. Row-oriented AoS (`MetricRow`, 128 B/row) vs columnar SoA (`ColumnarBatch`).
//!
//! Run with:
//! `cargo run --release -p project-d-etl --example etl_bench`

use etl::{
    ColumnarBatch, CountingSink, EtlError, FilterTransform, MetricRow, PipelineConfig, Record,
    Source, run_pipeline, run_pipeline_batched, sum_latency_aos,
};
use std::hint::black_box;
use std::time::Instant;

struct SyntheticSource {
    cur: usize,
    total: usize,
}

impl Source for SyntheticSource {
    fn next_record(&mut self) -> Option<Result<Record, EtlError>> {
        if self.cur >= self.total {
            return None;
        }
        let i = self.cur;
        self.cur += 1;
        Some(Ok(Record::new()
            .with_int("id", i as i64)
            .with_int("status", if i.is_multiple_of(8) { 503 } else { 200 })
            .with_int("latency_us", ((i * 53) % 5_000) as i64)))
    }
}

fn median_ms<F: FnMut()>(runs: usize, mut f: F) -> f64 {
    f();
    let mut times = Vec::with_capacity(runs);
    for _ in 0..runs {
        let start = Instant::now();
        f();
        times.push(start.elapsed().as_secs_f64() * 1_000.0);
    }
    times.sort_by(|a, b| a.total_cmp(b));
    times[runs / 2]
}

fn main() {
    let runs = 9_usize;
    let n_records = 100_000_usize;

    let unbatched_ms = median_ms(runs, || {
        let (stats, _sink) = run_pipeline(
            SyntheticSource {
                cur: 0,
                total: n_records,
            },
            vec![Box::new(FilterTransform::new(|r| {
                r.get_int("status").unwrap_or(0) >= 500
            }))],
            CountingSink::default(),
            PipelineConfig {
                channel_capacity: 64,
            },
        )
        .unwrap();
        black_box(stats.loaded);
    });

    let batched_ms = median_ms(runs, || {
        let (stats, _sink) = run_pipeline_batched(
            SyntheticSource {
                cur: 0,
                total: n_records,
            },
            vec![Box::new(FilterTransform::new(|r| {
                r.get_int("status").unwrap_or(0) >= 500
            }))],
            CountingSink::default(),
            PipelineConfig {
                channel_capacity: 64,
            },
            64,
        )
        .unwrap();
        black_box(stats.loaded);
    });

    // 2. Columnar AoS vs SoA over 500,000 MetricRows (64 MB)
    let rows: Vec<MetricRow> = (0..500_000).map(MetricRow::sample).collect();
    let batch = ColumnarBatch::from_metric_rows(&rows);

    let aos_ms = median_ms(runs, || {
        black_box(sum_latency_aos(black_box(&rows), 500));
    });
    let soa_ms = median_ms(runs, || {
        black_box(black_box(&batch).sum_latency_for_status_ge(500));
    });

    println!("group,variant,median_ms,speedup");
    println!("pipeline,Unbatched (1/send),{unbatched_ms:.3},1.00");
    println!(
        "pipeline,Batched (64/send),{batched_ms:.3},{:.2}",
        unbatched_ms / batched_ms
    );
    println!("columnar,AoS MetricRow (128 B),{aos_ms:.3},1.00");
    println!(
        "columnar,SoA ColumnarBatch,{soa_ms:.3},{:.2}",
        aos_ms / soa_ms
    );
}
