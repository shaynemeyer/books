//! Checks against real files from the PDF Association's PDF 2.0 examples
//! (CC BY-SA 4.0; see fixtures/README.md).

use pdf_core::{find_header, find_startxref, ByteSource, FileSource};
use std::path::PathBuf;

fn fixture(name: &str) -> FileSource {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name);
    FileSource::open(path).expect("fixture exists")
}

#[test]
fn simple_file_header_and_startxref() {
    let src = fixture("simple-2.0.pdf");
    let h = find_header(&src).unwrap();
    assert_eq!(h.offset, 0);
    assert_eq!(h.version, "2.0");
    assert!(h.has_binary_marker);

    let xref = find_startxref(&src).unwrap();
    assert_eq!(xref, 4851);
    // The offset must land exactly on the `xref` keyword.
    assert_eq!(src.read_vec(h.offset + xref, 4).unwrap(), b"xref");
}

#[test]
fn offset_start_file_counts_from_the_header() {
    let src = fixture("offset-start-2.0.pdf");
    let h = find_header(&src).unwrap();
    assert_eq!(h.offset, 656);
    let xref = find_startxref(&src).unwrap();
    // Offsets are relative to the start of the PDF data, not byte 0.
    assert_eq!(src.read_vec(h.offset + xref, 4).unwrap(), b"xref");
    assert_ne!(src.read_vec(xref, 4).unwrap(), b"xref");
}

#[test]
fn incremental_file_uses_the_last_startxref() {
    let src = fixture("incremental-2.0.pdf");
    let h = find_header(&src).unwrap();
    assert_eq!(h.version, "1.7");
    let xref = find_startxref(&src).unwrap();
    assert_eq!(xref, 5342);
    assert_eq!(src.read_vec(h.offset + xref, 4).unwrap(), b"xref");
}
