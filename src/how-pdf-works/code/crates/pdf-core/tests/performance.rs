//! Chapter 25: the caches and shortcuts must not change any result.

use pdf_core::extract::TextDevice;
use pdf_core::interp::{Device, FillRule, GraphicsState, Interpreter, Path};
use pdf_core::{Counters, Document, MemSource};
use std::path::PathBuf;

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn open(path: &std::path::Path, cache: bool) -> Option<(Document, Counters)> {
    let c = Counters::new(MemSource::new(std::fs::read(path).ok()?));
    let mut d = Document::from_source(Box::new(c.clone())).ok()?;
    d.set_object_cache(cache);
    Some((d, c))
}

fn text(doc: &Document) -> Vec<String> {
    let Ok((pages, _)) = pdf_core::pages::pages(doc) else { return Vec::new() };
    pages
        .iter()
        .flat_map(|p| {
            let mut it = Interpreter::new(doc, TextDevice::default());
            let _ = it.run_page(p);
            pdf_core::extract::lines(&it.device.chars)
        })
        .collect()
}

/// Every test file gives the same text, and `exercise::everything` the
/// same counts, with the caches on and off.
#[test]
fn caches_do_not_change_results() {
    let budget = pdf_core::exercise::Budget::default();
    let mut compared = 0;
    for entry in std::fs::read_dir(fixtures()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "pdf") {
            continue;
        }
        let (Some((on, _)), Some((off, _))) = (open(&path, true), open(&path, false)) else { continue };
        assert_eq!(text(&on), text(&off), "{}", path.display());
        let (a, b) = (pdf_core::exercise::everything(&on, &budget), pdf_core::exercise::everything(&off, &budget));
        assert_eq!((a.pages, a.objects, a.chars, a.images, a.annotations, a.fields), (b.pages, b.objects, b.chars, b.images, b.annotations, b.fields), "{}", path.display());
        compared += 1;
    }
    assert!(compared > 30, "only {compared} files compared");
}

/// Counts the paths painted, and whether it asked for painting.
struct Fills(usize, bool);

impl Device for Fills {
    fn fill_path(&mut self, _p: &Path, _r: FillRule, _gs: &GraphicsState) {
        self.0 += 1;
    }
    fn paints(&self) -> bool {
        self.1
    }
}

/// text-fonts.pdf shows text in a Type 3 font. A painting device gets the
/// glyphs' paths, read from the file once each; a text-only device skips
/// the glyph procedures altogether.
#[test]
fn type3_glyph_procedures() {
    let path = fixtures().join("text-fonts.pdf");
    let run = |cache: bool, paints: bool| {
        let (doc, counters) = open(&path, cache).unwrap();
        let page = pdf_core::pages::page(&doc, 0).unwrap().unwrap();
        let before = counters.get().0;
        let mut it = Interpreter::new(&doc, Fills(0, paints));
        it.run_page(&page).unwrap();
        (it.device.0, counters.get().0 - before)
    };
    let (fills_cached, reads_cached) = run(true, true);
    let (fills_uncached, reads_uncached) = run(false, true);
    let (fills_text_only, _) = run(true, false);
    assert_eq!(fills_cached, fills_uncached);
    assert!(fills_cached > fills_text_only, "the Type 3 glyphs paint paths");
    assert!(reads_cached <= reads_uncached);
}

#[test]
fn every_limit_is_listed() {
    let names: Vec<&str> = pdf_core::limits::ALL.iter().map(|l| l.name).collect();
    let src = include_str!("../src/limits.rs");
    let consts = src.lines().filter(|l| l.starts_with("pub const ") && !l.contains("ALL")).count();
    assert_eq!(names.len(), consts, "limits::ALL must list every constant");
}
