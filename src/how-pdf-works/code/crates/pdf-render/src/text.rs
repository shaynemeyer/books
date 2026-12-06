//! Chapter 12: subpixel glyph positioning, bounded glyph coverage caching,
//! optional hinting, and all 8 PDF text rendering modes (`Tr 0..7`,
//! ISO 32000-2 §9.3.6, Table 104).

use crate::blend::BlendMode;
use crate::clip::ClipMask;
use crate::color_mgmt::Paint;
use crate::font::{fallback_notdef_path, FontResolver, HintMode, LoadedFont, SystemFontResolver};
use crate::geom::{flatten_path, max_scale, Subpath};
use crate::pixmap::Pixmap;
use crate::rasterize::{rasterize_mask, CoverageMask};
use crate::stroke::{stroke_to_subpaths, LineCap, LineJoin, StrokeStyle};
use crate::transparency::{ActiveLayer, SoftMask};
use pdf_core::content::Matrix;
use pdf_core::fonts::{Font as PdfFont, FontKind};
use pdf_core::interp::{FillRule, GraphicsState, Path, ShownGlyph};
use pdf_core::paint::invert;
use std::collections::HashMap;
use std::rc::Rc;

/// Maximum cached glyph bitmaps before clearing (DoS guard for hostile PDFs).
pub const MAX_CACHED_GLYPHS: usize = 4096;
/// Maximum cached alpha bytes across all cached glyphs (16 MiB).
pub const MAX_CACHE_BYTES: usize = 16 * 1024 * 1024;
/// Maximum glyph ppem to cache as a bitmap; larger display glyphs rasterize directly.
pub const MAX_CACHE_PPEM: f64 = 128.0;
/// Subpixel quantization bins per pixel along X and Y (quarter-pixel phases).
pub const SUBPIXEL_BINS: u8 = 4;

/// Cache key identifying a rasterized glyph bitmap at a specific transform and
/// quarter-pixel subpixel phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct GlyphCacheKey {
    font_id: u64,
    gid: u32,
    /// Linear 2x2 transform `[a, b, c, d]` quantized to 1/16 px units.
    mat: [i32; 4],
    /// Subpixel X phase in `0..SUBPIXEL_BINS`.
    sub_x: u8,
    /// Subpixel Y phase in `0..SUBPIXEL_BINS`.
    sub_y: u8,
    hint_mode: HintMode,
}

/// Tight-bounded coverage mask relative to the integer pixel origin `(ix, iy)`.
#[derive(Debug, Clone)]
pub struct CachedGlyph {
    pub offset_x: i32,
    pub offset_y: i32,
    pub width: u32,
    pub height: u32,
    pub alpha: Vec<u8>,
}

/// Result of preparing a single glyph for rendering (filled, stroked, or clipped).
pub struct PreparedGlyph {
    /// Device-space flattened subpaths (for direct fill, pattern fill, or text clipping).
    pub device_subpaths: Vec<Subpath>,
    /// Optional cached bitmap relative to `(origin_x, origin_y)` for fast solid fills.
    pub cached_mask: Option<(i32, i32, Rc<CachedGlyph>)>,
    /// Unscaled path in font units + transform to user space (for stroked modes 1, 2, 5, 6).
    pub user_path_and_scale: Option<(Path, Matrix)>,
}

/// Stateful font + glyph cache owned by `RasterDevice`.
pub struct TextContext {
    resolver: Box<dyn FontResolver>,
    fonts: HashMap<u64, Option<Rc<LoadedFont>>>,
    glyph_cache: HashMap<GlyphCacheKey, Rc<CachedGlyph>>,
    cache_bytes: usize,
    pub hint_mode: HintMode,
    /// Accumulated device-space glyph subpaths for `Tr 4..7` inside the current `BT..ET`.
    pub pending_clip: Vec<Subpath>,
    pub cache_hits: usize,
    pub cache_misses: usize,
    pub substitute_fonts_used: usize,
}

impl Default for TextContext {
    fn default() -> Self {
        Self::new(Box::new(SystemFontResolver::new()), HintMode::None)
    }
}

