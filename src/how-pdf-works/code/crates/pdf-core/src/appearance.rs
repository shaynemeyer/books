//! Chapter 32: generating `/AP /N` appearance streams (Form XObjects) for form
//! widgets, markup annotations, and visible signature fields (ISO 32000-2
//! §12.5.5 and §12.7.4.3).
//!
//! PDF 2.0 removes `/NeedAppearances` from `/AcroForm`: a compliant writer must
//! generate normal appearance streams whenever it creates or edits a field or
//! annotation so every viewer renders the same pixels.

use crate::content::{parse_content, Item};
use crate::document::{DocError, Document};
use crate::encodings::WIN_ANSI;
use crate::forms::{self, FieldKind, Value};
use crate::object::{Dictionary, Name, ObjRef, Object, Stream};
use crate::pages;
use crate::std14::STANDARD_WIDTHS;
use crate::text::Rect;
use crate::writer::compress_stream;
use std::io::Write;

/// Parsed Default Appearance (`/DA`) string, e.g. `"/Helv 10 Tf 0 0 1 rg"`.
#[derive(Debug, Clone, PartialEq)]
pub struct DefaultAppearance {
    /// Font resource name without leading slash (default `"Helv"`).
    pub font: String,
    /// Point size; `0.0` means auto-size to fit the widget rectangle.
    pub size: f64,
    /// Raw PDF colour operator snippet (e.g. `"0 g"` or `"0 0 1 rg"`).
    pub colour_ops: String,
}

impl Default for DefaultAppearance {
    fn default() -> Self {
        Self { font: "Helv".into(), size: 0.0, colour_ops: "0 g".into() }
    }
}

impl DefaultAppearance {
    pub fn parse(da: &str) -> Self {
        let mut out = Self::default();
        let (items, _) = parse_content(da.as_bytes());
        for item in items {
            let Item::Op(op) = item else { continue };
            match op.operator.as_str() {
                "Tf" if op.operands.len() >= 2 => {
                    if let Some(n) = op.operands[0].as_name() {
                        out.font = String::from_utf8_lossy(n.as_bytes()).into_owned();
                    }
                    if let Some(sz) = op.operands[1].as_f64() {
                        out.size = sz.max(0.0);
                    }
                }
                "g" if op.operands.len() == 1 => {
                    if let Some(v) = op.operands[0].as_f64() {
                        out.colour_ops = format!("{v:.4} g");
                    }
                }
                "rg" if op.operands.len() == 3 => {
                    if let (Some(r), Some(g), Some(b)) = (
                        op.operands[0].as_f64(),
                        op.operands[1].as_f64(),
                        op.operands[2].as_f64(),
                    ) {
                        out.colour_ops = format!("{r:.4} {g:.4} {b:.4} rg");
                    }
                }
                "k" if op.operands.len() == 4 => {
                    if let (Some(c), Some(m), Some(y), Some(k)) = (
                        op.operands[0].as_f64(),
                        op.operands[1].as_f64(),
                        op.operands[2].as_f64(),
                        op.operands[3].as_f64(),
                    ) {
                        out.colour_ops = format!("{c:.4} {m:.4} {y:.4} {k:.4} k");
                    }
                }
                _ => {}
            }
        }
        out
    }
}

/// Map a `/DA` alias like `"Helv"` or `"Cour"` to a Standard 14 BaseFont name.
pub fn standard_base_font(alias: &str) -> &'static str {
    match alias {
        "HeBo" | "Helvetica-Bold" => "Helvetica-Bold",
        "HeOb" | "Helvetica-Oblique" => "Helvetica-Oblique",
        "Cour" | "Courier" => "Courier",
        "CoBo" | "Courier-Bold" => "Courier-Bold",
        "TiRo" | "Times-Roman" => "Times-Roman",
        "TiBo" | "Times-Bold" => "Times-Bold",
        "ZaDb" | "ZapfDingbats" => "ZapfDingbats",
        _ => "Helvetica",
    }
}

/// Encode a UTF-8 string into WinAnsi single-byte codes for Standard 14 fonts.
pub fn encode_winansi(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for ch in s.chars() {
        let code = ch as u32;
        if (0x20..=0x7E).contains(&code) || (0xA0..=0xFF).contains(&code) {
            out.push(code as u8);
        } else {
            let mapped = match ch {
                '\u{20AC}' => 0x80,
                '\u{201A}' => 0x82,
                '\u{0192}' => 0x83,
                '\u{201E}' => 0x84,
                '\u{2026}' => 0x85,
                '\u{2020}' => 0x86,
                '\u{2021}' => 0x87,
                '\u{02C6}' => 0x88,
                '\u{2030}' => 0x89,
                '\u{0160}' => 0x8A,
                '\u{2039}' => 0x8B,
                '\u{0152}' => 0x8C,
                '\u{017D}' => 0x8E,
                '\u{2018}' => 0x91,
                '\u{2019}' => 0x92,
                '\u{201C}' => 0x93,
                '\u{201D}' => 0x94,
                '\u{2022}' => 0x95,
                '\u{2013}' => 0x96,
                '\u{2014}' => 0x97,
                '\u{02DC}' => 0x98,
                '\u{2122}' => 0x99,
                '\u{0161}' => 0x9A,
                '\u{203A}' => 0x9B,
                '\u{0153}' => 0x9C,
                '\u{017E}' => 0x9E,
                '\u{0178}' => 0x9F,
                _ => b'?',
            };
            out.push(mapped);
        }
    }
    out
}

