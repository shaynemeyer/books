//! Chapter 15: PDF patterns — Type 1 Tiling Patterns (colored `PaintType 1`
//! and uncolored `PaintType 2`, ISO 32000-2 §8.7.3) and Type 2 Shading
//! Patterns (ISO 32000-2 §8.7.4).

use crate::clip::ClipMask;
use crate::color_mgmt::{ColorContext, PdfRenderingIntent};
use crate::device::RasterDevice;
use crate::geom::{transform_point, Point, Subpath};
use crate::pixmap::{Pixmap, Rgba8};
use crate::rasterize::{rasterize_mask, CoverageMask};
use crate::shading::render_shading;
use pdf_core::color::ColorSpace;
use pdf_core::content::Matrix;
use pdf_core::document::Document;
use pdf_core::interp::{Color, FillRule, GraphicsState, Interpreter};
use pdf_core::object::{Dictionary, Object};
use pdf_core::paint::{invert, Pattern};
use std::rc::Rc;

/// Maximum nested pattern recursion depth (guards against self-referencing patterns).
pub const MAX_PATTERN_DEPTH: usize = 8;
/// Maximum tiles stamped per single pattern fill (DoS guard for tiny XStep/YStep).
pub const MAX_PATTERN_TILES: usize = 4096;
/// Maximum offscreen cell width/height in pixels for the cached cell fast path.
const MAX_CACHED_CELL_DIM: u32 = 512;

