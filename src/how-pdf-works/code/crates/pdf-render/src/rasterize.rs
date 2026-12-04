//! Chapters 2 and 4: analytic scanline anti-aliased rasterization.
//!
//! Each flattened edge contributes exact signed area coverage to the pixel
//! cells it crosses, accumulated into a single prefix-sum delta buffer per
//! scanline. Sweeping left to right yields the exact signed winding number
//! inside every pixel, which maps cleanly to NonZero or EvenOdd coverage.

use crate::clip::ClipMask;
use crate::color_mgmt::Paint;
use crate::geom::{Point, Subpath};
use crate::pixmap::{Pixmap, Rgba8};
use pdf_core::interp::FillRule;

/// A tight-bounded 8-bit coverage mask produced by rasterizing a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverageMask {
    pub x0: u32,
    pub y0: u32,
    pub width: u32,
    pub height: u32,
    /// `width * height` coverage bytes in `0..=255`, row-major.
    pub alpha: Vec<u8>,
}

impl CoverageMask {
    pub fn empty() -> CoverageMask {
        CoverageMask { x0: 0, y0: 0, width: 0, height: 0, alpha: Vec::new() }
    }

    pub fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0 || self.alpha.is_empty()
    }

    #[inline]
    pub fn at(&self, x: u32, y: u32) -> u8 {
        if x < self.x0 || y < self.y0 {
            return 0;
        }
        let lx = x - self.x0;
        let ly = y - self.y0;
        if lx >= self.width || ly >= self.height {
            return 0;
        }
        self.alpha[(ly as usize) * (self.width as usize) + (lx as usize)]
    }
}

/// Rasterize `subpaths` into a tight-bounded analytic coverage mask clipped to
/// the viewport `[0..view_w, 0..view_h]` (and optionally to `clip_bounds`).
pub fn rasterize_mask(
    subpaths: &[Subpath],
    rule: FillRule,
    view_w: u32,
    view_h: u32,
    clip_bounds: Option<(u32, u32, u32, u32)>,
) -> CoverageMask {
    if view_w == 0 || view_h == 0 || subpaths.is_empty() {
        return CoverageMask::empty();
    }

    // Collect finite bounds of all subpaths to size the mask tightly.
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for sp in subpaths {
        if sp.points.len() < 2 {
            continue;
        }
        if let Some((x0, y0, x1, y1)) = sp.bounds() {
            min_x = min_x.min(x0);
            min_y = min_y.min(y0);
            max_x = max_x.max(x1);
            max_y = max_y.max(y1);
        }
    }
    if !min_x.is_finite() || max_x <= 0.0 || max_y <= 0.0 || min_x >= view_w as f64 || min_y >= view_h as f64 {
        return CoverageMask::empty();
    }

    let mut bx0 = min_x.floor().max(0.0) as u32;
    let mut by0 = min_y.floor().max(0.0) as u32;
    let mut bx1 = max_x.ceil().min(view_w as f64) as u32;
    let mut by1 = max_y.ceil().min(view_h as f64) as u32;

    if let Some((cx0, cy0, cx1, cy1)) = clip_bounds {
        bx0 = bx0.max(cx0);
        by0 = by0.max(cy0);
        bx1 = bx1.min(cx1);
        by1 = by1.min(cy1);
    }
    if bx0 >= bx1 || by0 >= by1 {
        return CoverageMask::empty();
    }

    let mw = bx1 - bx0;
    let mh = by1 - by0;
    let stride = (mw as usize) + 1;
    // Delta grid: for each row `ry`, prefix sum across `0..mw` gives exact signed winding.
    let mut deltas = vec![0.0f32; (mh as usize) * stride];

    for sp in subpaths {
        if sp.points.len() < 2 {
            continue;
        }
        for pair in sp.points.windows(2) {
            accumulate_edge(pair[0], pair[1], bx0, by0, mw, mh, stride, &mut deltas);
        }
        // Implicitly close every filled subpath (ISO 32000-2 §8.5.3.3).
        let first = sp.points[0];
        let last = *sp.points.last().unwrap();
        if (first.x - last.x).abs() > 1e-12 || (first.y - last.y).abs() > 1e-12 {
            accumulate_edge(last, first, bx0, by0, mw, mh, stride, &mut deltas);
        }
    }

    let mut alpha = vec![0u8; (mw as usize) * (mh as usize)];
    for ry in 0..(mh as usize) {
        let row = &deltas[ry * stride..(ry + 1) * stride];
        let out_row = &mut alpha[ry * (mw as usize)..(ry + 1) * (mw as usize)];
        let mut winding = 0.0f32;
        for rx in 0..(mw as usize) {
            winding += row[rx];
            let cov = winding_to_coverage(winding, rule);
            out_row[rx] = (cov * 255.0 + 0.5) as u8;
        }
    }

    CoverageMask { x0: bx0, y0: by0, width: mw, height: mh, alpha }
}

