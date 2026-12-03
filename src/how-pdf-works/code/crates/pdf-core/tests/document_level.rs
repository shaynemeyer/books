//! Chapters 12 to 16. Expected values come from the files' construction
//! (tools/make-fixtures.py) and were cross-checked with qpdf --json and
//! Poppler's pdfinfo when this was written.

use pdf_core::docinfo::{attachments, info, layers, structure, xmp, Content, StructElem};
use pdf_core::nav::{outline, page_labels, resolve_destination, OutlineItem, Target, View};
use pdf_core::pages::{page, pages};
use pdf_core::text::Rect;
use pdf_core::{Document, ObjRef, Object, PdfString, StringFormat};
use std::path::PathBuf;

fn open(name: &str) -> Document {
    Document::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)).unwrap()
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect {
    Rect { x0, y0, x1, y1 }
}

#[test]
fn page_tree_and_inheritance() {
    let doc = open("doc-features.pdf");
    let (ps, report) = pages(&doc).unwrap();
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    // Pages are objects 8 to 16, in order, whatever the tree's shape.
    let ids: Vec<u32> = ps.iter().map(|p| p.id.num).collect();
    assert_eq!(ids, (8..=16).collect::<Vec<_>>());
    // Pages 1-4 inherit A4 and /Rotate 90 from their node.
    assert_eq!((ps[0].media_box, ps[0].rotate), (rect(0.0, 0.0, 595.0, 842.0), 90));
    // Page 5 has its own box, and its crop box is clipped to it.
    assert_eq!(ps[4].media_box, rect(0.0, 0.0, 300.0, 300.0));
    assert_eq!(ps[4].crop_box, rect(0.0, 0.0, 200.0, 300.0));
    assert_eq!(ps[4].rotate, 0);
    // Pages 6-9 inherit Letter from the root and a crop box from node B.
    assert_eq!((ps[6].media_box, ps[6].crop_box), (rect(0.0, 0.0, 612.0, 792.0), rect(36.0, 36.0, 576.0, 756.0)));
    // /Rotate -90 means 270.
    assert_eq!(ps[8].rotate, 270);
    // Every page inherits /Resources from the root.
    assert!(ps.iter().all(|p| p.dict.get("Resources").is_some()));
    // Random access by /Count gives the same page.
    for i in [0, 4, 6, 8] {
        assert_eq!(page(&doc, i).unwrap().unwrap().id, ps[i].id);
    }
    assert!(page(&doc, 9).unwrap().is_none());
}

#[test]
fn damaged_page_tree_and_outline() {
    let doc = open("doc-damaged.pdf");
    let (ps, report) = pages(&doc).unwrap();
    assert_eq!(ps.len(), 2, "page 3 listed twice and the root listed in itself count once");
    assert!(report.warnings.iter().any(|w| w.contains("appears twice")));
    assert!(report.warnings.iter().any(|w| w.contains("/Count 7")));
    assert!(report.warnings.iter().any(|w| w.contains("/Rotate 45")));
    let titles: Vec<String> = outline(&doc).unwrap().into_iter().map(|i| i.title).collect();
    assert_eq!(titles, ["One", "Two"], "the loop back to One stops the list");
}

#[test]
fn labels() {
    let doc = open("doc-features.pdf");
    assert_eq!(page_labels(&doc, 9).unwrap(), ["i", "ii", "iii", "iv", "1", "2", "3", "A-8", "A-9"]);
    let utf8 = open("utf8-test-2.0.pdf");
    assert_eq!(page_labels(&utf8, 1).unwrap(), ["Prefixi"]);
}

fn page_index(doc: &Document, item: &OutlineItem) -> Option<usize> {
    let (ps, _) = pages(doc).unwrap();
    match &item.destination.as_ref()?.target {
        Target::Page(r) => ps.iter().position(|p| p.id == *r),
        Target::PageNumber(n) => Some(*n as usize),
    }
}

