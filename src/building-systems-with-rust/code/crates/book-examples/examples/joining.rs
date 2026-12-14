//! Times the ways of building a text in section 7.4.
//!
//! Run it with `cargo run --release --example joining`. Each line of output is
//! the function, the number of lines and the median time in microseconds.

use std::hint::black_box;
use std::time::Instant;

use book_examples::ch07::joining;

type Join = fn(&[&str]) -> String;

const RUNS: usize = 21;
const LINE: &str = "INFO request handled in 12 milliseconds";

/// Returns the median time of several runs, in microseconds.
fn median(join: Join, lines: &[&str]) -> f64 {
    let mut times = [0.0; RUNS];
    for time in &mut times {
        let start = Instant::now();
        black_box(join(black_box(lines)));
        *time = start.elapsed().as_secs_f64() * 1e6;
    }
    times.sort_by(f64::total_cmp);
    times[RUNS / 2]
}

fn main() {
    for count in [2_000, 4_000, 6_000, 8_000, 10_000] {
        let lines = vec![LINE; count];
        println!("rebuild,{count},{:.1}", median(joining::rebuild, &lines));
        println!("append,{count},{:.1}", median(joining::append, &lines));
    }
    let lines = vec![LINE; 100_000];
    let ways: [(&str, Join); 5] = [
        ("append", joining::append),
        ("append_with_plus", joining::append_with_plus),
        ("append_with_capacity", joining::append_with_capacity),
        ("number_with_format", joining::number_with_format),
        ("number_with_write", joining::number_with_write),
    ];
    for (name, join) in ways {
        println!("{name},{},{:.1}", lines.len(), median(join, &lines));
    }
}
