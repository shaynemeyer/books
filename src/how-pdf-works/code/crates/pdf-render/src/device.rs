//! Chapters 1 and 6: concrete `pdf_core::interp::Device` implementations.
//!
//! - `RasterDevice`: renders PDF geometry to a `Pixmap` (with clipping and alpha).
//! - `SvgDevice`: emits clean standalone SVG for visual debugging and inspection.
//! - `TestDevice`: captures normalized draw calls for deterministic unit tests.

use crate::clip::ClipStack;
use crate::color_mgmt::ColorContext;
use crate::geom::{flatten_path, max_scale, transform_point, Point, DEFAULT_TOLERANCE};
use crate::image_decode::decode_image;
use crate::image_draw::draw_decoded_image;
use crate::pixmap::{Pixmap, Rgba8};
use crate::rasterize::{fill_subpaths_paint, rasterize_mask};
use crate::stroke::{stroke_to_subpaths, LineCap, LineJoin, StrokeStyle};
use pdf_core::content::Matrix;
use pdf_core::document::Document;
use pdf_core::interp::{Device, FillRule, GraphicsState, ImageSource, Path, Segment, ShownGlyph};
use pdf_core::object::{Dictionary, ObjRef, Object};
use std::fmt::Write as _;

/// Counters recorded during a render pass (useful for diagnostics and tests).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderStats {
    pub paths_filled: usize,
    pub paths_stroked: usize,
    pub clips_applied: usize,
    pub forms_entered: usize,
    pub glyphs_seen: usize,
    pub images_seen: usize,
    pub images_drawn: usize,
    pub images_failed: usize,
    pub shadings_seen: usize,
}

/// CPU 2D rasterizing device (Parts I–IV: paths, color management, overprint, and images).
pub struct RasterDevice {
    pub pixmap: Pixmap,
    page_matrix: Matrix,
    clips: ClipStack,
    pub colors: ColorContext,
    pub tolerance: f64,
    pub stats: RenderStats,
}

impl RasterDevice {
    pub fn new(pixmap: Pixmap, page_matrix: Matrix) -> RasterDevice {
        RasterDevice {
            pixmap,
            page_matrix,
            clips: ClipStack::new(),
            colors: ColorContext::default(),
            tolerance: DEFAULT_TOLERANCE,
            stats: RenderStats::default(),
        }
    }

    #[inline]
    fn total_ctm(&self, gs: &GraphicsState) -> Matrix {
        gs.ctm.then(&self.page_matrix)
    }

    #[inline]
    fn effective_tolerance(&self, gs: &GraphicsState) -> f64 {
        // Honor PDF flatness (`i` operator) only when larger than our default,
        // capped so hostile values do not turn curves into triangles.
        let flat = if gs.flatness.is_finite() && gs.flatness > 0.0 {
            gs.flatness.clamp(self.tolerance, 2.0)
        } else {
            self.tolerance
        };
        flat.min(self.tolerance.max(0.25))
    }
}

impl Device for RasterDevice {
    fn save(&mut self) {
        self.clips.save();
    }

    fn restore(&mut self) {
        self.clips.restore();
    }

    fn fill_path(&mut self, path: &Path, rule: FillRule, gs: &GraphicsState) {
        self.stats.paths_filled += 1;
        let paint = self.colors.resolve_paint(&gs.fill, gs.fill_alpha, gs.fill_overprint, gs);
        let total = self.total_ctm(gs);
        let tol = self.effective_tolerance(gs);
        let subs = flatten_path(path, &total, tol);
        fill_subpaths_paint(&mut self.pixmap, &subs, rule, paint, self.clips.current());
    }

    fn stroke_path(&mut self, path: &Path, gs: &GraphicsState) {
        self.stats.paths_stroked += 1;
        let paint = self.colors.resolve_paint(&gs.stroke, gs.stroke_alpha, gs.stroke_overprint, gs);
        let total = self.total_ctm(gs);
        let tol = self.effective_tolerance(gs);
        let style = StrokeStyle {
            line_width: gs.line_width,
            cap: LineCap::from_pdf(gs.line_cap),
            join: LineJoin::from_pdf(gs.line_join),
            miter_limit: gs.miter_limit,
            dash_array: &gs.dash.0,
            dash_phase: gs.dash.1,
        };
        let outline = stroke_to_subpaths(path, &total, &style, tol);
        fill_subpaths_paint(&mut self.pixmap, &outline, FillRule::NonZero, paint, self.clips.current());
    }

