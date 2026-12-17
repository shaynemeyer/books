//! Chapter 32.6: what one log event, span or counter costs, on and off.
//!
//! Run with `cargo bench -p book-examples --bench ch32_costs`.

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tracing::subscriber::with_default;
use tracing::{debug, info, info_span};
use tracing_subscriber::EnvFilter;

static REQUESTS: AtomicU64 = AtomicU64::new(0);

fn event_off(bytes: u64) {
    debug!(bytes, "frame parsed");
}

fn event_on(bytes: u64) {
    info!(bytes, "frame parsed");
}

fn event_in_span(bytes: u64) {
    info_span!("request", id = bytes).in_scope(|| info!(bytes, "frame parsed"));
}

fn costs(c: &mut Criterion) {
    let mut group = c.benchmark_group("ch32_costs");
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(3));

    group.bench_function("counter", |b| {
        b.iter(|| REQUESTS.fetch_add(black_box(1), Ordering::Relaxed))
    });

    let text = || {
        tracing_subscriber::fmt()
            .with_env_filter(EnvFilter::new("info"))
            .with_ansi(false)
            .with_writer(io::sink)
    };
    with_default(text().finish(), || {
        group.bench_function("event_off", |b| b.iter(|| event_off(black_box(512))));
        group.bench_function("event_text", |b| b.iter(|| event_on(black_box(512))));
        group.bench_function("span_and_event_text", |b| {
            b.iter(|| event_in_span(black_box(512)))
        });
    });
    with_default(text().json().finish(), || {
        group.bench_function("event_json", |b| b.iter(|| event_on(black_box(512))));
        group.bench_function("span_and_event_json", |b| {
            b.iter(|| event_in_span(black_box(512)))
        });
    });
    group.finish();
}

criterion_group!(benches, costs);
criterion_main!(benches);
