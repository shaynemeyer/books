//! Chapter 31 (annotations): adding, updating and removing page annotations
//! (`/Text`, `/Highlight`, `/Underline`, `/StrikeOut`, `/FreeText`, `/Link`,
//! `/Ink`), with automatic `/AP /N` appearance generation via Chapter 32.

use crate::appearance::generate_annot_ap;
use crate::document::{DocError, Document};
use crate::object::{Dictionary, Name, ObjRef, Object, PdfString};
use crate::pages;
use crate::text::Rect;
use std::fmt;

/// Print flag (bit 3, value 4 in ISO 32000-2 Table 167): standard for visible annotations.
pub const FLAG_PRINT: i64 = 4;

#[derive(Debug)]
pub enum AnnotEditError {
    Doc(DocError),
    PageOutOfRange { index: usize, count: usize },
    NotFound(String),
    Invalid(String),
}

impl fmt::Display for AnnotEditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AnnotEditError::Doc(e) => write!(f, "{e}"),
            AnnotEditError::PageOutOfRange { index, count } => {
                write!(f, "page index {index} out of range (document has {count} pages)")
            }
            AnnotEditError::NotFound(s) => write!(f, "annotation not found: {s}"),
            AnnotEditError::Invalid(s) => write!(f, "invalid annotation: {s}"),
        }
    }
}

impl std::error::Error for AnnotEditError {}

impl From<DocError> for AnnotEditError {
    fn from(e: DocError) -> Self {
        AnnotEditError::Doc(e)
    }
}

fn rect_obj(r: Rect) -> Object {
    let (x0, x1) = if r.x0 <= r.x1 { (r.x0, r.x1) } else { (r.x1, r.x0) };
    let (y0, y1) = if r.y0 <= r.y1 { (r.y0, r.y1) } else { (r.y1, r.y0) };
    Object::Array(vec![
        Object::Real(x0),
        Object::Real(y0),
        Object::Real(x1),
        Object::Real(y1),
    ])
}

/// Encode a UTF-8 string as PDFDocEncoding (when ASCII) or UTF-16BE with BOM
/// so every viewer displays non-ASCII annotation text accurately.
pub(crate) fn encode_pdf_text(s: &str) -> Object {
    if s.is_ascii() {
        Object::String(PdfString::literal(s.as_bytes()))
    } else {
        let mut bytes = vec![0xFE, 0xFF];
        for u in s.encode_utf16() {
            bytes.extend_from_slice(&u.to_be_bytes());
        }
        Object::String(PdfString::hex(bytes))
    }
}

fn page_ref_at(doc: &Document, page_index: usize) -> Result<ObjRef, AnnotEditError> {
    let (all, _) = pages::pages(doc)?;
    all.get(page_index)
        .map(|p| p.id)
        .ok_or(AnnotEditError::PageOutOfRange { index: page_index, count: all.len() })
}

