//! Chapter 31: Property-based testing of Project B (`kvstore`) record encoding,
//! stateful `KvEngine` operations, compaction, torn-tail truncation, and WAL
//! crash recovery against an in-memory `BTreeMap` reference model.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use kvstore::{
    BufferView, KvEngine, RecordKind, SyncMode, decode_record, encode_record, encode_record_into,
};
use proptest::prelude::*;

static DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDbDir {
    path: PathBuf,
}

impl TempDbDir {
    fn new(tag: &str) -> Self {
        let id = DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "bswr-ch31-proptest-{tag}-{}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp db dir");
        Self { path }
    }
}

impl Drop for TempDbDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[derive(Clone, Debug)]
enum EngineOp {
    Put { key: Vec<u8>, value: Vec<u8> },
    Delete { key: Vec<u8> },
    Compact,
    CleanRestart,
}

/// Small key alphabet (`k0`..`k7`) ensures overwrites, deletes, and compactions
/// frequently target the same keys instead of only inserting disjoint entries.
fn key_strategy() -> impl Strategy<Value = Vec<u8>> {
    prop::sample::select(vec![
        b"k0".to_vec(),
        b"k1".to_vec(),
        b"k2".to_vec(),
        b"k3".to_vec(),
        b"k4".to_vec(),
        b"k5".to_vec(),
        b"k6".to_vec(),
        b"k7".to_vec(),
    ])
}

fn value_strategy() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(any::<u8>(), 0..=96)
}

fn op_strategy() -> impl Strategy<Value = EngineOp> {
    prop_oneof![
        5 => (key_strategy(), value_strategy()).prop_map(|(key, value)| EngineOp::Put { key, value }),
        2 => key_strategy().prop_map(|key| EngineOp::Delete { key }),
        1 => Just(EngineOp::Compact),
        1 => Just(EngineOp::CleanRestart),
    ]
}

