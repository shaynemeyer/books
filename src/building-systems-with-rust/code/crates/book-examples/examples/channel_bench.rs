//! Benchmark comparing `std::sync::mpsc` and `crossbeam-channel` throughput
//! (1-to-1 and 4-to-1 producer-consumer) for Section 21.3 / Figure 21.6.
//!
//! Run with:
//!     cargo run -p book-examples --release --example channel_bench

use std::hint::black_box;
use std::sync::mpsc;
use std::thread;
use std::time::Instant;

const MESSAGES: usize = 500_000;
const RUNS: usize = 11;

fn bench_mpsc_unbounded_1p1c() -> f64 {
    let (tx, rx) = mpsc::channel::<u64>();
    let start = Instant::now();
    let p = thread::spawn(move || {
        for i in 0..MESSAGES as u64 {
            tx.send(i).unwrap();
        }
    });
    let mut sum = 0_u64;
    for v in rx {
        sum = sum.wrapping_add(v);
    }
    p.join().unwrap();
    black_box(sum);
    start.elapsed().as_secs_f64() * 1_000.0
}

fn bench_mpsc_bounded_1p1c(cap: usize) -> f64 {
    let (tx, rx) = mpsc::sync_channel::<u64>(cap);
    let start = Instant::now();
    let p = thread::spawn(move || {
        for i in 0..MESSAGES as u64 {
            tx.send(i).unwrap();
        }
    });
    let mut sum = 0_u64;
    for v in rx {
        sum = sum.wrapping_add(v);
    }
    p.join().unwrap();
    black_box(sum);
    start.elapsed().as_secs_f64() * 1_000.0
}

fn bench_crossbeam_unbounded_1p1c() -> f64 {
    let (tx, rx) = crossbeam_channel::unbounded::<u64>();
    let start = Instant::now();
    let p = thread::spawn(move || {
        for i in 0..MESSAGES as u64 {
            tx.send(i).unwrap();
        }
    });
    let mut sum = 0_u64;
    for v in rx {
        sum = sum.wrapping_add(v);
    }
    p.join().unwrap();
    black_box(sum);
    start.elapsed().as_secs_f64() * 1_000.0
}

fn bench_crossbeam_bounded_1p1c(cap: usize) -> f64 {
    let (tx, rx) = crossbeam_channel::bounded::<u64>(cap);
    let start = Instant::now();
    let p = thread::spawn(move || {
        for i in 0..MESSAGES as u64 {
            tx.send(i).unwrap();
        }
    });
    let mut sum = 0_u64;
    for v in rx {
        sum = sum.wrapping_add(v);
    }
    p.join().unwrap();
    black_box(sum);
    start.elapsed().as_secs_f64() * 1_000.0
}

fn bench_crossbeam_mpmc_4p4c(cap: usize) -> f64 {
    let (tx, rx) = crossbeam_channel::bounded::<u64>(cap);
    let per_producer = (MESSAGES / 4) as u64;
    let start = Instant::now();
    thread::scope(|s| {
        for p_id in 0..4 {
            let ptx = tx.clone();
            s.spawn(move || {
                let base = p_id * per_producer;
                for i in 0..per_producer {
                    ptx.send(base + i).unwrap();
                }
            });
        }
        drop(tx);

        let mut consumers = Vec::with_capacity(4);
        for _ in 0..4 {
            let crx = rx.clone();
            consumers.push(s.spawn(move || {
                let mut sum = 0_u64;
                for v in crx {
                    sum = sum.wrapping_add(v);
                }
                sum
            }));
        }
        drop(rx);

        let mut total = 0_u64;
        for c in consumers {
            total = total.wrapping_add(c.join().unwrap());
        }
        black_box(total);
    });
    start.elapsed().as_secs_f64() * 1_000.0
}

fn median(mut f: impl FnMut() -> f64) -> f64 {
    // Warmup
    let _ = f();
    let mut samples = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        samples.push(f());
    }
    samples.sort_by(|a, b| a.total_cmp(b));
    samples[RUNS / 2]
}

type BenchCase = (&'static str, fn() -> f64);

fn main() {
    println!("channel,messages,median_ms,mmsg_per_sec");
    let cases: [BenchCase; 6] = [
        ("mpsc::sync_channel(1)", || bench_mpsc_bounded_1p1c(1)),
        ("mpsc::sync_channel(64)", || bench_mpsc_bounded_1p1c(64)),
        ("mpsc::channel()", bench_mpsc_unbounded_1p1c),
        ("crossbeam::bounded(64)", || {
            bench_crossbeam_bounded_1p1c(64)
        }),
        ("crossbeam::unbounded()", bench_crossbeam_unbounded_1p1c),
        ("crossbeam MPMC 4p4c(64)", || bench_crossbeam_mpmc_4p4c(64)),
    ];

    for (name, func) in cases {
        let ms = median(func);
        let mmsg = (MESSAGES as f64) / (ms * 1_000.0);
        println!("{name},{MESSAGES},{ms:.2},{mmsg:.2}");
    }
}
