//! Chapters 1 and 6: concrete `pdf_core::interp::Device` implementations.
//!
//! - `RasterDevice`: renders PDF geometry to a `Pixmap` (with clipping and alpha).
//! - `SvgDevice`: emits clean standalone SVG for visual debugging and inspection.
//! - `TestDevice`: captures normalized draw calls for deterministic unit tests.

use crate::blend::BlendMode;
use crate::clip::{ClipMask, ClipStack};
use crate::color_mgmt::ColorContext;
use crate::geom::{flatten_path, max_scale, transform_point, Point, DEFAULT_TOLERANCE};
use crate::image_decode::decode_image;
use crate::image_draw::draw_decoded_image;
use crate::pattern::paint_pattern_mask;
use crate::pixmap::{Pixmap, Rgba8};
use crate::rasterize::{fill_subpaths_paint, rasterize_mask, CoverageMask};
use crate::shading::render_shading;
use crate::stroke::{stroke_to_subpaths, LineCap, LineJoin, StrokeStyle};
use crate::text::{GlyphDrawResult, TextContext};
use crate::transparency::{
    parse_transparency_group, render_soft_mask, ActiveLayer, GroupFrame, SoftMask, MAX_GROUP_DEPTH,
};
use pdf_core::content::Matrix;
use pdf_core::document::Document;
use pdf_core::interp::{Device, FillRule, GraphicsState, ImageSource, Path, Segment, ShownGlyph};
use pdf_core::object::{Dictionary, ObjRef, Object};
use pdf_core::paint::Shading;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::rc::Rc;

/// Counters recorded during a render pass (useful for diagnostics and tests).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderStats {
    pub paths_filled: usize,
    pub paths_stroked: usize,
    pub clips_applied: usize,
    pub forms_entered: usize,
    pub glyphs_seen: usize,
    pub glyphs_drawn: usize,
    pub type3_glyphs: usize,
    pub glyph_cache_hits: usize,
    pub glyph_cache_misses: usize,
    pub substitute_fonts_used: usize,
    pub images_seen: usize,
    pub images_drawn: usize,
    pub images_failed: usize,
    pub shadings_seen: usize,
    pub shadings_drawn: usize,
    pub patterns_drawn: usize,
    pub groups_entered: usize,
    pub soft_masks_applied: usize,
    pub annotations_drawn: usize,
}

/// CPU 2D rasterizing device (Parts I–VIII: paths, color management, overprint,
/// images, text/glyph outlines, shadings, tiling patterns, transparency groups,
/// blend modes, soft masks, and annotations).
pub struct RasterDevice<'a> {
    doc: &'a Document,
    pub pixmap: Pixmap,
    page_matrix: Matrix,
    clips: ClipStack,
    pub colors: ColorContext,
    pub text: TextContext,
    pub tolerance: f64,
    pub stats: RenderStats,
    /// Stack of enclosing content stream initial CTMs (ISO 32000-2 §8.7.2):
    /// page root is `Matrix::IDENTITY`; each Form XObject pushes its initial CTM.
    parent_ctm_stack: Vec<Matrix>,
    /// Current tiling/shading pattern nesting depth.
    pattern_depth: usize,
    /// Active transparency layer accumulators for the current `pixmap`.
    active_layer: ActiveLayer,
    /// Stack of parent surfaces saved when entering transparency group XObjects.
    group_stack: Vec<GroupFrame>,
    /// Tracks whether each `begin_form` pushed a transparency group frame.
    group_entered_stack: Vec<bool>,
    /// Cached graphics-state soft masks keyed by `(gs.soft_mask_id, group_depth)`.
    smask_cache: HashMap<(u64, usize), Option<Rc<SoftMask>>>,
    /// Soft-mask recursion depth guard.
    smask_depth: usize,
}

