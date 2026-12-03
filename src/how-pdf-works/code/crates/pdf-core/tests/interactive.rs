//! Chapters 21 to 23. annots-actions.pdf and form.pdf are written by
//! tools/part7_fixtures.py; the form's fields were cross-checked with
//! qpdf --json's acroform section, and the signed files with Poppler's
//! pdfsig, OpenSSL's cms -verify and pyHanko's validator.

use pdf_core::actions::{document_actions, Action, ActionReport};
use pdf_core::annots::{annotations, draw_appearances};
use pdf_core::extract::{lines, TextDevice};
use pdf_core::forms::{form, FieldKind, Value};
use pdf_core::interp::Interpreter;
use pdf_core::pages::page;
use pdf_core::sigs::{signatures, Check};
use pdf_core::Document;
use std::path::PathBuf;

fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

fn open(name: &str) -> Document {
    Document::open(path(name)).unwrap()
}

#[test]
fn annotations_on_the_page() {
    let doc = open("annots-actions.pdf");
    let p = page(&doc, 0).unwrap().unwrap();
    let mut rep = ActionReport::default();
    let a = annotations(&doc, &p, &mut rep).unwrap();
    let kinds: Vec<&str> = a.iter().map(|x| x.subtype.as_str()).collect();
    assert_eq!(kinds, ["Link", "Link", "Link", "Link", "Link", "Text", "Popup", "Text", "FreeText", "Highlight", "Square", "Ink", "Square", "Stamp"]);
    assert_eq!(a.iter().filter(|x| x.is_markup()).count(), 8);
    // The reply points at the note it answers.
    assert_eq!(a[7].in_reply_to, a[5].id);
    assert_eq!(a[9].quad_points.len(), 8);
    // Links: a URI action, an explicit destination, a Named action, a
    // script (read, not run) and a Launch.
    assert_eq!(a[0].action.as_ref().unwrap().action, Action::Uri { uri: "https://pdfa.org/".into(), is_map: false });
    assert!(a[1].dest.is_some());
    assert_eq!(a[2].action.as_ref().unwrap().action, Action::Named("NextPage".into()));
    assert!(matches!(&a[3].action.as_ref().unwrap().action, Action::JavaScript(js) if js.contains("print")));
    assert_eq!(a[4].action.as_ref().unwrap().action, Action::Launch { file: Some("calc.exe".into()) });
    // Hidden (2) and NoView (32 + Print 4) are not shown on screen.
    assert!(!a[12].shown_on_screen() && !a[13].shown_on_screen() && a[8].shown_on_screen());
}

#[test]
fn appearances_drawn_over_the_page() {
    let doc = open("annots-actions.pdf");
    let p = page(&doc, 0).unwrap().unwrap();
    let mut rep = ActionReport::default();
    let a = annotations(&doc, &p, &mut rep).unwrap();
    let res = p.dict.get("Resources").and_then(|r| doc.resolve(r).ok()).and_then(|r| r.as_dict().cloned()).unwrap_or_default();
    let mut it = Interpreter::new(&doc, TextDevice::default());
    it.run_page(&p).unwrap();
    draw_appearances(&mut it, &a, &res);
    // The FreeText appearance's "Reviewed" lands in the annotation's
    // rectangle, scaled 2x from its 100 x 15 box; the hidden and NoView
    // stamps are not drawn.
    let chars = &it.device.chars;
    let r = chars.iter().find(|c| c.text == "R").unwrap();
    assert_eq!((r.x, r.y), (300.0 + 4.0 * 2.0, 460.0 + 4.0 * 2.0));
    assert_eq!(r.size, 14.0);
    let text = lines(chars);
    assert_eq!(text.last().unwrap(), "Reviewed");
    assert!(!text.iter().any(|l| l.contains("DRAFT")));
}

#[test]
fn document_actions_and_the_loop() {
    let doc = open("annots-actions.pdf");
    let mut rep = ActionReport::default();
    let t = document_actions(&doc, &mut rep).unwrap();
    let at: Vec<&str> = t.iter().map(|x| x.at.as_str()).collect();
    assert_eq!(at, ["OpenAction", "catalog AA /WC", "names /JavaScript (init)", "page 1 AA /O"]);
    let open = t[0].action.flatten();
    assert_eq!(open.len(), 3);
    assert!(matches!(open[2], Action::Named(n) if n == "FirstPage"));
    // FirstPage's /Next leads back to the first action: cut, and reported.
    assert_eq!(rep.warnings.len(), 1);
    assert!(rep.warnings[0].contains("reached twice"));
    // The script in a stream is decoded.
    assert!(matches!(&t[1].action.action, Action::JavaScript(js) if js.contains("closing")));
}

