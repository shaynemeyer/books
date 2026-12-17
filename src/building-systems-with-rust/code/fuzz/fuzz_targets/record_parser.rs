#![no_main]

use kvstore::{
    BufferView, Header, decode_record, encode_record, encode_record_into, try_decode_command,
};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // 1. Header parser must never panic on arbitrary bytes.
    let _ = Header::decode(data);

    // 2. Full record decoder + round-trip & differential check against BufferView.
    let view = BufferView::from_slice(data);
    let safe_res = decode_record(data);
    let view_res = view.read_record_at(0);

    match (safe_res, view_res) {
        (Ok((rec, rest)), Ok((view_rec, view_consumed))) => {
            let consumed = data.len() - rest.len();
            assert_eq!(consumed, view_consumed);
            assert!(consumed <= data.len());
            assert_eq!(rec.header, view_rec.header);
            assert_eq!(rec.key, view_rec.key);
            assert_eq!(rec.value, view_rec.value);

            // Re-encoding a valid decoded record must reproduce the exact wire bytes.
            let reencoded =
                encode_record(rec.header.kind, rec.header.timestamp, rec.key, rec.value)
                    .expect("decoded record obeys length bounds");
            assert_eq!(reencoded.as_slice(), &data[..consumed]);

            // Pure-core buffer encoder must agree byte-for-byte.
            let mut stack_or_vec = vec![0u8; consumed];
            let written = encode_record_into(
                rec.header.kind,
                rec.header.timestamp,
                rec.key,
                rec.value,
                &mut stack_or_vec,
            )
            .expect("exact-size buffer succeeds");
            assert_eq!(written, consumed);
            assert_eq!(stack_or_vec.as_slice(), &data[..consumed]);
        }
        (Err(_), Err(_)) => {}
        (safe, unsafe_view) => {
            panic!("safe decode_record ({safe:?}) disagreed with BufferView ({unsafe_view:?})");
        }
    }

    // 3. Walk the entire stream through RecordIter (exercising raw-pointer offset math).
    for item in view.scan() {
        if item.is_err() {
            break;
        }
    }

    // 4. Exercise the mini-Redis wire command parser as well.
    let mut wire = data.to_vec();
    let _ = try_decode_command(&mut wire);
});
