//! Chapter 33 (redaction): true content-stream redaction.
//!
//! Drawing a black rectangle on top of sensitive text is NOT redaction: the
//! original glyphs stay selectable in the content stream, and incremental
//! history preserves earlier revisions. This module excises every glyph,
//! painted path, image, `/ActualText` sequence and annotation intersecting a
//! redaction rectangle, paints an opaque replacement box, optionally scrubs
//! metadata and structure trees, and forces a full compacted rewrite so no
//! redacted bytes survive in the output file.

use crate::content::{parse_content, Item, Matrix, Op};
use crate::document::{DocError, Document};
use crate::fonts::Font;
use crate::interp::page_contents;
use crate::object::{Dictionary, Name, Object, PdfString, Stream, StringFormat};
use crate::pages;
use crate::text::Rect;
use crate::writer::{compress_stream, write_object, WriteError, WriteOptions};
use std::collections::HashMap;
use std::fmt;
use std::io::Write;
use std::rc::Rc;

#[derive(Debug)]
pub enum RedactError {
    Doc(DocError),
    Write(WriteError),
    PageOutOfRange { index: usize, count: usize },
}

impl fmt::Display for RedactError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RedactError::Doc(e) => write!(f, "{e}"),
            RedactError::Write(e) => write!(f, "{e}"),
            RedactError::PageOutOfRange { index, count } => {
                write!(f, "page index {index} out of range (document has {count} pages)")
            }
        }
    }
}

impl std::error::Error for RedactError {}

impl From<DocError> for RedactError {
    fn from(e: DocError) -> Self {
        RedactError::Doc(e)
    }
}

impl From<WriteError> for RedactError {
    fn from(e: WriteError) -> Self {
        RedactError::Write(e)
    }
}

/// One rectangular region to redact permanently from a page.
#[derive(Debug, Clone)]
pub struct Redaction {
    pub page_index: usize,
    pub rect: Rect,
    /// Fill colour of the replacement box (default black `[0.0, 0.0, 0.0]`).
    pub fill_rgb: [f64; 3],
    /// Optional white label centred inside the redaction box (e.g. `"REDACTED"`).
    pub label: Option<String>,
}

impl Redaction {
    pub fn black(page_index: usize, rect: Rect) -> Self {
        Self { page_index, rect, fill_rgb: [0.0, 0.0, 0.0], label: None }
    }
}

/// Document-wide cleanup options applied alongside content excision.
#[derive(Debug, Clone)]
pub struct RedactOptions {
    /// Remove `/Info` entries and `/Catalog /Metadata` XMP stream.
    pub strip_metadata: bool,
    /// Remove `/Catalog /StructTreeRoot` so redacted `/ActualText` or structure
    /// attributes cannot survive outside the content stream.
    pub strip_structure: bool,
    /// Remove `/Thumb` page thumbnail images from redacted pages.
    pub strip_thumbnails: bool,
    /// Write options for the mandatory clean full rewrite (`garbage_collect` is
    /// always forced `true` so orphaned pre-redaction streams are dropped).
    pub write_options: WriteOptions,
}

impl Default for RedactOptions {
    fn default() -> Self {
        Self {
            strip_metadata: true,
            strip_structure: true,
            strip_thumbnails: true,
            write_options: WriteOptions { garbage_collect: true, compress_streams: true, ..Default::default() },
        }
    }
}

/// Counts of items excised during redaction.
#[derive(Debug, Clone, Default)]
pub struct RedactReport {
    pub glyphs_removed: usize,
    pub paths_removed: usize,
    pub images_removed: usize,
    pub annots_removed: usize,
    pub actual_text_stripped: usize,
}

