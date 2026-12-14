//! Measures how long one `contains` takes in a `Vec` and in a `HashSet`,
//! for Table 9.16. Run it with `cargo run --release --example looking_up`.

use std::collections::HashSet;
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 21;
const LOOKUPS: u32 = 1_000_000;

fn main() {
    println!("items,vec_ns,hash_set_ns");
    for count in [5, 50, 500, 5_000] {
        let list: Vec<u32> = (0..count).collect();
        let set: HashSet<u32> = list.iter().copied().collect();
        let in_list = median_ns(count, |id| list.contains(id));
        let in_set = median_ns(count, |id| set.contains(id));
        println!("{count},{in_list:.1},{in_set:.1}");
    }
}

/// Returns the median time of one lookup, going through all the items in turn.
fn median_ns(count: u32, contains: impl Fn(&u32) -> bool) -> f64 {
    let mut times: Vec<f64> = (0..RUNS)
        .map(|_| {
            let start = Instant::now();
            for i in 0..LOOKUPS {
                black_box(contains(black_box(&(i % count))));
            }
            start.elapsed().as_secs_f64() * 1e9 / f64::from(LOOKUPS)
        })
        .collect();
    times.sort_by(f64::total_cmp);
    times[RUNS / 2]
}