impl TextContext {
    pub fn new(resolver: Box<dyn FontResolver>, hint_mode: HintMode) -> TextContext {
        TextContext {
            resolver,
            fonts: HashMap::new(),
            glyph_cache: HashMap::new(),
            cache_bytes: 0,
            hint_mode,
            pending_clip: Vec::new(),
            cache_hits: 0,
            cache_misses: 0,
            substitute_fonts_used: 0,
        }
    }

    /// Resolve and cache the `LoadedFont` for a PDF font.
    pub fn load_font(&mut self, pdf_font: &PdfFont) -> Option<Rc<LoadedFont>> {
        if let Some(entry) = self.fonts.get(&pdf_font.cache_id) {
            return entry.clone();
        }
        let loaded = LoadedFont::load(pdf_font, self.resolver.as_ref()).map(Rc::new);
        if loaded.as_ref().is_some_and(|f| f.is_substitute) {
            self.substitute_fonts_used += 1;
        }
        self.fonts.insert(pdf_font.cache_id, loaded.clone());
        loaded
    }

    /// Quantize a floating-point pixel origin `(ox, oy)` into `(ix, iy, sub_x, sub_y)`
    /// where `ix = floor(ox + 0.5 / BINS)` and `sub_x in 0..SUBPIXEL_BINS`.
    #[inline]
    pub fn quantize_subpixel(ox: f64, oy: f64) -> (i32, i32, u8, u8) {
        let bins = SUBPIXEL_BINS as f64;
        let qx = (ox * bins).round() as i64;
        let qy = (oy * bins).round() as i64;
        let ix = qx.div_euclid(SUBPIXEL_BINS as i64) as i32;
        let iy = qy.div_euclid(SUBPIXEL_BINS as i64) as i32;
        let sx = qx.rem_euclid(SUBPIXEL_BINS as i64) as u8;
        let sy = qy.rem_euclid(SUBPIXEL_BINS as i64) as u8;
        (ix, iy, sx, sy)
    }

    /// Build the transform from font units to device pixels for a glyph, including
    /// metrics-matched horizontal scaling when a Standard 14 substitute is active.
    fn glyph_device_matrix(
        &self,
        face: &LoadedFont,
        gid: skrifa::GlyphId,
        g: &ShownGlyph,
        page_matrix: &Matrix,
    ) -> (Matrix, Matrix) {
        // Horizontal width-matching ratio for substitute fonts (Chapter 13):
        // keeps unembedded Standard 14 lines aligned to the PDF's /Widths table.
        let mut h_stretch = 1.0;
        if face.is_substitute && g.glyph.width > 0.0 && g.glyph.text != " " {
            if let Some(native_1000) = face.advance_1000(gid) {
                let pdf_1000 = g.glyph.width * 1000.0;
                if native_1000 > 1.0 && pdf_1000 > 1.0 {
                    let ratio = pdf_1000 / native_1000;
                    if (ratio - 1.0).abs() > 0.015 {
                        h_stretch = ratio.clamp(0.5, 1.6);
                    }
                }
            }
        }
        let inv_upem = 1.0 / face.units_per_em;
        let font_to_em = Matrix([inv_upem * h_stretch, 0.0, 0.0, inv_upem, 0.0, 0.0]);
        let font_to_page = font_to_em.then(&g.trm);
        let font_to_dev = font_to_page.then(page_matrix);
        (font_to_page, font_to_dev)
    }

    /// Check whether this glyph matrix qualifies for hinted extraction at `ppem`.
    fn hinted_ppem(&self, font_to_dev: &Matrix, units_per_em: f64) -> Option<f32> {
        if self.hint_mode == HintMode::None {
            return None;
        }
        let [a, b, c, d, _, _] = font_to_dev.0;
        // Require axis-aligned upright text (no rotation or shear) and reasonable ppem.
        let sx = a * units_per_em;
        let sy = -d * units_per_em; // device Y points down
        if (b * units_per_em).abs() > 1e-2 || (c * units_per_em).abs() > 1e-2 {
            return None;
        }
        if sx <= 4.0 || sy <= 4.0 || sy > 72.0 {
            return None;
        }
        if (sx - sy).abs() / sy > 0.05 {
            return None;
        }
        Some(sy as f32)
    }

