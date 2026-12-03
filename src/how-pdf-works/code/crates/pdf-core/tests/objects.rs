//! Chapter 5: read every object in the example files at the offsets qpdf
//! reports. (Chapter 6 reads the offsets from the files' own xref tables.)

use pdf_core::{find_header, read_indirect_at, FileSource, LengthSource, ObjRef, Object};
use std::path::PathBuf;

fn fixture(name: &str) -> FileSource {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name);
    FileSource::open(path).expect("fixture exists")
}

#[test]
fn all_nine_objects_of_the_simple_file() {
    let src = fixture("simple-2.0.pdf");
    let base = find_header(&src).unwrap().offset;
    let offsets = [16, 96, 2547, 2619, 2782, 3587, 3811, 3972, 4524];
    let mut kinds = Vec::new();
    for (i, &off) in offsets.iter().enumerate() {
        let o = read_indirect_at(&src, base, off, None).unwrap();
        assert_eq!(o.id, ObjRef::new(i as u32 + 1, 0));
        // Each object's span ends at the next object's start or earlier.
        if let Some(&next) = offsets.get(i + 1) {
            assert!(o.span.1 <= next);
        }
        kinds.push(o.object.kind());
    }
    assert_eq!(
        kinds,
        ["dictionary", "stream", "dictionary", "dictionary", "stream", "stream", "dictionary", "array", "dictionary"]
    );
}

#[test]
fn stream_lengths_match_the_dictionaries() {
    let src = fixture("simple-2.0.pdf");
    for (off, len) in [(96, 2351), (2782, 746), (3587, 165)] {
        let o = read_indirect_at(&src, 0, off, None).unwrap();
        let Object::Stream(s) = o.object else { panic!("object at {off} is not a stream") };
        assert_eq!(s.data.len(), len);
        assert_eq!(s.length_source, LengthSource::Direct);
    }
    // The text stream, exactly as written in the file.
    let o = read_indirect_at(&src, 0, 3587, None).unwrap();
    let Object::Stream(s) = o.object else { panic!() };
    let text = String::from_utf8(s.data).unwrap();
    assert!(text.contains("(Hello World) Tj"));
}

#[test]
fn widths_array_and_font() {
    let src = fixture("simple-2.0.pdf");
    let widths = read_indirect_at(&src, 0, 3972, None).unwrap().object;
    let Object::Array(w) = widths else { panic!() };
    // FirstChar 33 to LastChar 126 is 94 widths.
    assert_eq!(w.len(), 94);
    assert_eq!(w[0], Object::Integer(278));

    let font = read_indirect_at(&src, 0, 3811, None).unwrap().object;
    let d = font.as_dict().unwrap();
    assert_eq!(d.type_name().as_deref(), Some("Font"));
    assert_eq!(d.get("Widths"), Some(&Object::Reference(ObjRef::new(8, 0))));
}

#[test]
fn offset_start_file_reads_relative_to_the_header() {
    let src = fixture("offset-start-2.0.pdf");
    let base = find_header(&src).unwrap().offset;
    assert_eq!(base, 656);
    let o = read_indirect_at(&src, base, 20, None).unwrap();
    assert_eq!(o.id, ObjRef::new(1, 0));
    assert_eq!(o.object.as_dict().unwrap().type_name().as_deref(), Some("Catalog"));
}

#[test]
fn round_trip_every_object() {
    // Writing an object with Display and parsing it again gives the same
    // value. (Streams are skipped: Display does not write their bytes.)
    let src = fixture("simple-2.0.pdf");
    for off in [16, 2547, 2619, 3811, 3972, 4524] {
        let o = read_indirect_at(&src, 0, off, None).unwrap().object;
        let again = pdf_core::parse(o.to_string().as_bytes()).unwrap();
        assert_eq!(o, again);
    }
}

#[test]
fn never_panics_at_any_offset() {
    // Start reading at every byte of every fixture. Most offsets are not
    // objects, so most calls return errors; none may panic.
    for name in ["simple-2.0.pdf", "offset-start-2.0.pdf", "incremental-2.0.pdf"] {
        let src = fixture(name);
        let len = pdf_core::ByteSource::len(&src);
        let mut found = 0;
        for off in 0..len {
            if read_indirect_at(&src, 0, off, None).is_ok() {
                found += 1;
            }
        }
        assert!(found >= 9, "{name}: only {found} objects found");
    }
}