    fn clip_path(&mut self, path: &Path, rule: FillRule, gs: &GraphicsState) {
        self.stats.clips_applied += 1;
        let total = self.total_ctm(gs);
        let tol = self.effective_tolerance(gs);
        let subs = flatten_path(path, &total, tol);
        let bounds = self.clips.current().bounds(self.pixmap.width(), self.pixmap.height());
        let mask = rasterize_mask(&subs, rule, self.pixmap.width(), self.pixmap.height(), bounds);
        self.clips.intersect(mask);
    }

    fn show_glyph(&mut self, _g: &ShownGlyph, _gs: &GraphicsState) {
        self.stats.glyphs_seen += 1;
    }

    fn draw_image(&mut self, doc: &Document, image: &ImageSource, resources: &Dictionary, gs: &GraphicsState) {
        self.stats.images_seen += 1;
        match decode_image(doc, image, resources, gs, &mut self.colors) {
            Ok(decoded) => {
                self.stats.images_drawn += 1;
                let total = self.total_ctm(gs);
                draw_decoded_image(&mut self.pixmap, &decoded, &total, gs.fill_alpha, self.clips.current());
            }
            Err(_) => {
                self.stats.images_failed += 1;
            }
        }
    }

    fn shade(&mut self, _doc: &Document, _shading: &Object, _gs: &GraphicsState) {
        self.stats.shadings_seen += 1;
    }

    fn begin_form(&mut self, _id: Option<ObjRef>, _form: &Dictionary, _gs: &GraphicsState) {
        self.stats.forms_entered += 1;
    }
}

// ------------------------------------------------------------------ SvgDevice

/// Debug device that emits standalone SVG representing every drawn vector path
/// and clip group in device coordinates.
pub struct SvgDevice {
    width: u32,
    height: u32,
    page_matrix: Matrix,
    defs: String,
    body: String,
    next_clip_id: usize,
    /// Number of `<g clip-path="...">` wrappers opened at each `save` depth.
    clip_groups_stack: Vec<usize>,
    open_clips_here: usize,
}

impl SvgDevice {
    pub fn new(width: u32, height: u32, page_matrix: Matrix) -> SvgDevice {
        SvgDevice {
            width,
            height,
            page_matrix,
            defs: String::new(),
            body: String::new(),
            next_clip_id: 0,
            clip_groups_stack: Vec::new(),
            open_clips_here: 0,
        }
    }

    pub fn finish(&self) -> String {
        let mut out = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n\
             <rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>\n",
            self.width, self.height, self.width, self.height
        );
        if !self.defs.is_empty() {
            out.push_str("<defs>\n");
            out.push_str(&self.defs);
            out.push_str("</defs>\n");
        }
        out.push_str(&self.body);
        let unclosed: usize = self.open_clips_here + self.clip_groups_stack.iter().sum::<usize>();
        for _ in 0..unclosed {
            out.push_str("</g>\n");
        }
        out.push_str("</svg>\n");
        out
    }

    fn path_d(&self, path: &Path, total: &Matrix) -> String {
        let mut d = String::new();
        for &seg in &path.segments {
            match seg {
                Segment::MoveTo(x, y) => {
                    let p = transform_point(total, Point::new(x, y));
                    let _ = write!(d, "M{:.2} {:.2} ", p.x, p.y);
                }
                Segment::LineTo(x, y) => {
                    let p = transform_point(total, Point::new(x, y));
                    let _ = write!(d, "L{:.2} {:.2} ", p.x, p.y);
                }
                Segment::CurveTo(x1, y1, x2, y2, x3, y3) => {
                    let p1 = transform_point(total, Point::new(x1, y1));
                    let p2 = transform_point(total, Point::new(x2, y2));
                    let p3 = transform_point(total, Point::new(x3, y3));
                    let _ = write!(d, "C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} ", p1.x, p1.y, p2.x, p2.y, p3.x, p3.y);
                }
                Segment::Close => d.push_str("Z "),
            }
        }
        d.trim_end().to_string()
    }
}

fn rgb_hex(rgb: [f64; 3]) -> String {
    let c = Rgba8::from_rgb_f64(rgb, 1.0);
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}

impl Device for SvgDevice {
    fn save(&mut self) {
        self.clip_groups_stack.push(self.open_clips_here);
        self.open_clips_here = 0;
    }

    fn restore(&mut self) {
        for _ in 0..self.open_clips_here {
            self.body.push_str("</g>\n");
        }
        self.open_clips_here = self.clip_groups_stack.pop().unwrap_or(0);
    }

