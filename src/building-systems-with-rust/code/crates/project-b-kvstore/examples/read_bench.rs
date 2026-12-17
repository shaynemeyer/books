//! Chapter 29 benchmark for Project B (`kvstore`) point reads:
//! compares Chapter 18/28 naive `File::open + seek + 2x read + 2x alloc`
//! against Chapter 29 `KvEngine::get` (persistent `pread` + 512 B stack buf)
//! and `KvEngine::get_into` (persistent `pread` + 512 B stack buf + 0 allocs).
//!
//! Run with:
//! `cargo run --release -p project-b-kvstore --example read_bench`

use kvstore::{HEADER_SIZE, Header, KvEngine, RecordKind, SyncMode, decode_record};
use std::collections::HashMap;
use std::fs::{self, File};
use std::hint::black_box;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::time::Instant;

fn naive_get(path: &Path, offset: u64, key: &[u8]) -> Option<Vec<u8>> {
    let mut file = File::open(path).ok()?;
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut hdr_buf = [0_u8; HEADER_SIZE];
    file.read_exact(&mut hdr_buf).ok()?;
    let header = Header::decode(&hdr_buf).ok()?;
    let total = header.record_size()?;
    let mut raw = vec![0_u8; total];
    raw[..HEADER_SIZE].copy_from_slice(&hdr_buf);
    file.read_exact(&mut raw[HEADER_SIZE..]).ok()?;
    let (record, _) = decode_record(&raw).ok()?;
    if record.header.kind != RecordKind::Put || record.key != key {
        return None;
    }
    Some(record.value.to_vec())
}

fn median_ms<F: FnMut()>(runs: usize, mut f: F) -> f64 {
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
    let dir = std::env::temp_dir().join(format!("kvstore-ch29-bench-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);

    let key_count = 1_000_usize;
    let reads_per_run = 50_000_usize;
    let runs = 9_usize;

    let mut engine = KvEngine::open(&dir, SyncMode::Full).unwrap();
    let mut keys = Vec::with_capacity(key_count);
    let mut offsets = HashMap::with_capacity(key_count);
    let payload = [b'V'; 96];

    for i in 0..key_count {
        let key = format!("tenant:prod:session:{i:06}").into_bytes();
        let off = engine.put(&key, &payload).unwrap();
        offsets.insert(key.clone(), off);
        keys.push(key);
    }
    let data_path = engine.data_path().to_path_buf();

    let naive_ms = median_ms(runs, || {
        let mut bytes = 0_usize;
        for i in 0..reads_per_run {
            let key = &keys[i % key_count];
            let off = offsets[key];
            let val = naive_get(&data_path, off, key).unwrap();
            bytes += val.len();
        }
        black_box(bytes);
    });

    let get_ms = median_ms(runs, || {
        let mut bytes = 0_usize;
        for i in 0..reads_per_run {
            let key = &keys[i % key_count];
            let val = engine.get(key).unwrap().unwrap();
            bytes += val.len();
        }
        black_box(bytes);
    });

    let mut scratch = Vec::with_capacity(256);
    let get_into_ms = median_ms(runs, || {
        let mut bytes = 0_usize;
        for i in 0..reads_per_run {
            let key = &keys[i % key_count];
            assert!(engine.get_into(key, &mut scratch).unwrap());
            bytes += scratch.len();
        }
        black_box(bytes);
    });

    let naive_kops = (reads_per_run as f64) / naive_ms;
    let get_kops = (reads_per_run as f64) / get_ms;
    let get_into_kops = (reads_per_run as f64) / get_into_ms;

    println!("variant,median_ms,kops_per_sec,speedup");
    println!("Ch 18/28 naive get,{naive_ms:.3},{naive_kops:.1},1.00");
    println!(
        "Ch 29 get (pread+stack),{get_ms:.3},{get_kops:.1},{:.2}",
        naive_ms / get_ms
    );
    println!(
        "Ch 29 get_into (0 alloc),{get_into_ms:.3},{get_into_kops:.1},{:.2}",
        naive_ms / get_into_ms
    );

    engine.close().unwrap();
    fs::remove_dir_all(&dir).unwrap();
}