#[test]
fn outline_and_destinations() {
    let doc = open("doc-features.pdf");
    let o = outline(&doc).unwrap();
    let titles: Vec<&str> = o.iter().map(|i| i.title.as_str()).collect();
    // A PDFDocEncoding title, a UTF-16BE one with a surrogate pair, plain ones.
    assert_eq!(titles, ["Front matter", "Chapter 1 \u{2013} Start \u{1F308}", "Appendix", "Web site"]);
    assert_eq!(o[0].children[0].title, "Pr\u{e9}face");
    assert!(o[0].open && !o[2].open, "/Count 1 is open, /Count -1 closed");
    // Front matter: string name in the /Dests name tree, first leaf.
    assert_eq!((page_index(&doc, &o[0]), &o[0].destination.as_ref().unwrap().view), (Some(0), &View::Fit));
    // Préface: explicit array; zoom 0 means "unchanged".
    let pre = &o[0].children[0];
    assert_eq!(pre.destination.as_ref().unwrap().view, View::Xyz { left: None, top: None, zoom: None });
    // Chapter 1: a GoTo action whose /D is a name in the tree, given as a dictionary with /D.
    assert_eq!((o[1].action.as_deref(), page_index(&doc, &o[1])), (Some("GoTo"), Some(4)));
    // Appendix: a name object, looked up in the old catalog /Dests dictionary.
    assert_eq!(page_index(&doc, &o[2]), Some(8));
    // Appendix A: second leaf of the name tree.
    assert_eq!(o[2].children[0].destination.as_ref().unwrap().view, View::FitH { top: Some(500.0) });
    // Web site: a URI action, no destination.
    assert_eq!((o[3].action.as_deref(), o[3].destination.is_none()), (Some("URI"), true));
    // A name that is not in the tree.
    let missing = Object::String(PdfString { bytes: b"chap9".to_vec(), format: StringFormat::Literal });
    assert!(resolve_destination(&doc, &missing).unwrap().is_none());
}

#[test]
fn utf8_outline_titles() {
    let doc = open("utf8-test-2.0.pdf");
    let titles: Vec<String> = outline(&doc).unwrap().into_iter().map(|i| i.title).collect();
    // The same strings qpdf --json reports, including the control characters.
    assert_eq!(titles, ["PDF 2.0 with UTF-8 test file", "\u{202a}\u{202a}test\u{202a}", "\u{1F308}\u{FE0F}\n"]);
}

#[test]
fn info_and_xmp() {
    let doc = open("doc-features.pdf");
    let i = info(&doc).unwrap();
    assert_eq!(i.title.as_deref(), Some("R\u{e9}sum\u{e9} of a test file \u{2122}"));
    assert_eq!(i.author.as_deref(), Some("Zo\u{eb} \u{2013} Author"));
    assert_eq!(i.creation_date.unwrap().to_string(), "2026-12-02T13:07:00-08:00");
    assert_eq!(i.mod_date.unwrap().to_string(), "2026-12-02T13:15:00-08:00");
    let x = xmp(&doc).unwrap().unwrap().unwrap();
    assert_eq!(x.title, i.title);
    assert_eq!(x.creators, ["Zo\u{eb} \u{2013} Author"]);
    assert_eq!(x.create_date.as_deref(), Some("2026-12-02T13:07:00-08:00"));
    assert_eq!(x.producer.as_deref(), Some("make-fixtures.py"));

    // The PDF Association's file uses the prefix "xap" for the XMP namespace.
    let simple = open("simple-2.0.pdf");
    let x = xmp(&simple).unwrap().unwrap().unwrap();
    assert_eq!(x.creator_tool.as_deref(), Some("Datalogics - example creator tool name here"));
    assert_eq!(x.title.as_deref(), Some("A simple PDF 2.0 example file"));

    let u = info(&open("utf8-test-2.0.pdf")).unwrap();
    assert_eq!(u.author.as_deref(), Some("Peter Wyatt"));
    assert_eq!(u.creation_date.unwrap().to_string(), "2021-12-30T13:46:41+11:00");
}

fn elements(c: &[Content]) -> Vec<&StructElem> {
    let mut out = Vec::new();
    for k in c {
        if let Content::Element(e) = k {
            out.push(e);
            out.extend(elements(&e.kids));
        }
    }
    out
}

