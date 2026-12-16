//! Measures how long it takes to scan 64-byte `EntryBefore` values vs 32-byte
//! `EntryAfter` values, for Figure 12.13 and Table 12.7. Run it with
//! `cargo run --release --example layout_scan`.

use book_examples::ch12::optimizing::{
    EntryAfter, EntryBefore, live_bytes_after, live_bytes_before,
};
use std::hint::black_box;
use std::num::NonZero;
use std::time::Instant;

const RUNS: usize = 21;

fn main() {
    println!("entries,before_us,after_us");
    for count in [100_000_usize, 500_000, 1_000_000, 2_000_000] {
        let before: Vec<EntryBefore> = (0..count)
            .map(|i| EntryBefore {
                key: String::new(),
                offset: (i as u64) * 64,
                length: (i % 512) + 16,
                file_id: Some(((i % 10) + 1) as u64),
                deleted: i % 17 == 0,
            })
            .collect();
        let after: Vec<EntryAfter> = (0..count)
            .map(|i| EntryAfter {
                key: Box::from(""),
                offset: (i as u64) * 64,
                length: ((i % 512) + 16) as u32,
                file_id: NonZero::new(((i % 10) + 1) as u16),
                deleted: i % 17 == 0,
            })
            .collect();

        let before_us = median_us(|| live_bytes_before(black_box(&before)));
        let after_us = median_us(|| live_bytes_after(black_box(&after)));
        println!("{count},{before_us:.1},{after_us:.1}");
    }
}

/// Returns the median duration of `work`, in microseconds.
fn median_us(mut work: impl FnMut() -> u64) -> f64 {
    let mut times: Vec<f64> = (0..RUNS)
        .map(|_| {
            let start = Instant::now();
            black_box(work());
            start.elapsed().as_secs_f64() * 1e6
        })
        .collect();
    times.sort_by(f64::total_cmp);
    times[RUNS / 2]
}