/// Measure a WinAnsi string's width in PDF points using Chapter 19's Standard 14 widths.
pub fn measure_winansi_width(base_font: &str, text: &str, size: f64) -> f64 {
    let table = STANDARD_WIDTHS
        .iter()
        .find(|(name, _)| *name == base_font)
        .or_else(|| STANDARD_WIDTHS.iter().find(|(name, _)| *name == "Helvetica"))
        .map(|(_, t)| *t)
        .unwrap_or(&[]);
    let mut sum = 0.0f64;
    for b in encode_winansi(text) {
        let gname = WIN_ANSI[b as usize];
        let w = table
            .iter()
            .find(|(k, _)| *k == gname)
            .map(|(_, w)| *w as f64)
            .unwrap_or(556.0);
        sum += w;
    }
    sum * size / 1000.0
}

fn write_pdf_literal(buf: &mut Vec<u8>, bytes: &[u8]) {
    buf.push(b'(');
    for &b in bytes {
        match b {
            b'(' | b')' | b'\\' => {
                buf.push(b'\\');
                buf.push(b);
            }
            b'\r' => buf.extend_from_slice(b"\\r"),
            b'\n' => buf.extend_from_slice(b"\\n"),
            0x20..=0x7E => buf.push(b),
            _ => {
                let _ = write!(buf, "\\{b:03o}");
            }
        }
    }
    buf.push(b')');
}

fn colour_cmd(comps: &[f64], stroke: bool) -> Option<String> {
    match comps.len() {
        1 => Some(format!("{:.4} {}", comps[0], if stroke { "G" } else { "g" })),
        3 => Some(format!(
            "{:.4} {:.4} {:.4} {}",
            comps[0],
            comps[1],
            comps[2],
            if stroke { "RG" } else { "rg" }
        )),
        4 => Some(format!(
            "{:.4} {:.4} {:.4} {:.4} {}",
            comps[0],
            comps[1],
            comps[2],
            comps[3],
            if stroke { "K" } else { "k" }
        )),
        _ => None,
    }
}

fn nums_from_dict(d: &Dictionary, key: &str) -> Vec<f64> {
    d.get(key)
        .and_then(Object::as_array)
        .map(|a| a.iter().filter_map(Object::as_f64).collect())
        .unwrap_or_default()
}

fn border_width(doc: &Document, annot: &Dictionary) -> f64 {
    if let Some(bs) = annot.get("BS").and_then(|o| doc.resolve(o).ok()) {
        if let Some(d) = bs.as_dict() {
            if let Some(w) = d.get("W").and_then(Object::as_f64) {
                return w.max(0.0);
            }
        }
    }
    if let Some(b) = annot.get("Border").and_then(|o| doc.resolve(o).ok()) {
        if let Some(a) = b.as_array() {
            if let Some(w) = a.get(2).and_then(Object::as_f64) {
                return w.max(0.0);
            }
        }
    }
    1.0
}

fn font_resources_for(alias: &str, dr_fonts: Option<&Dictionary>) -> Dictionary {
    let mut fonts = Dictionary::new();
    if let Some(dr) = dr_fonts {
        if let Some(existing) = dr.get(alias) {
            fonts.insert(Name::new(alias), existing.clone());
            let mut res = Dictionary::new();
            res.insert(Name::new("Font"), Object::Dictionary(fonts));
            return res;
        }
    }
    let mut fdict = Dictionary::new();
    fdict.insert(Name::new("Type"), Object::Name(Name::new("Font")));
    fdict.insert(Name::new("Subtype"), Object::Name(Name::new("Type1")));
    fdict.insert(Name::new("BaseFont"), Object::Name(Name::new(standard_base_font(alias))));
    fdict.insert(Name::new("Encoding"), Object::Name(Name::new("WinAnsiEncoding")));
    fonts.insert(Name::new(alias), Object::Dictionary(fdict));
    let mut res = Dictionary::new();
    res.insert(Name::new("Font"), Object::Dictionary(fonts));
    res
}

fn make_form_xobject(
    doc: &mut Document,
    bbox: Rect,
    resources: Dictionary,
    content: Vec<u8>,
) -> ObjRef {
    let mut d = Dictionary::new();
    d.insert(Name::new("Type"), Object::Name(Name::new("XObject")));
    d.insert(Name::new("Subtype"), Object::Name(Name::new("Form")));
    d.insert(Name::new("FormType"), Object::Integer(1));
    d.insert(
        Name::new("BBox"),
        Object::Array(vec![
            Object::Real(bbox.x0),
            Object::Real(bbox.y0),
            Object::Real(bbox.x1),
            Object::Real(bbox.y1),
        ]),
    );
    if !resources.is_empty() {
        d.insert(Name::new("Resources"), Object::Dictionary(resources));
    }
    let mut stm = Stream::new(d, content);
    compress_stream(&mut stm);
    doc.add(Object::Stream(stm))
}