#[test]
fn structure_trees() {
    let doc = open("doc-features.pdf");
    let tree = structure(&doc).unwrap().unwrap();
    let es = elements(&tree);
    let kinds: Vec<(&str, Option<&str>)> = es.iter().map(|e| (e.kind.as_str(), e.mapped.as_deref())).collect();
    assert_eq!(kinds, [("Document", None), ("Heading", Some("H1")), ("P", None), ("Figure", None)]);
    assert_eq!(es[3].alt.as_deref(), Some("A black square"));
    assert_eq!(es[3].kids, [Content::Mcid { page: Some(ObjRef::new(8, 0)), mcid: 2 }]);
    // From content back to structure: page 1, MCID 1 is the paragraph.
    let (ps, _) = pages(&doc).unwrap();
    let owner = pdf_core::docinfo::element_for_mcid(&doc, &ps[0].dict, 1).unwrap();
    assert_eq!(owner, es[2].id);

    let utf8 = structure(&open("utf8-test-2.0.pdf")).unwrap().unwrap();
    let kinds: Vec<String> = elements(&utf8).iter().map(|e| e.kind.clone()).collect();
    assert_eq!(kinds, ["Document", "H1", "H2", "H3", "P", "Figure"]);
    assert_eq!(elements(&utf8)[5].alt.as_deref(), Some("PDF Association logo with UTF-8 AltText"));

    // Chrome's output: headings, a list, a table and a figure with its alt text.
    let chrome = structure(&open("chrome-tagged.pdf")).unwrap().unwrap();
    let es = elements(&chrome);
    let kinds: Vec<&str> = es.iter().map(|e| e.mapped.as_deref().unwrap_or(&e.kind)).collect();
    for k in ["H1", "H2", "L", "LI", "Table", "TR", "TH", "TD", "Figure", "Link"] {
        assert!(kinds.contains(&k), "no {k} in {kinds:?}");
    }
    assert!(es.iter().any(|e| e.alt.as_deref() == Some("A red square")));
}

#[test]
fn optional_content() {
    let doc = open("doc-features.pdf");
    let ls = layers(&doc).unwrap();
    let got: Vec<(&str, bool, bool)> = ls.iter().map(|l| (l.name.as_str(), l.on, l.locked)).collect();
    // /BaseState /OFF, /ON [Notes], /Locked [Draft].
    assert_eq!(got, [("Draft watermark", false, true), ("Notes \u{2013} reviewer", true, false)]);
    let u = layers(&open("utf8-test-2.0.pdf")).unwrap();
    assert_eq!(u.iter().map(|l| (l.name.as_str(), l.on)).collect::<Vec<_>>(), [("Layer 1", false), ("\u{6af}\u{686}\u{67e}\u{698}", false)]);
}

#[test]
fn embedded_files() {
    let doc = open("doc-features.pdf");
    let a = attachments(&doc).unwrap();
    assert_eq!(a.len(), 1);
    assert_eq!((a[0].key.as_str(), a[0].filename.as_str()), ("notes.txt", "notes \u{2013} \u{fc}.txt"));
    assert_eq!((a[0].mime.as_deref(), a[0].description.as_deref()), (Some("text/plain"), Some("Reviewer notes")));
    let data = a[0].data.as_ref().unwrap();
    assert_eq!(data.len() as i64, a[0].size.unwrap());
    assert!(data.starts_with(b"Notes for the How PDF Works test file.\n"));
}

#[test]
fn every_truncation_of_the_features_file_is_handled() {
    // As in Chapter 8: every 13th prefix, through every function in Part V.
    let bytes = std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/doc-features.pdf")).unwrap();
    for len in (0..=bytes.len()).step_by(13) {
        let Ok(doc) = Document::from_source(Box::new(pdf_core::MemSource::new(bytes[..len].to_vec()))) else { continue };
        let n = pages(&doc).map(|(p, _)| p.len()).unwrap_or(0);
        let _ = page_labels(&doc, n);
        let _ = outline(&doc);
        let _ = info(&doc);
        let _ = xmp(&doc);
        let _ = structure(&doc);
        let _ = layers(&doc);
        let _ = attachments(&doc);
    }
}