#[test]
fn form_fields_match_qpdf() {
    let doc = open("form.pdf");
    let f = form(&doc).unwrap().unwrap();
    let names: Vec<&str> = f.fields.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, ["name.first", "name.last", "email", "comments", "agree", "colour", "country", "toppings", "submit", "reset", "total", "sig"]);
    let field = |n: &str| f.fields.iter().find(|x| x.name == n).unwrap();
    assert_eq!(field("name.first").value, Value::Text("Ada".into()));
    assert_eq!(field("name.first").kind, FieldKind::Text); // /FT inherited from "name"
    assert_eq!(field("name.last").flag_names(), ["Required"]);
    assert_eq!(field("comments").flag_names(), ["Multiline"]);
    assert_eq!(field("agree").value, Value::Name("Yes".into()));
    let colour = field("colour");
    assert_eq!((colour.kind.clone(), colour.value.clone(), colour.widgets.len()), (FieldKind::Radio, Value::Name("green".into()), 3));
    assert_eq!(field("country").options[1], ("UK".into(), "United Kingdom".into()));
    assert_eq!(field("toppings").value, Value::List(vec!["Cheese".into(), "Basil".into()]));
    assert_eq!(field("toppings").selected, vec![0, 2]);
    assert_eq!(field("email").max_len, Some(40));
    // DA comes down from the AcroForm dictionary unless the field has its own.
    assert_eq!(field("email").da.as_deref(), Some("/Helv 0 Tf 0 g"));
    assert_eq!(field("comments").da.as_deref(), Some("/Helv 9 Tf 0 0 1 rg"));
    assert_eq!(field("total").actions.len(), 2);
    assert!(matches!(field("submit").widgets[0].action.as_ref().unwrap().action, Action::SubmitForm { .. }));
    assert_eq!(f.calculation_order, ["total"]);
    assert_eq!((f.sig_flags, f.need_appearances, f.has_xfa), (1, false, false));
    assert!(f.warnings.is_empty(), "{:?}", f.warnings);
}

#[test]
fn reportlab_radio_widgets_are_widgets() {
    let doc = open("form-reportlab.pdf");
    let f = form(&doc).unwrap().unwrap();
    let names: Vec<&str> = f.fields.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, ["name", "subscribe", "size", "language"]);
    let size = &f.fields[2];
    assert_eq!(size.widgets.len(), 3);
    assert_eq!(size.widgets.iter().filter_map(|w| w.state.as_deref()).collect::<Vec<_>>(), ["Off", "M", "Off"]);
}

fn verdicts(name: &str) -> (bool, Vec<(String, bool)>) {
    let doc = open(name);
    let s = signatures(&doc).unwrap();
    assert_eq!(s.len(), 1);
    (s[0].intact(), s[0].checks.iter().map(|(w, c)| (w.clone(), c.passed())).collect())
}

#[test]
fn signatures_agree_with_pdfsig_and_openssl() {
    for name in ["signed-rsa.pdf", "signed-ec.pdf", "signed-certified.pdf", "signed-then-updated.pdf"] {
        assert!(verdicts(name).0, "{name}");
    }
    let (intact, checks) = verdicts("signed-tampered.pdf");
    assert!(!intact);
    assert!(checks.contains(&("digest".into(), false)));
    // The signature over the signed attributes still verifies: only the
    // document bytes changed.
    assert!(checks.contains(&("signature".into(), true)));

    let doc = open("signed-then-updated.pdf");
    let s = &signatures(&doc).unwrap()[0];
    assert!(s.signed_length < s.file_length);
    assert!(s.later_objects.iter().any(|(_, d)| d == "field \"email\""));
    let doc = open("signed-certified.pdf");
    assert_eq!(signatures(&doc).unwrap()[0].docmdp, Some(1));
    let doc = open("signed-ec.pdf");
    let s = &signatures(&doc).unwrap()[0];
    assert_eq!((s.sub_filter.as_str(), s.key.as_deref()), ("ETSI.CAdES.detached", Some("ECDSA P-256")));
    assert_eq!(s.chain.len(), 1);
    assert!(s.chain[0].ends_with("self-signed"));
}

#[test]
fn damaged_signatures_never_panic() {
    // Every prefix and a byte flipped at every position of the CMS blob.
    let doc = open("signed-ec.pdf");
    let f = form(&doc).unwrap().unwrap();
    let Value::Signature(Some(id)) = f.fields.iter().find(|x| x.kind == FieldKind::Signature).unwrap().value else { panic!() };
    let sig = doc.get(id).unwrap();
    let pdf_core::Object::String(contents) = sig.as_dict().unwrap().get("Contents").unwrap().clone() else { panic!() };
    let der = contents.bytes.clone();
    let end = der.iter().rposition(|b| *b != 0).unwrap() + 1;
    for cut in 0..end {
        let _ = pdf_core::cms::parse_signed_data(&der[..cut]);
    }
    for i in 0..end {
        let mut bad = der.clone();
        bad[i] ^= 0x41;
        if let Ok(sd) = pdf_core::cms::parse_signed_data(&bad) {
            for s in &sd.signers {
                let _ = sd.chain(s);
            }
        }
    }
    // And a changed /Contents in the file itself fails cleanly.
    let mut data = std::fs::read(path("signed-rsa.pdf")).unwrap();
    let at = data.windows(10).position(|w| w == b"/Contents ").unwrap() + 11;
    data[at + 40] = if data[at + 40] == b'0' { b'1' } else { b'0' };
    let doc = Document::from_source(Box::new(pdf_core::MemSource::new(data))).unwrap();
    let s = &signatures(&doc).unwrap()[0];
    assert!(!s.intact());
    assert!(s.checks.iter().any(|(_, c)| matches!(c, Check::Fail(_))));
}
