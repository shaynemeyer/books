//! Chapter 18: rendering PDF annotations and AcroForm widget fields
//! (ISO 32000-2 §12.5, Tables 165–169, and §12.7).
//!
//! Draws visible page annotations in `/Annots` order on top of the page content
//! stream:
//! 1. Filters by annotation flags (`Hidden`, `NoView`, `Print`, Table 165).
//! 2. Prefers each annotation's normal appearance stream (`/AP /N`, selecting
//!    state `/AS` when `/N` is a subdictionary) mapped onto `/Rect` via
//!    `pdf_core::annots::appearance_matrix` and `Interpreter::draw_form_at`.
//! 3. Synthesizes clean fallback appearances when `/AP /N` is absent
//!    (`Highlight` with Multiply blend, `Underline`, `StrikeOut`, `Square`,
//!    `Circle`, `Line`, `Ink`, `FreeText`, and basic `Widget` fields).

use crate::device::RasterDevice;
use pdf_core::actions::ActionReport;
use pdf_core::annots::{annotations, appearance_matrix, Annotation};
use pdf_core::color::ColorSpace;
use pdf_core::content::Matrix;
use pdf_core::document::Document;
use pdf_core::fonts::Font;
use pdf_core::interp::{Color, Device, FillRule, GraphicsState, Interpreter, Path, Segment, ShownGlyph};
use pdf_core::object::{Dictionary, Name, Object};
use pdf_core::pages::Page;
use pdf_core::text::Rect;
use std::rc::Rc;

/// Check whether an annotation should be rendered given `print_mode`
/// (ISO 32000-2 §12.5.3, Table 165).
#[inline]
pub fn is_annot_visible(annot: &Annotation, print_mode: bool) -> bool {
    let hidden = (annot.flags & (1 << 1)) != 0;
    if hidden {
        return false;
    }
    if print_mode {
        // Print bit (bit 3, 0-based index 2) must be set to print.
        (annot.flags & (1 << 2)) != 0
    } else {
        // Screen viewing hides annotations with NoView (bit 6, 0-based index 5).
        annot.shown_on_screen()
    }
}

/// Draw all visible annotations on `page` into the active `Interpreter<RasterDevice>`.
pub fn draw_page_annotations(
    doc: &Document,
    page: &Page,
    interp: &mut Interpreter<'_, RasterDevice<'_>>,
    print_mode: bool,
) {
    let mut report = ActionReport::default();
    let Ok(annots) = annotations(doc, page, &mut report) else {
        return;
    };
    if annots.is_empty() {
        return;
    }
    let page_resources = page
        .dict
        .get("Resources")
        .and_then(|r| doc.resolve(r).ok())
        .and_then(|r| r.as_dict().cloned())
        .unwrap_or_default();

    for annot in &annots {
        if !is_annot_visible(annot, print_mode) {
            continue;
        }
        if !is_valid_rect(&annot.rect) {
            continue;
        }
        if let Some((id, stream)) = &annot.appearance {
            if let Some(m) = appearance_matrix(&stream.dict, &annot.rect) {
                interp.draw_form_at(*id, stream, m, &page_resources);
                interp.device.stats.annotations_drawn += 1;
                continue;
            }
        }
        // No usable `/AP /N` stream: synthesize a clean fallback appearance.
        if draw_fallback_annotation(doc, annot, &mut interp.device) {
            interp.device.stats.annotations_drawn += 1;
        }
    }
}

fn is_valid_rect(r: &Rect) -> bool {
    r.x0.is_finite()
        && r.y0.is_finite()
        && r.x1.is_finite()
        && r.y1.is_finite()
        && r.width() > 0.0
        && r.height() > 0.0
}

fn color_from_components(comps: &[f64], default_rgb: [f64; 3]) -> Option<Color> {
    match comps.len() {
        0 => None, // ISO 32000-2 Table 166: 0 components means transparent / no color.
        1 => Some(Color {
            space: Rc::new(ColorSpace::DeviceGray),
            components: vec![comps[0].clamp(0.0, 1.0)],
            pattern: None,
        }),
        3 => Some(Color {
            space: Rc::new(ColorSpace::DeviceRGB),
            components: comps.iter().map(|v| v.clamp(0.0, 1.0)).collect(),
            pattern: None,
        }),
        4 => Some(Color {
            space: Rc::new(ColorSpace::DeviceCMYK),
            components: comps.iter().map(|v| v.clamp(0.0, 1.0)).collect(),
            pattern: None,
        }),
        _ => Some(Color {
            space: Rc::new(ColorSpace::DeviceRGB),
            components: default_rgb.to_vec(),
            pattern: None,
        }),
    }
}