fn assert_matches_model(
    engine: &KvEngine,
    model: &BTreeMap<Vec<u8>, Vec<u8>>,
    keys: &[&[u8]],
) -> Result<(), TestCaseError> {
    prop_assert_eq!(engine.len(), model.len());
    let mut reuse = Vec::new();
    for &key in keys {
        let expected = model.get(key).cloned();
        let actual = engine.get(key).expect("engine get succeeds");
        prop_assert_eq!(&actual, &expected);

        let found = engine
            .get_into(key, &mut reuse)
            .expect("engine get_into succeeds");
        match expected {
            Some(ref val) => {
                prop_assert!(found);
                prop_assert_eq!(&reuse, val);
            }
            None => prop_assert!(!found),
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 128,
        // Do not persist regression files into the repository tree during tests.
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn record_round_trip_and_single_bit_flip_detection(
        is_put in any::<bool>(),
        timestamp in any::<u64>(),
        key in prop::collection::vec(any::<u8>(), 0..=128),
        raw_val in prop::collection::vec(any::<u8>(), 0..=256),
        flip_bit in any::<usize>(),
    ) {
        let (kind, value): (RecordKind, &[u8]) = if is_put {
            (RecordKind::Put, &raw_val)
        } else {
            (RecordKind::Delete, &[])
        };

        let encoded = encode_record(kind, timestamp, &key, value).expect("valid record");

        let mut buf = vec![0u8; encoded.len()];
        let written = encode_record_into(kind, timestamp, &key, value, &mut buf)
            .expect("exact-fit buffer succeeds");
        prop_assert_eq!(written, encoded.len());
        prop_assert_eq!(&buf, &encoded);

        let (rec, rest) = decode_record(&encoded).expect("round-trip decode");
        let consumed = encoded.len() - rest.len();
        prop_assert_eq!(consumed, encoded.len());
        prop_assert!(rest.is_empty());
        prop_assert_eq!(rec.header.kind, kind);
        prop_assert_eq!(rec.header.timestamp, timestamp);
        prop_assert_eq!(rec.key, key.as_slice());
        prop_assert_eq!(rec.value, value);

        let view = BufferView::from_slice(&encoded);
        let (view_rec, view_consumed) = view.read_record_at(0).expect("BufferView agrees");
        prop_assert_eq!(view_consumed, consumed);
        prop_assert_eq!(view_rec.header, rec.header);
        prop_assert_eq!(view_rec.key, rec.key);
        prop_assert_eq!(view_rec.value, rec.value);

        // IEEE CRC32 + header invariants must reject every single-bit corruption.
        let mut damaged = encoded.clone();
        let bit_idx = flip_bit % (damaged.len() * 8);
        damaged[bit_idx / 8] ^= 1u8 << (bit_idx % 8);
        prop_assert!(decode_record(&damaged).is_err());
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 16,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn model_based_engine_matches_btreemap_across_compaction_and_restarts(
        ops in prop::collection::vec(op_strategy(), 1..=25),
    ) {
        let all_keys: [&[u8]; 8] = [b"k0", b"k1", b"k2", b"k3", b"k4", b"k5", b"k6", b"k7"];
        let dir = TempDbDir::new("model");
        let mut engine = KvEngine::open(&dir.path, SyncMode::Barrier).expect("open fresh engine");
        let mut model: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::new();

        for op in ops {
            match op {
                EngineOp::Put { key, value } => {
                    engine.put(&key, &value).expect("put succeeds");
                    model.insert(key, value);
                }
                EngineOp::Delete { key } => {
                    let existed_engine = engine.delete(&key).expect("delete succeeds");
                    let existed_model = model.remove(&key).is_some();
                    prop_assert_eq!(existed_engine, existed_model);
                }
                EngineOp::Compact => {
                    let report = engine.compact().expect("compact succeeds");
                    prop_assert_eq!(report.live_records, model.len());
                }
                EngineOp::CleanRestart => {
                    engine.close().expect("clean close");
                    engine = KvEngine::open(&dir.path, SyncMode::Barrier).expect("reopen engine");
                }
            }
            assert_matches_model(&engine, &model, &all_keys)?;
        }

        engine.close().expect("final close");
    }

    #[test]
    fn crash_recovery_truncates_torn_tail_and_replays_wal(
        base_ops in prop::collection::vec(
            (key_strategy(), value_strategy(), any::<bool>()),
            1..=12,
        ),
        wal_only_ops in prop::collection::vec(
            (key_strategy(), value_strategy(), any::<bool>()),
            1..=6,
        ),
        torn_prefix_len in 1usize..=23,
        wal_torn_len in 0usize..=19,
    ) {
        let all_keys: [&[u8]; 8] = [b"k0", b"k1", b"k2", b"k3", b"k4", b"k5", b"k6", b"k7"];
        let dir = TempDbDir::new("crash");
        let mut engine = KvEngine::open(&dir.path, SyncMode::Barrier).expect("open fresh");
        let mut model: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::new();
        let mut last_ts = 0u64;

        // 1. Apply committed operations to both engine and model.
        for (key, value, is_put) in base_ops {
            if is_put {
                last_ts = engine.put(&key, &value).expect("base put");
                model.insert(key, value);
            } else {
                let existed = engine.delete(&key).expect("base delete");
                if existed {
                    last_ts += 1;
                }
                model.remove(&key);
            }
        }
        let data_path = engine.data_path().to_path_buf();
        let wal_path = engine.wal_path().to_path_buf();
        engine.close().expect("close before simulated crash");

        // 2. Simulate a torn write on `data.log` by appending a truncated record
        //    (< HEADER_SIZE bytes, guaranteed never to form a valid complete record).
        let dummy_rec = encode_record(RecordKind::Put, last_ts + 10_000, b"torn", b"partial")
            .expect("encode torn record");
        {
            let mut f = OpenOptions::new().append(true).open(&data_path).expect("open data.log");
            f.write_all(&dummy_rec[..torn_prefix_len]).expect("write torn data tail");
        }

        // 3. Simulate committed WAL records written after `data.log` stopped,
        //    plus an optional torn WAL tail.
        let mut next_wal_ts = last_ts + 100;
        let mut expected_replayed = 0usize;
        {
            let mut wf = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&wal_path)
                .expect("open wal.log");
            for (key, value, is_put) in wal_only_ops {
                next_wal_ts += 1;
                let rec = if is_put {
                    model.insert(key.clone(), value.clone());
                    encode_record(RecordKind::Put, next_wal_ts, &key, &value).expect("encode wal put")
                } else {
                    model.remove(&key);
                    encode_record(RecordKind::Delete, next_wal_ts, &key, &[]).expect("encode wal del")
                };
                wf.write_all(&rec).expect("append wal record");
                expected_replayed += 1;
            }
            if wal_torn_len > 0 {
                wf.write_all(&dummy_rec[..wal_torn_len]).expect("append torn wal tail");
            }
        }

        // 4. Reopen and prove crash recovery restores the exact reference state.
        let recovered = KvEngine::open(&dir.path, SyncMode::Barrier).expect("recover after crash");
        let report = recovered.recovery_report();
        prop_assert_eq!(report.truncated_data_bytes, torn_prefix_len as u64);
        prop_assert_eq!(report.truncated_wal_bytes, wal_torn_len as u64);
        prop_assert_eq!(report.replayed_wal_records, expected_replayed);
        assert_matches_model(&recovered, &model, &all_keys)?;

        recovered.close().expect("close recovered");
    }
}
