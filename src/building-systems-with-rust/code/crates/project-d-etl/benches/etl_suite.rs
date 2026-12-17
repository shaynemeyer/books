//! Chapter 30 Criterion benchmark suite for Project D (`etl`):
//! statistically validates Chapter 29's throughput optimizations across:
//! 1. Unbatched `run_pipeline` (1 record/send) vs `run_pipeline_batched(64)`
//! 2. Row-oriented AoS `MetricRow` vs columnar SoA `ColumnarBatch` across row counts
//! 3. Zero-copy line-borrowing `CsvLinesSource` parsing throughput
//!
//! Run with:
//! `cargo bench -p project-d-etl --bench etl_suite`

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use etl::{
    ColumnarBatch, CountingSink, CsvLinesSource, EtlError, FilterTransform, MetricRow,
    PipelineConfig, Record, Source, run_pipeline, run_pipeline_batched, sum_latency_aos,
};
use std::hint::black_box;
use std::io::Cursor;
use std::time::Duration;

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

fn bench_pipeline_batching(c: &mut Criterion) {
    let mut group = c.benchmark_group("etl_pipeline_batching");
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(3));
    group.sample_size(30);

    let n_records = 25_000_usize;
    group.throughput(Throughput::Elements(n_records as u64));

    group.bench_function("unbatched_1_per_send", |b| {
        b.iter(|| {
            let (stats, _sink) = run_pipeline(
                SyntheticSource {
                    cur: 0,
                    total: black_box(n_records),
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
    });

    group.bench_function("batched_64_per_send", |b| {
        b.iter(|| {
            let (stats, _sink) = run_pipeline_batched(
                SyntheticSource {
                    cur: 0,
                    total: black_box(n_records),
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
    });

    group.finish();
}

fn bench_columnar_scan(c: &mut Criterion) {
    let mut group = c.benchmark_group("etl_columnar_scan");
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(2));
    group.sample_size(50);

    for n_rows in [10_000_usize, 100_000, 500_000] {
        let rows: Vec<MetricRow> = (0..n_rows).map(MetricRow::sample).collect();
        let batch = ColumnarBatch::from_metric_rows(&rows);
        group.throughput(Throughput::Elements(n_rows as u64));

        group.bench_with_input(BenchmarkId::new("aos_metric_row", n_rows), &rows, |b, r| {
            b.iter(|| black_box(sum_latency_aos(black_box(r), black_box(500))));
        });

        group.bench_with_input(
            BenchmarkId::new("soa_columnar_batch", n_rows),
            &batch,
            |b, col| {
                b.iter(|| black_box(black_box(col).sum_latency_for_status_ge(black_box(500))));
            },
        );
    }

    group.finish();
}

fn bench_csv_source(c: &mut Criterion) {
    let mut group = c.benchmark_group("etl_csv_parse");
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(2));
    group.sample_size(40);

    let n_rows = 5_000_usize;
    let mut csv = String::with_capacity(n_rows * 40);
    csv.push_str("id,service,status,latency_us\n");
    for i in 0..n_rows {
        let status = if i.is_multiple_of(8) { 503 } else { 200 };
        csv.push_str(&format!("{i},gateway,{status},{}\n", (i * 53) % 5_000));
    }
    group.throughput(Throughput::Elements(n_rows as u64));

    group.bench_function("csv_lines_source_5k", |b| {
        b.iter(|| {
            let mut src = CsvLinesSource::new(Cursor::new(black_box(csv.as_bytes())));
            let mut count = 0_usize;
            while let Some(res) = src.next_record() {
                black_box(res.unwrap());
                count += 1;
            }
            black_box(count);
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_pipeline_batching,
    bench_columnar_scan,
    bench_csv_source
);
criterion_main!(benches);