fn wrap_lines(base_font: &str, text: &str, size: f64, max_w: f64) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.split('\n') {
        let para = para.trim_end_matches('\r');
        if para.is_empty() {
            out.push(String::new());
            continue;
        }
        let mut current = String::new();
        for word in para.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{current} {word}")
            };
            if !current.is_empty() && measure_winansi_width(base_font, &candidate, size) > max_w {
                out.push(current);
                current = word.to_string();
            } else {
                current = candidate;
            }
        }
        if !current.is_empty() {
            out.push(current);
        }
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

fn draw_box_frame(buf: &mut Vec<u8>, w: f64, h: f64, bg: &[f64], bc: &[f64], bw: f64) {
    if let Some(cmd) = colour_cmd(bg, false) {
        let _ = writeln!(buf, "q {cmd} 0 0 {w:.2} {h:.2} re f Q");
    }
    if bw > 0.0 {
        if let Some(cmd) = colour_cmd(bc, true) {
            let half = bw / 2.0;
            let _ = writeln!(
                buf,
                "q {cmd} {bw:.2} w {half:.2} {half:.2} {:.2} {:.2} re S Q",
                (w - bw).max(0.0),
                (h - bw).max(0.0)
            );
        }
    }
}

/// Generate a `/Tx` Form XObject normal appearance for a text or combo field
/// (ISO 32000-2 §12.7.4.3).
#[allow(clippy::too_many_arguments)]
pub fn generate_text_field_ap(
    doc: &mut Document,
    rect: Rect,
    text: &str,
    da: &DefaultAppearance,
    align_q: i64,
    flags: i64,
    max_len: Option<i64>,
    mk: Option<&Dictionary>,
    bw: f64,
    dr_fonts: Option<&Dictionary>,
) -> ObjRef {
    let w = rect.width().max(1.0);
    let h = rect.height().max(1.0);
    let multiline = (flags & (1 << 12)) != 0;
    let password = (flags & (1 << 13)) != 0;
    let comb = (flags & (1 << 24)) != 0 && !multiline && max_len.is_some_and(|m| m > 0);

    let shown = if password { "*".repeat(text.chars().count()) } else { text.to_string() };
    let base_font = standard_base_font(&da.font);

    let mut bg = mk.map(|d| nums_from_dict(d, "BG")).unwrap_or_default();
    let mut bc = mk.map(|d| nums_from_dict(d, "BC")).unwrap_or_default();
    if bg.is_empty() {
        bg = vec![0.97, 0.98, 1.0];
    }
    if bc.is_empty() {
        bc = vec![0.65, 0.70, 0.78];
    }

    let pad = (bw + 2.0).max(2.0);
    let inner_w = (w - 2.0 * pad).max(1.0);
    let inner_h = (h - 2.0 * pad).max(1.0);

    let size = if da.size > 0.0 {
        da.size
    } else if multiline {
        10.0f64.min(inner_h * 0.7)
    } else {
        let mut s = (inner_h * 0.78).clamp(6.0, 14.0);
        let tw = measure_winansi_width(base_font, &shown, s);
        if tw > inner_w && tw > 0.0 {
            s = (s * inner_w / tw).max(5.0);
        }
        s
    };

    let mut buf = Vec::new();
    draw_box_frame(&mut buf, w, h, &bg, &bc, bw);

    let _ = writeln!(buf, "/Tx BMC");
    let _ = writeln!(buf, "q");
    let _ = writeln!(buf, "{pad:.2} {pad:.2} {inner_w:.2} {inner_h:.2} re W n");
    let _ = writeln!(buf, "BT");
    let _ = writeln!(buf, "/{} {size:.2} Tf", da.font);
    let _ = writeln!(buf, "{}", da.colour_ops);

    if comb {
        let cells = max_len.unwrap() as usize;
        let cell_w = w / (cells as f64);
        let y = ((h - size * 0.72) / 2.0).max(pad);
        for (i, ch) in shown.chars().take(cells).enumerate() {
            let s = ch.to_string();
            let cw = measure_winansi_width(base_font, &s, size);
            let x = (i as f64) * cell_w + (cell_w - cw) / 2.0;
            let _ = write!(buf, "1 0 0 1 {x:.2} {y:.2} Tm ");
            write_pdf_literal(&mut buf, &encode_winansi(&s));
            let _ = writeln!(buf, " Tj");
        }
    } else if multiline {
        let leading = size * 1.25;
        let lines = wrap_lines(base_font, &shown, size, inner_w);
        let mut y = h - pad - size * 0.9;
        for line in lines {
            if y < -size {
                break;
            }
            let lw = measure_winansi_width(base_font, &line, size);
            let x = match align_q {
                1 => pad + (inner_w - lw) / 2.0,
                2 => pad + inner_w - lw,
                _ => pad,
            };
            let _ = write!(buf, "1 0 0 1 {x:.2} {y:.2} Tm ");
            write_pdf_literal(&mut buf, &encode_winansi(&line));
            let _ = writeln!(buf, " Tj");
            y -= leading;
        }
    } else {
        let lw = measure_winansi_width(base_font, &shown, size);
        let x = match align_q {
            1 => pad + (inner_w - lw) / 2.0,
            2 => pad + inner_w - lw,
            _ => pad,
        };
        let y = ((h - size * 0.72) / 2.0).max(pad);
        let _ = write!(buf, "{x:.2} {y:.2} Td ");
        write_pdf_literal(&mut buf, &encode_winansi(&shown));
        let _ = writeln!(buf, " Tj");
    }

    let _ = writeln!(buf, "ET");
    let _ = writeln!(buf, "Q");
    let _ = writeln!(buf, "EMC");

    let res = font_resources_for(&da.font, dr_fonts);
    make_form_xobject(doc, Rect { x0: 0.0, y0: 0.0, x1: w, y1: h }, res, buf)
}