fn attach_to_page(doc: &mut Document, page_ref: ObjRef, annot_ref: ObjRef) -> Result<(), AnnotEditError> {
    let Object::Dictionary(mut pdict) = doc.get(page_ref)? else {
        return Err(AnnotEditError::Invalid("page object is not a dictionary".into()));
    };
    let mut annots = match pdict.get("Annots").cloned() {
        Some(Object::Array(a)) => a,
        Some(r @ Object::Reference(_)) => match doc.resolve(&r)? {
            Object::Array(a) => a,
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    annots.push(Object::Reference(annot_ref));
    pdict.insert(Name::new("Annots"), Object::Array(annots));
    doc.set(page_ref, Object::Dictionary(pdict));
    Ok(())
}

fn base_annot(subtype: &str, rect: Rect, page_ref: ObjRef) -> Dictionary {
    let mut d = Dictionary::new();
    d.insert(Name::new("Type"), Object::Name(Name::new("Annot")));
    d.insert(Name::new("Subtype"), Object::Name(Name::new(subtype)));
    d.insert(Name::new("Rect"), rect_obj(rect));
    d.insert(Name::new("P"), Object::Reference(page_ref));
    d.insert(Name::new("F"), Object::Integer(FLAG_PRINT));
    d
}

fn attach_ap(doc: &mut Document, d: &mut Dictionary) {
    if let Some(ap_ref) = generate_annot_ap(doc, d) {
        let mut ap = Dictionary::new();
        ap.insert(Name::new("N"), Object::Reference(ap_ref));
        d.insert(Name::new("AP"), Object::Dictionary(ap));
    }
}

/// Add a `/Text` sticky-note annotation (and optionally a linked `/Popup`) to
/// `page_index`, generating its `/AP /N` vector icon automatically.
#[allow(clippy::too_many_arguments)]
pub fn add_text_note(
    doc: &mut Document,
    page_index: usize,
    rect: Rect,
    author: &str,
    contents: &str,
    colour: [f64; 3],
    with_popup: bool,
    mod_date: Option<&str>,
) -> Result<ObjRef, AnnotEditError> {
    let page_ref = page_ref_at(doc, page_index)?;
    let note_ref = doc.alloc();

    let mut d = base_annot("Text", rect, page_ref);
    d.insert(Name::new("T"), encode_pdf_text(author));
    d.insert(Name::new("Contents"), encode_pdf_text(contents));
    d.insert(Name::new("Name"), Object::Name(Name::new("Comment")));
    d.insert(
        Name::new("C"),
        Object::Array(colour.iter().map(|&v| Object::Real(v)).collect()),
    );
    d.insert(Name::new("NM"), encode_pdf_text(&format!("note-{}", note_ref.num)));
    if let Some(m) = mod_date {
        d.insert(Name::new("M"), Object::String(PdfString::literal(m.as_bytes())));
    }
    attach_ap(doc, &mut d);

    if with_popup {
        let popup_rect = Rect {
            x0: rect.x1 + 8.0,
            y0: (rect.y0 - 70.0).max(18.0),
            x1: rect.x1 + 178.0,
            y1: rect.y1,
        };
        let mut pop = base_annot("Popup", popup_rect, page_ref);
        pop.insert(Name::new("Parent"), Object::Reference(note_ref));
        pop.insert(Name::new("Open"), Object::Boolean(false));
        let pop_ref = doc.add(Object::Dictionary(pop));
        d.insert(Name::new("Popup"), Object::Reference(pop_ref));
        doc.set(note_ref, Object::Dictionary(d));
        attach_to_page(doc, page_ref, note_ref)?;
        attach_to_page(doc, page_ref, pop_ref)?;
    } else {
        doc.set(note_ref, Object::Dictionary(d));
        attach_to_page(doc, page_ref, note_ref)?;
    }
    Ok(note_ref)
}

/// Add a text-markup annotation (`"Highlight"`, `"Underline"`, or `"StrikeOut"`)
/// covering one or more `rects`, automatically writing `/QuadPoints` in ISO
/// 32000-2 order (UL, UR, LL, LR) and generating its `/AP /N` stream.
pub fn add_text_markup(
    doc: &mut Document,
    page_index: usize,
    subtype: &str,
    rects: &[Rect],
    author: &str,
    contents: &str,
    colour: [f64; 3],
) -> Result<ObjRef, AnnotEditError> {
    if !matches!(subtype, "Highlight" | "Underline" | "StrikeOut") {
        return Err(AnnotEditError::Invalid(format!("unsupported text markup subtype {subtype}")));
    }
    if rects.is_empty() {
        return Err(AnnotEditError::Invalid("markup requires at least one rectangle".into()));
    }
    let page_ref = page_ref_at(doc, page_index)?;

    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut quads = Vec::with_capacity(rects.len() * 8);
    for r in rects {
        let (x0, x1) = if r.x0 <= r.x1 { (r.x0, r.x1) } else { (r.x1, r.x0) };
        let (y0, y1) = if r.y0 <= r.y1 { (r.y0, r.y1) } else { (r.y1, r.y0) };
        min_x = min_x.min(x0);
        min_y = min_y.min(y0);
        max_x = max_x.max(x1);
        max_y = max_y.max(y1);
        // ISO 32000-2 Table 181: (x1,y1)=UL, (x2,y2)=UR, (x3,y3)=LL, (x4,y4)=LR.
        for v in [x0, y1, x1, y1, x0, y0, x1, y0] {
            quads.push(Object::Real(v));
        }
    }
    let bbox = Rect { x0: min_x, y0: min_y, x1: max_x, y1: max_y };
    let annot_ref = doc.alloc();

    let mut d = base_annot(subtype, bbox, page_ref);
    d.insert(Name::new("QuadPoints"), Object::Array(quads));
    d.insert(Name::new("T"), encode_pdf_text(author));
    if !contents.is_empty() {
        d.insert(Name::new("Contents"), encode_pdf_text(contents));
    }
    d.insert(Name::new("C"), Object::Array(colour.iter().map(|&v| Object::Real(v)).collect()));
    d.insert(Name::new("NM"), encode_pdf_text(&format!("{subtype}-{}", annot_ref.num)));
    attach_ap(doc, &mut d);

    doc.set(annot_ref, Object::Dictionary(d));
    attach_to_page(doc, page_ref, annot_ref)?;
    Ok(annot_ref)
}

/// Add a `/FreeText` callout box on `page_index` with `/DA` and a generated `/AP /N`.
pub fn add_freetext(
    doc: &mut Document,
    page_index: usize,
    rect: Rect,
    contents: &str,
    da: &str,
    border_colour: [f64; 3],
) -> Result<ObjRef, AnnotEditError> {
    let page_ref = page_ref_at(doc, page_index)?;
    let annot_ref = doc.alloc();
    let mut d = base_annot("FreeText", rect, page_ref);
    d.insert(Name::new("Contents"), encode_pdf_text(contents));
    d.insert(Name::new("DA"), Object::String(PdfString::literal(da.as_bytes())));
    d.insert(
        Name::new("C"),
        Object::Array(border_colour.iter().map(|&v| Object::Real(v)).collect()),
    );
    d.insert(Name::new("NM"), encode_pdf_text(&format!("freetext-{}", annot_ref.num)));
    attach_ap(doc, &mut d);
    doc.set(annot_ref, Object::Dictionary(d));
    attach_to_page(doc, page_ref, annot_ref)?;
    Ok(annot_ref)
}

/// Add a `/Link` annotation opening an external URI (`/A << /S /URI ... >>`).
pub fn add_link_uri(
    doc: &mut Document,
    page_index: usize,
    rect: Rect,
    uri: &str,
) -> Result<ObjRef, AnnotEditError> {
    let page_ref = page_ref_at(doc, page_index)?;
    let mut action = Dictionary::new();
    action.insert(Name::new("Type"), Object::Name(Name::new("Action")));
    action.insert(Name::new("S"), Object::Name(Name::new("URI")));
    action.insert(Name::new("URI"), Object::String(PdfString::literal(uri.as_bytes())));

    let mut d = base_annot("Link", rect, page_ref);
    d.insert(Name::new("Border"), Object::Array(vec![Object::Integer(0), Object::Integer(0), Object::Integer(0)]));
    d.insert(Name::new("A"), Object::Dictionary(action));
    let annot_ref = doc.add(Object::Dictionary(d));
    attach_to_page(doc, page_ref, annot_ref)?;
    Ok(annot_ref)
}

/// Add a `/Link` annotation jumping to another page (`/Dest [target_page /Fit]`).
pub fn add_link_goto(
    doc: &mut Document,
    page_index: usize,
    rect: Rect,
    target_page_index: usize,
) -> Result<ObjRef, AnnotEditError> {
    let page_ref = page_ref_at(doc, page_index)?;
    let target_ref = page_ref_at(doc, target_page_index)?;
    let mut d = base_annot("Link", rect, page_ref);
    d.insert(Name::new("Border"), Object::Array(vec![Object::Integer(0), Object::Integer(0), Object::Integer(0)]));
    d.insert(
        Name::new("Dest"),
        Object::Array(vec![Object::Reference(target_ref), Object::Name(Name::new("Fit"))]),
    );
    let annot_ref = doc.add(Object::Dictionary(d));
    attach_to_page(doc, page_ref, annot_ref)?;
    Ok(annot_ref)
}

/// Add an `/Ink` freehand stroke annotation from one or more `(x, y)` polylines.
pub fn add_ink(
    doc: &mut Document,
    page_index: usize,
    strokes: &[Vec<(f64, f64)>],
    author: &str,
    contents: &str,
    colour: [f64; 3],
) -> Result<ObjRef, AnnotEditError> {
    if strokes.is_empty() || strokes.iter().all(|s| s.len() < 2) {
        return Err(AnnotEditError::Invalid("ink annotation needs at least one stroke with 2 points".into()));
    }
    let page_ref = page_ref_at(doc, page_index)?;
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut ink_list = Vec::with_capacity(strokes.len());
    for s in strokes {
        let mut pts = Vec::with_capacity(s.len() * 2);
        for &(x, y) in s {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
            pts.push(Object::Real(x));
            pts.push(Object::Real(y));
        }
        ink_list.push(Object::Array(pts));
    }
    let pad = 4.0;
    let rect = Rect { x0: min_x - pad, y0: min_y - pad, x1: max_x + pad, y1: max_y + pad };
    let annot_ref = doc.alloc();
    let mut d = base_annot("Ink", rect, page_ref);
    d.insert(Name::new("InkList"), Object::Array(ink_list));
    d.insert(Name::new("T"), encode_pdf_text(author));
    if !contents.is_empty() {
        d.insert(Name::new("Contents"), encode_pdf_text(contents));
    }
    d.insert(Name::new("C"), Object::Array(colour.iter().map(|&v| Object::Real(v)).collect()));
    attach_ap(doc, &mut d);
    doc.set(annot_ref, Object::Dictionary(d));
    attach_to_page(doc, page_ref, annot_ref)?;
    Ok(annot_ref)
}

/// Update an existing annotation's `/Contents` text and regenerate its `/AP /N`
/// appearance if it is a type whose appearance shows its text (such as `/FreeText`).
pub fn update_annotation_contents(
    doc: &mut Document,
    annot_ref: ObjRef,
    new_contents: &str,
) -> Result<(), AnnotEditError> {
    let Object::Dictionary(mut d) = doc.get(annot_ref)? else {
        return Err(AnnotEditError::NotFound(format!("{annot_ref}")));
    };
    d.insert(Name::new("Contents"), encode_pdf_text(new_contents));
    if d.get("Subtype").and_then(Object::as_name).is_some_and(|n| n == &"FreeText") {
        attach_ap(doc, &mut d);
    }
    doc.set(annot_ref, Object::Dictionary(d));
    Ok(())
}

/// Remove `target_ref` (and any linked `/Popup` child) from `page_index`'s
/// `/Annots` array.
pub fn remove_annotation(
    doc: &mut Document,
    page_index: usize,
    target_ref: ObjRef,
) -> Result<(), AnnotEditError> {
    let page_ref = page_ref_at(doc, page_index)?;
    let popup_ref = match doc.get(target_ref)? {
        Object::Dictionary(d) => d.get("Popup").and_then(Object::as_reference),
        _ => None,
    };
    let Object::Dictionary(mut pdict) = doc.get(page_ref)? else {
        return Err(AnnotEditError::Invalid("page is not a dictionary".into()));
    };
    let mut annots = match pdict.get("Annots").cloned() {
        Some(Object::Array(a)) => a,
        Some(r @ Object::Reference(_)) => match doc.resolve(&r)? {
            Object::Array(a) => a,
            _ => Vec::new(),
        },
        _ => return Err(AnnotEditError::NotFound(format!("{target_ref}"))),
    };
    let before = annots.len();
    annots.retain(|item| {
        let r = item.as_reference();
        r != Some(target_ref) && (popup_ref.is_none() || r != popup_ref)
    });
    if annots.len() == before {
        return Err(AnnotEditError::NotFound(format!("{target_ref}")));
    }
    if annots.is_empty() {
        pdict.remove("Annots");
    } else {
        pdict.insert(Name::new("Annots"), Object::Array(annots));
    }
    doc.set(page_ref, Object::Dictionary(pdict));
    Ok(())
}
