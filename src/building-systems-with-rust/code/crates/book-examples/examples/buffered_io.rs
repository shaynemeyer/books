//! Benchmarks raw unbuffered `File::write_all` vs `BufWriter` across several
//! record counts, printing CSV rows for Chapter 17's buffered I/O chart.
//!
//! Run from `code/`:
//!   cargo run --release -p book-examples --example buffered_io

use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::time::Instant;

fn median_us(mut samples: Vec<f64>) -> f64 {
    samples.sort_by(f64::total_cmp);
    samples[samples.len() / 2]
}

fn main() {
    let record = b"0123456789abcde\n"; // 16 bytes per record
    let counts = [1_000_usize, 5_000, 10_000, 25_000];
    let runs = 11;
    let path = std::env::temp_dir().join(format!("bswr-ch17-bench-{}.log", std::process::id()));

    println!("records,raw_syscalls,buf_syscalls,raw_us,buf_us,speedup");
    for &n in &counts {
        let mut raw_samples = Vec::with_capacity(runs);
        let mut buf_samples = Vec::with_capacity(runs);

        for _ in 0..runs {
            let start = Instant::now();
            {
                let mut f = File::create(&path).unwrap();
                for _ in 0..n {
                    f.write_all(record).unwrap();
                }
            }
            raw_samples.push(start.elapsed().as_secs_f64() * 1_000_000.0);

            let start = Instant::now();
            {
                let f = File::create(&path).unwrap();
                let mut w = BufWriter::with_capacity(8_192, f);
                for _ in 0..n {
                    w.write_all(record).unwrap();
                }
                w.flush().unwrap();
            }
            buf_samples.push(start.elapsed().as_secs_f64() * 1_000_000.0);
        }

        let raw_med = median_us(raw_samples);
        let buf_med = median_us(buf_samples);
        let total_bytes = n * record.len();
        let buf_syscalls = total_bytes.div_ceil(8_192);
        println!(
            "{n},{n},{buf_syscalls},{raw_med:.1},{buf_med:.1},{:.2}",
            raw_med / buf_med
        );
    }

    let _ = fs::remove_file(&path);
}