/// Generate a `/Tx` Form XObject normal appearance for a list box showing
/// every option and highlighting selected rows.
#[allow(clippy::too_many_arguments)]
pub fn generate_listbox_ap(
    doc: &mut Document,
    rect: Rect,
    options: &[(String, String)],
    selected: &[String],
    da: &DefaultAppearance,
    mk: Option<&Dictionary>,
    bw: f64,
    dr_fonts: Option<&Dictionary>,
) -> ObjRef {
    let w = rect.width().max(1.0);
    let h = rect.height().max(1.0);
    let bg = mk.map(|d| nums_from_dict(d, "BG")).filter(|v| !v.is_empty()).unwrap_or_else(|| vec![0.97, 0.98, 1.0]);
    let bc = mk.map(|d| nums_from_dict(d, "BC")).filter(|v| !v.is_empty()).unwrap_or_else(|| vec![0.65, 0.70, 0.78]);
    let pad = (bw + 2.0).max(2.0);
    let size = if da.size > 0.0 { da.size } else { 10.0 };
    let row_h = size * 1.35;

    let mut buf = Vec::new();
    draw_box_frame(&mut buf, w, h, &bg, &bc, bw);
    let _ = writeln!(buf, "/Tx BMC\nq\n{pad:.2} {pad:.2} {:.2} {:.2} re W n", (w - 2.0 * pad).max(1.0), (h - 2.0 * pad).max(1.0));

    let mut y_top = h - pad;
    for (export, display) in options {
        let is_sel = selected.iter().any(|s| s == export || s == display);
        let y_bot = y_top - row_h;
        if y_top < 0.0 {
            break;
        }
        if is_sel {
            let _ = writeln!(buf, "q 0.18 0.43 0.87 rg {pad:.2} {y_bot:.2} {:.2} {row_h:.2} re f Q", (w - 2.0 * pad).max(1.0));
        }
        let text_col = if is_sel { "1 g" } else { &da.colour_ops };
        let baseline = y_bot + (row_h - size * 0.72) / 2.0;
        let _ = write!(buf, "BT /{} {size:.2} Tf {text_col} {:.2} {baseline:.2} Td ", da.font, pad + 2.0);
        write_pdf_literal(&mut buf, &encode_winansi(display));
        let _ = writeln!(buf, " Tj ET");
        y_top = y_bot;
    }

    let _ = writeln!(buf, "Q\nEMC");
    let res = font_resources_for(&da.font, dr_fonts);
    make_form_xobject(doc, Rect { x0: 0.0, y0: 0.0, x1: w, y1: h }, res, buf)
}

/// Generate `/AP /N` state dictionary `<< /<on_state> on_ref /Off off_ref >>`
/// for a checkbox using pure vector strokes (works in every viewer without
/// depending on external symbol fonts).
pub fn generate_checkbox_ap(
    doc: &mut Document,
    rect: Rect,
    on_state: &str,
    mk: Option<&Dictionary>,
    bw: f64,
) -> Dictionary {
    let w = rect.width().max(6.0);
    let h = rect.height().max(6.0);
    let bg = mk.map(|d| nums_from_dict(d, "BG")).filter(|v| !v.is_empty()).unwrap_or_else(|| vec![1.0]);
    let bc = mk.map(|d| nums_from_dict(d, "BC")).filter(|v| !v.is_empty()).unwrap_or_else(|| vec![0.25]);

    let mut off_buf = Vec::new();
    draw_box_frame(&mut off_buf, w, h, &bg, &bc, bw);
    let off_ref = make_form_xobject(doc, Rect { x0: 0.0, y0: 0.0, x1: w, y1: h }, Dictionary::new(), off_buf);

    let mut on_buf = Vec::new();
    draw_box_frame(&mut on_buf, w, h, &bg, &bc, bw);
    let lw = (w.min(h) * 0.14).clamp(1.2, 2.8);
    let _ = writeln!(
        on_buf,
        "q 0.12 0.35 0.78 RG {lw:.2} w 1 J 1 j {:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} l S Q",
        w * 0.22,
        h * 0.50,
        w * 0.42,
        h * 0.26,
        w * 0.80,
        h * 0.76
    );
    let on_ref = make_form_xobject(doc, Rect { x0: 0.0, y0: 0.0, x1: w, y1: h }, Dictionary::new(), on_buf);

    let mut states = Dictionary::new();
    states.insert(Name::new(on_state), Object::Reference(on_ref));
    states.insert(Name::new("Off"), Object::Reference(off_ref));
    states
}