impl<'a> RasterDevice<'a> {
    pub fn new(doc: &'a Document, pixmap: Pixmap, page_matrix: Matrix) -> RasterDevice<'a> {
        RasterDevice {
            doc,
            pixmap,
            page_matrix,
            clips: ClipStack::new(),
            colors: ColorContext::default(),
            text: TextContext::default(),
            tolerance: DEFAULT_TOLERANCE,
            stats: RenderStats::default(),
            parent_ctm_stack: vec![Matrix::IDENTITY],
            pattern_depth: 0,
            active_layer: ActiveLayer::page_root(),
            group_stack: Vec::new(),
            group_entered_stack: Vec::new(),
            smask_cache: HashMap::new(),
            smask_depth: 0,
        }
    }

    /// Construct a nested `RasterDevice` for re-entrant tiling pattern cell rendering.
    pub(crate) fn new_nested(
        doc: &'a Document,
        pixmap: Pixmap,
        page_matrix: Matrix,
        default_bpc: bool,
        overprint_preview: bool,
        tolerance: f64,
        pattern_depth: usize,
    ) -> RasterDevice<'a> {
        RasterDevice {
            doc,
            pixmap,
            page_matrix,
            clips: ClipStack::new(),
            colors: ColorContext::new(default_bpc, overprint_preview),
            text: TextContext::default(),
            tolerance,
            stats: RenderStats::default(),
            parent_ctm_stack: vec![Matrix::IDENTITY],
            pattern_depth,
            active_layer: ActiveLayer::page_root(),
            group_stack: Vec::new(),
            group_entered_stack: Vec::new(),
            smask_cache: HashMap::new(),
            smask_depth: 0,
        }
    }

