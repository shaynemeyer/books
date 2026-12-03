//! Chapter 24: run every reader in the library over one document.
//!
//! Fuzz targets, the hardening tests, `pdfx sweep` and the benchmarks all
//! call `everything`, so a hostile file meets the same code whichever way
//! it arrives. It never returns an error: problems are counted, because the
//! question it answers is "did anything panic, hang or blow up?", not "is
//! this a good file?".

use crate::actions::{document_actions, ActionReport};
use crate::annots::annotations;
use crate::document::Document;
use crate::extract::TextDevice;
use crate::interp::{Device, GraphicsState, ImageSource, Interpreter};
use crate::object::{Dictionary, ObjRef};
use std::time::{Duration, Instant};

/// How much of a document to visit. The defaults keep one call bounded on
/// large files; they are this library's choices for testing, not limits on
/// what a reader may open.
#[derive(Debug, Clone)]
pub struct Budget {
    pub max_pages: usize,
    pub max_objects: usize,
    /// Decode images to pixels (slow, but it reaches the codecs' callers).
    pub decode_images: bool,
}

impl Default for Budget {
    fn default() -> Self {
        Budget { max_pages: 50, max_objects: 20_000, decode_images: true }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Summary {
    pub pages: usize,
    pub objects: usize,
    pub object_errors: usize,
    pub chars: usize,
    pub images: usize,
    pub image_errors: usize,
    pub annotations: usize,
    pub fields: usize,
    pub signatures: usize,
    pub outline_items: usize,
    pub warnings: usize,
    /// Steps that returned an error, with the error.
    pub errors: Vec<String>,
    pub elapsed: Duration,
}

/// Counts glyphs and images; optionally decodes every image to pixels.
struct Sink {
    text: TextDevice,
    images: usize,
    image_errors: usize,
    decode: bool,
}

impl Device for Sink {
    fn show_glyph(&mut self, g: &crate::interp::ShownGlyph, gs: &GraphicsState) {
        self.text.show_glyph(g, gs);
    }
    fn begin_marked_content(&mut self, tag: &str, p: Option<&Dictionary>) {
        self.text.begin_marked_content(tag, p);
    }
    fn end_marked_content(&mut self) {
        self.text.end_marked_content();
    }
    fn draw_image(&mut self, doc: &Document, image: &ImageSource, res: &Dictionary, gs: &GraphicsState) {
        self.images += 1;
        if self.decode && crate::raster::decode(doc, image, res, gs.fill.rgb()).is_err() {
            self.image_errors += 1;
        }
    }
    fn shade(&mut self, doc: &Document, shading: &crate::object::Object, _gs: &GraphicsState) {
        if let Ok(s) = crate::paint::Shading::load(doc, shading) {
            let _ = s.colour_at(0.5, 0.5);
        }
    }
}

/// Visit the document the way a viewer and an inspector would: every
/// object in the cross-reference table, the page tree, each page's content
/// (text and images), annotations, actions, the form, signatures, the
/// outline, page labels, metadata, structure, layers and attachments.
pub fn everything(doc: &Document, budget: &Budget) -> Summary {
    let start = Instant::now();
    let mut s = Summary::default();
    let err = |s: &mut Summary, what: &str, e: &dyn std::fmt::Display| {
        if s.errors.len() < 100 {
            s.errors.push(format!("{what}: {e}"));
        }
    };

    // Every object the cross-reference table knows about.
    let ids: Vec<ObjRef> = doc
        .xref
        .entries
        .iter()
        .take(budget.max_objects)
        .filter_map(|(&n, e)| match e {
            crate::xref::XrefEntry::InUse { generation, .. } => Some(ObjRef::new(n, *generation)),
            crate::xref::XrefEntry::Compressed { .. } => Some(ObjRef::new(n, 0)),
            crate::xref::XrefEntry::Free { .. } => None,
        })
        .collect();
    for id in ids {
        s.objects += 1;
        if doc.get(id).is_err() {
            s.object_errors += 1;
        }
    }

    let _ = doc.effective_version();
    let pages = match crate::pages::pages(doc) {
        Ok((p, rep)) => {
            s.warnings += rep.warnings.len();
            p
        }
        Err(e) => {
            err(&mut s, "page tree", &e);
            Vec::new()
        }
    };
    s.pages = pages.len();

    let mut actions = ActionReport::default();
    for p in pages.iter().take(budget.max_pages) {
        let mut it = Interpreter::new(doc, Sink { text: TextDevice::default(), images: 0, image_errors: 0, decode: budget.decode_images });
        if let Err(e) = it.run_page(p) {
            err(&mut s, "content", &e);
        }
        match annotations(doc, p, &mut actions) {
            Ok(list) => {
                s.annotations += list.len();
                let res = p.dict.get("Resources").and_then(|r| doc.resolve(r).ok()).and_then(|r| r.as_dict().cloned()).unwrap_or_default();
                crate::annots::draw_appearances(&mut it, &list, &res);
            }
            Err(e) => err(&mut s, "annotations", &e),
        }
        s.warnings += it.report.warnings.len();
        s.chars += crate::extract::lines(&it.device.text.chars).iter().map(|l| l.chars().count()).sum::<usize>();
        s.images += it.device.images;
        s.image_errors += it.device.image_errors;
    }

    if let Err(e) = document_actions(doc, &mut actions) {
        err(&mut s, "actions", &e);
    }
    match crate::forms::form(doc) {
        Ok(Some(f)) => s.fields = f.fields.len(),
        Ok(None) => {}
        Err(e) => err(&mut s, "form", &e),
    }
    match crate::sigs::signatures(doc) {
        Ok(list) => s.signatures = list.len(),
        Err(e) => err(&mut s, "signatures", &e),
    }
    match crate::nav::outline(doc) {
        Ok(items) => s.outline_items = items.len(),
        Err(e) => err(&mut s, "outline", &e),
    }
    if let Err(e) = crate::nav::page_labels(doc, s.pages.min(budget.max_pages)) {
        err(&mut s, "page labels", &e);
    }
    if let Err(e) = crate::docinfo::info(doc) {
        err(&mut s, "info", &e);
    }
    if let Err(e) = crate::docinfo::xmp(doc) {
        err(&mut s, "xmp", &e);
    }
    if let Err(e) = crate::docinfo::structure(doc) {
        err(&mut s, "structure", &e);
    }
    if let Err(e) = crate::docinfo::layers(doc) {
        err(&mut s, "layers", &e);
    }
    if let Err(e) = crate::docinfo::attachments(doc) {
        err(&mut s, "attachments", &e);
    }
    s.warnings += actions.warnings.len();
    s.elapsed = start.elapsed();
    s
}

/// Open bytes from memory and visit everything. `None` if the bytes do not
/// open at all.
pub fn bytes(data: &[u8], budget: &Budget) -> Option<Summary> {
    let doc = Document::from_source(Box::new(crate::source::MemSource::new(data.to_vec()))).ok()?;
    Some(everything(&doc, budget))
}

/// The round-trip oracle: parse each object in `data`, write it with
/// `Display`, parse that again, and compare. Numbers compare by value, so
/// a real written as `3` and read back as the integer 3 counts as the same
/// (an integer may be used wherever a real is expected), as long as the
/// values differ by no more than the six decimals the writer keeps.
/// Streams are skipped: `Display` prints a placeholder for their data.
pub fn roundtrip(data: &[u8]) -> Result<usize, String> {
    use crate::object::Object;
    use crate::parser::{parse, Parser};
    fn same(a: &Object, b: &Object) -> bool {
        match (a, b) {
            (Object::Array(x), Object::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
            (Object::Dictionary(x), Object::Dictionary(y)) => {
                x.len() == y.len() && x.iter().zip(y.iter()).all(|((k1, v1), (k2, v2))| k1 == k2 && same(v1, v2))
            }
            (Object::String(x), Object::String(y)) => x.bytes == y.bytes,
            _ => match (a.as_f64(), b.as_f64()) {
                // Rounding to six decimals moves a value by at most half a
                // millionth; allow for the binary representation on top.
                (Some(x), Some(y)) if !matches!((a, b), (Object::Integer(_), Object::Integer(_))) => {
                    (x - y).abs() <= 5e-7 + 4.0 * f64::EPSILON * x.abs().max(y.abs()).max(1.0)
                }
                _ => a == b,
            },
        }
    }

    let mut p = Parser::new(data);
    let mut checked = 0;
    for _ in 0..1000 {
        let Ok(o) = p.parse_object() else { break };
        let text = o.to_string();
        let again = parse(text.as_bytes()).map_err(|e| format!("{text:?} does not parse back: {e}"))?;
        if !same(&o, &again) {
            return Err(format!("{o:?} was written as {text:?} and read back as {again:?}"));
        }
        checked += 1;
    }
    Ok(checked)
}