fn circle_path(buf: &mut Vec<u8>, cx: f64, cy: f64, r: f64) {
    // Standard 4-segment cubic Bézier circle approximation (kappa ≈ 0.55228475).
    let k = r * 0.55228475;
    let _ = writeln!(buf, "{:.2} {:.2} m", cx + r, cy);
    let _ = writeln!(buf, "{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c", cx + r, cy + k, cx + k, cy + r, cx, cy + r);
    let _ = writeln!(buf, "{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c", cx - k, cy + r, cx - r, cy + k, cx - r, cy);
    let _ = writeln!(buf, "{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c", cx - r, cy - k, cx - k, cy - r, cx, cy - r);
    let _ = writeln!(buf, "{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c", cx + k, cy - r, cx + r, cy - k, cx + r, cy);
}

/// Generate `/AP /N` state dictionary for one radio-button widget.
pub fn generate_radio_ap(doc: &mut Document, rect: Rect, on_state: &str) -> Dictionary {
    let w = rect.width().max(6.0);
    let h = rect.height().max(6.0);
    let cx = w / 2.0;
    let cy = h / 2.0;
    let r = (w.min(h) / 2.0 - 1.0).max(2.0);

    let mut off_buf = Vec::new();
    let _ = writeln!(off_buf, "q 1 g 0.25 G 1 w");
    circle_path(&mut off_buf, cx, cy, r);
    let _ = writeln!(off_buf, "B Q");
    let off_ref = make_form_xobject(doc, Rect { x0: 0.0, y0: 0.0, x1: w, y1: h }, Dictionary::new(), off_buf);

    let mut on_buf = Vec::new();
    let _ = writeln!(on_buf, "q 1 g 0.25 G 1 w");
    circle_path(&mut on_buf, cx, cy, r);
    let _ = writeln!(on_buf, "B");
    let _ = writeln!(on_buf, "0.12 0.35 0.78 rg");
    circle_path(&mut on_buf, cx, cy, r * 0.52);
    let _ = writeln!(on_buf, "f Q");
    let on_ref = make_form_xobject(doc, Rect { x0: 0.0, y0: 0.0, x1: w, y1: h }, Dictionary::new(), on_buf);

    let mut states = Dictionary::new();
    states.insert(Name::new(on_state), Object::Reference(on_ref));
    states.insert(Name::new("Off"), Object::Reference(off_ref));
    states
}

/// Generate a visible digital signature appearance stream for Chapter 33.
pub fn generate_signature_ap(
    doc: &mut Document,
    rect: Rect,
    signer: &str,
    reason: Option<&str>,
    date: &str,
) -> ObjRef {
    let w = rect.width().max(40.0);
    let h = rect.height().max(20.0);
    let mut buf = Vec::new();
    let _ = writeln!(buf, "q 0.96 0.98 0.96 rg 0 0 {w:.2} {h:.2} re f");
    let _ = writeln!(buf, "0.24 0.56 0.36 RG 1.2 w 0.6 0.6 {:.2} {:.2} re S Q", w - 1.2, h - 1.2);

    let mut lines = vec![format!("Digitally signed by {signer}")];
    if let Some(r) = reason {
        if !r.is_empty() {
            lines.push(format!("Reason: {r}"));
        }
    }
    lines.push(format!("Date: {date}"));

    let size = ((h - 8.0) / (lines.len() as f64 * 1.45)).clamp(6.0, 9.5);
    let leading = size * 1.35;
    let mut y = h - 6.0 - size * 0.85;
    let _ = writeln!(buf, "q 4 4 {:.2} {:.2} re W n BT 0.12 0.16 0.14 rg", (w - 8.0).max(1.0), (h - 8.0).max(1.0));
    for (i, line) in lines.iter().enumerate() {
        let font = if i == 0 { "HeBo" } else { "Helv" };
        let _ = write!(buf, "/{font} {size:.2} Tf 1 0 0 1 6.00 {y:.2} Tm ");
        write_pdf_literal(&mut buf, &encode_winansi(line));
        let _ = writeln!(buf, " Tj");
        y -= leading;
    }
    let _ = writeln!(buf, "ET Q");

    let mut fonts = Dictionary::new();
    for (alias, base) in [("Helv", "Helvetica"), ("HeBo", "Helvetica-Bold")] {
        let mut fd = Dictionary::new();
        fd.insert(Name::new("Type"), Object::Name(Name::new("Font")));
        fd.insert(Name::new("Subtype"), Object::Name(Name::new("Type1")));
        fd.insert(Name::new("BaseFont"), Object::Name(Name::new(base)));
        fd.insert(Name::new("Encoding"), Object::Name(Name::new("WinAnsiEncoding")));
        fonts.insert(Name::new(alias), Object::Dictionary(fd));
    }
    let mut res = Dictionary::new();
    res.insert(Name::new("Font"), Object::Dictionary(fonts));
    make_form_xobject(doc, Rect { x0: 0.0, y0: 0.0, x1: w, y1: h }, res, buf)
}

