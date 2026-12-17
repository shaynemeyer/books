#![no_main]

use arbitrary::Arbitrary;
use kvstore::{BufferView, RecordKind, decode_record, encode_record};
use libfuzzer_sys::fuzz_target;

#[derive(Arbitrary, Debug)]
enum FuzzOp {
    Put {
        timestamp: u64,
        key: Vec<u8>,
        value: Vec<u8>,
    },
    Delete {
        timestamp: u64,
        key: Vec<u8>,
    },
}

#[derive(Arbitrary, Debug)]
struct FuzzStream {
    ops: Vec<FuzzOp>,
    /// Optional corruption applied after assembling a valid multi-record stream.
    corrupt_byte_at: Option<(u16, u8)>,
    /// Optional tail truncation (simulating a torn write on power loss).
    truncate_by: u8,
}

fuzz_target!(|input: FuzzStream| {
    let mut stream = Vec::new();
    let mut expected_records = 0usize;

    // Assemble a valid multi-record log from structured operations.
    for op in input.ops.iter().take(32) {
        let encoded = match op {
            FuzzOp::Put {
                timestamp,
                key,
                value,
            } => encode_record(
                RecordKind::Put,
                *timestamp,
                &key[..key.len().min(256)],
                &value[..value.len().min(512)],
            ),
            FuzzOp::Delete { timestamp, key } => encode_record(
                RecordKind::Delete,
                *timestamp,
                &key[..key.len().min(256)],
                &[],
            ),
        };
        if let Ok(bytes) = encoded {
            stream.extend_from_slice(&bytes);
            expected_records += 1;
        }
    }

    // Before corruption, both parsers must decode every single record cleanly.
    let view = BufferView::from_slice(&stream);
    let mut decoded_count = 0usize;
    let mut offset = 0usize;
    for item in view.scan() {
        let (view_off, view_rec) = item.expect("uncorrupted stream must decode cleanly");
        assert_eq!(view_off, offset);
        let (safe_rec, rest) =
            decode_record(&stream[offset..]).expect("safe decoder agrees with BufferView");
        let consumed = (stream.len() - offset) - rest.len();
        assert_eq!(safe_rec.header, view_rec.header);
        assert_eq!(safe_rec.key, view_rec.key);
        assert_eq!(safe_rec.value, view_rec.value);
        offset += consumed;
        decoded_count += 1;
    }
    assert_eq!(decoded_count, expected_records);
    assert_eq!(offset, stream.len());

    // Now inject a single-byte flip or tail truncation and verify no panics or divergence.
    if let Some((pos, xor_mask)) = input.corrupt_byte_at
        && !stream.is_empty()
        && xor_mask != 0
    {
        let idx = usize::from(pos) % stream.len();
        stream[idx] ^= xor_mask;
    }
    let trim = usize::from(input.truncate_by).min(stream.len());
    stream.truncate(stream.len() - trim);

    let corrupt_view = BufferView::from_slice(&stream);
    let mut cursor = 0usize;
    for item in corrupt_view.scan() {
        let safe = decode_record(&stream[cursor..]);
        match (item, safe) {
            (Ok((voff, vr)), Ok((sr, rest))) => {
                assert_eq!(voff, cursor);
                let consumed = (stream.len() - cursor) - rest.len();
                assert_eq!(vr.header, sr.header);
                cursor += consumed;
            }
            (Err(_), Err(_)) => break,
            (a, b) => panic!("corrupt stream divergence: view={a:?}, safe={b:?}"),
        }
    }
});
