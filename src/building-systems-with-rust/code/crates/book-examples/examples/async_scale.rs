//! Chapter 23.1 real scaling benchmark: OS threads vs Tokio async tasks.
//!
//! Run with:
//!     cargo run -p book-examples --release --example async_scale

use std::hint::black_box;
use std::sync::Barrier;
use std::thread;
use std::time::Instant;
use tokio::sync::watch;

const RUNS: usize = 9;

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(|a, b| a.total_cmp(b));
    values[values.len() / 2]
}

fn bench_os_threads(n: usize) -> f64 {
    let mut times_ms = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let start = Instant::now();
        let barrier = std::sync::Arc::new(Barrier::new(n + 1));
        let mut handles = Vec::with_capacity(n);
        for i in 0..n {
            let b = std::sync::Arc::clone(&barrier);
            handles.push(
                thread::Builder::new()
                    .spawn(move || {
                        b.wait();
                        i as u64
                    })
                    .expect("spawn os thread"),
            );
        }
        barrier.wait();
        let mut sum = 0_u64;
        for h in handles {
            sum += h.join().expect("join os thread");
        }
        black_box(sum);
        times_ms.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    median(times_ms)
}

fn bench_tokio_tasks(n: usize, multi_thread: bool) -> f64 {
    let rt = if multi_thread {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("build multi_thread runtime")
    } else {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("build current_thread runtime")
    };

    let mut times_ms = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let start = Instant::now();
        let sum = rt.block_on(async move {
            let (gate_tx, gate_rx) = watch::channel(false);
            let mut handles = Vec::with_capacity(n);
            for i in 0..n {
                let mut rx = gate_rx.clone();
                handles.push(tokio::spawn(async move {
                    let _ = rx.wait_for(|ready| *ready).await;
                    i as u64
                }));
            }
            gate_tx.send_replace(true);
            let mut total = 0_u64;
            for h in handles {
                total += h.await.expect("join task");
            }
            total
        });
        black_box(sum);
        times_ms.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    median(times_ms)
}

fn main() {
    println!("kind,concurrency,median_ms,us_per_unit");
    for &n in &[100_usize, 500, 1_000] {
        let ms = bench_os_threads(n);
        println!("os_thread,{n},{ms:.3},{:.2}", (ms * 1000.0) / (n as f64));
    }
    for &n in &[100_usize, 500, 1_000, 10_000] {
        let ms_st = bench_tokio_tasks(n, false);
        println!(
            "tokio_current_thread,{n},{ms_st:.3},{:.2}",
            (ms_st * 1000.0) / (n as f64)
        );
        let ms_mt = bench_tokio_tasks(n, true);
        println!(
            "tokio_multi_thread,{n},{ms_mt:.3},{:.2}",
            (ms_mt * 1000.0) / (n as f64)
        );
    }
}
