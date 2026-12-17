//! Chapter 30 Criterion benchmark suite for Project B (`kvstore`):
//! statistically backs up Chapter 29's read-path optimizations across inline
//! stack-buffer payloads (64 B, 96 B) and heap-spill payloads (1,024 B), plus
//! binary record encoding (`encode_record` vs `encode_record_into`) and CRC32
//! decoding (`decode_record`).
//!
//! Run with:
//! `cargo bench -p project-b-kvstore --bench kvstore_reads`

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use kvstore::{
    HEADER_SIZE, Header, KvEngine, RecordKind, SyncMode, decode_record, encode_record,
    encode_record_into,
};
use std::collections::HashMap;
use std::fs::{self, File};
use std::hint::black_box;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::time::Duration;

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

fn bench_point_reads(c: &mut Criterion) {
    let mut group = c.benchmark_group("kvstore_point_reads");
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(3));
    group.sample_size(60);

    for value_len in [64_usize, 96, 1_024] {
        let dir = std::env::temp_dir().join(format!(
            "kvstore-criterion-{}-{value_len}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);

        let key_count = 256_usize;
        let mut engine = KvEngine::open(&dir, SyncMode::Full).unwrap();
        let mut keys = Vec::with_capacity(key_count);
        let mut offsets = HashMap::with_capacity(key_count);
        let payload = vec![b'V'; value_len];

        for i in 0..key_count {
            let key = format!("tenant:prod:session:{i:06}").into_bytes();
            let off = engine.put(&key, &payload).unwrap();
            offsets.insert(key.clone(), off);
            keys.push(key);
        }
        let data_path = engine.data_path().to_path_buf();

        group.throughput(Throughput::Bytes(value_len as u64));

        let mut idx = 0_usize;
        group.bench_with_input(
            BenchmarkId::new("ch18_naive_get", value_len),
            &value_len,
            |b, _| {
                b.iter(|| {
                    let key = &keys[idx % key_count];
                    idx = idx.wrapping_add(1);
                    let off = offsets[key];
                    let val = naive_get(&data_path, off, black_box(key)).unwrap();
                    black_box(val);
                });
            },
        );

        let mut idx = 0_usize;
        group.bench_with_input(
            BenchmarkId::new("ch29_get", value_len),
            &value_len,
            |b, _| {
                b.iter(|| {
                    let key = &keys[idx % key_count];
                    idx = idx.wrapping_add(1);
                    let val = engine.get(black_box(key)).unwrap().unwrap();
                    black_box(val);
                });
            },
        );

        let mut idx = 0_usize;
        let mut scratch = Vec::with_capacity(value_len);
        group.bench_with_input(
            BenchmarkId::new("ch29_get_into", value_len),
            &value_len,
            |b, _| {
                b.iter(|| {
                    let key = &keys[idx % key_count];
                    idx = idx.wrapping_add(1);
                    let found = engine.get_into(black_box(key), &mut scratch).unwrap();
                    black_box((found, scratch.len()));
                });
            },
        );

        engine.close().unwrap();
        fs::remove_dir_all(&dir).unwrap();
    }

    group.finish();
}

fn bench_record_codec(c: &mut Criterion) {
    let mut group = c.benchmark_group("kvstore_record_codec");
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(2));

    let key = b"tenant:prod:session:000042";
    let value = [b'K'; 96];
    let encoded = encode_record(RecordKind::Put, 42, key, &value).unwrap();
    group.throughput(Throughput::Bytes(encoded.len() as u64));

    group.bench_function("encode_record_heap", |b| {
        b.iter(|| {
            let out = encode_record(
                RecordKind::Put,
                black_box(42),
                black_box(key),
                black_box(&value),
            )
            .unwrap();
            black_box(out);
        });
    });

    let mut stack_buf = [0_u8; 256];
    group.bench_function("encode_record_into_stack", |b| {
        b.iter(|| {
            let n = encode_record_into(
                RecordKind::Put,
                black_box(42),
                black_box(key),
                black_box(&value),
                &mut stack_buf,
            )
            .unwrap();
            black_box((n, stack_buf[0]));
        });
    });

    group.bench_function("decode_record_crc32", |b| {
        b.iter(|| {
            let (rec, consumed) = decode_record(black_box(&encoded)).unwrap();
            black_box((rec.header.timestamp, consumed));
        });
    });

    group.finish();
}

criterion_group!(benches, bench_point_reads, bench_record_codec);
criterion_main!(benches);