    /// Rasterize and cache a glyph coverage mask at `(sub_x, sub_y)` phase.
    fn get_or_rasterize_cached(
        &mut self,
        key: GlyphCacheKey,
        face: &LoadedFont,
        gid: skrifa::GlyphId,
        font_to_dev: &Matrix,
        tol: f64,
    ) -> Option<Rc<CachedGlyph>> {
        if let Some(hit) = self.glyph_cache.get(&key) {
            self.cache_hits += 1;
            return Some(Rc::clone(hit));
        }
        self.cache_misses += 1;

        let sub_ox = (key.sub_x as f64) / (SUBPIXEL_BINS as f64);
        let sub_oy = (key.sub_y as f64) / (SUBPIXEL_BINS as f64);

        let subpaths = if let Some(ppem) = self.hinted_ppem(font_to_dev, face.units_per_em) {
            let path = face.outline_scaled(gid, ppem, self.hint_mode)?;
            // Scaled outlines are in pixel units (Y-up); flip Y and shift by subpixel phase.
            let m = Matrix([1.0, 0.0, 0.0, -1.0, sub_ox, sub_oy]);
            flatten_path(&path, &m, tol)
        } else {
            let path = face.outline_unscaled(gid)?;
            let [a, b, c, d, _, _] = font_to_dev.0;
            let local_m = Matrix([a, b, c, d, sub_ox, sub_oy]);
            flatten_path(&path, &local_m, tol)
        };

        if subpaths.is_empty() {
            let empty = Rc::new(CachedGlyph { offset_x: 0, offset_y: 0, width: 0, height: 0, alpha: Vec::new() });
            self.insert_cache(key, Rc::clone(&empty));
            return Some(empty);
        }

        // Compute tight bounding box in local coordinates relative to (0, 0).
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for sp in &subpaths {
            if let Some((x0, y0, x1, y1)) = sp.bounds() {
                min_x = min_x.min(x0);
                min_y = min_y.min(y0);
                max_x = max_x.max(x1);
                max_y = max_y.max(y1);
            }
        }
        if !min_x.is_finite() {
            return None;
        }
        let ox = min_x.floor() as i32;
        let oy = min_y.floor() as i32;
        let w = (max_x.ceil() as i32 - ox).max(0) as u32;
        let h = (max_y.ceil() as i32 - oy).max(0) as u32;
        if w == 0 || h == 0 || w > 512 || h > 512 {
            return None;
        }

        // Shift subpaths into `[0..w, 0..h]` and rasterize with exact analytic coverage.
        let shifted: Vec<Subpath> = subpaths
            .into_iter()
            .map(|mut sp| {
                for p in &mut sp.points {
                    p.x -= ox as f64;
                    p.y -= oy as f64;
                }
                sp
            })
            .collect();
        let mask = rasterize_mask(&shifted, FillRule::NonZero, w, h, None);
        let entry = Rc::new(CachedGlyph {
            offset_x: ox + mask.x0 as i32,
            offset_y: oy + mask.y0 as i32,
            width: mask.width,
            height: mask.height,
            alpha: mask.alpha,
        });
        self.insert_cache(key, Rc::clone(&entry));
        Some(entry)
    }

    fn insert_cache(&mut self, key: GlyphCacheKey, entry: Rc<CachedGlyph>) {
        let sz = entry.alpha.len() + 64;
        if self.glyph_cache.len() >= MAX_CACHED_GLYPHS || self.cache_bytes + sz > MAX_CACHE_BYTES {
            self.glyph_cache.clear();
            self.cache_bytes = 0;
        }
        self.cache_bytes += sz;
        self.glyph_cache.insert(key, entry);
    }