fn rgb_color(rgb: [f64; 3]) -> Color {
    Color {
        space: Rc::new(ColorSpace::DeviceRGB),
        components: rgb.to_vec(),
        pattern: None,
    }
}

fn border_width(doc: &Document, dict: &Dictionary) -> f64 {
    if let Some(bs) = dict.get("BS").and_then(|o| doc.resolve(o).ok()) {
        if let Some(w) = bs.as_dict().and_then(|d| d.get("W")).and_then(Object::as_f64) {
            return w.clamp(0.0, 36.0);
        }
    }
    if let Some(border) = dict.get("Border").and_then(|o| doc.resolve(o).ok()) {
        if let Some(arr) = border.as_array() {
            if let Some(w) = arr.get(2).and_then(Object::as_f64) {
                return w.clamp(0.0, 36.0);
            }
        }
    }
    1.0
}

fn annot_opacity(doc: &Document, dict: &Dictionary) -> f64 {
    dict.get("CA")
        .and_then(|o| doc.resolve(o).ok())
        .and_then(|o| o.as_f64())
        .unwrap_or(1.0)
        .clamp(0.0, 1.0)
}

fn dict_nums(doc: &Document, dict: &Dictionary, key: &str) -> Vec<f64> {
    dict.get(key)
        .and_then(|o| doc.resolve(o).ok())
        .and_then(|o| o.as_array().map(|a| a.iter().filter_map(Object::as_f64).collect()))
        .unwrap_or_default()
}

fn ellipse_path(r: &Rect) -> Path {
    let cx = 0.5 * (r.x0 + r.x1);
    let cy = 0.5 * (r.y0 + r.y1);
    let rx = 0.5 * r.width();
    let ry = 0.5 * r.height();
    let kx = 0.552_284_749_8 * rx;
    let ky = 0.552_284_749_8 * ry;
    let mut p = Path::default();
    p.segments.push(Segment::MoveTo(cx + rx, cy));
    p.segments.push(Segment::CurveTo(cx + rx, cy + ky, cx + kx, cy + ry, cx, cy + ry));
    p.segments.push(Segment::CurveTo(cx - kx, cy + ry, cx - rx, cy + ky, cx - rx, cy));
    p.segments.push(Segment::CurveTo(cx - rx, cy - ky, cx - kx, cy - ry, cx, cy - ry));
    p.segments.push(Segment::CurveTo(cx + kx, cy - ry, cx + rx, cy - ky, cx + rx, cy));
    p.segments.push(Segment::Close);
    p
}

fn quad_paths(annot: &Annotation) -> Vec<(f64, f64, f64, f64, Path)> {
    let mut out = Vec::new();
    if annot.quad_points.len() >= 8 {
        for q in annot.quad_points.chunks_exact(8) {
            if !q.iter().all(|v| v.is_finite()) {
                continue;
            }
            // ISO 32000-2 Table 179: QuadPoints order is (x1,y1, x2,y2, x3,y3, x4,y4).
            // Bounding box for underline/strikeout plus polygon (p0 -> p1 -> p3 -> p2).
            let x0 = q[0].min(q[2]).min(q[4]).min(q[6]);
            let x1 = q[0].max(q[2]).max(q[4]).max(q[6]);
            let y0 = q[1].min(q[3]).min(q[5]).min(q[7]);
            let y1 = q[1].max(q[3]).max(q[5]).max(q[7]);
            let mut p = Path::default();
            p.segments.push(Segment::MoveTo(q[0], q[1]));
            p.segments.push(Segment::LineTo(q[2], q[3]));
            p.segments.push(Segment::LineTo(q[6], q[7]));
            p.segments.push(Segment::LineTo(q[4], q[5]));
            p.segments.push(Segment::Close);
            out.push((x0, y0, x1, y1, p));
        }
    }
    if out.is_empty() {
        let r = annot.rect;
        out.push((r.x0, r.y0, r.x1, r.y1, Path::rect(r.x0, r.y0, r.width(), r.height())));
    }
    out
}