/// Generate a `/AP /N` Form XObject for a markup or ink annotation.
/// Returns `None` for subtypes that do not need a generated appearance (e.g. `/Link`, `/Popup`).
pub fn generate_annot_ap(doc: &mut Document, annot: &Dictionary) -> Option<ObjRef> {
    let subtype = annot.get("Subtype").and_then(Object::as_name)?;
    let rect = annot.get("Rect").and_then(Rect::from_object)?;
    let w = rect.width().max(1.0);
    let h = rect.height().max(1.0);
    let col = nums_from_dict(annot, "C");

    match subtype.as_bytes() {
        b"Highlight" => {
            let rgb = if col.len() == 3 { col } else { vec![1.0, 0.94, 0.35] };
            let quads = nums_from_dict(annot, "QuadPoints");
            let mut buf = Vec::new();
            let _ = writeln!(buf, "q /GS gs {:.4} {:.4} {:.4} rg", rgb[0], rgb[1], rgb[2]);
            if quads.len() >= 8 && quads.len() % 8 == 0 {
                for q in quads.chunks_exact(8) {
                    // ISO 32000-2 Table 181: (x1,y1) UL, (x2,y2) UR, (x3,y3) LL, (x4,y4) LR.
                    let _ = writeln!(
                        buf,
                        "{:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} l {:.2} {:.2} l h f",
                        q[0], q[1], q[2], q[3], q[6], q[7], q[4], q[5]
                    );
                }
            } else {
                let _ = writeln!(buf, "{:.2} {:.2} {w:.2} {h:.2} re f", rect.x0, rect.y0);
            }
            let _ = writeln!(buf, "Q");
            let mut gs = Dictionary::new();
            gs.insert(Name::new("Type"), Object::Name(Name::new("ExtGState")));
            gs.insert(Name::new("ca"), Object::Real(0.45));
            gs.insert(Name::new("BM"), Object::Name(Name::new("Multiply")));
            let mut gs_map = Dictionary::new();
            gs_map.insert(Name::new("GS"), Object::Dictionary(gs));
            let mut res = Dictionary::new();
            res.insert(Name::new("ExtGState"), Object::Dictionary(gs_map));
            Some(make_form_xobject(doc, rect, res, buf))
        }
        b"Underline" | b"StrikeOut" => {
            let is_strike = subtype.as_bytes() == b"StrikeOut";
            let rgb = if col.len() == 3 {
                col
            } else if is_strike {
                vec![0.85, 0.15, 0.15]
            } else {
                vec![0.15, 0.45, 0.85]
            };
            let quads = nums_from_dict(annot, "QuadPoints");
            let mut buf = Vec::new();
            let _ = writeln!(buf, "q {:.4} {:.4} {:.4} RG 1.2 w", rgb[0], rgb[1], rgb[2]);
            if quads.len() >= 8 && quads.len() % 8 == 0 {
                for q in quads.chunks_exact(8) {
                    let y = if is_strike { (q[1] + q[5]) / 2.0 } else { q[5] + 1.0 };
                    let _ = writeln!(buf, "{:.2} {y:.2} m {:.2} {y:.2} l S", q[4], q[6]);
                }
            } else {
                let y = if is_strike { (rect.y0 + rect.y1) / 2.0 } else { rect.y0 + 1.5 };
                let _ = writeln!(buf, "{:.2} {y:.2} m {:.2} {y:.2} l S", rect.x0, rect.x1);
            }
            let _ = writeln!(buf, "Q");
            Some(make_form_xobject(doc, rect, Dictionary::new(), buf))
        }
        b"FreeText" => {
            let da_str = crate::text::text_of(annot.get("DA")).unwrap_or_else(|| "/Helv 11 Tf 0.70 0.15 0.12 rg".into());
            let da = DefaultAppearance::parse(&da_str);
            let text = crate::text::text_of(annot.get("Contents")).unwrap_or_default();
            let mut mk = Dictionary::new();
            mk.insert(Name::new("BG"), Object::Array(vec![Object::Real(1.0), Object::Real(0.98), Object::Real(0.92)]));
            if !col.is_empty() {
                mk.insert(Name::new("BC"), Object::Array(col.iter().map(|&v| Object::Real(v)).collect()));
            } else {
                mk.insert(Name::new("BC"), Object::Array(vec![Object::Real(0.70), Object::Real(0.15), Object::Real(0.12)]));
            }
            let bw = border_width(doc, annot);
            Some(generate_text_field_ap(doc, rect, &text, &da, 0, 1 << 12, None, Some(&mk), bw, None))
        }
        b"Text" => {
            // Vector sticky-note icon scaled to Rect.
            let rgb = if col.len() == 3 { col } else { vec![1.0, 0.88, 0.25] };
            let mut buf = Vec::new();
            let _ = writeln!(buf, "q {:.4} {:.4} {:.4} rg 0.35 0.28 0.10 RG 1 w", rgb[0], rgb[1], rgb[2]);
            let fold = w.min(h) * 0.28;
            let _ = writeln!(
                buf,
                "1 1 m {:.2} 1 l {:.2} {:.2} l {:.2} {:.2} l 1 {:.2} l h B",
                w - fold,
                w - 1.0,
                fold,
                w - 1.0,
                h - 1.0,
                h - 1.0
            );
            let _ = writeln!(
                buf,
                "{:.2} 1 m {:.2} {:.2} l {:.2} {:.2} l S",
                w - fold,
                w - fold,
                fold,
                w - 1.0,
                fold
            );
            let _ = writeln!(buf, "0.75 w {:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} m {:.2} {:.2} l S Q",
                w * 0.22, h * 0.65, w * 0.78, h * 0.65,
                w * 0.22, h * 0.42, w * 0.68, h * 0.42);
            Some(make_form_xobject(doc, Rect { x0: 0.0, y0: 0.0, x1: w, y1: h }, Dictionary::new(), buf))
        }
        b"Ink" => {
            let rgb = if col.len() == 3 { col } else { vec![0.12, 0.35, 0.78] };
            let bw = border_width(doc, annot).max(1.5);
            let mut buf = Vec::new();
            let _ = writeln!(buf, "q {:.4} {:.4} {:.4} RG {bw:.2} w 1 J 1 j", rgb[0], rgb[1], rgb[2]);
            if let Some(Object::Array(lists)) = annot.get("InkList") {
                for stroke in lists {
                    if let Some(pts) = stroke.as_array() {
                        let coords: Vec<f64> = pts.iter().filter_map(Object::as_f64).collect();
                        if coords.len() >= 4 {
                            let _ = write!(buf, "{:.2} {:.2} m", coords[0], coords[1]);
                            for pair in coords[2..].chunks_exact(2) {
                                let _ = write!(buf, " {:.2} {:.2} l", pair[0], pair[1]);
                            }
                            let _ = writeln!(buf, " S");
                        }
                    }
                }
            }
            let _ = writeln!(buf, "Q");
            Some(make_form_xobject(doc, rect, Dictionary::new(), buf))
        }
        b"Square" => {
            let rgb = if col.len() == 3 { col } else { vec![0.12, 0.48, 0.25] };
            let bw = border_width(doc, annot).max(1.0);
            let half = bw / 2.0;
            let mut buf = Vec::new();
            let _ = writeln!(
                buf,
                "q {:.4} {:.4} {:.4} RG {bw:.2} w {half:.2} {half:.2} {:.2} {:.2} re S Q",
                rgb[0],
                rgb[1],
                rgb[2],
                (w - bw).max(0.0),
                (h - bw).max(0.0)
            );
            Some(make_form_xobject(doc, Rect { x0: 0.0, y0: 0.0, x1: w, y1: h }, Dictionary::new(), buf))
        }
        _ => None,
    }
}