    fn fill_path(&mut self, path: &Path, rule: FillRule, gs: &GraphicsState) {
        let total = gs.ctm.then(&self.page_matrix);
        let d = self.path_d(path, &total);
        let fill_rule = match rule {
            FillRule::NonZero => "nonzero",
            FillRule::EvenOdd => "evenodd",
        };
        let _ = writeln!(
            self.body,
            "<path d=\"{d}\" fill=\"{}\" fill-opacity=\"{:.3}\" fill-rule=\"{fill_rule}\"/>",
            rgb_hex(gs.fill.rgb()),
            gs.fill_alpha.clamp(0.0, 1.0)
        );
    }

    fn stroke_path(&mut self, path: &Path, gs: &GraphicsState) {
        let total = gs.ctm.then(&self.page_matrix);
        let d = self.path_d(path, &total);
        let scale = max_scale(&total);
        let sw = if gs.line_width == 0.0 { 1.0 } else { gs.line_width * scale };
        let cap = match LineCap::from_pdf(gs.line_cap) {
            LineCap::Butt => "butt",
            LineCap::Round => "round",
            LineCap::Square => "square",
        };
        let join = match LineJoin::from_pdf(gs.line_join) {
            LineJoin::Miter => "miter",
            LineJoin::Round => "round",
            LineJoin::Bevel => "bevel",
        };
        let dash_attr = if gs.dash.0.is_empty() {
            String::new()
        } else {
            let list: Vec<String> = gs.dash.0.iter().map(|v| format!("{:.2}", v * scale)).collect();
            format!(" stroke-dasharray=\"{}\" stroke-dashoffset=\"{:.2}\"", list.join(","), gs.dash.1 * scale)
        };
        let _ = writeln!(
            self.body,
            "<path d=\"{d}\" fill=\"none\" stroke=\"{}\" stroke-opacity=\"{:.3}\" stroke-width=\"{sw:.2}\" stroke-linecap=\"{cap}\" stroke-linejoin=\"{join}\" stroke-miterlimit=\"{:.2}\"{dash_attr}/>",
            rgb_hex(gs.stroke.rgb()),
            gs.stroke_alpha.clamp(0.0, 1.0),
            gs.miter_limit
        );
    }

    fn clip_path(&mut self, path: &Path, rule: FillRule, gs: &GraphicsState) {
        let total = gs.ctm.then(&self.page_matrix);
        let d = self.path_d(path, &total);
        let clip_rule = match rule {
            FillRule::NonZero => "nonzero",
            FillRule::EvenOdd => "evenodd",
        };
        self.next_clip_id += 1;
        let cid = format!("clip-{}", self.next_clip_id);
        let _ = writeln!(
            self.defs,
            "<clipPath id=\"{cid}\"><path d=\"{d}\" clip-rule=\"{clip_rule}\"/></clipPath>"
        );
        let _ = writeln!(self.body, "<g clip-path=\"url(#{cid})\">");
        self.open_clips_here += 1;
    }
}

// ----------------------------------------------------------------- TestDevice

#[derive(Debug, Clone, PartialEq)]
pub enum DrawCall {
    Save,
    Restore,
    Fill { rule: FillRule, color: Rgba8, segment_count: usize },
    Stroke { color: Rgba8, line_width: f64, cap: LineCap, join: LineJoin, segment_count: usize },
    Clip { rule: FillRule, segment_count: usize },
}

/// Lightweight recording device for unit tests that assert draw call sequences
/// without rasterizing pixels.
#[derive(Debug, Clone, Default)]
pub struct TestDevice {
    pub calls: Vec<DrawCall>,
}

impl Device for TestDevice {
    fn save(&mut self) {
        self.calls.push(DrawCall::Save);
    }

    fn restore(&mut self) {
        self.calls.push(DrawCall::Restore);
    }

    fn fill_path(&mut self, path: &Path, rule: FillRule, gs: &GraphicsState) {
        self.calls.push(DrawCall::Fill {
            rule,
            color: Rgba8::from_rgb_f64(gs.fill.rgb(), gs.fill_alpha),
            segment_count: path.segments.len(),
        });
    }

    fn stroke_path(&mut self, path: &Path, gs: &GraphicsState) {
        self.calls.push(DrawCall::Stroke {
            color: Rgba8::from_rgb_f64(gs.stroke.rgb(), gs.stroke_alpha),
            line_width: gs.line_width,
            cap: LineCap::from_pdf(gs.line_cap),
            join: LineJoin::from_pdf(gs.line_join),
            segment_count: path.segments.len(),
        });
    }

    fn clip_path(&mut self, path: &Path, rule: FillRule, _gs: &GraphicsState) {
        self.calls.push(DrawCall::Clip { rule, segment_count: path.segments.len() });
    }
}
