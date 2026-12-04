//! Chapters 1 and 3: 2D geometry, PDF page-to-pixel transforms (handling
//! `/CropBox`, `/Rotate` and DPI), subpaths, and adaptive cubic Bézier
//! flattening via de Casteljau subdivision.

use pdf_core::content::Matrix;
use pdf_core::interp::{Path, Segment};
use pdf_core::text::Rect;

use std::ops::{Add, Sub};

/// Default curve flattening tolerance in device pixels.
pub const DEFAULT_TOLERANCE: f64 = 0.15;
/// Hard ceiling on subdivision recursion depth per cubic Bézier.
pub const MAX_SUBDIV_DEPTH: u32 = 14;
/// Hard ceiling on total flattened line segments for one path (DoS guard).
pub const MAX_FLATTENED_SEGMENTS: usize = 500_000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    #[inline]
    pub const fn new(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    #[inline]
    pub fn scale(self, s: f64) -> Point {
        Point { x: self.x * s, y: self.y * s }
    }

    #[inline]
    pub fn dot(self, o: Point) -> PointScalar {
        self.x * o.x + self.y * o.y
    }

    #[inline]
    pub fn cross(self, o: Point) -> f64 {
        self.x * o.y - self.y * o.x
    }

    #[inline]
    pub fn len_sq(self) -> f64 {
        self.x * self.x + self.y * self.y
    }

    #[inline]
    pub fn len(self) -> f64 {
        self.len_sq().sqrt()
    }

    #[inline]
    pub fn normalize(self) -> Option<Point> {
        let l = self.len();
        if l > 1e-12 && l.is_finite() {
            Some(Point { x: self.x / l, y: self.y / l })
        } else {
            None
        }
    }

    /// 90-degree counter-clockwise perpendicular `(-y, x)`.
    #[inline]
    pub fn perp(self) -> Point {
        Point { x: -self.y, y: self.x }
    }

    #[inline]
    pub fn midpoint(self, o: Point) -> Point {
        Point { x: 0.5 * (self.x + o.x), y: 0.5 * (self.y + o.y) }
    }

    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

impl Add for Point {
    type Output = Point;
    #[inline]
    fn add(self, o: Point) -> Point {
        Point { x: self.x + o.x, y: self.y + o.y }
    }
}

impl Sub for Point {
    type Output = Point;
    #[inline]
    fn sub(self, o: Point) -> Point {
        Point { x: self.x - o.x, y: self.y - o.y }
    }
}

pub type PointScalar = f64;

#[inline]
pub fn transform_point(m: &Matrix, p: Point) -> Point {
    let (x, y) = m.apply(p.x, p.y);
    Point { x, y }
}

/// Upper bound on how much `m` stretches any unit vector (Frobenius/column norm).
/// Used to translate a device-pixel curve tolerance back into user space.
pub fn max_scale(m: &Matrix) -> f64 {
    let [a, b, c, d, _, _] = m.0;
    let sx = (a * a + b * b).sqrt();
    let sy = (c * c + d * d).sqrt();
    sx.max(sy).max(1e-6)
}

/// Compute the affine transform mapping PDF default user space (origin at
/// bottom-left, `+Y` up) to top-left device pixel space (`+Y` down), taking
/// `/CropBox`, clockwise `/Rotate` (0/90/180/270) and DPI into account.
///
/// Returns `(matrix, pixel_width, pixel_height)`.
pub fn page_transform(crop_box: Rect, rotate: i64, dpi: f64) -> (Matrix, u32, u32) {
    let scale = (dpi / 72.0).max(1e-6);
    let x0 = crop_box.x0.min(crop_box.x1);
    let y0 = crop_box.y0.min(crop_box.y1);
    let x1 = crop_box.x0.max(crop_box.x1);
    let y1 = crop_box.y0.max(crop_box.y1);
    let w = (x1 - x0).max(0.0);
    let h = (y1 - y0).max(0.0);

    let rot = rotate.rem_euclid(360) / 90 * 90;
    let to_px = |v: f64| -> u32 {
        let px = (v * scale).ceil();
        if !px.is_finite() || px < 1.0 {
            1
        } else if px > u32::MAX as f64 {
            u32::MAX
        } else {
            px as u32
        }
    };

    match rot {
        90 => (Matrix([0.0, scale, scale, 0.0, -y0 * scale, -x0 * scale]), to_px(h), to_px(w)),
        180 => (Matrix([-scale, 0.0, 0.0, scale, x1 * scale, -y0 * scale]), to_px(w), to_px(h)),
        270 => (Matrix([0.0, -scale, -scale, 0.0, y1 * scale, x1 * scale]), to_px(h), to_px(w)),
        _ => (Matrix([scale, 0.0, 0.0, -scale, -x0 * scale, y1 * scale]), to_px(w), to_px(h)),
    }
}

/// One flattened polyline subpath.
#[derive(Debug, Clone, PartialEq)]
pub struct Subpath {
    pub points: Vec<Point>,
    pub closed: bool,
}

impl Subpath {
    pub fn transform(&self, m: &Matrix) -> Subpath {
        Subpath {
            points: self.points.iter().map(|&p| transform_point(m, p)).collect(),
            closed: self.closed,
        }
    }

    pub fn bounds(&self) -> Option<(f64, f64, f64, f64)> {
        let mut iter = self.points.iter().copied().filter(|p| p.is_finite());
        let first = iter.next()?;
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (first.x, first.y, first.x, first.y);
        for p in iter {
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
        }
        Some((min_x, min_y, max_x, max_y))
    }
}

/// Flatten a PDF `Path` through `transform` into polylines whose cubic Bézier
/// chords stay within `tolerance` units of the true curve.
pub fn flatten_path(path: &Path, transform: &Matrix, tolerance: f64) -> Vec<Subpath> {
    let tol = tolerance.clamp(1e-4, 100.0);
    let mut out: Vec<Subpath> = Vec::new();
    let mut cur: Option<Subpath> = None;
    let mut total_segments: usize = 0;

    for &seg in &path.segments {
        if total_segments >= MAX_FLATTENED_SEGMENTS {
            break;
        }
        match seg {
            Segment::MoveTo(x, y) => {
                if let Some(sp) = cur.take() {
                    if !sp.points.is_empty() {
                        out.push(sp);
                    }
                }
                let p = transform_point(transform, Point::new(x, y));
                if p.is_finite() {
                    cur = Some(Subpath { points: vec![p], closed: false });
                }
            }
            Segment::LineTo(x, y) => {
                let p = transform_point(transform, Point::new(x, y));
                if !p.is_finite() {
                    continue;
                }
                match cur.as_mut() {
                    Some(sp) => {
                        sp.points.push(p);
                        total_segments += 1;
                    }
                    None => cur = Some(Subpath { points: vec![p], closed: false }),
                }
            }
            Segment::CurveTo(x1, y1, x2, y2, x3, y3) => {
                let p1 = transform_point(transform, Point::new(x1, y1));
                let p2 = transform_point(transform, Point::new(x2, y2));
                let p3 = transform_point(transform, Point::new(x3, y3));
                if !p1.is_finite() || !p2.is_finite() || !p3.is_finite() {
                    continue;
                }
                let sp = cur.get_or_insert_with(|| Subpath { points: vec![p1], closed: false });
                let p0 = *sp.points.last().unwrap_or(&p1);
                flatten_cubic([p0, p1, p2, p3], tol, 0, &mut sp.points, &mut total_segments);
            }
            Segment::Close => {
                if let Some(mut sp) = cur.take() {
                    if !sp.points.is_empty() {
                        sp.closed = true;
                        out.push(sp);
                    }
                }
            }
        }
    }
    if let Some(sp) = cur {
        if !sp.points.is_empty() {
            out.push(sp);
        }
    }
    out
}

/// Adaptive de Casteljau subdivision using the exact cubic chord-deviation bound:
/// `max_{t in [0,1]} |B(t) - L(t)| <= (1/4) * max(|3*p1 - 2*p0 - p3|, |3*p2 - p0 - 2*p3|)`.
///
/// Works cleanly even when `p0 == p3` (closed loops and cusps) without dividing by zero.
pub fn flatten_cubic(
    pts: [Point; 4],
    tol: f64,
    depth: u32,
    out: &mut Vec<Point>,
    total_segments: &mut usize,
) {
    if *total_segments >= MAX_FLATTENED_SEGMENTS {
        return;
    }
    let [p0, p1, p2, p3] = pts;
    let ux = 3.0 * p1.x - 2.0 * p0.x - p3.x;
    let uy = 3.0 * p1.y - 2.0 * p0.y - p3.y;
    let vx = 3.0 * p2.x - p0.x - 2.0 * p3.x;
    let vy = 3.0 * p2.y - p0.y - 2.0 * p3.y;
    let err_sq = (ux * ux + uy * uy).max(vx * vx + vy * vy);

    if depth >= MAX_SUBDIV_DEPTH || err_sq <= 16.0 * tol * tol {
        out.push(p3);
        *total_segments += 1;
        return;
    }

    let p01 = p0.midpoint(p1);
    let p12 = p1.midpoint(p2);
    let p23 = p2.midpoint(p3);
    let p012 = p01.midpoint(p12);
    let p123 = p12.midpoint(p23);
    let mid = p012.midpoint(p123);

    flatten_cubic([p0, p01, p012, mid], tol, depth + 1, out, total_segments);
    flatten_cubic([mid, p123, p23, p3], tol, depth + 1, out, total_segments);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_transform_maps_all_four_rotations() {
        let crop = Rect { x0: 10.0, y0: 20.0, x1: 110.0, y1: 220.0 }; // 100 x 200 pt
        // 0 deg at 72 DPI: (10, 220) top-left -> (0, 0), (110, 20) bottom-right -> (100, 200)
        let (m0, w0, h0) = page_transform(crop, 0, 72.0);
        assert_eq!((w0, h0), (100, 200));
        assert_eq!(transform_point(&m0, Point::new(10.0, 220.0)), Point::new(0.0, 0.0));
        assert_eq!(transform_point(&m0, Point::new(110.0, 20.0)), Point::new(100.0, 200.0));

        // 90 deg CW: dims swap to 200 x 100; bottom-left (10, 20) -> top-left (0, 0)
        let (m90, w90, h90) = page_transform(crop, 90, 72.0);
        assert_eq!((w90, h90), (200, 100));
        assert_eq!(transform_point(&m90, Point::new(10.0, 20.0)), Point::new(0.0, 0.0));
        assert_eq!(transform_point(&m90, Point::new(10.0, 220.0)), Point::new(200.0, 0.0));

        // 180 deg: bottom-right (110, 20) -> top-left (0, 0)
        let (m180, w180, h180) = page_transform(crop, 180, 72.0);
        assert_eq!((w180, h180), (100, 200));
        assert_eq!(transform_point(&m180, Point::new(110.0, 20.0)), Point::new(0.0, 0.0));
        assert_eq!(transform_point(&m180, Point::new(10.0, 220.0)), Point::new(100.0, 200.0));

        // 270 deg CW: dims swap to 200 x 100; top-right (110, 220) -> top-left (0, 0)
        let (m270, w270, h270) = page_transform(crop, 270, 72.0);
        assert_eq!((w270, h270), (200, 100));
        assert_eq!(transform_point(&m270, Point::new(110.0, 220.0)), Point::new(0.0, 0.0));
        assert_eq!(transform_point(&m270, Point::new(110.0, 20.0)), Point::new(200.0, 0.0));
    }

    #[test]
    fn cubic_flattening_stays_within_tolerance() {
        // Quarter-circle of radius 100 using kappa = 0.55228475
        let r = 100.0;
        let k = 0.5522847498 * r;
        let mut pts = vec![Point::new(r, 0.0)];
        let mut segs = 0;
        flatten_cubic(
            [Point::new(r, 0.0), Point::new(r, k), Point::new(k, r), Point::new(0.0, r)],
            0.1,
            0,
            &mut pts,
            &mut segs,
        );
        assert!(pts.len() >= 5 && pts.len() <= 64, "pts={}", pts.len());
        // Midpoint of every chord must sit within ~0.15 px of the circle radius.
        for w in pts.windows(2) {
            let m = w[0].midpoint(w[1]);
            let err = (m.len() - r).abs();
            assert!(err < 0.15, "chord midpoint error {err} exceeded tolerance");
        }
    }
}
