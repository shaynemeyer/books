//! Benchmark comparing 4-thread counter strategies for Section 22.6 / Figure 22.11:
//! `Mutex<u64>`, contended shared `AtomicU64` (`SeqCst` and `Relaxed`),
//! false-sharing adjacent `AtomicU64`s, and 128-byte cache-padded per-thread shards.
//!
//! Run with:
//!     cargo run -p book-examples --release --example atomic_bench

use book_examples::ch22::types::CachePadded;
use std::hint::black_box;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Instant;

const THREADS: usize = 4;
const PER_THREAD: u64 = 1_000_000;
const TOTAL: u64 = (THREADS as u64) * PER_THREAD;
const RUNS: usize = 11;

fn bench_mutex() -> f64 {
    let counter = Mutex::new(0_u64);
    let start = Instant::now();
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                for _ in 0..PER_THREAD {
                    let mut guard = counter.lock().unwrap();
                    *guard += 1;
                }
            });
        }
    });
    assert_eq!(*counter.lock().unwrap(), TOTAL);
    black_box(counter);
    start.elapsed().as_secs_f64() * 1_000.0
}

fn bench_shared_atomic(order: Ordering) -> f64 {
    let counter = AtomicU64::new(0);
    let start = Instant::now();
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                for _ in 0..PER_THREAD {
                    counter.fetch_add(1, order);
                }
            });
        }
    });
    assert_eq!(counter.into_inner(), TOTAL);
    start.elapsed().as_secs_f64() * 1_000.0
}

fn bench_false_sharing() -> f64 {
    // All 4 `AtomicU64`s occupy 32 consecutive bytes on a single cache line.
    let counters: [AtomicU64; THREADS] = std::array::from_fn(|_| AtomicU64::new(0));
    let start = Instant::now();
    thread::scope(|s| {
        for slot in &counters {
            s.spawn(move || {
                for _ in 0..PER_THREAD {
                    slot.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    let sum: u64 = counters.iter().map(|c| c.load(Ordering::Relaxed)).sum();
    assert_eq!(sum, TOTAL);
    black_box(sum);
    start.elapsed().as_secs_f64() * 1_000.0
}

fn bench_padded_shards() -> f64 {
    // Each `AtomicU64` sits on its own 128-byte cache line (`CachePadded`).
    let counters: [CachePadded<AtomicU64>; THREADS] =
        std::array::from_fn(|_| CachePadded(AtomicU64::new(0)));
    let start = Instant::now();
    thread::scope(|s| {
        for slot in &counters {
            s.spawn(move || {
                for _ in 0..PER_THREAD {
                    slot.0.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    let sum: u64 = counters.iter().map(|c| c.0.load(Ordering::Relaxed)).sum();
    assert_eq!(sum, TOTAL);
    black_box(sum);
    start.elapsed().as_secs_f64() * 1_000.0
}

fn median(mut f: impl FnMut() -> f64) -> f64 {
    let _ = f(); // warmup
    let mut samples = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        samples.push(f());
    }
    samples.sort_by(|a, b| a.total_cmp(b));
    samples[RUNS / 2]
}

type BenchCase = (&'static str, fn() -> f64);

fn main() {
    println!("strategy,ops,median_ms,mops_per_sec");
    let cases: [BenchCase; 5] = [
        ("Mutex<u64>", bench_mutex),
        ("Shared AtomicU64 (SeqCst)", || {
            bench_shared_atomic(Ordering::SeqCst)
        }),
        ("Shared AtomicU64 (Relaxed)", || {
            bench_shared_atomic(Ordering::Relaxed)
        }),
        ("4 adjacent AtomicU64 (false sharing)", bench_false_sharing),
        ("4 CachePadded AtomicU64 (128B)", bench_padded_shards),
    ];

    for (name, func) in cases {
        let ms = median(func);
        let mops = (TOTAL as f64) / (ms * 1_000.0);
        println!("{name},{TOTAL},{ms:.2},{mops:.2}");
    }
}