    /// Construct a nested `RasterDevice` for evaluating a graphics-state `/SMask /G`
    /// transparency group (spot colorants disabled per ISO 32000-2 §11.6.5.1).
    pub(crate) fn new_for_smask(
        doc: &'a Document,
        pixmap: Pixmap,
        page_matrix: Matrix,
        default_bpc: bool,
        tolerance: f64,
        smask_depth: usize,
    ) -> RasterDevice<'a> {
        RasterDevice {
            doc,
            pixmap,
            page_matrix,
            clips: ClipStack::new(),
            colors: ColorContext::new(default_bpc, false),
            text: TextContext::default(),
            tolerance,
            stats: RenderStats::default(),
            parent_ctm_stack: vec![Matrix::IDENTITY],
            pattern_depth: 0,
            active_layer: ActiveLayer::page_root(),
            group_stack: Vec::new(),
            group_entered_stack: Vec::new(),
            smask_cache: HashMap::new(),
            smask_depth,
        }
    }

    /// Resolve and cache the active graphics-state `/SMask` for the current layer.
    fn resolve_active_smask(&mut self, gs: &GraphicsState) -> Option<Rc<SoftMask>> {
        let smask_obj = gs.soft_mask.as_ref()?;
        if gs.soft_mask_id == 0 {
            return None;
        }
        let key = (gs.soft_mask_id, self.group_stack.len());
        if let Some(cached) = self.smask_cache.get(&key) {
            return cached.clone();
        }
        let evaluated = render_soft_mask(
            self.doc,
            smask_obj,
            gs,
            &self.page_matrix,
            self.pixmap.width(),
            self.pixmap.height(),
            &mut self.colors,
            self.tolerance,
            self.smask_depth,
        );
        if evaluated.is_some() {
            self.stats.soft_masks_applied += 1;
        }
        self.smask_cache.insert(key, evaluated.clone());
        evaluated
    }

    pub(crate) fn push_clip_mask(&mut self, mask: CoverageMask) {
        self.clips.save();
        self.clips.intersect(mask);
    }

    pub(crate) fn pop_clip_mask(&mut self) {
        self.clips.restore();
    }

    #[inline]
    fn current_parent_ctm(&self) -> Matrix {
        self.parent_ctm_stack.last().copied().unwrap_or(Matrix::IDENTITY)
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

    /// Copy glyph cache counters from `TextContext` into `stats` before finishing.
    pub fn finalize_stats(&mut self) {
        self.stats.glyph_cache_hits = self.text.cache_hits;
        self.stats.glyph_cache_misses = self.text.cache_misses;
        self.stats.substitute_fonts_used = self.text.substitute_fonts_used;
    }

    fn fill_subpaths_with_color(
        &mut self,
        subs: &[crate::geom::Subpath],
        rule: FillRule,
        color: &pdf_core::interp::Color,
        alpha: f64,
        overprint: bool,
        gs: &GraphicsState,
    ) {
        let mode = BlendMode::from_pdf(&gs.blend_mode);
        let smask = self.resolve_active_smask(gs);
        let use_trans = mode != BlendMode::Normal || smask.is_some() || self.active_layer.needs_tracking();

        if color.pattern.is_some() {
            let bounds = self.clips.current().bounds(self.pixmap.width(), self.pixmap.height());
            let mask = rasterize_mask(subs, rule, self.pixmap.width(), self.pixmap.height(), bounds);
            if mask.is_empty() {
                return;
            }
            let parent = self.current_parent_ctm();
            if !use_trans {
                if paint_pattern_mask(
                    self.doc,
                    &mut self.pixmap,
                    mask,
                    color,
                    alpha,
                    gs,
                    &parent,
                    &self.page_matrix,
                    self.clips.current(),
                    &mut self.colors,
                    self.tolerance,
                    self.pattern_depth,
                ) {
                    self.stats.patterns_drawn += 1;
                }
            } else {
                let (bx0, by0, bw, bh) = (mask.x0, mask.y0, mask.width, mask.height);
                if let Ok(mut elem_pm) = Pixmap::new(bw, bh, Rgba8::TRANSPARENT) {
                    let shift = Matrix::translate(-(bx0 as f64), -(by0 as f64));
                    let shifted_page = self.page_matrix.then(&shift);
                    let shifted_mask = CoverageMask {
                        x0: 0,
                        y0: 0,
                        width: bw,
                        height: bh,
                        alpha: mask.alpha,
                    };
                    if paint_pattern_mask(
                        self.doc,
                        &mut elem_pm,
                        shifted_mask,
                        color,
                        1.0,
                        gs,
                        &parent,
                        &shifted_page,
                        &ClipMask::Unclipped,
                        &mut self.colors,
                        self.tolerance,
                        self.pattern_depth,
                    ) {
                        self.stats.patterns_drawn += 1;
                        self.active_layer.composite_element_pixmap(
                            &mut self.pixmap,
                            bx0,
                            by0,
                            &elem_pm,
                            None,
                            alpha as f32,
                            mode,
                            smask.as_deref(),
                            gs.alpha_is_shape,
                            self.clips.current(),
                        );
                    }
                }
            }
            return;
        }
        let paint = self.colors.resolve_paint(color, alpha, overprint, gs);
        if use_trans {
            self.active_layer.fill_subpaths_transparent(
                &mut self.pixmap,
                subs,
                rule,
                paint,
                alpha,
                mode,
                smask.as_deref(),
                gs.alpha_is_shape,
                self.clips.current(),
            );
        } else {
            fill_subpaths_paint(&mut self.pixmap, subs, rule, paint, self.clips.current());
        }
    }
}

