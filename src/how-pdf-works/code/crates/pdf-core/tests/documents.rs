//! Chapters 6 to 8: open whole files through their cross-reference data,
//! and repair the ones whose data is broken.

use pdf_core::{Document, ObjRef, Object, SectionKind, XrefEntry};
use std::path::PathBuf;

fn open(name: &str) -> Document {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name);
    Document::open(path).expect("opens")
}

fn kinds(doc: &Document, nums: std::ops::RangeInclusive<u32>) -> Vec<&'static str> {
    nums.map(|n| doc.get(ObjRef::new(n, 0)).unwrap().kind()).collect()
}

#[test]
fn simple_file_through_its_table() {
    let doc = open("simple-2.0.pdf");
    assert!(doc.repaired.is_none());
    assert_eq!(doc.xref.sections.len(), 1);
    assert_eq!(doc.xref.sections[0].kind, SectionKind::Table);
    assert_eq!(doc.xref.entries.len(), 9);
    assert_eq!(doc.root_ref(), Some(ObjRef::new(1, 0)));
    assert_eq!(
        kinds(&doc, 1..=9),
        ["dictionary", "stream", "dictionary", "dictionary", "stream", "stream", "dictionary", "array", "dictionary"]
    );
    // References to objects that do not exist are references to null.
    assert_eq!(doc.get(ObjRef::new(42, 0)).unwrap(), Object::Null);
    // So are references with the wrong generation.
    assert_eq!(doc.get(ObjRef::new(1, 3)).unwrap(), Object::Null);
    assert_eq!(doc.effective_version(), "2.0");
}

#[test]
fn offset_start_file() {
    let doc = open("offset-start-2.0.pdf");
    assert_eq!(doc.base, 656);
    assert!(doc.repaired.is_none());
    assert_eq!(doc.catalog().unwrap().type_name().as_deref(), Some("Catalog"));
}

#[test]
fn incremental_file_follows_prev() {
    let doc = open("incremental-2.0.pdf");
    assert!(doc.repaired.is_none());
    assert_eq!(doc.xref.sections.len(), 2);
    let newest = &doc.xref.sections[0];
    assert_eq!(newest.trailer.get("Prev").and_then(Object::as_i64), Some(doc.xref.sections[1].offset as i64));
    // The update replaced objects 1, 6 and 9; the merged table uses the new copies.
    for n in [1u32, 6, 9] {
        let XrefEntry::InUse { offset, .. } = doc.xref.entries[&n] else { panic!() };
        let XrefEntry::InUse { offset: old, .. } = doc.xref.sections[1].entries[&n] else { panic!() };
        assert!(offset > old, "object {n} should come from the update");
    }
    assert_eq!(doc.version, "1.7");
    assert_eq!(doc.effective_version(), "2.0");
}

#[test]
fn xref_stream_and_object_stream() {
    let doc = open("objstm-2.0.pdf");
    assert!(doc.repaired.is_none());
    assert_eq!(doc.xref.sections[0].kind, SectionKind::Stream);
    assert_eq!(doc.xref.entries[&3], XrefEntry::Compressed { stream: 1, index: 1 });
    // qpdf renumbered the objects: the catalog is now 2 0 R, inside stream 1.
    assert_eq!(doc.root_ref(), Some(ObjRef::new(2, 0)));
    let cat = doc.catalog().unwrap();
    assert_eq!(cat.type_name().as_deref(), Some("Catalog"));
    let pages = doc.resolve(cat.get("Pages").unwrap()).unwrap();
    assert_eq!(pages.as_dict().unwrap().get("Count"), Some(&Object::Integer(1)));
    // Every object, compressed or not, can be fetched.
    for n in 1..=11 {
        assert_ne!(doc.get(ObjRef::new(n, 0)).unwrap(), Object::Null, "object {n}");
    }
}

#[test]
fn wrong_startxref_is_repaired() {
    let doc = open("damaged-startxref.pdf");
    let report = doc.repaired.as_ref().expect("repaired");
    assert_eq!(report.objects_found, 9);
    // One trailer, counted once even though the file uses CR LF line ends.
    assert_eq!(report.trailers_found, 1);
    assert!(!report.root_guessed);
    assert_eq!(doc.catalog().unwrap().type_name().as_deref(), Some("Catalog"));
}

#[test]
fn shifted_offsets_are_repaired() {
    let doc = open("damaged-shifted.pdf");
    let report = doc.repaired.as_ref().expect("repaired");
    assert!(report.reason.contains("object 4"), "{}", report.reason);
    assert_eq!(doc.get(ObjRef::new(4, 0)).unwrap().as_dict().unwrap().type_name().as_deref(), Some("Page"));
}

#[test]
fn truncated_file_finds_its_catalog_by_type() {
    let doc = open("damaged-truncated.pdf");
    let report = doc.repaired.as_ref().expect("repaired");
    assert_eq!(report.trailers_found, 0);
    assert!(report.root_guessed);
    assert_eq!(doc.root_ref(), Some(ObjRef::new(1, 0)));
    assert_eq!(kinds(&doc, 7..=9), ["dictionary", "array", "dictionary"]);
}

#[test]
fn every_truncation_opens_or_fails_cleanly() {
    // Cut the simple file at every 7th byte. Each prefix must either open
    // (usually through repair) or return an error. None may panic.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/simple-2.0.pdf");
    let bytes = std::fs::read(path).unwrap();
    let mut opened = 0;
    for len in (0..=bytes.len()).step_by(7) {
        let src = pdf_core::MemSource::new(bytes[..len].to_vec());
        if let Ok(doc) = Document::from_source(Box::new(src)) {
            opened += 1;
            for n in 1..=9 {
                let _ = doc.get(ObjRef::new(n, 0));
            }
        }
    }
    assert!(opened > 600, "only {opened} prefixes opened");
}

#[test]
fn every_truncation_of_the_object_stream_file_is_handled() {
    // The same, for a file with an xref stream and an object stream, where
    // a cut often lands inside compressed data.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/objstm-2.0.pdf");
    let bytes = std::fs::read(path).unwrap();
    for len in (0..=bytes.len()).step_by(5) {
        let src = pdf_core::MemSource::new(bytes[..len].to_vec());
        if let Ok(doc) = Document::from_source(Box::new(src)) {
            for n in 1..=11 {
                let _ = doc.get(ObjRef::new(n, 0));
            }
        }
    }
}

#[test]
fn repair_finds_objects_inside_object_streams() {
    let doc = open("damaged-objstm-startxref.pdf");
    let report = doc.repaired.as_ref().expect("should have been repaired");
    // 1, 8, 9, 10, 11 are direct; 2 to 7 are found by opening stream 1.
    assert_eq!(report.objects_found, 11);
    assert_eq!(report.trailers_found, 1, "the xref stream's dictionary counts");
    assert_eq!(doc.xref.get(ObjRef::new(3, 0)), Some(XrefEntry::Compressed { stream: 1, index: 1 }));
    assert_eq!(doc.root_ref(), Some(ObjRef::new(2, 0)));
}

#[test]
fn repair_finds_a_compressed_catalog_without_any_trailer() {
    let doc = open("damaged-objstm-truncated.pdf");
    let report = doc.repaired.as_ref().unwrap();
    assert_eq!(report.trailers_found, 0);
    assert!(report.root_guessed);
    assert_eq!(doc.root_ref(), Some(ObjRef::new(2, 0)));
    assert_eq!(doc.catalog().unwrap().type_name().as_deref(), Some("Catalog"));
}
