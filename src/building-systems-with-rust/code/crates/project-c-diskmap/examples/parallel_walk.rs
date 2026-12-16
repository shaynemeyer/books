//! Measures single-threaded `walk_dir` vs `walk_dir_parallel` across worker
//! counts on a synthetic nested tree and prints CSV rows for Figure 20.13.

use diskmap::{walk_dir, walk_dir_parallel};
use std::fs;
use std::time::Instant;

fn median_us(mut samples: Vec<f64>) -> f64 {
    samples.sort_by(f64::total_cmp);
    samples[samples.len() / 2]
}

fn main() {
    let root = std::env::temp_dir().join(format!("diskmap-bench-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();

    // 80 directories x 50 files = 4,000 regular files (each requires lstat + getattrlist on macOS).
    for d in 0..80 {
        let dir = root.join(format!("group-{:02}/leaf-{:02}", d / 10, d));
        fs::create_dir_all(&dir).unwrap();
        for f in 0..50 {
            let p = dir.join(format!("f-{f:03}.dat"));
            fs::write(&p, b"diskmap-bench-payload").unwrap();
        }
    }

    // Warm up filesystem caches once.
    let baseline_report = walk_dir(&root).unwrap();
    assert_eq!(baseline_report.files, 4_000);

    let runs = 11;
    let mut seq_samples = Vec::with_capacity(runs);
    for _ in 0..runs {
        let t0 = Instant::now();
        let r = walk_dir(&root).unwrap();
        let dt = t0.elapsed().as_secs_f64() * 1_000.0;
        assert_eq!(r, baseline_report);
        seq_samples.push(dt);
    }
    let seq_ms = median_us(seq_samples);

    println!("mode,workers,median_ms,speedup");
    println!("walk_dir,1,{seq_ms:.2},1.00");

    for workers in [1_usize, 2, 4, 8] {
        let mut samples = Vec::with_capacity(runs);
        for _ in 0..runs {
            let t0 = Instant::now();
            let r = walk_dir_parallel(&root, workers).unwrap();
            let dt = t0.elapsed().as_secs_f64() * 1_000.0;
            assert_eq!(r.report, baseline_report);
            samples.push(dt);
        }
        let ms = median_us(samples);
        let speedup = seq_ms / ms;
        println!("walk_dir_parallel,{workers},{ms:.2},{speedup:.2}");
    }

    fs::remove_dir_all(&root).unwrap();
}