    /// Paint a single `ShownGlyph` into `pixmap` for solid fills/strokes or
    /// return its device-space mask/subpaths when patterns or text clipping are active.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_glyph_solid(
        &mut self,
        g: &ShownGlyph,
        gs: &GraphicsState,
        page_matrix: &Matrix,
        tol: f64,
        fill_paint: Paint,
        stroke_paint: Paint,
        pixmap: &mut Pixmap,
        clip: &ClipMask,
    ) -> GlyphDrawResult {
        let mut root = ActiveLayer::page_root();
        self.draw_glyph_with_transparency(
            g,
            gs,
            page_matrix,
            tol,
            fill_paint,
            stroke_paint,
            pixmap,
            clip,
            &mut root,
            BlendMode::Normal,
            None,
        )
    }

    /// Paint a single `ShownGlyph` with full PDF transparency support (blend modes,
    /// soft masks, non-isolated groups, and knockout groups).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_glyph_with_transparency(
        &mut self,
        g: &ShownGlyph,
        gs: &GraphicsState,
        page_matrix: &Matrix,
        tol: f64,
        fill_paint: Paint,
        stroke_paint: Paint,
        pixmap: &mut Pixmap,
        clip: &ClipMask,
        layer: &mut ActiveLayer,
        blend_mode: BlendMode,
        soft_mask: Option<&SoftMask>,
    ) -> GlyphDrawResult {
        let use_trans = blend_mode != BlendMode::Normal || soft_mask.is_some() || layer.needs_tracking();
        // Type 3 glyphs are executed directly by pdf-core's Interpreter::type3_glyph.
        if g.font.kind == FontKind::Type3 {
            return GlyphDrawResult::Type3;
        }
        let mode = g.render_mode;
        if mode == 3 {
            return GlyphDrawResult::Invisible;
        }
        let do_fill = matches!(mode, 0 | 2 | 4 | 6);
        let do_stroke = matches!(mode, 1 | 2 | 5 | 6);
        let do_clip = matches!(mode, 4..=7);
        if !do_fill && !do_stroke && !do_clip {
            return GlyphDrawResult::Invisible;
        }

        // Load embedded or substitute font; if none exists, render a crisp .notdef fallback box.
        let Some(face) = self.load_font(&g.font) else {
            if g.glyph.text == " " {
                return GlyphDrawResult::Skipped;
            }
            let path = fallback_notdef_path(g.glyph.width * 1000.0);
            let font_to_page = Matrix([0.001, 0.0, 0.0, 0.001, 0.0, 0.0]).then(&g.trm);
            let font_to_dev = font_to_page.then(page_matrix);
            let subs = flatten_path(&path, &font_to_dev, tol);
            if do_fill {
                if use_trans {
                    layer.fill_subpaths_transparent(
                        pixmap,
                        &subs,
                        FillRule::NonZero,
                        fill_paint,
                        gs.fill_alpha,
                        blend_mode,
                        soft_mask,
                        gs.alpha_is_shape,
                        clip,
                    );
                } else {
                    crate::rasterize::fill_subpaths_paint(pixmap, &subs, FillRule::NonZero, fill_paint, clip);
                }
            }
            if do_clip {
                self.pending_clip.extend(subs);
            }
            return GlyphDrawResult::Fallback;
        };

        let Some(gid) = face.resolve_gid(&g.font, &g.glyph) else {
            return GlyphDrawResult::Skipped;
        };

        let (font_to_page, font_to_dev) = self.glyph_device_matrix(&face, gid, g, page_matrix);
        let ppem_est = max_scale(&font_to_dev) * face.units_per_em;
        if !ppem_est.is_finite() || ppem_est <= 1e-4 {
            return GlyphDrawResult::Skipped;
        }

        // Fast cached bitmap path for standard filled glyphs (mode 0 or 4 without pattern fill).
        let can_cache = do_fill && !do_stroke && !do_clip && ppem_est <= MAX_CACHE_PPEM && gs.fill.pattern.is_none();
        if can_cache {
            let [a, b, c, d, tx, ty] = font_to_dev.0;
            let (ix, iy, sub_x, sub_y) = Self::quantize_subpixel(tx, ty);
            let scale_q = face.units_per_em * 16.0;
            let key = GlyphCacheKey {
                font_id: g.font.cache_id,
                gid: gid.to_u32(),
                mat: [
                    (a * scale_q).round() as i32,
                    (b * scale_q).round() as i32,
                    (c * scale_q).round() as i32,
                    (d * scale_q).round() as i32,
                ],
                sub_x,
                sub_y,
                hint_mode: self.hint_mode,
            };
            if let Some(cached) = self.get_or_rasterize_cached(key, &face, gid, &font_to_dev, tol) {
                if use_trans {
                    blit_cached_glyph_transparent(
                        pixmap,
                        &cached,
                        ix,
                        iy,
                        fill_paint,
                        gs.fill_alpha,
                        blend_mode,
                        soft_mask,
                        gs.alpha_is_shape,
                        clip,
                        layer,
                    );
                } else {
                    blit_cached_glyph(pixmap, &cached, ix, iy, fill_paint, clip);
                }
                return GlyphDrawResult::Drawn;
            }
        }

        // General vector outline path (large display text, strokes, text clipping, or pattern fill).
        let dev_subs = if let Some(ppem) = self.hinted_ppem(&font_to_dev, face.units_per_em) {
            let Some(path) = face.outline_scaled(gid, ppem, self.hint_mode) else {
                return GlyphDrawResult::Skipped;
            };
            let m = Matrix([1.0, 0.0, 0.0, -1.0, font_to_dev.0[4], font_to_dev.0[5]]);
            flatten_path(&path, &m, tol)
        } else {
            let Some(path) = face.outline_unscaled(gid) else {
                return GlyphDrawResult::Skipped;
            };
            flatten_path(&path, &font_to_dev, tol)
        };

        if dev_subs.is_empty() {
            return GlyphDrawResult::Skipped;
        }

        if do_fill && gs.fill.pattern.is_none() {
            if use_trans {
                layer.fill_subpaths_transparent(
                    pixmap,
                    &dev_subs,
                    FillRule::NonZero,
                    fill_paint,
                    gs.fill_alpha,
                    blend_mode,
                    soft_mask,
                    gs.alpha_is_shape,
                    clip,
                );
            } else {
                crate::rasterize::fill_subpaths_paint(pixmap, &dev_subs, FillRule::NonZero, fill_paint, clip);
            }
        }

        if do_stroke && gs.stroke.pattern.is_none() {
            if let Some(outline_path) = face.outline_unscaled(gid) {
                // Stroking happens in PDF user space (where gs.line_width is defined),
                // then maps through gs.ctm * page_matrix (ISO 32000-2 §9.3.6).
                let total_ctm = gs.ctm.then(page_matrix);
                let font_to_user = invert(&gs.ctm)
                    .map(|inv| font_to_page.then(&inv))
                    .unwrap_or(font_to_page);
                let user_path = transform_path(&outline_path, &font_to_user);
                let style = StrokeStyle {
                    line_width: gs.line_width,
                    cap: LineCap::from_pdf(gs.line_cap),
                    join: LineJoin::from_pdf(gs.line_join),
                    miter_limit: gs.miter_limit,
                    dash_array: &gs.dash.0,
                    dash_phase: gs.dash.1,
                };
                let stroke_subs = stroke_to_subpaths(&user_path, &total_ctm, &style, tol);
                if use_trans {
                    layer.fill_subpaths_transparent(
                        pixmap,
                        &stroke_subs,
                        FillRule::NonZero,
                        stroke_paint,
                        gs.stroke_alpha,
                        blend_mode,
                        soft_mask,
                        gs.alpha_is_shape,
                        clip,
                    );
                } else {
                    crate::rasterize::fill_subpaths_paint(pixmap, &stroke_subs, FillRule::NonZero, stroke_paint, clip);
                }
            }
        }

        if do_clip {
            self.pending_clip.extend(dev_subs.clone());
        }

        // If fill or stroke uses a Pattern color space, return the subpaths so
        // RasterDevice can paint them with the active shading/tiling pattern.
        if (do_fill && gs.fill.pattern.is_some()) || (do_stroke && gs.stroke.pattern.is_some()) {
            let stroke_subs = if do_stroke && gs.stroke.pattern.is_some() {
                face.outline_unscaled(gid).map(|outline_path| {
                    let total_ctm = gs.ctm.then(page_matrix);
                    let font_to_user = invert(&gs.ctm)
                        .map(|inv| font_to_page.then(&inv))
                        .unwrap_or(font_to_page);
                    let user_path = transform_path(&outline_path, &font_to_user);
                    let style = StrokeStyle {
                        line_width: gs.line_width,
                        cap: LineCap::from_pdf(gs.line_cap),
                        join: LineJoin::from_pdf(gs.line_join),
                        miter_limit: gs.miter_limit,
                        dash_array: &gs.dash.0,
                        dash_phase: gs.dash.1,
                    };
                    stroke_to_subpaths(&user_path, &total_ctm, &style, tol)
                })
            } else {
                None
            };
            return GlyphDrawResult::NeedsPattern {
                fill_subpaths: if do_fill && gs.fill.pattern.is_some() { Some(dev_subs) } else { None },
                stroke_subpaths: stroke_subs,
            };
        }

        GlyphDrawResult::Drawn
    }

    /// Finalize accumulated `Tr 4..7` text clipping at `ET` (ISO 32000-2 §9.3.6).
    pub fn finish_text_clip(&mut self, view_w: u32, view_h: u32, clip_bounds: Option<(u32, u32, u32, u32)>) -> CoverageMask {
        let subs = std::mem::take(&mut self.pending_clip);
        if subs.is_empty() {
            return CoverageMask::empty();
        }
        rasterize_mask(&subs, FillRule::NonZero, view_w, view_h, clip_bounds)
    }
}