/// Fill `subpaths` directly into `pixmap` using solid `color` and active `clip`.
pub fn fill_subpaths(pixmap: &mut Pixmap, subpaths: &[Subpath], rule: FillRule, color: Rgba8, clip: &ClipMask) {
    fill_subpaths_paint(pixmap, subpaths, rule, Paint::Solid(color), clip);
}

/// Fill `subpaths` directly into `pixmap` using resolved `paint` (supporting
/// solid sRGB as well as CMYK and spot-ink overprint) and active `clip`.
pub fn fill_subpaths_paint(pixmap: &mut Pixmap, subpaths: &[Subpath], rule: FillRule, paint: Paint, clip: &ClipMask) {
    if matches!(paint, Paint::None) || matches!(clip, ClipMask::Empty) {
        return;
    }
    if let Paint::Solid(c) = paint {
        if c.a == 0 {
            return;
        }
    }
    let clip_bounds = clip.bounds(pixmap.width(), pixmap.height());
    let mask = rasterize_mask(subpaths, rule, pixmap.width(), pixmap.height(), clip_bounds);
    if mask.is_empty() {
        return;
    }
    for ly in 0..mask.height {
        let y = mask.y0 + ly;
        let row_off = (ly as usize) * (mask.width as usize);
        for lx in 0..mask.width {
            let mut cov = mask.alpha[row_off + (lx as usize)];
            if cov == 0 {
                continue;
            }
            let x = mask.x0 + lx;
            if let Some(c) = clip.coverage_at(x, y) {
                if c == 0 {
                    continue;
                }
                if c < 255 {
                    cov = ((cov as u16 * c as u16 + 127) / 255) as u8;
                }
            }
            if cov > 0 {
                pixmap.blend_paint(x, y, paint, cov);
            }
        }
    }
}

#[inline]
fn winding_to_coverage(w: f32, rule: FillRule) -> f32 {
    let a = w.abs();
    match rule {
        FillRule::NonZero => a.min(1.0),
        FillRule::EvenOdd => {
            let m = a % 2.0;
            if m > 1.0 { 2.0 - m } else { m }
        }
    }
}

