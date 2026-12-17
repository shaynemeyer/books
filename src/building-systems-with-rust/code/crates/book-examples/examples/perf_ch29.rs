//! Chapter 29 microbenchmarks: cache locality (AoS vs. SoA), allocation reuse,
//! branch prediction (branchy vs. branchless), and SIMD vectorization.
//!
//! Run with:
//! `cargo run --release -p book-examples --example perf_ch29`

use book_examples::ch29::allocation::{format_lines_naive, format_lines_reused};
use book_examples::ch29::branches::{
    count_and_sum_branchless, count_and_sum_branchy, generate_random_u32,
};
use book_examples::ch29::cache::{TelemetryRowAoS, TelemetrySoA, sum_error_latency_aos};
use book_examples::ch29::simd::{
    dot_product_lanes4, dot_product_scalar, sum_u32_scalar, sum_u32_simd,
};
use std::hint::black_box;
use std::time::Instant;

fn median_ms<F: FnMut()>(runs: usize, mut f: F) -> f64 {
    // One warmup run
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
    let runs = 9;
    println!("group,label,median_ms");

    // 1. Cache locality: AoS (128 B/row) vs SoA (12 B hot/row), 1,000,000 rows
    let aos: Vec<TelemetryRowAoS> = (0..1_000_000).map(TelemetryRowAoS::sample).collect();
    let soa = TelemetrySoA::from_aos(&aos);
    let aos_ms = median_ms(runs, || {
        black_box(sum_error_latency_aos(black_box(&aos)));
    });
    let soa_ms = median_ms(runs, || {
        black_box(black_box(&soa).sum_error_latency());
    });
    println!("cache,AoS (128 B/row),{aos_ms:.3}");
    println!("cache,SoA (12 B hot),{soa_ms:.3}");

    // 2. Allocation overhead: 500,000 formatted lines
    let vals: Vec<u64> = (0..500_000).collect();
    let alloc_naive_ms = median_ms(runs, || {
        black_box(format_lines_naive(black_box(&vals)));
    });
    let alloc_reused_ms = median_ms(runs, || {
        black_box(format_lines_reused(black_box(&vals)));
    });
    println!("alloc,format! per line,{alloc_naive_ms:.3}");
    println!("alloc,Reused String buf,{alloc_reused_ms:.3}");

    // 3. Branch prediction: 2,000,000 elements, threshold = 128 (~50% taken)
    let unsorted = generate_random_u32(2_000_000, 0xCAFE_BABE);
    let mut sorted = unsorted.clone();
    sorted.sort_unstable();
    let branchy_unsorted_ms = median_ms(runs, || {
        black_box(count_and_sum_branchy(black_box(&unsorted), 128));
    });
    let branchless_unsorted_ms = median_ms(runs, || {
        black_box(count_and_sum_branchless(black_box(&unsorted), 128));
    });
    let branchy_sorted_ms = median_ms(runs, || {
        black_box(count_and_sum_branchy(black_box(&sorted), 128));
    });
    println!("branch,Branchy (unsorted),{branchy_unsorted_ms:.3}");
    println!("branch,Branchless (unsorted),{branchless_unsorted_ms:.3}");
    println!("branch,Branchy (sorted),{branchy_sorted_ms:.3}");

    // 4. SIMD vectorization: 2,000,000 f32 dot product + 4,000,000 u32 sum
    let a: Vec<f32> = (0..2_000_000).map(|i| ((i % 97) as f32) * 0.125).collect();
    let b: Vec<f32> = (0..2_000_000).map(|i| ((i % 53) as f32) * 0.25).collect();
    let dot_scalar_ms = median_ms(runs, || {
        black_box(dot_product_scalar(black_box(&a), black_box(&b)));
    });
    let dot_lanes4_ms = median_ms(runs, || {
        black_box(dot_product_lanes4(black_box(&a), black_box(&b)));
    });
    println!("simd_f32,f32 dot (scalar),{dot_scalar_ms:.3}");
    println!("simd_f32,f32 dot (4-lane vec),{dot_lanes4_ms:.3}");

    let ints: Vec<u32> = (0..4_000_000)
        .map(|i| (i as u32).wrapping_mul(31))
        .collect();
    let sum_scalar_ms = median_ms(runs, || {
        black_box(sum_u32_scalar(black_box(&ints)));
    });
    let sum_simd_ms = median_ms(runs, || {
        black_box(sum_u32_simd(black_box(&ints)));
    });
    println!("simd_u32,u32 sum (auto-vec),{sum_scalar_ms:.3}");
    println!("simd_u32,u32 sum (std::arch),{sum_simd_ms:.3}");
}
