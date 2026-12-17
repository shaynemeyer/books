//! Chapter 30.6 Criterion benchmark demonstrating microbenchmarking pitfalls:
//! 1. Dead-code elimination / constant folding without `black_box` vs guarded
//! 2. Mutating state across iterations (accidentally sorting an already-sorted
//!    `Vec`) vs using `iter_batched` to supply fresh unsorted input outside the
//!    timed closure.
//!
//! Run with:
//! `cargo bench -p book-examples --bench ch30_pitfalls`

use book_examples::ch30::pitfalls::{checksum_mix, unsorted_numbers};
use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use std::hint::black_box;
use std::time::Duration;

fn bench_dce_pitfall(c: &mut Criterion) {
    let mut group = c.benchmark_group("ch30_dce_pitfall");
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(2));

    // PITFALL: Constant input with discarded output — LLVM folds this to ~0.2 ns!
    group.bench_function("unboxed_constant_folded", |b| {
        b.iter(|| {
            let _ = checksum_mix(42);
        });
    });

    // CORRECT: Both input and output wrapped in `std::hint::black_box`.
    group.bench_function("black_boxed_real_work", |b| {
        b.iter(|| black_box(checksum_mix(black_box(42))));
    });

    group.finish();
}

fn bench_mutated_sort_pitfall(c: &mut Criterion) {
    let mut group = c.benchmark_group("ch30_mutated_sort_pitfall");
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(2));

    let template = unsorted_numbers(4_096);
    group.throughput(Throughput::Elements(template.len() as u64));

    // PITFALL: Reuses `&mut data` across iterations -> after iter 1 it sorts
    // ALREADY-SORTED data!
    let mut reused = template.clone();
    group.bench_function("pitfall_resorting_sorted_vec", |b| {
        b.iter(|| {
            reused.sort_unstable();
            black_box(reused[0]);
        });
    });

    // PITFALL 2: Cloning INSIDE `b.iter` mixes allocation/copy setup time into
    // the sort measurement!
    group.bench_function("pitfall_clone_inside_iter", |b| {
        b.iter(|| {
            let mut copy = template.clone();
            copy.sort_unstable();
            black_box(copy[0]);
        });
    });

    // CORRECT: `iter_batched` prepares a fresh unsorted `Vec` OUTSIDE timing!
    group.bench_function("correct_iter_batched", |b| {
        b.iter_batched(
            || template.clone(),
            |mut fresh| {
                fresh.sort_unstable();
                black_box(fresh[0]);
            },
            BatchSize::SmallInput,
        );
    });

    group.finish();
}

criterion_group!(benches, bench_dce_pitfall, bench_mutated_sort_pitfall);
criterion_main!(benches);
