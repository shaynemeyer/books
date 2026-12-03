//! Chapter 11: open files that qpdf encrypted, in every revision of the
//! standard security handler, and check our file key against the one
//! `qpdf --show-encryption-key` prints for the same file and password.

use pdf_core::crypt::{Auth, CryptError};
use pdf_core::filters::decode_stream;
use pdf_core::{DocError, Document, ObjRef, Object};
use std::path::PathBuf;

fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// (file, revision, file key from qpdf 11.9.0)
const FILES: &[(&str, i64, &str)] = &[
    ("enc-r2-rc4-40.pdf", 2, "9133d030cd"),
    ("enc-r3-rc4-128.pdf", 3, "b23abcf43f87fb2d6dea523b2270aa7b"),
    ("enc-r4-aes-128.pdf", 4, "b23abcf43f87fb2d6dea523b2270aa7b"),
    ("enc-r4-aes-128-clear-metadata.pdf", 4, "04fbe0d9a9f13d58eb74b9a96c86aab6"),
    ("enc-r5-aes-256.pdf", 5, "45baa2609620a71eacd5563a523f898222bee0e163588521dd3e5c839089fbf2"),
    ("enc-r6-aes-256.pdf", 6, "609a5f85368cb742fc60b7ae77f4958566b58238423ecefe01b19311654cb1c7"),
    ("enc-r6-objstm.pdf", 6, "742e9b206a3114b9a917f91f299bfb6ea763774c744b47d73a6d63c3adfa7eb2"),
    ("enc-r6-restricted.pdf", 6, "540c34ea6e5ae3be877da2986d22be75e053242463b13fe9daf602165d48f0a9"),
];

/// The decoded content stream that draws the text, wherever it is.
fn text_stream(doc: &Document) -> Vec<u8> {
    for &n in doc.xref.entries.keys() {
        if let Ok(Object::Stream(s)) = doc.get(ObjRef::new(n, 0)) {
            if let Ok(d) = decode_stream(&s) {
                if d.windows(16).any(|w| w == b"(Hello World) Tj") {
                    return d;
                }
            }
        }
    }
    panic!("no content stream with the text");
}

#[test]
fn user_and_owner_passwords_in_every_revision() {
    for &(file, r, key) in FILES {
        for (pw, auth) in [(&b"user"[..], Auth::User), (&b"owner"[..], Auth::Owner)] {
            let doc = Document::open_with_password(path(file), pw).unwrap_or_else(|e| panic!("{file}: {e}"));
            let h = doc.security.as_ref().unwrap();
            assert_eq!(h.r, r, "{file}");
            assert_eq!(h.auth, auth, "{file}");
            assert_eq!(hex(h.file_key()), key, "{file} with {:?}", String::from_utf8_lossy(pw));
            if r == 6 {
                assert_eq!(h.perms_valid, Some(true), "{file}");
            }
            text_stream(&doc);
        }
    }
}

#[test]
fn wrong_or_missing_password_is_refused() {
    for &(file, _, _) in FILES {
        for pw in [&b""[..], b"wrong"] {
            match Document::open_with_password(path(file), pw) {
                Err(DocError::Encryption(CryptError::BadPassword)) => {}
                other => panic!("{file}: expected BadPassword, got {:?}", other.map(|_| ())),
            }
        }
    }
}

#[test]
fn an_empty_user_password_opens_without_asking() {
    let doc = Document::open(path("enc-r6-no-user-password.pdf")).unwrap();
    let h = doc.security.as_ref().unwrap();
    assert_eq!(h.auth, Auth::User);
    assert_eq!(hex(h.file_key()), "0d3e398a95c4e4a8a86e23d219bb343030cfb016a220c0943c87a8f7b86438db");
    text_stream(&doc);
}

#[test]
fn metadata_left_in_clear_text() {
    for file in ["enc-r4-aes-128-clear-metadata.pdf", "enc-r4-aes-128.pdf"] {
        let doc = Document::open_with_password(path(file), b"user").unwrap();
        let Object::Stream(m) = doc.get(ObjRef::new(2, 0)).unwrap() else { panic!() };
        let xml = decode_stream(&m).unwrap();
        assert!(xml.starts_with(b"<?xpacket") || xml.starts_with(b"<x:xmpmeta"), "{file}");
    }
}

#[test]
fn permissions() {
    let doc = Document::open_with_password(path("enc-r6-restricted.pdf"), b"user").unwrap();
    let p = doc.security.as_ref().unwrap().permissions;
    // qpdf --show-encryption: only "extract for accessibility" is allowed.
    assert_eq!(p.0 as i32, -3392);
    assert!(p.extract_for_accessibility());
    assert!(!p.print() && !p.print_high_quality() && !p.modify() && !p.copy());
    assert!(!p.annotate() && !p.fill_forms() && !p.assemble());
}