fn rects_overlap(a: &Rect, b: &Rect) -> bool {
    let (ax0, ax1) = if a.x0 <= a.x1 { (a.x0, a.x1) } else { (a.x1, a.x0) };
    let (ay0, ay1) = if a.y0 <= a.y1 { (a.y0, a.y1) } else { (a.y1, a.y0) };
    let (bx0, bx1) = if b.x0 <= b.x1 { (b.x0, b.x1) } else { (b.x1, b.x0) };
    let (by0, by1) = if b.y0 <= b.y1 { (b.y0, b.y1) } else { (b.y1, b.y0) };
    ax0 < bx1 && ax1 > bx0 && ay0 < by1 && ay1 > by0
}

fn hits_any(box_: &Rect, targets: &[&Redaction]) -> bool {
    targets.iter().any(|r| rects_overlap(box_, &r.rect))
}

#[derive(Clone)]
struct State {
    ctm: Matrix,
    font_name: Option<Vec<u8>>,
    font_size: f64,
    tc: f64,
    tw: f64,
    tz: f64,
    tl: f64,
    ts: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            ctm: Matrix::IDENTITY,
            font_name: None,
            font_size: 12.0,
            tc: 0.0,
            tw: 0.0,
            tz: 100.0,
            tl: 0.0,
            ts: 0.0,
        }
    }
}

fn load_page_fonts(doc: &Document, page_dict: &Dictionary) -> HashMap<Vec<u8>, Rc<Font>> {
    let mut map = HashMap::new();
    let Some(res) = page_dict.get("Resources").and_then(|o| doc.resolve(o).ok()) else {
        return map;
    };
    let Some(fonts) = res
        .as_dict()
        .and_then(|d| d.get("Font"))
        .and_then(|o| doc.resolve(o).ok())
    else {
        return map;
    };
    let Some(fdict) = fonts.as_dict() else { return map };
    for (k, v) in fdict.iter() {
        if let Ok(Object::Dictionary(fd)) = doc.resolve(v) {
            let font = Font::load(doc, &fd);
            map.insert(k.as_bytes().to_vec(), Rc::new(font));
        }
    }
    map
}

fn load_page_xobject_kinds(doc: &Document, page_dict: &Dictionary) -> HashMap<Vec<u8>, String> {
    let mut map = HashMap::new();
    let Some(res) = page_dict.get("Resources").and_then(|o| doc.resolve(o).ok()) else {
        return map;
    };
    let Some(xobjs) = res
        .as_dict()
        .and_then(|d| d.get("XObject"))
        .and_then(|o| doc.resolve(o).ok())
    else {
        return map;
    };
    let Some(xdict) = xobjs.as_dict() else { return map };
    for (k, v) in xdict.iter() {
        if let Ok(Object::Stream(s)) = doc.resolve(v) {
            if let Some(sub) = s.dict.get("Subtype").and_then(Object::as_name) {
                map.insert(k.as_bytes().to_vec(), String::from_utf8_lossy(sub.as_bytes()).into_owned());
            }
        }
    }
    map
}

