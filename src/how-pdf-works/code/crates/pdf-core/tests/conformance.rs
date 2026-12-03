//! Chapter 26: PDF/A and PDF/UA claims and checks.

use pdf_core::conformance::{check, claims, Outcome, Profile};
use pdf_core::Document;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn open(name: &str) -> Document {
    Document::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)).unwrap()
}

fn failed(doc: &Document, p: Profile) -> BTreeSet<&'static str> {
    check(doc, p).unwrap().findings.iter().filter(|f| f.outcome == Outcome::Fail).map(|f| f.rule).collect()
}

#[test]
fn claims_come_from_the_xmp() {
    let c = claims(&open("conform.pdf")).unwrap();
    assert_eq!(c.pdfa_part.as_deref(), Some("4"));
    assert_eq!(c.pdfa_rev.as_deref(), Some("2020"));
    assert_eq!(c.pdfa_conformance, None);
    assert_eq!(c.pdfua_part.as_deref(), Some("2"));
    assert_eq!(c.pdfua_rev.as_deref(), Some("2024"));
    assert_eq!(c.profiles(), vec![Profile::PdfA4, Profile::PdfUa2]);
    // A file with no XMP claims nothing.
    assert_eq!(claims(&open("simple-2.0.pdf")).unwrap().profiles(), vec![]);
}

#[test]
fn the_good_file_passes_every_check() {
    let doc = open("conform.pdf");
    for p in [Profile::PdfA4, Profile::PdfUa2] {
        let r = check(&doc, p).unwrap();
        assert!(r.findings.len() > 10);
        assert_eq!(failed(&doc, p), BTreeSet::new(), "{}", p.name());
    }
}

#[test]
fn the_broken_file_fails_exactly_the_planted_faults() {
    let doc = open("conform-broken.pdf");
    let a4: BTreeSet<_> = ["6.1.3-1", "6.1.3-4", "6.1.3-5", "6.2.7.1-3", "6.2.10.4.1-1", "6.3.2-1", "6.4.1-2", "6.6.1-1", "6.7.3-3", "6.7.3-5"].into();
    assert_eq!(failed(&doc, Profile::PdfA4), a4);
    let ua2: BTreeSet<_> = ["5-5", "8.11.1-1", "8.11.2-1", "8.4.4-1", "8.2.5.28.2-1", "8.9.3.3-1", "8.2.5.20-1", "8.2.2-1", "8.4.5.5.1-1"].into();
    assert_eq!(failed(&doc, Profile::PdfUa2), ua2);
    // The same faults, numbered by PDF/UA-1, plus its link description rule.
    let ua1: BTreeSet<_> = ["5-2", "7.1-9", "7.1-10", "7.3-1", "7.18.3-1", "7.18.5-1", "7.18.5-2", "7.1-3", "7.21.4.1-1"].into();
    assert_eq!(failed(&doc, Profile::PdfUa1), ua1);
}

/// PDF/A-4 allows JavaScript actions, which PDF/A-2 forbids.
#[test]
fn javascript_is_allowed_in_pdfa4_only() {
    let doc = open("annots-actions.pdf");
    let detail = |p| {
        check(&doc, p).unwrap().findings.into_iter().find(|f| f.rule == if p == Profile::PdfA2 { "6.5.1-1" } else { "6.6.1-1" }).unwrap().detail.join(" ")
    };
    assert!(detail(Profile::PdfA2).contains("/JavaScript"));
    assert!(!detail(Profile::PdfA4).contains("/JavaScript"));
    assert!(detail(Profile::PdfA4).contains("/Launch"));
}

/// Chrome's tagged output, checked as if it claimed PDF/UA-1: tagged and
/// marked, but no XMP title (it writes no XMP at all).
#[test]
fn chrome_tagged_output_against_pdfua1() {
    let doc = open("chrome-tagged.pdf");
    let f = failed(&doc, Profile::PdfUa1);
    assert!(f.contains("7.1-9"), "{f:?}");
    assert!(!f.contains("6.2-1") && !f.contains("7.1-11"), "{f:?}");
}