/// Paint a target `CoverageMask` (from a filled path, stroked outline, or glyph)
/// using the pattern stored in `color.pattern`.
#[allow(clippy::too_many_arguments)]
pub fn paint_pattern_mask(
    doc: &Document,
    pixmap: &mut Pixmap,
    mask: CoverageMask,
    color: &Color,
    alpha: f64,
    gs: &GraphicsState,
    parent_ctm: &Matrix,
    page_matrix: &Matrix,
    clip: &ClipMask,
    colors: &mut ColorContext,
    tolerance: f64,
    depth: usize,
) -> bool {
    if depth >= MAX_PATTERN_DEPTH || mask.is_empty() || alpha <= 0.0 || matches!(clip, ClipMask::Empty) {
        return false;
    }
    let Some((_, pat_obj)) = &color.pattern else {
        return false;
    };
    let Ok(pattern) = Pattern::load(doc, pat_obj) else {
        return false;
    };

    // Intersect the shape's coverage mask with the current graphics clip.
    let shape_clip = clip.intersect(mask);
    if matches!(shape_clip, ClipMask::Empty) {
        return true;
    }

    // ISO 32000-2 §8.7.2: Pattern matrix maps pattern space to the parent
    // content stream's initial user space (page root or enclosing Form XObject),
    // NOT to the current `gs.ctm`!
    match pattern {
        Pattern::Shading { shading, matrix, ext_gstate, .. } => {
            let pat_to_dev = matrix.then(parent_ctm).then(page_matrix);
            let mut eff_gs = gs.clone();
            let mut eff_alpha = alpha;
            if let Some(egd) = &ext_gstate {
                if let Some(ca) = egd.get("ca").and_then(Object::as_f64) {
                    eff_alpha *= ca.clamp(0.0, 1.0);
                }
                if let Some(ri) = egd.get("RI").and_then(Object::as_name) {
                    eff_gs.rendering_intent = String::from_utf8_lossy(&ri.0).into_owned();
                }
            }
            render_shading(
                pixmap,
                &shading,
                &pat_to_dev,
                eff_alpha,
                true,
                &shape_clip,
                colors,
                &eff_gs,
            );
            true
        }
        Pattern::Tiling {
            paint_type,
            tiling_type: _,
            bbox,
            x_step,
            y_step,
            matrix,
            resources,
            data,
        } => {
            render_tiling_pattern(
                doc,
                pixmap,
                &shape_clip,
                paint_type,
                &bbox,
                x_step,
                y_step,
                &matrix,
                &resources,
                &data,
                color,
                alpha,
                gs,
                parent_ctm,
                page_matrix,
                colors,
                tolerance,
                depth,
            );
            true
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_tiling_pattern(
    doc: &Document,
    pixmap: &mut Pixmap,
    shape_clip: &ClipMask,
    paint_type: i64,
    bbox: &[f64],
    x_step: f64,
    y_step: f64,
    pattern_matrix: &Matrix,
    resources: &Dictionary,
    data: &[u8],
    color: &Color,
    alpha: f64,
    gs: &GraphicsState,
    parent_ctm: &Matrix,
    page_matrix: &Matrix,
    colors: &mut ColorContext,
    tolerance: f64,
    depth: usize,
) {
    if bbox.len() != 4 || !bbox.iter().all(|v| v.is_finite()) {
        return;
    }
    let x_step = x_step.abs();
    let y_step = y_step.abs();
    if !x_step.is_finite() || !y_step.is_finite() || x_step <= 1e-6 || y_step <= 1e-6 {
        return;
    }
    let (bx0, by0, bx1, by1) = (
        bbox[0].min(bbox[2]),
        bbox[1].min(bbox[3]),
        bbox[0].max(bbox[2]),
        bbox[1].max(bbox[3]),
    );
    if bx1 - bx0 <= 1e-6 || by1 - by0 <= 1e-6 {
        return;
    }

    let pat_to_dev = pattern_matrix.then(parent_ctm).then(page_matrix);
    let Some(dev_to_pat) = invert(&pat_to_dev) else {
        return;
    };
    let Some((dx0, dy0, dx1, dy1)) = shape_clip.bounds(pixmap.width(), pixmap.height()) else {
        return;
    };

    // Map the 4 corners of the target device bbox back into pattern space to find
    // the exact tile grid range (ix_min..=ix_max, iy_min..=iy_max).
    let corners = [
        transform_point(&dev_to_pat, Point::new(dx0 as f64, dy0 as f64)),
        transform_point(&dev_to_pat, Point::new(dx1 as f64, dy0 as f64)),
        transform_point(&dev_to_pat, Point::new(dx1 as f64, dy1 as f64)),
        transform_point(&dev_to_pat, Point::new(dx0 as f64, dy1 as f64)),
    ];
    let p_min_x = corners.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
    let p_max_x = corners.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
    let p_min_y = corners.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
    let p_max_y = corners.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);

    let ix_min = ((p_min_x - bx1) / x_step).floor() as i64;
    let ix_max = ((p_max_x - bx0) / x_step).ceil() as i64;
    let iy_min = ((p_min_y - by1) / y_step).floor() as i64;
    let iy_max = ((p_max_y - by0) / y_step).ceil() as i64;

    let nx = (ix_max - ix_min + 1).max(0) as u64;
    let ny = (iy_max - iy_min + 1).max(0) as u64;
    if nx == 0 || ny == 0 || nx.saturating_mul(ny) > MAX_PATTERN_TILES as u64 {
        return;
    }

    // Build initial GraphicsState for the pattern cell stream (ISO 32000-2 §8.7.3.1–8.7.3.3).
    let uncolored = paint_type == 2;
    let mut cell_gs = GraphicsState::new(Matrix::IDENTITY);
    cell_gs.rendering_intent = gs.rendering_intent.clone();
    cell_gs.black_point_compensation = gs.black_point_compensation.clone();
    if uncolored {
        // Uncolored tiling pattern paints using the underlying color passed to scn/SCN.
        let underlying_cs = match color.space.as_ref() {
            ColorSpace::Pattern(Some(base)) => Rc::clone(base),
            _ => Rc::new(ColorSpace::DeviceGray),
        };
        let underlying_color = Color {
            space: underlying_cs,
            components: color.components.clone(),
            pattern: None,
        };
        cell_gs.fill = underlying_color.clone();
        cell_gs.stroke = underlying_color;
    }

    // Fast path: axis-aligned non-overlapping tiles with reasonable cell size ->
    // render the pattern cell ONCE into an offscreen RGBA8 Pixmap and stamp across
    // every visible tile!
    let [pa, pb, pc, pd, _, _] = pat_to_dev.0;
    let axis_aligned = pb.abs() < 1e-6 && pc.abs() < 1e-6;
    let non_overlapping = (bx1 - bx0) <= x_step + 1e-6 && (by1 - by0) <= y_step + 1e-6;
    if axis_aligned && non_overlapping {
        let step_px_x = (x_step * pa.abs()).round();
        let step_px_y = (y_step * pd.abs()).round();
        let near_int_step = (x_step * pa.abs() - step_px_x).abs() < 0.02
            && (y_step * pd.abs() - step_px_y).abs() < 0.02;
        let cell_w = ((bx1 - bx0) * pa.abs()).ceil() as u32;
        let cell_h = ((by1 - by0) * pd.abs()).ceil() as u32;
        if near_int_step && cell_w > 0 && cell_h > 0 && cell_w <= MAX_CACHED_CELL_DIM && cell_h <= MAX_CACHED_CELL_DIM {
            if let Ok(cell_buf) = Pixmap::new(cell_w, cell_h, Rgba8::TRANSPARENT) {
                // Map pattern cell BBox [bx0..bx1, by0..by1] directly into [0..cell_w, 0..cell_h].
                let sx = pa;
                let sy = pd;
                let tx = if sx >= 0.0 { -bx0 * sx } else { -bx1 * sx };
                let ty = if sy >= 0.0 { -by0 * sy } else { -by1 * sy };
                let cell_page_mat = Matrix([sx, 0.0, 0.0, sy, tx, ty]);

                let mut cell_dev = RasterDevice::new_nested(
                    doc,
                    cell_buf,
                    cell_page_mat,
                    colors.default_bpc,
                    colors.overprint_preview,
                    tolerance,
                    depth + 1,
                );
                let mut interp = Interpreter::new(doc, cell_dev);
                interp.run_with_state(data, resources, cell_gs, uncolored);
                cell_dev = interp.device;

                let cell_pixmap = &cell_dev.pixmap;
                let alpha_u8 = (alpha * 255.0).round() as u8;
                let step_x_i = (x_step * pa).round() as i32;
                let step_y_i = (y_step * pd).round() as i32;

                // Origin of tile (0, 0)'s cell pixmap (0, 0) in target device coordinates:
                let base_x = (if pa >= 0.0 { bx0 } else { bx1 } * pa + pat_to_dev.0[4]).round() as i32;
                let base_y = (if pd >= 0.0 { by0 } else { by1 } * pd + pat_to_dev.0[5]).round() as i32;

                for iy in iy_min..=iy_max {
                    let oy = base_y + (iy as i32) * step_y_i;
                    for ix in ix_min..=ix_max {
                        let ox = base_x + (ix as i32) * step_x_i;
                        blit_tile_pixmap(pixmap, cell_pixmap, ox, oy, alpha_u8, shape_clip);
                    }
                }
                return;
            }
        }
    }

    // General exact path: rotated, sheared, fractional-step, or overlapping tiles.
    // Re-entrantly execute each visible tile directly into a sub-pixmap covering
    // only the clipped target bounding box, clipping each tile to its /BBox.
    let sub_w = dx1 - dx0;
    let sub_h = dy1 - dy0;
    let Ok(sub_buf) = Pixmap::new(sub_w, sub_h, Rgba8::TRANSPARENT) else {
        return;
    };
    let shift_to_sub = Matrix::translate(-(dx0 as f64), -(dy0 as f64));
    let mut sub_dev = RasterDevice::new_nested(
        doc,
        sub_buf,
        pat_to_dev.then(&shift_to_sub),
        colors.default_bpc,
        colors.overprint_preview,
        tolerance,
        depth + 1,
    );

    let mut interp = Interpreter::new(doc, sub_dev);
    for iy in iy_min..=iy_max {
        for ix in ix_min..=ix_max {
            let tx = (ix as f64) * x_step;
            let ty = (iy as f64) * y_step;
            let mut tile_gs = cell_gs.clone();
            tile_gs.ctm = Matrix::translate(tx, ty);

            // Clip each tile instance strictly to its pattern /BBox.
            let tile_to_sub = tile_gs.ctm.then(&pat_to_dev).then(&shift_to_sub);
            let bbox_sp = Subpath {
                points: vec![
                    transform_point(&tile_to_sub, Point::new(bx0, by0)),
                    transform_point(&tile_to_sub, Point::new(bx1, by0)),
                    transform_point(&tile_to_sub, Point::new(bx1, by1)),
                    transform_point(&tile_to_sub, Point::new(bx0, by1)),
                ],
                closed: true,
            };
            let bbox_mask = rasterize_mask(&[bbox_sp], FillRule::NonZero, sub_w, sub_h, None);
            if bbox_mask.is_empty() {
                continue;
            }
            interp.device.push_clip_mask(bbox_mask);
            interp.run_with_state(data, resources, tile_gs, uncolored);
            interp.device.pop_clip_mask();
        }
    }
    sub_dev = interp.device;

    let alpha_u8 = (alpha * 255.0).round() as u8;
    blit_tile_pixmap(pixmap, &sub_dev.pixmap, dx0 as i32, dy0 as i32, alpha_u8, shape_clip);
}

/// Composite a premultiplied tile `Pixmap` onto `dst` at `(ox, oy)` modulated
/// by `alpha_u8` and `shape_clip`.
fn blit_tile_pixmap(dst: &mut Pixmap, src: &Pixmap, ox: i32, oy: i32, alpha_u8: u8, shape_clip: &ClipMask) {
    if alpha_u8 == 0 {
        return;
    }
    let dw = dst.width() as i32;
    let dh = dst.height() as i32;
    let sw = src.width() as i32;
    let sh = src.height() as i32;
    let x_start = ox.max(0);
    let y_start = oy.max(0);
    let x_end = (ox + sw).min(dw);
    let y_end = (oy + sh).min(dh);
    if x_start >= x_end || y_start >= y_end {
        return;
    }
    let src_bytes = src.data();
    let stride = src.width() as usize * 4;
    for y in y_start..y_end {
        let sy = (y - oy) as usize;
        let row_off = sy * stride;
        for x in x_start..x_end {
            let mut cov = shape_clip.coverage_at(x as u32, y as u32).unwrap_or(255);
            if cov == 0 {
                continue;
            }
            let sx = (x - ox) as usize;
            let p = row_off + sx * 4;
            let sa = src_bytes[p + 3];
            if sa == 0 {
                continue;
            }
            if alpha_u8 < 255 {
                cov = ((cov as u16 * alpha_u8 as u16 + 127) / 255) as u8;
                if cov == 0 {
                    continue;
                }
            }
            // Unpremultiply tile pixel cleanly before source-over compositing with coverage.
            let sr = if sa == 255 { src_bytes[p] } else { ((src_bytes[p] as u32 * 255 + sa as u32 / 2) / sa as u32).min(255) as u8 };
            let sg = if sa == 255 { src_bytes[p + 1] } else { ((src_bytes[p + 1] as u32 * 255 + sa as u32 / 2) / sa as u32).min(255) as u8 };
            let sb = if sa == 255 { src_bytes[p + 2] } else { ((src_bytes[p + 2] as u32 * 255 + sa as u32 / 2) / sa as u32).min(255) as u8 };
            dst.blend_pixel(x as u32, y as u32, Rgba8 { r: sr, g: sg, b: sb, a: sa }, cov);
        }
    }
}

/// Silence unused import when `PdfRenderingIntent` is referenced in helper extensions.
#[allow(dead_code)]
fn _intent_used(_: PdfRenderingIntent) {}
