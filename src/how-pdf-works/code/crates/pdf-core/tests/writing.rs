//! Part IX-A integration tests (Chapters 27 to 29): full rewrites,
//! cross-reference and object streams, garbage collection, cache invalidation,
//! incremental saves (including signed files), and page operations.

use pdf_core::page_ops::{
    append_pages, delete_pages, extract_pages, merge_documents, parse_page_spec, reorder_pages,
    rotate_page, set_crop_box, set_page_rotation, PageOpError,
};
use pdf_core::text::Rect;
use pdf_core::writer::{build_sample_document, IncrementalOptions, WriteError, WriteOptions};
use pdf_core::{
    Dictionary, Document, MemSource, Name, ObjRef, Object, PdfString, SectionKind, XrefEntry,
};
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

fn page_text(doc: &Document, page: &pdf_core::pages::Page) -> String {
    let mut it = pdf_core::interp::Interpreter::new(doc, pdf_core::extract::TextDevice::default());
    let _ = it.run_page(page);
    pdf_core::extract::lines(&it.device.chars).join("\n")
}

#[test]
fn full_rewrite_round_trips_existing_fixtures() {
    let cases = [
        "simple-2.0.pdf",
        "objstm-2.0.pdf",
        "incremental-2.0.pdf",
        "offset-start-2.0.pdf",
        "doc-features.pdf",
        "text-fonts.pdf",
        "graphics.pdf",
        "annots-actions.pdf",
        "form.pdf",
        "chrome-tagged.pdf",
        "conform.pdf",
    ];

    for name in cases {
        let orig = Document::open(fixture(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let (orig_pages, _) = pdf_core::pages::pages(&orig).unwrap();
        let orig_texts: Vec<String> = orig_pages.iter().map(|p| page_text(&orig, p)).collect();

        for (label, opts) in [
            ("table", WriteOptions { deterministic_id: Some([0x10; 16]), ..Default::default() }),
            (
                "objstm+gc",
                WriteOptions {
                    use_xref_stream: true,
                    use_object_streams: true,
                    garbage_collect: true,
                    deterministic_id: Some([0x20; 16]),
                    ..Default::default()
                },
            ),
        ] {
            let bytes = orig.to_bytes(&opts).unwrap_or_else(|e| panic!("{name} ({label}): {e}"));
            let reopened = Document::from_source(Box::new(MemSource::new(bytes)))
                .unwrap_or_else(|e| panic!("{name} ({label}) reopen: {e}"));
            assert!(
                reopened.repaired.is_none(),
                "{name} ({label}) unexpectedly triggered repair: {:?}",
                reopened.repaired
            );
            let (new_pages, rep) = pdf_core::pages::pages(&reopened).unwrap();
            assert!(rep.warnings.is_empty(), "{name} ({label}) warnings: {:?}", rep.warnings);
            assert_eq!(new_pages.len(), orig_pages.len(), "{name} ({label}) page count");
            for (i, (op, np)) in orig_pages.iter().zip(new_pages.iter()).enumerate() {
                assert_eq!(op.media_box, np.media_box, "{name} ({label}) p{i} media_box");
                assert_eq!(op.rotate, np.rotate, "{name} ({label}) p{i} rotate");
                let new_text = page_text(&reopened, np);
                assert_eq!(new_text, orig_texts[i], "{name} ({label}) p{i} text mismatch");
            }
        }
    }
}

#[test]
fn cache_invalidation_reflects_edits_immediately() {
    let mut doc = Document::open(fixture("simple-2.0.pdf")).unwrap();
    // Warm object cache and page/content readers.
    let (before_pages, _) = pdf_core::pages::pages(&doc).unwrap();
    let page_id = before_pages[0].id;
    assert_eq!(before_pages[0].rotate, 0);
    let _ = doc.get(page_id).unwrap();

    // Mutate the cached page object and confirm every reader sees it at once.
    set_page_rotation(&mut doc, 0, 90).unwrap();
    assert!(doc.is_dirty());
    assert_eq!(doc.dirty_ids(), vec![page_id.num]);
    let (after_pages, _) = pdf_core::pages::pages(&doc).unwrap();
    assert_eq!(after_pages[0].rotate, 90);

    // Removing a cached object makes it read back as null immediately.
    let extra = doc.add(Object::Integer(42));
    assert_eq!(doc.get(extra).unwrap(), Object::Integer(42));
    doc.remove(extra);
    assert_eq!(doc.get(extra).unwrap(), Object::Null);
}

#[test]
fn encrypted_and_repaired_guards() {
    // Encrypted document refused by default, allowed with allow_decrypt, never incremental.
    let enc = Document::open_with_password(fixture("enc-r6-aes-256.pdf"), b"user").unwrap();
    assert!(matches!(enc.to_bytes(&WriteOptions::default()), Err(WriteError::Encrypted)));
    assert!(matches!(
        enc.save_incremental_bytes(&IncrementalOptions::default()),
        Err(WriteError::Encrypted)
    ));
    let decrypted = enc
        .to_bytes(&WriteOptions { allow_decrypt: true, ..Default::default() })
        .unwrap();
    let plain = Document::from_source(Box::new(MemSource::new(decrypted))).unwrap();
    assert!(plain.security.is_none());
    assert!(plain.repaired.is_none());

    // Repaired document refused on incremental save, allowed on full rewrite.
    let repaired = Document::open(fixture("damaged-startxref.pdf")).unwrap();
    assert!(repaired.repaired.is_some());
    assert!(matches!(
        repaired.save_incremental_bytes(&IncrementalOptions::default()),
        Err(WriteError::Repaired)
    ));
    let fixed = repaired.to_bytes(&WriteOptions::default()).unwrap();
    let clean = Document::from_source(Box::new(MemSource::new(fixed))).unwrap();
    assert!(clean.repaired.is_none());

    // Brand-new Document::new refused on incremental save.
    let fresh = build_sample_document().unwrap();
    assert!(matches!(
        fresh.save_incremental_bytes(&IncrementalOptions::default()),
        Err(WriteError::NoBaseFile)
    ));
}

#[test]
fn incremental_save_on_table_offset_start_and_objstm() {
    // 1. Classic xref table with non-zero header offset (offset-start-2.0.pdf).
    let orig_bytes = std::fs::read(fixture("offset-start-2.0.pdf")).unwrap();
    let mut doc = Document::open(fixture("offset-start-2.0.pdf")).unwrap();
    assert!(doc.base > 0);
    set_page_rotation(&mut doc, 0, 270).unwrap();
    let inc = doc.save_incremental_bytes(&IncrementalOptions::default()).unwrap();
    assert!(inc.starts_with(&orig_bytes));
    let reopened = Document::from_source(Box::new(MemSource::new(inc))).unwrap();
    assert!(reopened.repaired.is_none());
    assert_eq!(reopened.xref.sections.len(), 2);
    assert_eq!(reopened.xref.sections[0].kind, SectionKind::Table);
    let (p, _) = pdf_core::pages::pages(&reopened).unwrap();
    assert_eq!(p[0].rotate, 270);

    // 2. Xref stream + object stream (objstm-2.0.pdf): override a compressed object.
    let orig_objstm = std::fs::read(fixture("objstm-2.0.pdf")).unwrap();
    let mut doc2 = Document::open(fixture("objstm-2.0.pdf")).unwrap();
    let (p2, _) = pdf_core::pages::pages(&doc2).unwrap();
    let page_id = p2[0].id;
    assert!(matches!(doc2.xref.get(page_id), Some(XrefEntry::Compressed { .. })));
    rotate_page(&mut doc2, 0, 90).unwrap();
    let inc2 = doc2.save_incremental_bytes(&IncrementalOptions::default()).unwrap();
    assert!(inc2.starts_with(&orig_objstm));
    let reopened2 = Document::from_source(Box::new(MemSource::new(inc2))).unwrap();
    assert!(reopened2.repaired.is_none());
    assert_eq!(reopened2.xref.sections.len(), 2);
    assert_eq!(reopened2.xref.sections[0].kind, SectionKind::Stream);
    // The overridden page object is now a top-level InUse entry shadowing the ObjStm.
    assert!(matches!(reopened2.xref.get(page_id), Some(XrefEntry::InUse { .. })));
    let (p2_after, _) = pdf_core::pages::pages(&reopened2).unwrap();
    assert_eq!(p2_after[0].rotate, 90);
}

#[test]
fn incremental_save_preserves_earlier_digital_signature() {
    let orig = std::fs::read(fixture("signed-rsa.pdf")).unwrap();
    let mut doc = Document::open(fixture("signed-rsa.pdf")).unwrap();
    let before = pdf_core::sigs::signatures(&doc).unwrap();
    assert_eq!(before.len(), 1);
    assert!(before[0].intact());
    assert!(before[0].later_objects.is_empty());

    // Append an incremental edit to /Info without touching any signed byte.
    let info_ref = doc.alloc();
    let mut info = Dictionary::new();
    info.insert(Name::new("Subject"), Object::String(PdfString::literal(b"Appended note")));
    doc.set(info_ref, Object::Dictionary(info));
    doc.trailer_mut().insert(Name::new("Info"), Object::Reference(info_ref));

    let updated = doc.save_incremental_bytes(&IncrementalOptions::default()).unwrap();
    assert!(updated.starts_with(&orig));

    let reopened = Document::from_source(Box::new(MemSource::new(updated))).unwrap();
    assert!(reopened.repaired.is_none());
    let after = pdf_core::sigs::signatures(&reopened).unwrap();
    assert_eq!(after.len(), 1);
    assert!(after[0].intact(), "incremental save must keep earlier signature intact");
    assert!(
        after[0].later_objects.iter().any(|&(num, _)| num == info_ref.num),
        "later update should list added object {}: {:?}",
        info_ref.num,
        after[0].later_objects
    );
}

#[test]
fn page_operations_on_real_fixtures_and_cycles() {
    // doc-features.pdf has multiple pages and inherited attributes.
    let features = Document::open(fixture("doc-features.pdf")).unwrap();
    let simple = Document::open(fixture("simple-2.0.pdf")).unwrap();
    let (fp, _) = pdf_core::pages::pages(&features).unwrap();
    assert!(fp.len() >= 2);

    // Extract last page + first page (reversed) and merge with simple-2.0.pdf.
    let extracted = extract_pages(&features, &[fp.len() - 1, 0]).unwrap();
    let merged = merge_documents(&[&extracted, &simple]).unwrap();
    let bytes = merged
        .to_bytes(&WriteOptions {
            use_xref_stream: true,
            use_object_streams: true,
            garbage_collect: true,
            ..Default::default()
        })
        .unwrap();
    let reopened = Document::from_source(Box::new(MemSource::new(bytes))).unwrap();
    assert!(reopened.repaired.is_none());
    let (mp, rep) = pdf_core::pages::pages(&reopened).unwrap();
    assert!(rep.warnings.is_empty(), "{:?}", rep.warnings);
    assert_eq!(mp.len(), 3);

    // Delete middle page, crop first, rotate last.
    let mut editable = reopened;
    delete_pages(&mut editable, &[1]).unwrap();
    set_crop_box(&mut editable, 0, Rect { x0: 18.0, y0: 18.0, x1: 500.0, y1: 700.0 }).unwrap();
    rotate_page(&mut editable, 1, 90).unwrap();
    reorder_pages(&mut editable, &[1, 0]).unwrap();
    let (ep, _) = pdf_core::pages::pages(&editable).unwrap();
    assert_eq!(ep.len(), 2);
    assert_eq!(ep[0].rotate, 90);
    assert_eq!(ep[1].crop_box.x0, 18.0);

    // Cycle safety during deep copy (A -> B -> A attached to a page).
    let mut cyclic = build_sample_document().unwrap();
    let a = cyclic.alloc();
    let b = cyclic.alloc();
    let mut da = Dictionary::new();
    da.insert(Name::new("Next"), Object::Reference(b));
    let mut db = Dictionary::new();
    db.insert(Name::new("Next"), Object::Reference(a));
    cyclic.set(a, Object::Dictionary(da));
    cyclic.set(b, Object::Dictionary(db));
    let (cp, _) = pdf_core::pages::pages(&cyclic).unwrap();
    let Object::Dictionary(mut pd) = cyclic.get(cp[0].id).unwrap() else { panic!() };
    pd.insert(Name::new("CustomCycle"), Object::Reference(a));
    cyclic.set(cp[0].id, Object::Dictionary(pd));

    let mut dst = Document::new("2.0");
    let added = append_pages(&mut dst, &cyclic, &[0]).unwrap();
    assert_eq!(added.len(), 1);
    let out = dst.to_bytes(&WriteOptions::default()).unwrap();
    let back = Document::from_source(Box::new(MemSource::new(out))).unwrap();
    assert!(back.repaired.is_none());

    // Error paths & page spec parsing.
    assert_eq!(parse_page_spec("1,3-4,2", 5).unwrap(), vec![0, 2, 3, 1]);
    assert!(matches!(parse_page_spec("0", 5), Err(PageOpError::InvalidOrder(_))));
    assert!(matches!(parse_page_spec("6", 5), Err(PageOpError::PageOutOfRange { .. })));
    assert!(matches!(delete_pages(&mut editable, &[0, 1]), Err(PageOpError::EmptyResult)));
    assert!(matches!(rotate_page(&mut editable, 0, 45), Err(PageOpError::InvalidRotation(45))));
}

#[test]
fn damaged_written_files_never_panic() {
    let sample = build_sample_document().unwrap();
    let bytes = sample
        .to_bytes(&WriteOptions {
            use_xref_stream: true,
            use_object_streams: true,
            ..Default::default()
        })
        .unwrap();
    // Truncations at every stride and single-byte flips must never panic.
    for cut in (0..bytes.len()).step_by(37) {
        let _ = Document::from_source(Box::new(MemSource::new(bytes[..cut].to_vec())));
    }
    for pos in (0..bytes.len()).step_by(29) {
        let mut m = bytes.clone();
        m[pos] ^= 0xFF;
        if let Ok(d) = Document::from_source(Box::new(MemSource::new(m))) {
            let _ = pdf_core::pages::pages(&d);
            let _ = d.to_bytes(&WriteOptions::default());
        }
    }
    // Reference to missing object in an edit writes cleanly.
    let mut doc = build_sample_document().unwrap();
    let id = doc.add(Object::Reference(ObjRef::new(9999, 0)));
    assert!(matches!(doc.get(id).unwrap(), Object::Reference(_)));
    let _ = doc.to_bytes(&WriteOptions { garbage_collect: true, ..Default::default() }).unwrap();
}
