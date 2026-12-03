//! Chapter 10: identify image codecs and hand the data off. The exported
//! files were compared with Poppler's pdfimages when this was written.

use pdf_core::images::{export, identify, jpeg_header, Codec, ImageInfo};
use pdf_core::{Document, ObjRef, Object};
use std::path::PathBuf;

fn image(file: &str, num: u32) -> ImageInfo {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(file);
    let doc = Document::open(path).unwrap();
    let Object::Stream(s) = doc.get(ObjRef::new(num, 0)).unwrap() else { panic!("not a stream") };
    identify(&doc, &s).unwrap()
}

#[test]
fn jpeg_with_a_calibrated_colour_space() {
    let info = image("image-bpc-2.0.pdf", 6);
    assert_eq!(info.codec, Codec::Jpeg);
    assert_eq!((info.width, info.height, info.components), (72, 72, Some(3)));
    assert!(info.warnings.is_empty(), "{:?}", info.warnings);
    let h = jpeg_header(&info.data).unwrap();
    assert_eq!((h.width, h.height, h.components, h.precision), (72, 72, 3, 8));
    assert_eq!(export(&info).0, "jpg");
}

#[test]
fn jpeg_2000() {
    let info = image("image-jpx.pdf", 6);
    assert_eq!(info.codec, Codec::Jpeg2000);
    assert!(info.warnings.is_empty());
    assert_eq!(export(&info).0, "jp2");
}

#[test]
fn ccitt_becomes_a_tiff_file() {
    for file in ["image-ccitt.pdf", "image-ccitt-black-is-0.pdf"] {
        let info = image(file, 6);
        assert_eq!(info.codec, Codec::CcittFax);
        let (ext, bytes) = export(&info);
        assert_eq!(ext, "tif");
        assert!(bytes.starts_with(b"II*\0"));
        assert!(bytes.ends_with(&info.data));
    }
}

#[test]
fn raw_samples_become_a_ppm_file() {
    let info = image("output-intent-2.0.pdf", 5);
    assert_eq!(info.codec, Codec::Raw);
    assert_eq!(info.data.len(), 12 * 12 * 3);
    let (ext, bytes) = export(&info);
    assert_eq!(ext, "ppm");
    assert!(bytes.starts_with(b"P6\n12 12\n255\n"));
}