/// Outcome of `TextContext::draw_glyph_solid`.
pub enum GlyphDrawResult {
    Drawn,
    Fallback,
    Type3,
    Invisible,
    Skipped,
    NeedsPattern {
        fill_subpaths: Option<Vec<Subpath>>,
        stroke_subpaths: Option<Vec<Subpath>>,
    },
}

/// Transform all points of a `Path` by affine matrix `m`.
fn transform_path(path: &Path, m: &Matrix) -> Path {
    use pdf_core::interp::Segment;
    let mut out = Path::default();
    out.segments.reserve(path.segments.len());
    for &seg in &path.segments {
        out.segments.push(match seg {
            Segment::MoveTo(x, y) => {
                let (nx, ny) = m.apply(x, y);
                Segment::MoveTo(nx, ny)
            }
            Segment::LineTo(x, y) => {
                let (nx, ny) = m.apply(x, y);
                Segment::LineTo(nx, ny)
            }
            Segment::CurveTo(x1, y1, x2, y2, x3, y3) => {
                let (a, b) = m.apply(x1, y1);
                let (c, d) = m.apply(x2, y2);
                let (e, f) = m.apply(x3, y3);
                Segment::CurveTo(a, b, c, d, e, f)
            }
            Segment::Close => Segment::Close,
        });
    }
    out
}

