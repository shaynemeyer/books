//! Chapter 5: PDF path stroking (ISO 32000-2 §8.4.3 and §8.5.3.2).
//!
//! Converts stroked paths into filled outline subpaths:
//! - Dash splitting (`d` operator, phase wrapping, odd-length pattern doubling)
//! - Caps: Butt (0), Round (1), Projecting Square (2)
//! - Joins: Miter (0, with `miter_limit` bevel fallback), Round (1), Bevel (2)
//! - User-space stroke expansion so anisotropic CTMs stretch the pen accurately
//! - Zero-width hairline strokes (`line_width == 0.0` → 1 device pixel)

use crate::geom::{flatten_path, max_scale, Point, Subpath, DEFAULT_TOLERANCE};
use pdf_core::content::Matrix;
use pdf_core::interp::Path;
use std::f64::consts::PI;
use std::ops::{Add, Sub};

/// Hard ceiling on dash steps generated per subpath (prevents `[0.0001]` DoS).
const MAX_DASH_STEPS: usize = 200_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineCap {
    Butt = 0,
    Round = 1,
    Square = 2,
}

impl LineCap {
    pub fn from_pdf(v: i64) -> LineCap {
        match v {
            1 => LineCap::Round,
            2 => LineCap::Square,
            _ => LineCap::Butt,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineJoin {
    Miter = 0,
    Round = 1,
    Bevel = 2,
}

impl LineJoin {
    pub fn from_pdf(v: i64) -> LineJoin {
        match v {
            1 => LineJoin::Round,
            2 => LineJoin::Bevel,
            _ => LineJoin::Miter,
        }
    }
}

#[derive(Debug, Clone)]
pub struct StrokeStyle<'a> {
    pub line_width: f64,
    pub cap: LineCap,
    pub join: LineJoin,
    pub miter_limit: f64,
    pub dash_array: &'a [f64],
    pub dash_phase: f64,
}

/// Expand a PDF `Path` (in user space) into closed device-space outline subpaths
/// ready to fill with `FillRule::NonZero`.
pub fn stroke_to_subpaths(path: &Path, total_ctm: &Matrix, style: &StrokeStyle<'_>, device_tol: f64) -> Vec<Subpath> {
    if path.is_empty() || !style.line_width.is_finite() || style.line_width < 0.0 {
        return Vec::new();
    }
    let scale = max_scale(total_ctm);
    let user_tol = (device_tol / scale).clamp(1e-4, 10.0);

    // Flatten and dash in user space (ISO 32000-2: dash lengths are in user space).
    let user_subpaths = flatten_path(path, &Matrix::IDENTITY, user_tol);
    let dashed = apply_dash(&user_subpaths, style.dash_array, style.dash_phase);

    if style.line_width == 0.0 {
        // ISO 32000-2 §8.4.3.2: line width 0 means 1 device pixel (hairline).
        let dev_subpaths: Vec<Subpath> = dashed.iter().map(|sp| sp.transform(total_ctm)).collect();
        let mut out = Vec::new();
        for sp in &dev_subpaths {
            expand_subpath(sp, 0.5, style.cap, style.join, style.miter_limit, device_tol.max(DEFAULT_TOLERANCE), &mut out);
        }
        out
    } else {
        let half_w = style.line_width * 0.5;
        let mut user_out = Vec::new();
        for sp in &dashed {
            expand_subpath(sp, half_w, style.cap, style.join, style.miter_limit, user_tol, &mut user_out);
        }
        user_out.into_iter().map(|sp| sp.transform(total_ctm)).collect()
    }
}

/// Split subpaths according to the PDF dash pattern `(dash_array, dash_phase)`.
pub fn apply_dash(subpaths: &[Subpath], dash_array: &[f64], dash_phase: f64) -> Vec<Subpath> {
    if dash_array.is_empty() || dash_array.iter().any(|&v| !v.is_finite() || v < 0.0) {
        return subpaths.to_vec();
    }
    let mut pattern: Vec<f64> = dash_array.to_vec();
    if pattern.len() % 2 == 1 {
        pattern.extend_from_slice(dash_array);
    }
    let period: f64 = pattern.iter().sum();
    if !period.is_finite() || period <= 1e-9 {
        return subpaths.to_vec();
    }

    let phase = if dash_phase.is_finite() { dash_phase.rem_euclid(period) } else { 0.0 };
    let mut out = Vec::new();

    for sp in subpaths {
        let mut pts = sp.points.clone();
        if pts.is_empty() {
            continue;
        }
        if sp.closed && pts.len() >= 2 {
            let first = pts[0];
            let last = *pts.last().unwrap();
            if first.sub(last).len() > 1e-9 {
                pts.push(first);
            }
        }
        if pts.len() < 2 {
            out.push(sp.clone());
            continue;
        }

        let total_len: f64 = pts.windows(2).map(|w| w[1].sub(w[0]).len()).sum();
        if !total_len.is_finite() || total_len <= 1e-12 {
            out.push(sp.clone());
            continue;
        }
        // Guard against tiny-period DoS patterns (visually solid anyway).
        if (total_len / period) * (pattern.len() as f64) > MAX_DASH_STEPS as f64 {
            out.push(sp.clone());
            continue;
        }

        // Advance to initial dash phase.
        let mut idx = 0usize;
        let mut rem = phase;
        while rem >= pattern[idx] && pattern[idx] >= 0.0 {
            rem -= pattern[idx];
            idx = (idx + 1) % pattern.len();
            if pattern[idx] == 0.0 && rem == 0.0 {
                break;
            }
        }
        let mut on = idx % 2 == 0;
        let mut dash_left = pattern[idx] - rem;
        let mut cur_dash: Option<Vec<Point>> = if on { Some(vec![pts[0]]) } else { None };
        let mut steps = 0usize;

        for w in pts.windows(2) {
            let mut a = w[0];
            let b = w[1];
            let mut seg_len = b.sub(a).len();
            if seg_len <= 1e-12 {
                continue;
            }
            let dir = b.sub(a).scale(1.0 / seg_len);

            while seg_len > 1e-12 && steps < MAX_DASH_STEPS {
                steps += 1;
                if dash_left <= 1e-12 {
                    // Emit zero-length on-dash dot if needed, then toggle state.
                    if on {
                        if let Some(d) = cur_dash.take() {
                            out.push(Subpath { points: d, closed: false });
                        } else {
                            out.push(Subpath { points: vec![a, a], closed: false });
                        }
                    }
                    idx = (idx + 1) % pattern.len();
                    on = idx % 2 == 0;
                    dash_left = pattern[idx];
                    if on {
                        cur_dash = Some(vec![a]);
                    }
                    continue;
                }
                if seg_len < dash_left {
                    if on {
                        cur_dash.get_or_insert_with(|| vec![a]).push(b);
                    }
                    dash_left -= seg_len;
                    seg_len = 0.0;
                } else {
                    let mid = a.add(dir.scale(dash_left));
                    if on {
                        let mut d = cur_dash.take().unwrap_or_else(|| vec![a]);
                        d.push(mid);
                        out.push(Subpath { points: d, closed: false });
                    }
                    a = mid;
                    seg_len -= dash_left;
                    idx = (idx + 1) % pattern.len();
                    on = idx % 2 == 0;
                    dash_left = pattern[idx];
                    if on {
                        cur_dash = Some(vec![a]);
                    }
                }
            }
        }
        if let Some(d) = cur_dash {
            if !d.is_empty() {
                out.push(Subpath { points: d, closed: false });
            }
        }
    }
    out
}

/// Remove consecutive duplicate points so every segment has non-zero length.
fn clean_polyline(sp: &Subpath) -> (Vec<Point>, bool) {
    let mut pts: Vec<Point> = Vec::with_capacity(sp.points.len());
    for &p in &sp.points {
        if !p.is_finite() {
            continue;
        }
        if pts.last().is_none_or(|&prev| p.sub(prev).len() > 1e-9) {
            pts.push(p);
        }
    }
    let closed = sp.closed;
    if closed && pts.len() >= 2 && pts.last().unwrap().sub(pts[0]).len() <= 1e-9 {
        pts.pop();
    }
    (pts, closed)
}

fn expand_subpath(
    sp: &Subpath,
    half_w: f64,
    cap: LineCap,
    join: LineJoin,
    miter_limit: f64,
    tol: f64,
    out: &mut Vec<Subpath>,
) {
    let (pts, closed) = clean_polyline(sp);
    if pts.is_empty() {
        return;
    }

    // Zero-length subpath (e.g. `m x y l x y S` or `m x y h S` or zero-length dash).
    if pts.len() == 1 {
        let p = pts[0];
        match cap {
            LineCap::Round => out.push(circle_subpath(p, half_w, tol)),
            LineCap::Square => out.push(Subpath {
                points: vec![
                    Point::new(p.x - half_w, p.y - half_w),
                    Point::new(p.x + half_w, p.y - half_w),
                    Point::new(p.x + half_w, p.y + half_w),
                    Point::new(p.x - half_w, p.y + half_w),
                ],
                closed: true,
            }),
            LineCap::Butt => {}
        }
        return;
    }

    let seg_count = if closed { pts.len() } else { pts.len() - 1 };
    let mut tangents: Vec<Point> = Vec::with_capacity(seg_count);
    for i in 0..seg_count {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        let Some(t) = b.sub(a).normalize() else { return };
        tangents.push(t);
    }

    let ml = if miter_limit.is_finite() && miter_limit >= 1.0 { miter_limit } else { 1.0 };

    if !closed {
        // Open path: build left rail forward, end cap, right rail backward, start cap.
        let mut left: Vec<Point> = Vec::new();
        let mut right: Vec<Point> = Vec::new();

        let n0 = tangents[0].perp().scale(half_w);
        left.push(pts[0].add(n0));
        right.push(pts[0].sub(n0));

        for i in 1..(pts.len() - 1) {
            add_join(pts[i], tangents[i - 1], tangents[i], half_w, join, ml, tol, &mut left, &mut right);
        }

        let n_last = tangents[seg_count - 1].perp().scale(half_w);
        let p_end = *pts.last().unwrap();
        left.push(p_end.add(n_last));
        right.push(p_end.sub(n_last));

        let mut poly = left;
        add_cap(p_end, tangents[seg_count - 1], half_w, cap, tol, &mut poly);
        right.reverse();
        poly.extend(right);
        add_cap(pts[0], tangents[0].scale(-1.0), half_w, cap, tol, &mut poly);
        out.push(Subpath { points: poly, closed: true });
    } else {
        // Closed path: left and right rails close independently (opposite windings).
        let mut left: Vec<Point> = Vec::new();
        let mut right: Vec<Point> = Vec::new();
        for i in 0..pts.len() {
            let prev_t = tangents[(i + seg_count - 1) % seg_count];
            let next_t = tangents[i];
            add_join(pts[i], prev_t, next_t, half_w, join, ml, tol, &mut left, &mut right);
        }
        right.reverse();
        out.push(Subpath { points: left, closed: true });
        out.push(Subpath { points: right, closed: true });
    }
}

/// Emit the left-rail and right-rail vertices for a corner at `p` joining
/// incoming unit tangent `t0` to outgoing unit tangent `t1`.
#[allow(clippy::too_many_arguments)]
fn add_join(
    p: Point,
    t0: Point,
    t1: Point,
    half_w: f64,
    join: LineJoin,
    miter_limit: f64,
    tol: f64,
    left: &mut Vec<Point>,
    right: &mut Vec<Point>,
) {
    let n0 = t0.perp();
    let n1 = t1.perp();
    let cross = t0.cross(t1);
    let dot = t0.dot(t1).clamp(-1.0, 1.0);

    // Nearly collinear continuation: single offset point on each side.
    if cross.abs() < 1e-6 && dot > 0.0 {
        left.push(p.add(n1.scale(half_w)));
        right.push(p.sub(n1.scale(half_w)));
        return;
    }

    let l0 = p.add(n0.scale(half_w));
    let l1 = p.add(n1.scale(half_w));
    let r0 = p.sub(n0.scale(half_w));
    let r1 = p.sub(n1.scale(half_w));

    // When cross < 0 (clockwise turn in Y-down, or right turn), left is the outer side.
    // When cross > 0, right is the outer side.
    let (outer, inner, out_n0, out_n1, out_p0, out_p1, in_p0, in_p1, ccw_arc) = if cross < 0.0 {
        (left, right, n0, n1, l0, l1, r0, r1, false)
    } else {
        (right, left, n0.scale(-1.0), n1.scale(-1.0), r0, r1, l0, l1, true)
    };

    // Inner corner routes through the center vertex to avoid self-intersecting bowties.
    inner.push(in_p0);
    inner.push(p);
    inner.push(in_p1);

    // Outer corner uses the requested join style.
    outer.push(out_p0);
    match join {
        LineJoin::Bevel => {
            outer.push(out_p1);
        }
        LineJoin::Round => {
            add_arc(p, out_n0, out_n1, half_w, ccw_arc, tol, outer);
            outer.push(out_p1);
        }
        LineJoin::Miter => {
            // ISO 32000-2 §8.4.3.5: miter_length / line_width = 1 / sin(phi / 2).
            // Since cos(phi) = -t0.dot(t1), sin(phi / 2) = sqrt((1 + dot) / 2).
            let sin_half = ((1.0 + dot) * 0.5).max(0.0).sqrt();
            if sin_half > 1e-9 && (1.0 / sin_half) <= miter_limit + 1e-9 {
                let bisector = out_n0.add(out_n1);
                if let Some(b_dir) = bisector.normalize() {
                    let miter_dist = half_w / sin_half;
                    outer.push(p.add(b_dir.scale(miter_dist)));
                }
            }
            outer.push(out_p1);
        }
    }
}

/// Emit a cap connecting the left offset point (`p + perp(dir)*half_w`) around to
/// the right offset point (`p - perp(dir)*half_w`), facing outward along `dir`.
fn add_cap(p: Point, dir: Point, half_w: f64, cap: LineCap, tol: f64, out: &mut Vec<Point>) {
    let n = dir.perp();
    match cap {
        LineCap::Butt => {}
        LineCap::Square => {
            let ext = dir.scale(half_w);
            out.push(p.add(n.scale(half_w)).add(ext));
            out.push(p.sub(n.scale(half_w)).add(ext));
        }
        LineCap::Round => {
            // Sweep 180 degrees from +n through +dir to -n (clockwise in +x,+y).
            let start = n.y.atan2(n.x);
            let steps = arc_steps(PI, half_w, tol);
            for i in 1..steps {
                let a = start - PI * (i as f64) / (steps as f64);
                out.push(Point::new(p.x + half_w * a.cos(), p.y + half_w * a.sin()));
            }
        }
    }
}

fn add_arc(center: Point, from_n: Point, to_n: Point, radius: f64, ccw: bool, tol: f64, out: &mut Vec<Point>) {
    let a0 = from_n.y.atan2(from_n.x);
    let a1 = to_n.y.atan2(to_n.x);
    let mut sweep = a1 - a0;
    if ccw {
        while sweep <= 0.0 {
            sweep += 2.0 * PI;
        }
    } else {
        while sweep >= 0.0 {
            sweep -= 2.0 * PI;
        }
    }
    let steps = arc_steps(sweep.abs(), radius, tol);
    for i in 1..steps {
        let a = a0 + sweep * (i as f64) / (steps as f64);
        out.push(Point::new(center.x + radius * a.cos(), center.y + radius * a.sin()));
    }
}

fn circle_subpath(center: Point, radius: f64, tol: f64) -> Subpath {
    let steps = arc_steps(2.0 * PI, radius, tol).max(8);
    let mut pts = Vec::with_capacity(steps);
    for i in 0..steps {
        let a = 2.0 * PI * (i as f64) / (steps as f64);
        pts.push(Point::new(center.x + radius * a.cos(), center.y + radius * a.sin()));
    }
    Subpath { points: pts, closed: true }
}

fn arc_steps(angle: f64, radius: f64, tol: f64) -> usize {
    if radius <= tol || angle <= 1e-6 {
        return 2;
    }
    let cos_half = (1.0 - tol / radius).clamp(-1.0, 1.0);
    let max_step = 2.0 * cos_half.acos();
    if max_step <= 1e-6 {
        return 64;
    }
    ((angle / max_step).ceil() as usize).clamp(2, 64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rasterize::rasterize_mask;
    use pdf_core::interp::FillRule;

    #[test]
    fn dash_splits_horizontal_line_with_phase() {
        let sp = Subpath { points: vec![Point::new(0.0, 0.0), Point::new(20.0, 0.0)], closed: false };
        let dashed = apply_dash(&[sp], &[6.0, 4.0], 2.0);
        // Phase 2 eats 2 of first 6 -> [0..4], gap [4..8], dash [8..14], gap [14..18], dash [18..20]
        assert_eq!(dashed.len(), 3);
        assert!((dashed[0].points[0].x - 0.0).abs() < 1e-6);
        assert!((dashed[0].points[1].x - 4.0).abs() < 1e-6);
        assert!((dashed[1].points[0].x - 8.0).abs() < 1e-6);
        assert!((dashed[1].points[1].x - 14.0).abs() < 1e-6);
        assert!((dashed[2].points[0].x - 18.0).abs() < 1e-6);
        assert!((dashed[2].points[1].x - 20.0).abs() < 1e-6);
    }

    #[test]
    fn miter_limit_falls_back_to_bevel_on_sharp_angle() {
        let mut p = Path::default();
        p.segments.push(pdf_core::interp::Segment::MoveTo(0.0, 10.0));
        p.segments.push(pdf_core::interp::Segment::LineTo(20.0, 10.0));
        p.segments.push(pdf_core::interp::Segment::LineTo(0.0, 12.0)); // very sharp turn
        let sharp = stroke_to_subpaths(
            &p,
            &Matrix::IDENTITY,
            &StrokeStyle { line_width: 4.0, cap: LineCap::Butt, join: LineJoin::Miter, miter_limit: 2.0, dash_array: &[], dash_phase: 0.0 },
            0.15,
        );
        let max_x = sharp.iter().flat_map(|s| s.points.iter()).map(|pt| pt.x).fold(0.0f64, f64::max);
        // With miter_limit 2.0, sharp spike must be beveled near x=20..22 rather than shooting to x=60.
        assert!(max_x < 23.0, "expected bevel fallback, got max_x={max_x}");
    }

    #[test]
    fn zero_width_hairline_paints_one_device_pixel() {
        let mut p = Path::default();
        p.segments.push(pdf_core::interp::Segment::MoveTo(2.0, 5.5));
        p.segments.push(pdf_core::interp::Segment::LineTo(10.0, 5.5));
        let subs = stroke_to_subpaths(
            &p,
            &Matrix::IDENTITY,
            &StrokeStyle { line_width: 0.0, cap: LineCap::Butt, join: LineJoin::Miter, miter_limit: 10.0, dash_array: &[], dash_phase: 0.0 },
            0.15,
        );
        let mask = rasterize_mask(&subs, FillRule::NonZero, 16, 16, None);
        assert_eq!(mask.at(5, 5), 255);
        assert_eq!(mask.at(5, 4), 0);
        assert_eq!(mask.at(5, 6), 0);
    }

    #[test]
    fn hostile_tiny_dash_does_not_hang() {
        let sp = Subpath { points: vec![Point::new(0.0, 0.0), Point::new(1000.0, 0.0)], closed: false };
        let dashed = apply_dash(&[sp], &[1e-5], 0.0);
        assert_eq!(dashed.len(), 1);
    }
}
