//! Section 31.3: Coverage-guided fuzzing patterns (differential oracles and
//! regression corpora).
//!
//! Mirrors the differential invariant in `fuzz/fuzz_targets/record_parser.rs`
//! so every discovered edge case can be locked in as a fast deterministic unit
//! test in `cargo test`.

/// Verifies that `kvstore`'s safe slice decoder (`decode_record`) and its
/// `unsafe` raw-pointer decoder (`BufferView::read_record_at`) agree on every
/// byte sequence in a regression corpus, and that any valid record round-trips
/// byte-for-byte.
#[cfg(test)]
pub fn check_record_parser_oracle(data: &[u8]) {
    use kvstore::{BufferView, Header, decode_record, encode_record};

    let _ = Header::decode(data);
    let view = BufferView::from_slice(data);

    match (decode_record(data), view.read_record_at(0)) {
        (Ok((safe_rec, rest)), Ok((view_rec, view_len))) => {
            let safe_len = data.len() - rest.len();
            assert_eq!(safe_len, view_len);
            assert_eq!(safe_rec.header, view_rec.header);
            assert_eq!(safe_rec.key, view_rec.key);
            assert_eq!(safe_rec.value, view_rec.value);

            let reencoded = encode_record(
                safe_rec.header.kind,
                safe_rec.header.timestamp,
                safe_rec.key,
                safe_rec.value,
            )
            .expect("decoded record obeys length bounds");
            assert_eq!(reencoded.as_slice(), &data[..safe_len]);
        }
        (Err(_), Err(_)) => {}
        (a, b) => panic!("parser divergence: safe={a:?}, view={b:?}"),
    }

    for item in view.scan() {
        if item.is_err() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kvstore::{RecordKind, encode_record};

    #[test]
    fn regression_corpus_covers_edge_cases_without_panics() {
        let valid_put = encode_record(RecordKind::Put, 42, b"alpha", b"beta").unwrap();
        let valid_del = encode_record(RecordKind::Delete, 43, b"alpha", b"").unwrap();
        let mut flipped = valid_put.clone();
        flipped[0] ^= 0x80; // corrupt checksum
        let mut nonzero_reserved = valid_put.clone();
        nonzero_reserved[23] = 1;
        let mut huge_len = [0u8; 24];
        huge_len[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
        huge_len[16..20].copy_from_slice(&u32::MAX.to_le_bytes());
        huge_len[20] = 1;

        let corpus: &[&[u8]] = &[
            b"",
            b"\x00",
            &valid_put[..12],
            &valid_put[..24],
            &valid_put,
            &valid_del,
            &flipped,
            &nonzero_reserved,
            &huge_len,
        ];

        for seed in corpus {
            check_record_parser_oracle(seed);
        }
    }
}