/// Composite a cached glyph coverage bitmap into `pixmap` at integer origin `(ix, iy)`.
fn blit_cached_glyph(pixmap: &mut Pixmap, glyph: &CachedGlyph, ix: i32, iy: i32, paint: Paint, clip: &ClipMask) {
    if glyph.width == 0 || glyph.height == 0 || matches!(paint, Paint::None) || matches!(clip, ClipMask::Empty) {
        return;
    }
    if let Paint::Solid(c) = paint {
        if c.a == 0 {
            return;
        }
    }
    let pw = pixmap.width() as i32;
    let ph = pixmap.height() as i32;
    let gx0 = ix + glyph.offset_x;
    let gy0 = iy + glyph.offset_y;
    let gx1 = gx0 + glyph.width as i32;
    let gy1 = gy0 + glyph.height as i32;

    let x_start = gx0.max(0);
    let y_start = gy0.max(0);
    let x_end = gx1.min(pw);
    let y_end = gy1.min(ph);
    if x_start >= x_end || y_start >= y_end {
        return;
    }

    let gw = glyph.width as usize;
    for y in y_start..y_end {
        let ly = (y - gy0) as usize;
        let row_off = ly * gw;
        for x in x_start..x_end {
            let lx = (x - gx0) as usize;
            let mut cov = glyph.alpha[row_off + lx];
            if cov == 0 {
                continue;
            }
            if let Some(c) = clip.coverage_at(x as u32, y as u32) {
                if c == 0 {
                    continue;
                }
                if c < 255 {
                    cov = ((cov as u16 * c as u16 + 127) / 255) as u8;
                }
            }
            if cov > 0 {
                pixmap.blend_paint(x as u32, y as u32, paint, cov);
            }
        }
    }
}