fn draw_fallback_text(doc: &Document, dev: &mut RasterDevice<'_>, rect: &Rect, text: &str, font_size: f64, color: Color) {
    if text.is_empty() {
        return;
    }
    let mut fdict = Dictionary::new();
    fdict.insert(Name::new("Type"), Object::Name(Name::new("Font")));
    fdict.insert(Name::new("Subtype"), Object::Name(Name::new("Type1")));
    fdict.insert(Name::new("BaseFont"), Object::Name(Name::new("Helvetica")));
    let font = Rc::new(Font::load(doc, &fdict));

    let mut gs = GraphicsState::new(Matrix::IDENTITY);
    gs.fill = color;
    dev.save();
    dev.clip_path(&Path::rect(rect.x0, rect.y0, rect.width(), rect.height()), FillRule::NonZero, &gs);

    let size = font_size.clamp(6.0, (rect.height() * 0.78).max(6.0));
    let mut x = rect.x0 + 3.0;
    let y = rect.y0 + (rect.height() - size * 0.72) * 0.5;
    for g in font.glyphs(text.as_bytes()) {
        let adv = g.width * size;
        if x + adv > rect.x1 - 2.0 {
            break;
        }
        let trm = Matrix([size, 0.0, 0.0, size, x, y]);
        let shown = ShownGlyph {
            glyph: g,
            trm,
            font: Rc::clone(&font),
            render_mode: 0,
            font_size: size,
        };
        dev.show_glyph(&shown, &gs);
        x += adv;
    }
    dev.restore();
}