/// The bytes of the highlight annotation's /Contents string. qpdf
/// renumbers objects when it writes, so search for the annotation.
fn highlight_contents(doc: &Document) -> Vec<u8> {
    for &n in doc.xref.entries.keys() {
        if let Ok(Object::Dictionary(d)) = doc.get(ObjRef::new(n, 0)) {
            if d.get("Subtype").and_then(Object::as_name).map(|n| n.as_bytes()) == Some(b"Highlight") {
                if let Some(Object::String(s)) = d.get("Contents") {
                    return s.bytes.clone();
                }
            }
        }
    }
    panic!("no highlight annotation");
}

#[test]
fn strings_decrypt_to_the_original() {
    let want = highlight_contents(&Document::open(path("utf8-annotation-2.0.pdf")).unwrap());
    // A UTF-8 string, marked by the byte order mark EF BB BF (PDF 2.0).
    assert!(want.starts_with(&[0xEF, 0xBB, 0xBF]));
    for file in ["enc-r3-annotation.pdf", "enc-r6-annotation.pdf"] {
        let doc = Document::open_with_password(path(file), b"user").unwrap();
        assert_eq!(highlight_contents(&doc), want, "{file}");
    }
}

#[test]
fn every_truncation_of_an_encrypted_file_is_handled() {
    // As in Chapter 8: open every 7th prefix, fetch everything, never panic.
    let bytes = std::fs::read(path("enc-r4-aes-128.pdf")).unwrap();
    for len in (0..=bytes.len()).step_by(7) {
        let src = pdf_core::MemSource::new(bytes[..len].to_vec());
        if let Ok(doc) = Document::from_source_with_password(Box::new(src), b"user") {
            for n in 1..=12 {
                if let Ok(Object::Stream(s)) = doc.get(ObjRef::new(n, 0)) {
                    let _ = decode_stream(&s);
                }
            }
        }
    }
}

/// Chapter 24's differential testing found a file (pdf.js's issue7665.pdf)
/// whose /CF is an indirect reference. Rebuild that situation from
/// enc-r6-aes-256.pdf with an incremental update: a new object holds the
/// crypt filters, and a new version of the encryption dictionary points
/// at it. The file must still decrypt to the same content.
#[test]
fn indirect_crypt_filter_dictionary() {
    let original = std::fs::read(path("enc-r6-aes-256.pdf")).unwrap();
    let doc = Document::open_with_password(path("enc-r6-aes-256.pdf"), b"user").unwrap();
    let want = text_stream(&doc);
    let enc_ref = doc.trailer().get("Encrypt").and_then(Object::as_reference).unwrap();
    let Object::Dictionary(mut enc) = doc.get(enc_ref).unwrap() else { panic!() };
    let cf = enc.get("CF").cloned().unwrap();
    let size = doc.trailer().get("Size").and_then(Object::as_i64).unwrap() as u32;
    enc.insert(pdf_core::Name::new("CF"), Object::Reference(ObjRef::new(size, 0)));

    let mut f = original.clone();
    let at_cf = f.len();
    f.extend_from_slice(format!("{size} 0 obj\n{cf}\nendobj\n").as_bytes());
    let at_enc = f.len();
    f.extend_from_slice(format!("{} 0 obj\n{}\nendobj\n", enc_ref.num, Object::Dictionary(enc)).as_bytes());
    let xref = f.len();
    let prev = pdf_core::find_startxref(&pdf_core::MemSource::new(original.clone())).unwrap();
    let mut trailer = pdf_core::Dictionary::new();
    for k in ["Root", "Info", "ID", "Encrypt"] {
        if let Some(v) = doc.trailer().get(k) {
            trailer.insert(pdf_core::Name::new(k), v.clone());
        }
    }
    trailer.insert(pdf_core::Name::new("Size"), Object::Integer(size as i64 + 1));
    trailer.insert(pdf_core::Name::new("Prev"), Object::Integer(prev as i64));
    f.extend_from_slice(format!("xref\n{} 1\n{at_enc:010} {:05} n \n{size} 1\n{at_cf:010} 00000 n \n", enc_ref.num, enc_ref.generation).as_bytes());
    f.extend_from_slice(format!("trailer\n{}\nstartxref\n{xref}\n%%EOF\n", Object::Dictionary(trailer)).as_bytes());

    let updated = Document::from_source_with_password(Box::new(pdf_core::MemSource::new(f)), b"user").unwrap();
    assert!(updated.repaired.is_none());
    assert!(matches!(updated.get(ObjRef::new(enc_ref.num, enc_ref.generation)).unwrap().as_dict().and_then(|d| d.get("CF")), Some(Object::Reference(_))));
    assert_eq!(text_stream(&updated), want);
}