fn transform_rect(m: &Matrix, r: Rect) -> Rect {
    let corners = [
        m.apply(r.x0, r.y0),
        m.apply(r.x1, r.y0),
        m.apply(r.x0, r.y1),
        m.apply(r.x1, r.y1),
    ];
    let mut x0 = f64::INFINITY;
    let mut y0 = f64::INFINITY;
    let mut x1 = f64::NEG_INFINITY;
    let mut y1 = f64::NEG_INFINITY;
    for (x, y) in corners {
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    Rect { x0, y0, x1, y1 }
}

fn write_item(item: &Item, out: &mut Vec<u8>) -> Result<(), WriteError> {
    match item {
        Item::Op(op) => {
            for (i, arg) in op.operands.iter().enumerate() {
                if i > 0 {
                    out.push(b' ');
                }
                write_object(arg, out)?;
            }
            if !op.operands.is_empty() {
                out.push(b' ');
            }
            out.extend_from_slice(op.operator.as_bytes());
            out.push(b'\n');
        }
        Item::InlineImage(im) => {
            out.extend_from_slice(b"BI\n");
            for (k, v) in im.dict.iter() {
                write_object(&Object::Name(k.clone()), out)?;
                out.push(b' ');
                write_object(v, out)?;
                out.push(b'\n');
            }
            out.extend_from_slice(b"ID ");
            out.extend_from_slice(&im.data);
            out.extend_from_slice(b"\nEI\n");
        }
    }
    Ok(())
}

/// Filter a `Tj`/`TJ` sequence at glyph granularity: keeps unredacted glyphs
/// and replaces excised glyphs with exact negative `TJ` kerning offsets so
/// surviving text on the same line never shifts.
fn filter_text_elements(
    elements: &[Object],
    state: &State,
    tm: &mut Matrix,
    fonts: &HashMap<Vec<u8>, Rc<Font>>,
    targets: &[&Redaction],
    report: &mut RedactReport,
) -> (Vec<Object>, bool) {
    let font = state.font_name.as_ref().and_then(|n| fonts.get(n));
    let tz = state.tz / 100.0;
    let mut out_elems: Vec<Object> = Vec::new();
    let mut cur_bytes: Vec<u8> = Vec::new();
    let mut cur_fmt = StringFormat::Literal;
    let mut pending_kern: f64 = 0.0;
    let mut any_removed = false;

    let flush_bytes = |out: &mut Vec<Object>, bytes: &mut Vec<u8>, fmt: StringFormat| {
        if !bytes.is_empty() {
            out.push(Object::String(PdfString { bytes: std::mem::take(bytes), format: fmt }));
        }
    };
    let flush_kern = |out: &mut Vec<Object>, kern: &mut f64| {
        if kern.abs() > 0.05 {
            out.push(Object::Real(*kern));
            *kern = 0.0;
        }
    };

    for elem in elements {
        match elem {
            Object::Integer(n) => {
                let n = *n as f64;
                flush_bytes(&mut out_elems, &mut cur_bytes, cur_fmt);
                pending_kern += n;
                let tx = -(n / 1000.0) * state.font_size * tz;
                *tm = Matrix::translate(tx, 0.0).then(tm);
            }
            Object::Real(n) => {
                let n = *n;
                flush_bytes(&mut out_elems, &mut cur_bytes, cur_fmt);
                pending_kern += n;
                let tx = -(n / 1000.0) * state.font_size * tz;
                *tm = Matrix::translate(tx, 0.0).then(tm);
            }
            Object::String(s) => {
                if cur_bytes.is_empty() {
                    cur_fmt = s.format;
                } else if cur_fmt != s.format {
                    flush_bytes(&mut out_elems, &mut cur_bytes, cur_fmt);
                    cur_fmt = s.format;
                }
                let glyphs: Vec<(usize, f64, bool)> = match font {
                    Some(f) => f
                        .glyphs(&s.bytes)
                        .into_iter()
                        .map(|g| (g.code.len.max(1), g.width, g.word_space))
                        .collect(),
                    None => s.bytes.iter().map(|&b| (1usize, 0.556, b == b' ')).collect(),
                };
                let mut pos = 0usize;
                for (code_len, w_em_raw, is_space) in glyphs {
                    if pos >= s.bytes.len() {
                        break;
                    }
                    let len = code_len.min(s.bytes.len() - pos);
                    let glyph_slice = &s.bytes[pos..pos + len];
                    pos += len;

                    let tx_unscaled = w_em_raw * state.font_size
                        + state.tc
                        + if is_space { state.tw } else { 0.0 };
                    let tx = tx_unscaled * tz;

                    let trm = Matrix([
                        state.font_size * tz,
                        0.0,
                        0.0,
                        state.font_size,
                        0.0,
                        state.ts,
                    ])
                    .then(tm)
                    .then(&state.ctm);

                    // Approximate glyph bounding box in user space.
                    let w_em = w_em_raw.max(0.15);
                    let gbox = transform_rect(&trm, Rect { x0: 0.0, y0: -0.22, x1: w_em, y1: 0.85 });

                    if hits_any(&gbox, targets) {
                        flush_bytes(&mut out_elems, &mut cur_bytes, cur_fmt);
                        // Negative TJ adjustment shifts right by +tx (same advance as the removed glyph).
                        let kern_equiv = if state.font_size.abs() > 1e-6 {
                            -(tx_unscaled / state.font_size) * 1000.0
                        } else {
                            -(w_em_raw * 1000.0)
                        };
                        pending_kern += kern_equiv;
                        any_removed = true;
                        report.glyphs_removed += 1;
                    } else {
                        flush_kern(&mut out_elems, &mut pending_kern);
                        cur_bytes.extend_from_slice(glyph_slice);
                    }

                    *tm = Matrix::translate(tx, 0.0).then(tm);
                }
            }
            _ => {}
        }
    }
    flush_bytes(&mut out_elems, &mut cur_bytes, cur_fmt);
    (out_elems, any_removed)
}

fn redact_single_page(
    doc: &mut Document,
    page: &pages::Page,
    targets: &[&Redaction],
    opts: &RedactOptions,
    report: &mut RedactReport,
) -> Result<(), RedactError> {
    let raw_content = page_contents(doc, &page.dict)?;
    let (items, _) = parse_content(&raw_content);
    let fonts = load_page_fonts(doc, &page.dict);
    let xobj_kinds = load_page_xobject_kinds(doc, &page.dict);

    let mut stack: Vec<State> = Vec::new();
    let mut state = State::default();
    let mut tm = Matrix::IDENTITY;
    let mut tlm = Matrix::IDENTITY;

    let mut kept: Vec<Item> = Vec::with_capacity(items.len());
    let mut path_buf: Vec<Item> = Vec::new();
    let mut path_pts: Vec<(f64, f64)> = Vec::new();
    // Track open BDC indices in `kept` so we can strip /ActualText if any inner glyph was redacted.
    let mut mc_stack: Vec<(usize, bool)> = Vec::new();

    for item in items {
        match &item {
            Item::InlineImage(_) => {
                let ibox = transform_rect(&state.ctm, Rect { x0: 0.0, y0: 0.0, x1: 1.0, y1: 1.0 });
                if hits_any(&ibox, targets) {
                    report.images_removed += 1;
                } else {
                    kept.push(item);
                }
            }
            Item::Op(op) => match op.operator.as_str() {
                // Graphics state
                "q" => {
                    stack.push(state.clone());
                    kept.push(item);
                }
                "Q" => {
                    if let Some(prev) = stack.pop() {
                        state = prev;
                    }
                    kept.push(item);
                }
                "cm" if op.operands.len() == 6 => {
                    if let (Some(a), Some(b), Some(c), Some(d), Some(e), Some(f)) = (
                        op.operands[0].as_f64(),
                        op.operands[1].as_f64(),
                        op.operands[2].as_f64(),
                        op.operands[3].as_f64(),
                        op.operands[4].as_f64(),
                        op.operands[5].as_f64(),
                    ) {
                        state.ctm = Matrix([a, b, c, d, e, f]).then(&state.ctm);
                    }
                    kept.push(item);
                }
                // Text object & state
                "BT" => {
                    tm = Matrix::IDENTITY;
                    tlm = Matrix::IDENTITY;
                    kept.push(item);
                }
                "Tf" if op.operands.len() >= 2 => {
                    state.font_name = op.operands[0].as_name().map(|n| n.as_bytes().to_vec());
                    state.font_size = op.operands[1].as_f64().unwrap_or(12.0);
                    kept.push(item);
                }
                "Tc" if op.operands.len() == 1 => {
                    state.tc = op.operands[0].as_f64().unwrap_or(0.0);
                    kept.push(item);
                }
                "Tw" if op.operands.len() == 1 => {
                    state.tw = op.operands[0].as_f64().unwrap_or(0.0);
                    kept.push(item);
                }
                "Tz" if op.operands.len() == 1 => {
                    state.tz = op.operands[0].as_f64().unwrap_or(100.0);
                    kept.push(item);
                }
                "TL" if op.operands.len() == 1 => {
                    state.tl = op.operands[0].as_f64().unwrap_or(0.0);
                    kept.push(item);
                }
                "Ts" if op.operands.len() == 1 => {
                    state.ts = op.operands[0].as_f64().unwrap_or(0.0);
                    kept.push(item);
                }
                "Td" if op.operands.len() == 2 => {
                    let tx = op.operands[0].as_f64().unwrap_or(0.0);
                    let ty = op.operands[1].as_f64().unwrap_or(0.0);
                    tlm = Matrix::translate(tx, ty).then(&tlm);
                    tm = tlm;
                    kept.push(item);
                }
                "TD" if op.operands.len() == 2 => {
                    let tx = op.operands[0].as_f64().unwrap_or(0.0);
                    let ty = op.operands[1].as_f64().unwrap_or(0.0);
                    state.tl = -ty;
                    tlm = Matrix::translate(tx, ty).then(&tlm);
                    tm = tlm;
                    kept.push(item);
                }
                "Tm" if op.operands.len() == 6 => {
                    if let (Some(a), Some(b), Some(c), Some(d), Some(e), Some(f)) = (
                        op.operands[0].as_f64(),
                        op.operands[1].as_f64(),
                        op.operands[2].as_f64(),
                        op.operands[3].as_f64(),
                        op.operands[4].as_f64(),
                        op.operands[5].as_f64(),
                    ) {
                        tlm = Matrix([a, b, c, d, e, f]);
                        tm = tlm;
                    }
                    kept.push(item);
                }
                "T*" => {
                    tlm = Matrix::translate(0.0, -state.tl).then(&tlm);
                    tm = tlm;
                    kept.push(item);
                }
                // Text showing operators
                "Tj" if op.operands.len() == 1 => {
                    let (elems, removed) = filter_text_elements(&op.operands, &state, &mut tm, &fonts, targets, report);
                    if removed {
                        for entry in &mut mc_stack {
                            entry.1 = true;
                        }
                    }
                    if elems.iter().any(|o| matches!(o, Object::String(_))) {
                        kept.push(Item::Op(Op {
                            operator: "TJ".into(),
                            operands: vec![Object::Array(elems)],
                            at: op.at,
                        }));
                    }
                }
                "TJ" if op.operands.len() == 1 => {
                    if let Some(arr) = op.operands[0].as_array() {
                        let (elems, removed) = filter_text_elements(arr, &state, &mut tm, &fonts, targets, report);
                        if removed {
                            for entry in &mut mc_stack {
                                entry.1 = true;
                            }
                        }
                        if elems.iter().any(|o| matches!(o, Object::String(_))) {
                            kept.push(Item::Op(Op {
                                operator: "TJ".into(),
                                operands: vec![Object::Array(elems)],
                                at: op.at,
                            }));
                        }
                    }
                }
                "'" if op.operands.len() == 1 => {
                    tlm = Matrix::translate(0.0, -state.tl).then(&tlm);
                    tm = tlm;
                    kept.push(Item::Op(Op { operator: "T*".into(), operands: vec![], at: op.at }));
                    let (elems, removed) = filter_text_elements(&op.operands, &state, &mut tm, &fonts, targets, report);
                    if removed {
                        for entry in &mut mc_stack {
                            entry.1 = true;
                        }
                    }
                    if elems.iter().any(|o| matches!(o, Object::String(_))) {
                        kept.push(Item::Op(Op {
                            operator: "TJ".into(),
                            operands: vec![Object::Array(elems)],
                            at: op.at,
                        }));
                    }
                }
                "\"" if op.operands.len() == 3 => {
                    state.tw = op.operands[0].as_f64().unwrap_or(0.0);
                    state.tc = op.operands[1].as_f64().unwrap_or(0.0);
                    tlm = Matrix::translate(0.0, -state.tl).then(&tlm);
                    tm = tlm;
                    kept.push(Item::Op(Op { operator: "Tw".into(), operands: vec![op.operands[0].clone()], at: op.at }));
                    kept.push(Item::Op(Op { operator: "Tc".into(), operands: vec![op.operands[1].clone()], at: op.at }));
                    kept.push(Item::Op(Op { operator: "T*".into(), operands: vec![], at: op.at }));
                    let (elems, removed) = filter_text_elements(&op.operands[2..3], &state, &mut tm, &fonts, targets, report);
                    if removed {
                        for entry in &mut mc_stack {
                            entry.1 = true;
                        }
                    }
                    if elems.iter().any(|o| matches!(o, Object::String(_))) {
                        kept.push(Item::Op(Op {
                            operator: "TJ".into(),
                            operands: vec![Object::Array(elems)],
                            at: op.at,
                        }));
                    }
                }
                // Path construction (buffered until painted or clipped)
                "m" | "l" if op.operands.len() == 2 => {
                    if let (Some(x), Some(y)) = (op.operands[0].as_f64(), op.operands[1].as_f64()) {
                        path_pts.push(state.ctm.apply(x, y));
                    }
                    path_buf.push(item);
                }
                "c" if op.operands.len() == 6 => {
                    for pair in op.operands.chunks_exact(2) {
                        if let (Some(x), Some(y)) = (pair[0].as_f64(), pair[1].as_f64()) {
                            path_pts.push(state.ctm.apply(x, y));
                        }
                    }
                    path_buf.push(item);
                }
                "v" | "y" if op.operands.len() == 4 => {
                    for pair in op.operands.chunks_exact(2) {
                        if let (Some(x), Some(y)) = (pair[0].as_f64(), pair[1].as_f64()) {
                            path_pts.push(state.ctm.apply(x, y));
                        }
                    }
                    path_buf.push(item);
                }
                "re" if op.operands.len() == 4 => {
                    if let (Some(x), Some(y), Some(w), Some(h)) = (
                        op.operands[0].as_f64(),
                        op.operands[1].as_f64(),
                        op.operands[2].as_f64(),
                        op.operands[3].as_f64(),
                    ) {
                        path_pts.push(state.ctm.apply(x, y));
                        path_pts.push(state.ctm.apply(x + w, y));
                        path_pts.push(state.ctm.apply(x, y + h));
                        path_pts.push(state.ctm.apply(x + w, y + h));
                    }
                    path_buf.push(item);
                }
                "h" => {
                    path_buf.push(item);
                }
                // Clipping must always keep the path so subsequent drawing stays clipped properly.
                "W" | "W*" => {
                    kept.append(&mut path_buf);
                    path_pts.clear();
                    kept.push(item);
                }
                // Path painting: drop if bounding box overlaps any redaction rectangle.
                "S" | "s" | "f" | "F" | "f*" | "B" | "B*" | "b" | "b*" => {
                    let drop_path = if !path_pts.is_empty() {
                        let (mut x0, mut y0, mut x1, mut y1) =
                            (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                        for &(x, y) in &path_pts {
                            x0 = x0.min(x);
                            y0 = y0.min(y);
                            x1 = x1.max(x);
                            y1 = y1.max(y);
                        }
                        hits_any(&Rect { x0, y0, x1, y1 }, targets)
                    } else {
                        false
                    };
                    if drop_path {
                        path_buf.clear();
                        path_pts.clear();
                        report.paths_removed += 1;
                    } else {
                        kept.append(&mut path_buf);
                        path_pts.clear();
                        kept.push(item);
                    }
                }
                "n" => {
                    kept.append(&mut path_buf);
                    path_pts.clear();
                    kept.push(item);
                }
                // Image XObjects
                "Do" if op.operands.len() == 1 => {
                    let is_img = op.operands[0]
                        .as_name()
                        .and_then(|n| xobj_kinds.get(n.as_bytes()))
                        .is_some_and(|k| k == "Image");
                    if is_img {
                        let ibox = transform_rect(&state.ctm, Rect { x0: 0.0, y0: 0.0, x1: 1.0, y1: 1.0 });
                        if hits_any(&ibox, targets) {
                            report.images_removed += 1;
                            continue;
                        }
                    }
                    kept.push(item);
                }
                // Marked content: watch for /ActualText leaking redacted text.
                "BDC" => {
                    mc_stack.push((kept.len(), false));
                    kept.push(item);
                }
                "BMC" => {
                    mc_stack.push((kept.len(), false));
                    kept.push(item);
                }
                "EMC" => {
                    if let Some((idx, touched)) = mc_stack.pop() {
                        if touched {
                            if let Some(Item::Op(bdc)) = kept.get_mut(idx) {
                                if let Some(Object::Dictionary(d)) = bdc.operands.get_mut(1) {
                                    if d.remove("ActualText").is_some() {
                                        report.actual_text_stripped += 1;
                                    }
                                }
                            }
                        }
                    }
                    kept.push(item);
                }
                _ => kept.push(item),
            },
        }
    }
    kept.append(&mut path_buf);

    // Serialise clean surviving stream + append opaque redaction rectangles.
    let mut out_stream = Vec::new();
    for item in &kept {
        write_item(item, &mut out_stream)?;
    }

    let mut need_label_font = false;
    for r in targets {
        let (x0, x1) = if r.rect.x0 <= r.rect.x1 { (r.rect.x0, r.rect.x1) } else { (r.rect.x1, r.rect.x0) };
        let (y0, y1) = if r.rect.y0 <= r.rect.y1 { (r.rect.y0, r.rect.y1) } else { (r.rect.y1, r.rect.y0) };
        let w = (x1 - x0).max(0.0);
        let h = (y1 - y0).max(0.0);
        let _ = writeln!(
            out_stream,
            "q {:.4} {:.4} {:.4} rg {x0:.2} {y0:.2} {w:.2} {h:.2} re f Q",
            r.fill_rgb[0], r.fill_rgb[1], r.fill_rgb[2]
        );
        if let Some(label) = &r.label {
            if !label.is_empty() && w > 8.0 && h > 6.0 {
                need_label_font = true;
                let mut sz = (h * 0.65).clamp(5.0, 11.0);
                let tw = crate::appearance::measure_winansi_width("Helvetica-Bold", label, sz);
                if tw > w - 4.0 && tw > 0.0 {
                    sz = (sz * (w - 4.0) / tw).max(4.0);
                }
                let tw2 = crate::appearance::measure_winansi_width("Helvetica-Bold", label, sz);
                let tx = x0 + (w - tw2) / 2.0;
                let ty = y0 + (h - sz * 0.72) / 2.0;
                let _ = write!(out_stream, "q 1 g BT /HelvRedact {sz:.2} Tf {tx:.2} {ty:.2} Td ");
                write_object(&Object::String(PdfString::literal(label.as_bytes())), &mut out_stream)?;
                let _ = writeln!(out_stream, " Tj ET Q");
            }
        }
    }

    let mut new_stream = Stream::new(Dictionary::new(), out_stream);
    compress_stream(&mut new_stream);
    let content_ref = doc.add(Object::Stream(new_stream));

    // Update page dictionary: replace /Contents, prune intersecting /Annots, drop /Thumb.
    let mut pdict = match doc.get(page.id)? {
        Object::Dictionary(d) => d,
        _ => page.dict.clone(),
    };
    pdict.insert(Name::new("Contents"), Object::Reference(content_ref));
    if opts.strip_thumbnails {
        pdict.remove("Thumb");
    }

    // Ensure /Resources /Font has /HelvRedact if any overlay label was drawn.
    if need_label_font {
        let mut res = match pdict.get("Resources").or_else(|| page.dict.get("Resources")).cloned() {
            Some(o) => match doc.resolve(&o)? {
                Object::Dictionary(d) => d,
                _ => Dictionary::new(),
            },
            None => Dictionary::new(),
        };
        let mut fonts_dict = match res.get("Font").cloned() {
            Some(o) => match doc.resolve(&o)? {
                Object::Dictionary(d) => d,
                _ => Dictionary::new(),
            },
            None => Dictionary::new(),
        };
        let mut hf = Dictionary::new();
        hf.insert(Name::new("Type"), Object::Name(Name::new("Font")));
        hf.insert(Name::new("Subtype"), Object::Name(Name::new("Type1")));
        hf.insert(Name::new("BaseFont"), Object::Name(Name::new("Helvetica-Bold")));
        hf.insert(Name::new("Encoding"), Object::Name(Name::new("WinAnsiEncoding")));
        let hf_ref = doc.add(Object::Dictionary(hf));
        fonts_dict.insert(Name::new("HelvRedact"), Object::Reference(hf_ref));
        res.insert(Name::new("Font"), Object::Dictionary(fonts_dict));
        pdict.insert(Name::new("Resources"), Object::Dictionary(res));
    }

    // Remove annotations intersecting any redaction rectangle on this page.
    if let Some(annots_obj) = pdict.get("Annots").cloned() {
        if let Object::Array(list) = doc.resolve(&annots_obj)? {
            let mut surviving = Vec::with_capacity(list.len());
            for item in list {
                let mut remove = false;
                if let Ok(Object::Dictionary(ad)) = doc.resolve(&item) {
                    if let Some(r) = ad.get("Rect").and_then(Rect::from_object) {
                        if hits_any(&r, targets) {
                            remove = true;
                            report.annots_removed += 1;
                        }
                    }
                }
                if !remove {
                    surviving.push(item);
                }
            }
            if surviving.is_empty() {
                pdict.remove("Annots");
            } else {
                pdict.insert(Name::new("Annots"), Object::Array(surviving));
            }
        }
    }

    doc.set(page.id, Object::Dictionary(pdict));
    Ok(())
}

/// Apply permanent redactions to `doc` and write a clean, compacted PDF file
/// (`garbage_collect: true`) so no redacted content streams, annotations or
/// earlier incremental revisions survive anywhere in the output bytes.
pub fn redact_to_bytes(
    doc: &mut Document,
    redactions: &[Redaction],
    opts: &RedactOptions,
) -> Result<(Vec<u8>, RedactReport), RedactError> {
    let (all_pages, _) = pages::pages(doc)?;
    let mut by_page: HashMap<usize, Vec<&Redaction>> = HashMap::new();
    for r in redactions {
        if r.page_index >= all_pages.len() {
            return Err(RedactError::PageOutOfRange { index: r.page_index, count: all_pages.len() });
        }
        by_page.entry(r.page_index).or_default().push(r);
    }

    let mut report = RedactReport::default();
    for (page_idx, targets) in by_page {
        redact_single_page(doc, &all_pages[page_idx], &targets, opts, &mut report)?;
    }

    if opts.strip_metadata {
        doc.trailer_mut().remove("Info");
    }
    if opts.strip_metadata || opts.strip_structure {
        if let Some(root_ref) = doc.root_ref() {
            if let Object::Dictionary(mut cat) = doc.get(root_ref)? {
                if opts.strip_metadata {
                    cat.remove("Metadata");
                }
                if opts.strip_structure {
                    cat.remove("StructTreeRoot");
                }
                doc.set(root_ref, Object::Dictionary(cat));
            }
        }
    }

    // Force a full compacted rewrite — NEVER incremental save — so orphaned
    // pre-redaction streams and earlier revisions are permanently discarded.
    let mut wopts = opts.write_options.clone();
    wopts.garbage_collect = true;
    let bytes = doc.to_bytes(&wopts)?;
    Ok((bytes, report))
}