/// Accumulate one edge segment `(p0 -> p1)` into the local delta grid covering
/// pixels `[bx0..bx0+mw, by0..by0+mh]`.
#[allow(clippy::too_many_arguments)]
fn accumulate_edge(p0: Point, p1: Point, bx0: u32, by0: u32, mw: u32, mh: u32, stride: usize, deltas: &mut [f32]) {
    if !p0.is_finite() || !p1.is_finite() {
        return;
    }
    let dy_total = p1.y - p0.y;
    if dy_total.abs() < 1e-12 {
        return; // Horizontal edges contribute zero vertical coverage.
    }
    let (dir, mut x0, mut y0, x1, mut y1) = if dy_total > 0.0 {
        (1.0f64, p0.x, p0.y, p1.x, p1.y)
    } else {
        (-1.0f64, p1.x, p1.y, p0.x, p0.y)
    };

    let y_top = by0 as f64;
    let y_bot = (by0 + mh) as f64;
    if y1 <= y_top || y0 >= y_bot {
        return;
    }

    let dx_dy = (x1 - x0) / (y1 - y0);
    if y0 < y_top {
        x0 += (y_top - y0) * dx_dy;
        y0 = y_top;
    }
    if y1 > y_bot {
        y1 = y_bot;
    }

    let bx0_f = bx0 as f64;
    let bx1_f = (bx0 + mw) as f64;

    let row_start = (y0.floor() as i64 - by0 as i64).clamp(0, (mh as i64) - 1) as usize;
    let row_end = ((y1.ceil() as i64) - (by0 as i64)).clamp(0, mh as i64) as usize;

    for ry in row_start..row_end {
        let py0 = (by0 as usize + ry) as f64;
        let py1 = py0 + 1.0;
        let sy0 = y0.max(py0);
        let sy1 = y1.min(py1);
        let dy = sy1 - sy0;
        if dy <= 1e-12 {
            continue;
        }
        let sx0 = x0 + (sy0 - y0) * dx_dy;
        let sx1 = x0 + (sy1 - y0) * dx_dy;
        let row = &mut deltas[ry * stride..(ry + 1) * stride];

        // Fast paths when the entire scanline slice lies strictly left or right of the box.
        if sx0 <= bx0_f && sx1 <= bx0_f {
            row[0] += (dir * dy) as f32;
            continue;
        }
        if sx0 >= bx1_f && sx1 >= bx1_f {
            continue;
        }

        // Split the horizontal traverse across each pixel column boundary.
        let (lx0, lx1) = if sx0 <= sx1 { (sx0, sx1) } else { (sx1, sx0) };
        let span_x = lx1 - lx0;

        if span_x < 1e-12 {
            // Vertical (or near-vertical) slice inside one column.
            let col_f = lx0.floor();
            if col_f < bx0_f {
                row[0] += (dir * dy) as f32;
            } else if col_f < bx1_f {
                let col = (col_f - bx0_f) as usize;
                let xm = (lx0 - col_f).clamp(0.0, 1.0);
                row[col] += (dir * (1.0 - xm) * dy) as f32;
                row[col + 1] += (dir * xm * dy) as f32;
            }
            continue;
        }

        // Portion strictly left of bx0 contributes full winding to column 0.
        if lx0 < bx0_f {
            let left_end = lx1.min(bx0_f);
            let frac = (left_end - lx0) / span_x;
            row[0] += (dir * dy * frac) as f32;
        }

        // Intersect with pixel columns inside `[bx0, bx1)`.
        let c_start = lx0.max(bx0_f).floor() as i64;
        let c_end = lx1.min(bx1_f).ceil() as i64;
        let col_min = (c_start - bx0 as i64).clamp(0, mw as i64) as usize;
        let col_max = (c_end - bx0 as i64).clamp(0, mw as i64) as usize;

        for col in col_min..col_max {
            let cx0 = (bx0 as usize + col) as f64;
            let cx1 = cx0 + 1.0;
            let seg_l = lx0.max(cx0);
            let seg_r = lx1.min(cx1);
            let dx_cell = seg_r - seg_l;
            if dx_cell <= 1e-12 {
                continue;
            }
            let dy_cell = dy * (dx_cell / span_x);
            let xm = 0.5 * (seg_l + seg_r) - cx0;
            row[col] += (dir * (1.0 - xm) * dy_cell) as f32;
            row[col + 1] += (dir * xm * dy_cell) as f32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect_subpath(x0: f64, y0: f64, x1: f64, y1: f64) -> Subpath {
        Subpath {
            points: vec![Point::new(x0, y0), Point::new(x1, y0), Point::new(x1, y1), Point::new(x0, y1)],
            closed: true,
        }
    }

    #[test]
    fn exact_subpixel_rectangle_coverage() {
        // Rectangle [1.25, 4.75] x [2.0, 3.0] -> row 2 has coverage [0, 0.75, 1.0, 1.0, 0.75, 0]
        let mask = rasterize_mask(&[rect_subpath(1.25, 2.0, 4.75, 3.0)], FillRule::NonZero, 8, 6, None);
        assert_eq!(mask.at(0, 2), 0);
        assert!((mask.at(1, 2) as i16 - 191).abs() <= 1, "x=1 got {}", mask.at(1, 2));
        assert_eq!(mask.at(2, 2), 255);
        assert_eq!(mask.at(3, 2), 255);
        assert!((mask.at(4, 2) as i16 - 191).abs() <= 1, "x=4 got {}", mask.at(4, 2));
        assert_eq!(mask.at(5, 2), 0);
    }

    #[test]
    fn diagonal_triangle_has_half_coverage_on_hypotenuse() {
        // Right triangle (0,0) -> (4,0) -> (4,4): pixels (i, i) along diagonal are 50% covered.
        let tri = Subpath {
            points: vec![Point::new(0.0, 0.0), Point::new(4.0, 0.0), Point::new(4.0, 4.0)],
            closed: true,
        };
        let mask = rasterize_mask(&[tri], FillRule::NonZero, 6, 6, None);
        for i in 0..4 {
            assert!((mask.at(i, i) as i16 - 128).abs() <= 1, "diag ({i},{i})={}", mask.at(i, i));
        }
        assert_eq!(mask.at(3, 0), 255);
        assert_eq!(mask.at(0, 3), 0);
    }

    #[test]
    fn nonzero_vs_evenodd_on_nested_same_winding_squares() {
        let outer = rect_subpath(0.0, 0.0, 10.0, 10.0);
        let inner = rect_subpath(3.0, 3.0, 7.0, 7.0); // same winding as outer
        let nz = rasterize_mask(&[outer.clone(), inner.clone()], FillRule::NonZero, 10, 10, None);
        let eo = rasterize_mask(&[outer, inner], FillRule::EvenOdd, 10, 10, None);
        assert_eq!(nz.at(5, 5), 255);
        assert_eq!(eo.at(5, 5), 0);
        assert_eq!(eo.at(1, 1), 255);
    }
}
