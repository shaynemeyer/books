//! Chapter 9: every stream in filters.pdf decodes to the same bytes that
//! tools/make-fixtures.py encoded, and that qpdf also decodes them to.

use pdf_core::filters::decode_stream;
use pdf_core::{Document, ObjRef, Object};
use std::path::PathBuf;

fn payload() -> Vec<u8> {
    let mut p = b"How PDF Works: filters test. ".repeat(40);
    for _ in 0..4 {
        p.extend(0..=255u8);
    }
    p.extend([0u8; 312]);
    p
}

fn big_payload() -> Vec<u8> {
    let mut x: u32 = 1;
    (0..40000)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            b'a' + (x & 15) as u8
        })
        .collect()
}

#[test]
fn every_filter_decodes_to_the_payload() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/filters.pdf");
    let doc = Document::open(path).unwrap();
    assert!(doc.repaired.is_none());
    for n in 3..=12 {
        let Object::Stream(s) = doc.get(ObjRef::new(n, 0)).unwrap() else { panic!("object {n} is not a stream") };
        let want = if n == 12 { big_payload() } else { payload() };
        let got = decode_stream(&s).unwrap_or_else(|e| panic!("object {n}: {e}"));
        assert!(got == want, "object {n} ({}) decodes wrongly", s.dict.get("Filter").unwrap());
    }
}