impl Device for RasterDevice<'_> {
    fn save(&mut self) {
        self.clips.save();
    }

    fn restore(&mut self) {
        self.clips.restore();
    }

    fn fill_path(&mut self, path: &Path, rule: FillRule, gs: &GraphicsState) {
        self.stats.paths_filled += 1;
        let total = self.total_ctm(gs);
        let tol = self.effective_tolerance(gs);
        let subs = flatten_path(path, &total, tol);
        self.fill_subpaths_with_color(&subs, rule, &gs.fill, gs.fill_alpha, gs.fill_overprint, gs);
    }

    fn stroke_path(&mut self, path: &Path, gs: &GraphicsState) {
        self.stats.paths_stroked += 1;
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
        self.fill_subpaths_with_color(
            &outline,
            FillRule::NonZero,
            &gs.stroke,
            gs.stroke_alpha,
            gs.stroke_overprint,
            gs,
        );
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

    fn show_glyph(&mut self, g: &ShownGlyph, gs: &GraphicsState) {
        self.stats.glyphs_seen += 1;
        let tol = self.effective_tolerance(gs);
        let mode = BlendMode::from_pdf(&gs.blend_mode);
        let smask = self.resolve_active_smask(gs);
        let fill_paint = self.colors.resolve_paint(&gs.fill, gs.fill_alpha, gs.fill_overprint, gs);
        let stroke_paint = self.colors.resolve_paint(&gs.stroke, gs.stroke_alpha, gs.stroke_overprint, gs);
        match self.text.draw_glyph_with_transparency(
            g,
            gs,
            &self.page_matrix,
            tol,
            fill_paint,
            stroke_paint,
            &mut self.pixmap,
            self.clips.current(),
            &mut self.active_layer,
            mode,
            smask.as_deref(),
        ) {
            GlyphDrawResult::Drawn | GlyphDrawResult::Fallback => {
                self.stats.glyphs_drawn += 1;
            }
            GlyphDrawResult::Type3 => {
                self.stats.type3_glyphs += 1;
            }
            GlyphDrawResult::NeedsPattern { fill_subpaths, stroke_subpaths } => {
                self.stats.glyphs_drawn += 1;
                if let Some(subs) = fill_subpaths {
                    self.fill_subpaths_with_color(&subs, FillRule::NonZero, &gs.fill, gs.fill_alpha, gs.fill_overprint, gs);
                }
                if let Some(subs) = stroke_subpaths {
                    self.fill_subpaths_with_color(&subs, FillRule::NonZero, &gs.stroke, gs.stroke_alpha, gs.stroke_overprint, gs);
                }
            }
            GlyphDrawResult::Invisible | GlyphDrawResult::Skipped => {}
        }
    }

    fn end_text(&mut self, clip: bool) {
        if clip {
            let bounds = self.clips.current().bounds(self.pixmap.width(), self.pixmap.height());
            let mask = self.text.finish_text_clip(self.pixmap.width(), self.pixmap.height(), bounds);
            self.clips.intersect(mask);
            self.stats.clips_applied += 1;
        } else {
            self.text.pending_clip.clear();
        }
    }

    fn draw_image(&mut self, doc: &Document, image: &ImageSource, resources: &Dictionary, gs: &GraphicsState) {
        self.stats.images_seen += 1;
        match decode_image(doc, image, resources, gs, &mut self.colors) {
            Ok(decoded) => {
                self.stats.images_drawn += 1;
                let total = self.total_ctm(gs);
                let mode = BlendMode::from_pdf(&gs.blend_mode);
                let smask = self.resolve_active_smask(gs);
                let use_trans = mode != BlendMode::Normal || smask.is_some() || self.active_layer.needs_tracking();
                if !use_trans {
                    draw_decoded_image(&mut self.pixmap, &decoded, &total, gs.fill_alpha, self.clips.current());
                } else {
                    let corners = [
                        transform_point(&total, Point::new(0.0, 0.0)),
                        transform_point(&total, Point::new(1.0, 0.0)),
                        transform_point(&total, Point::new(1.0, 1.0)),
                        transform_point(&total, Point::new(0.0, 1.0)),
                    ];
                    if !corners.iter().all(|p| p.is_finite()) {
                        return;
                    }
                    let pw = self.pixmap.width();
                    let ph = self.pixmap.height();
                    let mut x0 = corners.iter().map(|p| p.x).fold(f64::INFINITY, f64::min).floor().max(0.0) as u32;
                    let mut y0 = corners.iter().map(|p| p.y).fold(f64::INFINITY, f64::min).floor().max(0.0) as u32;
                    let mut x1 = corners.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max).ceil().clamp(0.0, pw as f64) as u32;
                    let mut y1 = corners.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max).ceil().clamp(0.0, ph as f64) as u32;
                    if let Some((cx0, cy0, cx1, cy1)) = self.clips.current().bounds(pw, ph) {
                        x0 = x0.max(cx0);
                        y0 = y0.max(cy0);
                        x1 = x1.min(cx1);
                        y1 = y1.min(cy1);
                    }
                    if x0 >= x1 || y0 >= y1 {
                        return;
                    }
                    let (bw, bh) = (x1 - x0, y1 - y0);
                    if let Ok(mut elem_pm) = Pixmap::new(bw, bh, Rgba8::TRANSPARENT) {
                        let shifted = total.then(&Matrix::translate(-(x0 as f64), -(y0 as f64)));
                        draw_decoded_image(&mut elem_pm, &decoded, &shifted, 1.0, &ClipMask::Unclipped);
                        self.active_layer.composite_element_pixmap(
                            &mut self.pixmap,
                            x0,
                            y0,
                            &elem_pm,
                            None,
                            gs.fill_alpha as f32,
                            mode,
                            smask.as_deref(),
                            gs.alpha_is_shape,
                            self.clips.current(),
                        );
                    }
                }
            }
            Err(_) => {
                self.stats.images_failed += 1;
            }
        }
    }

    fn shade(&mut self, doc: &Document, shading_obj: &Object, gs: &GraphicsState) {
        self.stats.shadings_seen += 1;
        if let Ok(shading) = Shading::load(doc, shading_obj) {
            let total = self.total_ctm(gs);
            let mode = BlendMode::from_pdf(&gs.blend_mode);
            let smask = self.resolve_active_smask(gs);
            let use_trans = mode != BlendMode::Normal || smask.is_some() || self.active_layer.needs_tracking();
            if !use_trans {
                render_shading(
                    &mut self.pixmap,
                    &shading,
                    &total,
                    gs.fill_alpha,
                    false,
                    self.clips.current(),
                    &mut self.colors,
                    gs,
                );
            } else if let Some((x0, y0, x1, y1)) = self.clips.current().bounds(self.pixmap.width(), self.pixmap.height()) {
                if x0 < x1 && y0 < y1 {
                    let (bw, bh) = (x1 - x0, y1 - y0);
                    if let Ok(mut elem_pm) = Pixmap::new(bw, bh, Rgba8::TRANSPARENT) {
                        let shifted = total.then(&Matrix::translate(-(x0 as f64), -(y0 as f64)));
                        let shifted_clip = self.clips.current().shifted_to(x0, y0, bw, bh);
                        render_shading(
                            &mut elem_pm,
                            &shading,
                            &shifted,
                            1.0,
                            false,
                            &shifted_clip,
                            &mut self.colors,
                            gs,
                        );
                        self.active_layer.composite_element_pixmap(
                            &mut self.pixmap,
                            x0,
                            y0,
                            &elem_pm,
                            None,
                            gs.fill_alpha as f32,
                            mode,
                            smask.as_deref(),
                            gs.alpha_is_shape,
                            self.clips.current(),
                        );
                    }
                }
            }
            self.stats.shadings_drawn += 1;
        }
    }

    fn begin_form(&mut self, _id: Option<ObjRef>, form: &Dictionary, gs: &GraphicsState) {
        self.stats.forms_entered += 1;
        self.parent_ctm_stack.push(gs.ctm);

        let Some(attrs) = parse_transparency_group(self.doc, form) else {
            self.group_entered_stack.push(false);
            return;
        };
        if self.group_stack.len() >= MAX_GROUP_DEPTH {
            self.group_entered_stack.push(false);
            return;
        }
        let pw = self.pixmap.width();
        let ph = self.pixmap.height();
        let Some((gx0, gy0, gx1, gy1)) = self.clips.current().bounds(pw, ph) else {
            self.group_entered_stack.push(false);
            return;
        };
        if gx0 >= gx1 || gy0 >= gy1 {
            self.group_entered_stack.push(false);
            return;
        }
        let (gw, gh) = (gx1 - gx0, gy1 - gy0);

        // Evaluate outer soft mask in the parent's coordinate space before shifting.
        let outer_smask = self.resolve_active_smask(gs);

        // Build the group canvas and optional initial backdrop (ISO 32000-2 §11.4.5–11.4.6).
        let (canvas, initial_backdrop) = if attrs.isolated {
            let Ok(c) = Pixmap::new(gw, gh, Rgba8::TRANSPARENT) else {
                self.group_entered_stack.push(false);
                return;
            };
            (c, None)
        } else {
            // ISO 32000-2 §11.4.6 Note 6: a non-isolated group inside a knockout group
            // inherits the outer knockout group's initial backdrop rather than its immediate backdrop.
            let bg_res = if self.active_layer.knockout {
                match &self.active_layer.initial_backdrop {
                    Some(outer_bg) => outer_bg.copy_region(gx0, gy0, gw, gh),
                    None => Pixmap::new(gw, gh, Rgba8::TRANSPARENT),
                }
            } else {
                self.pixmap.copy_region(gx0, gy0, gw, gh)
            };
            let Ok(bg) = bg_res else {
                self.group_entered_stack.push(false);
                return;
            };
            (bg.clone(), Some(bg))
        };

        let new_layer = ActiveLayer::for_group(
            gw,
            gh,
            attrs.isolated,
            attrs.knockout,
            self.active_layer.knockout,
            initial_backdrop,
        );
        let shifted_clip = self.clips.current().shifted_to(gx0, gy0, gw, gh);
        let shifted_page_matrix = self.page_matrix.then(&Matrix::translate(-(gx0 as f64), -(gy0 as f64)));

        let parent_pixmap = std::mem::replace(&mut self.pixmap, canvas);
        let parent_page_matrix = std::mem::replace(&mut self.page_matrix, shifted_page_matrix);
        let parent_clip = self.clips.replace_current(shifted_clip);
        let parent_layer = std::mem::replace(&mut self.active_layer, new_layer);

        self.group_stack.push(GroupFrame {
            parent_pixmap,
            parent_page_matrix,
            parent_clip,
            parent_layer,
            origin_x: gx0,
            origin_y: gy0,
            blend_mode: BlendMode::from_pdf(&gs.blend_mode),
            alpha: gs.fill_alpha.clamp(0.0, 1.0) as f32,
            alpha_is_shape: gs.alpha_is_shape,
            soft_mask: outer_smask,
        });
        self.group_entered_stack.push(true);
        self.stats.groups_entered += 1;
    }

    fn end_form(&mut self) {
        if self.parent_ctm_stack.len() > 1 {
            self.parent_ctm_stack.pop();
        }
        if self.group_entered_stack.pop() == Some(true) {
            if let Some(frame) = self.group_stack.pop() {
                let group_canvas = std::mem::replace(&mut self.pixmap, frame.parent_pixmap);
                self.page_matrix = frame.parent_page_matrix;
                self.clips.restore_current(frame.parent_clip);
                let group_layer = std::mem::replace(&mut self.active_layer, frame.parent_layer);

                let (group_pm, group_shape) = group_layer.finish_group(group_canvas);
                self.active_layer.composite_element_pixmap(
                    &mut self.pixmap,
                    frame.origin_x,
                    frame.origin_y,
                    &group_pm,
                    group_shape.as_deref(),
                    frame.alpha,
                    frame.blend_mode,
                    frame.soft_mask.as_deref(),
                    frame.alpha_is_shape,
                    self.clips.current(),
                );
                let depth = self.group_stack.len();
                self.smask_cache.retain(|&(_, d), _| d <= depth);
            }
        }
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