/// Transparency-aware cached glyph blit (supports blend modes, soft masks,
/// non-isolated groups, and knockout groups while keeping the 4x4 subpixel cache).
#[allow(clippy::too_many_arguments)]
fn blit_cached_glyph_transparent(
    pixmap: &mut Pixmap,
    glyph: &CachedGlyph,
    ix: i32,
    iy: i32,
    paint: Paint,
    alpha: f64,
    blend_mode: BlendMode,
    soft_mask: Option<&SoftMask>,
    alpha_is_shape: bool,
    clip: &ClipMask,
    layer: &mut ActiveLayer,
) {
    if glyph.width == 0 || glyph.height == 0 || matches!(paint, Paint::None) || matches!(clip, ClipMask::Empty) {
        return;
    }
    let ca = alpha.clamp(0.0, 1.0) as f32;
    if ca <= 0.0 {
        return;
    }
    let pw = pixmap.width() as i32;
    let ph = pixmap.height() as i32;
    let gx0 = ix + glyph.offset_x;
    let gy0 = iy + glyph.offset_y;
    let gx1 = gx0 + glyph.width as i32;
    let gy1 = gy0 + glyph.height as i32;

    let x_start = gx0.max(0);
    let y_start = gy0.max(0);
    let x_end = gx1.min(pw);
    let y_end = gy1.min(ph);
    if x_start >= x_end || y_start >= y_end {
        return;
    }
    let gw = glyph.width as usize;
    match paint {
        Paint::None => {}
        Paint::Solid(src) => {
            let src_rgb = [src.r as f32 / 255.0, src.g as f32 / 255.0, src.b as f32 / 255.0];
            for y in y_start..y_end {
                let ly = (y - gy0) as usize;
                let row_off = ly * gw;
                for x in x_start..x_end {
                    let lx = (x - gx0) as usize;
                    let cov = glyph.alpha[row_off + lx];
                    if cov == 0 {
                        continue;
                    }
                    let ux = x as u32;
                    let uy = y as u32;
                    let clip_cov = clip.coverage_at(ux, uy).unwrap_or(255);
                    if clip_cov == 0 {
                        continue;
                    }
                    let m = soft_mask.map_or(1.0f32, |sm| sm.at(ux, uy) as f32 / 255.0);
                    if m <= 0.0 {
                        continue;
                    }
                    let geom_cov = (cov as f32 / 255.0) * (clip_cov as f32 / 255.0);
                    let (f_s, alpha_s) = if alpha_is_shape {
                        let s = geom_cov * ca * m;
                        (s, s)
                    } else {
                        (geom_cov, geom_cov * ca * m)
                    };
                    layer.composite_pixel(pixmap, ux, uy, src_rgb, f_s, alpha_s, blend_mode);
                }
            }
        }
        Paint::CmykOverprint { .. } | Paint::SpotOverprint(_) => {
            for y in y_start..y_end {
                let ly = (y - gy0) as usize;
                let row_off = ly * gw;
                for x in x_start..x_end {
                    let lx = (x - gx0) as usize;
                    let mut cov = glyph.alpha[row_off + lx];
                    if cov == 0 {
                        continue;
                    }
                    let ux = x as u32;
                    let uy = y as u32;
                    if let Some(c) = clip.coverage_at(ux, uy) {
                        if c == 0 {
                            continue;
                        }
                        if c < 255 {
                            cov = ((cov as u16 * c as u16 + 127) / 255) as u8;
                        }
                    }
                    if let Some(sm) = soft_mask {
                        let mv = sm.at(ux, uy);
                        if mv == 0 {
                            continue;
                        }
                        if mv < 255 {
                            cov = ((cov as u16 * mv as u16 + 127) / 255) as u8;
                        }
                    }
                    if cov > 0 {
                        pixmap.blend_paint(ux, uy, paint, cov);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subpixel_quantization_bins_correctly() {
        assert_eq!(TextContext::quantize_subpixel(10.0, 20.0), (10, 20, 0, 0));
        assert_eq!(TextContext::quantize_subpixel(10.24, 20.51), (10, 20, 1, 2));
        assert_eq!(TextContext::quantize_subpixel(10.95, 20.99), (11, 21, 0, 0));
        assert_eq!(TextContext::quantize_subpixel(-0.25, -0.75), (-1, -1, 3, 1));
    }
}