/// Synthesize a fallback appearance for an annotation lacking `/AP /N`.
fn draw_fallback_annotation(doc: &Document, annot: &Annotation, dev: &mut RasterDevice<'_>) -> bool {
    let alpha = annot_opacity(doc, &annot.dict);
    let bw = border_width(doc, &annot.dict);

    match annot.subtype.as_str() {
        "Highlight" => {
            let color = if annot.dict.get("C").is_some() {
                color_from_components(&annot.color, [1.0, 0.92, 0.23])
            } else {
                Some(rgb_color([1.0, 0.92, 0.23]))
            };
            let Some(fill) = color else { return false };
            let mut gs = GraphicsState::new(Matrix::IDENTITY);
            gs.fill = fill;
            gs.fill_alpha = alpha;
            gs.blend_mode = "Multiply".into();
            for (_, _, _, _, p) in quad_paths(annot) {
                dev.fill_path(&p, FillRule::NonZero, &gs);
            }
            true
        }
        "Underline" | "StrikeOut" | "Squiggly" => {
            let color = if annot.dict.get("C").is_some() {
                color_from_components(&annot.color, [0.1, 0.4, 0.8])
            } else {
                Some(rgb_color([0.1, 0.4, 0.8]))
            };
            let Some(stroke) = color else { return false };
            let mut gs = GraphicsState::new(Matrix::IDENTITY);
            gs.stroke = stroke;
            gs.stroke_alpha = alpha;
            gs.line_width = bw.max(1.0);
            for (x0, y0, x1, y1, _) in quad_paths(annot) {
                let y = if annot.subtype == "StrikeOut" {
                    0.5 * (y0 + y1)
                } else {
                    y0 + (y1 - y0) * 0.12
                };
                let mut p = Path::default();
                p.segments.push(Segment::MoveTo(x0, y));
                p.segments.push(Segment::LineTo(x1, y));
                dev.stroke_path(&p, &gs);
            }
            true
        }
        "Square" | "Circle" => {
            let inset = bw * 0.5;
            let r = Rect {
                x0: annot.rect.x0 + inset,
                y0: annot.rect.y0 + inset,
                x1: (annot.rect.x1 - inset).max(annot.rect.x0 + inset),
                y1: (annot.rect.y1 - inset).max(annot.rect.y0 + inset),
            };
            let path = if annot.subtype == "Circle" {
                ellipse_path(&r)
            } else {
                Path::rect(r.x0, r.y0, r.width(), r.height())
            };
            let mut gs = GraphicsState::new(Matrix::IDENTITY);
            gs.fill_alpha = alpha;
            gs.stroke_alpha = alpha;
            gs.line_width = bw;
            let mut drew = false;
            let ic = dict_nums(doc, &annot.dict, "IC");
            if let Some(fill) = color_from_components(&ic, [1.0, 1.0, 1.0]) {
                gs.fill = fill;
                dev.fill_path(&path, FillRule::NonZero, &gs);
                drew = true;
            }
            if bw > 0.0 {
                let stroke = if annot.dict.get("C").is_some() {
                    color_from_components(&annot.color, [0.7, 0.15, 0.12])
                } else {
                    Some(rgb_color([0.0, 0.0, 0.0]))
                };
                if let Some(stroke) = stroke {
                    gs.stroke = stroke;
                    dev.stroke_path(&path, &gs);
                    drew = true;
                }
            }
            drew
        }
        "Line" => {
            let coords = dict_nums(doc, &annot.dict, "L");
            if coords.len() < 4 || !coords[..4].iter().all(|v| v.is_finite()) {
                return false;
            }
            let stroke = if annot.dict.get("C").is_some() {
                color_from_components(&annot.color, [0.0, 0.0, 0.0])
            } else {
                Some(rgb_color([0.0, 0.0, 0.0]))
            };
            let Some(stroke) = stroke else { return false };
            let mut gs = GraphicsState::new(Matrix::IDENTITY);
            gs.stroke = stroke;
            gs.stroke_alpha = alpha;
            gs.line_width = bw.max(1.0);
            let mut p = Path::default();
            p.segments.push(Segment::MoveTo(coords[0], coords[1]));
            p.segments.push(Segment::LineTo(coords[2], coords[3]));
            dev.stroke_path(&p, &gs);
            true
        }
        "FreeText" => {
            let mut gs = GraphicsState::new(Matrix::IDENTITY);
            gs.fill_alpha = alpha;
            gs.stroke_alpha = alpha;
            gs.line_width = bw;
            let rect_path = Path::rect(annot.rect.x0, annot.rect.y0, annot.rect.width(), annot.rect.height());
            if annot.dict.get("C").is_some() {
                if let Some(bg) = color_from_components(&annot.color, [1.0, 0.99, 0.90]) {
                    gs.fill = bg;
                    dev.fill_path(&rect_path, FillRule::NonZero, &gs);
                }
            }
            if bw > 0.0 {
                gs.stroke = rgb_color([0.35, 0.35, 0.35]);
                dev.stroke_path(&rect_path, &gs);
            }
            if let Some(txt) = &annot.contents {
                draw_fallback_text(doc, dev, &annot.rect, txt, 10.0, Color::black());
            }
            true
        }
        "Widget" => {
            let mut gs = GraphicsState::new(Matrix::IDENTITY);
            let r = annot.rect;
            let rect_path = Path::rect(r.x0, r.y0, r.width(), r.height());
            // Optional /MK /BG background and /MK /BC border color.
            let mk = annot.dict.get("MK").and_then(|o| doc.resolve(o).ok());
            let bg_nums = mk.as_ref().and_then(|m| m.as_dict()).map(|d| dict_nums(doc, d, "BG")).unwrap_or_default();
            let bc_nums = mk.as_ref().and_then(|m| m.as_dict()).map(|d| dict_nums(doc, d, "BC")).unwrap_or_default();
            gs.fill = color_from_components(&bg_nums, [0.96, 0.97, 0.99]).unwrap_or_else(|| rgb_color([0.96, 0.97, 0.99]));
            dev.fill_path(&rect_path, FillRule::NonZero, &gs);
            gs.stroke = color_from_components(&bc_nums, [0.35, 0.42, 0.50]).unwrap_or_else(|| rgb_color([0.35, 0.42, 0.50]));
            gs.line_width = bw.max(0.75);
            dev.stroke_path(&rect_path, &gs);

            let ft = annot
                .dict
                .get("FT")
                .and_then(|o| doc.resolve(o).ok())
                .and_then(|o| o.as_name().map(|n| String::from_utf8_lossy(&n.0).into_owned()));
            if ft.as_deref() == Some("Btn") {
                let checked = annot
                    .state
                    .as_deref()
                    .is_some_and(|s| s != "Off");
                if checked {
                    gs.stroke = rgb_color([0.06, 0.46, 0.43]);
                    gs.line_width = (r.width().min(r.height()) * 0.14).clamp(1.2, 3.0);
                    let mut p = Path::default();
                    p.segments.push(Segment::MoveTo(r.x0 + r.width() * 0.22, r.y0 + r.height() * 0.48));
                    p.segments.push(Segment::LineTo(r.x0 + r.width() * 0.44, r.y0 + r.height() * 0.24));
                    p.segments.push(Segment::LineTo(r.x0 + r.width() * 0.80, r.y0 + r.height() * 0.76));
                    dev.stroke_path(&p, &gs);
                }
            } else if let Some(val) = annot
                .dict
                .get("V")
                .and_then(|o| doc.resolve(o).ok())
                .and_then(|o| pdf_core::text::text_of(Some(&o)))
            {
                draw_fallback_text(doc, dev, &r, &val, 10.0, Color::black());
            }
            true
        }
        _ => false,
    }
}