/// Look up `/AcroForm /DR /Font` dictionary if present.
pub(crate) fn acroform_dr_fonts(doc: &Document) -> Option<Dictionary> {
    let cat = doc.catalog().ok()?;
    let af = doc.resolve(cat.get("AcroForm")?).ok()?;
    let dr = doc.resolve(af.as_dict()?.get("DR")?).ok()?;
    let fonts = doc.resolve(dr.as_dict()?.get("Font")?).ok()?;
    fonts.as_dict().cloned()
}

/// Regenerate normal appearance streams (`/AP /N`) for every AcroForm field
/// widget (except pushbuttons and signatures) and every supported markup
/// annotation missing an appearance, and remove `/NeedAppearances` from
/// `/AcroForm` (PDF 2.0 compliance). Returns the count of updated widgets/annots.
pub fn regenerate_all_appearances(doc: &mut Document) -> Result<usize, DocError> {
    let mut updated = 0usize;
    let dr_fonts = acroform_dr_fonts(doc);

    if let Some(form) = forms::form(doc)? {
        let form_da = form.da.clone().unwrap_or_else(|| "/Helv 0 Tf 0 g".into());
        for field in &form.fields {
            if matches!(field.kind, FieldKind::PushButton | FieldKind::Signature | FieldKind::Unknown) {
                continue;
            }
            let da = DefaultAppearance::parse(field.da.as_deref().unwrap_or(&form_da));
            for widget in &field.widgets {
                let Some(wid) = widget.id else { continue };
                let Object::Dictionary(mut wdict) = doc.get(wid)? else { continue };
                let mk = wdict.get("MK").and_then(|o| doc.resolve(o).ok()).and_then(|o| o.as_dict().cloned());
                let bw = border_width(doc, &wdict);
                let align_q = wdict
                    .get("Q")
                    .and_then(Object::as_i64)
                    .or_else(|| {
                        field.id.and_then(|fid| {
                            doc.get(fid).ok().and_then(|o| o.as_dict().and_then(|d| d.get("Q")).and_then(Object::as_i64))
                        })
                    })
                    .unwrap_or(0);

                match field.kind {
                    FieldKind::Text | FieldKind::ComboBox => {
                        let raw_val = match &field.value {
                            Value::Text(s) => s.clone(),
                            Value::List(v) => v.first().cloned().unwrap_or_default(),
                            _ => String::new(),
                        };
                        let shown = if field.kind == FieldKind::ComboBox {
                            field
                                .options
                                .iter()
                                .find(|(exp, _)| exp == &raw_val)
                                .map(|(_, disp)| disp.clone())
                                .unwrap_or(raw_val)
                        } else {
                            raw_val
                        };
                        let ap_ref = generate_text_field_ap(
                            doc,
                            widget.rect,
                            &shown,
                            &da,
                            align_q,
                            field.flags,
                            field.max_len,
                            mk.as_ref(),
                            bw,
                            dr_fonts.as_ref(),
                        );
                        let mut ap = Dictionary::new();
                        ap.insert(Name::new("N"), Object::Reference(ap_ref));
                        wdict.insert(Name::new("AP"), Object::Dictionary(ap));
                        doc.set(wid, Object::Dictionary(wdict));
                        updated += 1;
                    }
                    FieldKind::ListBox => {
                        let sel: Vec<String> = match &field.value {
                            Value::List(v) => v.clone(),
                            Value::Text(s) => vec![s.clone()],
                            _ => Vec::new(),
                        };
                        let ap_ref = generate_listbox_ap(
                            doc,
                            widget.rect,
                            &field.options,
                            &sel,
                            &da,
                            mk.as_ref(),
                            bw,
                            dr_fonts.as_ref(),
                        );
                        let mut ap = Dictionary::new();
                        ap.insert(Name::new("N"), Object::Reference(ap_ref));
                        wdict.insert(Name::new("AP"), Object::Dictionary(ap));
                        doc.set(wid, Object::Dictionary(wdict));
                        updated += 1;
                    }
                    FieldKind::CheckBox => {
                        let on_name = widget
                            .on_states
                            .first()
                            .cloned()
                            .unwrap_or_else(|| "Yes".into());
                        let states = generate_checkbox_ap(doc, widget.rect, &on_name, mk.as_ref(), bw);
                        let mut ap = Dictionary::new();
                        ap.insert(Name::new("N"), Object::Dictionary(states));
                        wdict.insert(Name::new("AP"), Object::Dictionary(ap));
                        doc.set(wid, Object::Dictionary(wdict));
                        updated += 1;
                    }
                    FieldKind::Radio => {
                        let on_name = widget
                            .on_states
                            .first()
                            .cloned()
                            .unwrap_or_else(|| "On".into());
                        let states = generate_radio_ap(doc, widget.rect, &on_name);
                        let mut ap = Dictionary::new();
                        ap.insert(Name::new("N"), Object::Dictionary(states));
                        wdict.insert(Name::new("AP"), Object::Dictionary(ap));
                        doc.set(wid, Object::Dictionary(wdict));
                        updated += 1;
                    }
                    _ => {}
                }
            }
        }
        // Clear deprecated /NeedAppearances now that /AP /N streams exist.
        clear_need_appearances(doc)?;
    }

    // Generate appearances for non-widget annotations that lack one.
    let (all_pages, _) = pages::pages(doc)?;
    for p in all_pages {
        let Some(annots_obj) = p.dict.get("Annots").cloned() else { continue };
        let Object::Array(items) = doc.resolve(&annots_obj)? else { continue };
        for item in items {
            let Some(aid) = item.as_reference() else { continue };
            let Object::Dictionary(mut adict) = doc.get(aid)? else { continue };
            if adict.get("Subtype").and_then(Object::as_name).is_some_and(|n| n == &"Widget") {
                continue;
            }
            if adict.get("AP").is_some() {
                continue;
            }
            if let Some(ap_ref) = generate_annot_ap(doc, &adict) {
                let mut ap = Dictionary::new();
                ap.insert(Name::new("N"), Object::Reference(ap_ref));
                adict.insert(Name::new("AP"), Object::Dictionary(ap));
                doc.set(aid, Object::Dictionary(adict));
                updated += 1;
            }
        }
    }

    Ok(updated)
}

pub(crate) fn clear_need_appearances(doc: &mut Document) -> Result<(), DocError> {
    let Some(root_ref) = doc.root_ref() else { return Ok(()) };
    let Object::Dictionary(mut cat) = doc.get(root_ref)? else { return Ok(()) };
    match cat.get("AcroForm").cloned() {
        Some(Object::Reference(af_ref)) => {
            if let Object::Dictionary(mut af) = doc.get(af_ref)? {
                if af.remove("NeedAppearances").is_some() {
                    doc.set(af_ref, Object::Dictionary(af));
                }
            }
        }
        Some(Object::Dictionary(mut af)) => {
            if af.remove("NeedAppearances").is_some() {
                cat.insert(Name::new("AcroForm"), Object::Dictionary(af));
                doc.set(root_ref, Object::Dictionary(cat));
            }
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_da_strings() {
        let da = DefaultAppearance::parse("/Helv 11.5 Tf 0 0 1 rg");
        assert_eq!(da.font, "Helv");
        assert_eq!(da.size, 11.5);
        assert_eq!(da.colour_ops, "0.0000 0.0000 1.0000 rg");

        let auto = DefaultAppearance::parse("/Cour 0 Tf 0.2 g");
        assert_eq!(auto.font, "Cour");
        assert_eq!(auto.size, 0.0);
        assert_eq!(auto.colour_ops, "0.2000 g");
    }
}
