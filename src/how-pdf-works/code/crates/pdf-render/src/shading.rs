//! Chapter 14: PDF shadings — all 7 shading types (ISO 32000-2 §8.7.4.5,
//! Tables 77–85):
//!
//! - Type 1: Function-based
//! - Type 2: Axial (linear gradient)
//! - Type 3: Radial (conical / circular gradient)
//! - Type 4: Free-form Gouraud-shaded triangle mesh
//! - Type 5: Lattice-form Gouraud-shaded triangle mesh
//! - Type 6: Coons patch mesh (promoted to bicubic tensor-product)
//! - Type 7: Tensor-product bicubic patch mesh

use crate::clip::ClipMask;
use crate::color_mgmt::{ColorContext, Paint, PdfRenderingIntent};
use crate::geom::{transform_point, Point, Subpath};
use crate::pixmap::{Pixmap, Rgba8};
use crate::rasterize::rasterize_mask;
use pdf_core::content::Matrix;
use pdf_core::interp::{FillRule, GraphicsState};
use pdf_core::paint::{invert, Shading};

/// Maximum mesh vertices or patches decoded from a single shading stream (DoS guard).
const MAX_MESH_ELEMENTS: usize = 100_000;
/// Maximum per-axis subdivision steps for a single Coons/tensor patch.
const MAX_PATCH_STEPS: usize = 32;

/// Render a PDF `Shading` into `pixmap`.
///
/// - `shading_to_device`: maps shading coordinate space to device pixels.
///   - For the `sh` operator (§8.7.4.2): `gs.ctm.then(page_matrix)`.
///   - For a Type 2 shading pattern (§8.7.2): `pattern.matrix.then(parent_ctm).then(page_matrix)`.
/// - `is_pattern`: true when painting a Type 2 shading pattern (`/Background`
///   only applies to shading patterns, never to the `sh` operator, Table 77).
#[allow(clippy::too_many_arguments)]
pub fn render_shading(
    pixmap: &mut Pixmap,
    shading: &Shading,
    shading_to_device: &Matrix,
    alpha: f64,
    is_pattern: bool,
    clip: &ClipMask,
    colors: &mut ColorContext,
    gs: &GraphicsState,
) {
    let alpha = alpha.clamp(0.0, 1.0);
    if alpha <= 0.0 || matches!(clip, ClipMask::Empty) {
        return;
    }

    let intent = PdfRenderingIntent::from_pdf(&gs.rendering_intent);
    let bpc = colors.effective_bpc(gs);

    // 1. Type 2 shading patterns paint optional /Background across the entire
    // clipped target area before the shading itself (ISO 32000-2 Table 77).
    if is_pattern {
        if let Some(bg) = &shading.background {
            let rgb = colors.to_srgb(&shading.space, bg, intent, bpc);
            let bg_rgba = Rgba8::from_rgb_f64(rgb, alpha);
            fill_clip_solid(pixmap, clip, bg_rgba);
        }
    }

    // 2. Intersect the active clip with the optional shading /BBox (in shading space).
    let effective_clip: ClipMask;
    let active_clip: &ClipMask = if let Some(bbox) = &shading.bbox {
        if bbox.len() == 4 && bbox.iter().all(|v| v.is_finite()) {
            let (x0, y0, x1, y1) = (bbox[0], bbox[1], bbox[2], bbox[3]);
            let sp = Subpath {
                points: vec![
                    transform_point(shading_to_device, Point::new(x0, y0)),
                    transform_point(shading_to_device, Point::new(x1, y0)),
                    transform_point(shading_to_device, Point::new(x1, y1)),
                    transform_point(shading_to_device, Point::new(x0, y1)),
                ],
                closed: true,
            };
            let clip_bounds = clip.bounds(pixmap.width(), pixmap.height());
            let mask = rasterize_mask(&[sp], FillRule::NonZero, pixmap.width(), pixmap.height(), clip_bounds);
            effective_clip = clip.intersect(mask);
            if matches!(effective_clip, ClipMask::Empty) {
                return;
            }
            &effective_clip
        } else {
            clip
        }
    } else {
        clip
    };

    match shading.kind {
        1 => render_type1(pixmap, shading, shading_to_device, alpha, active_clip, colors, intent, bpc),
        2 => render_type2_axial(pixmap, shading, shading_to_device, alpha, active_clip, colors, intent, bpc),
        3 => render_type3_radial(pixmap, shading, shading_to_device, alpha, active_clip, colors, intent, bpc),
        4 => render_type4_freeform(pixmap, shading, shading_to_device, alpha, active_clip, colors, intent, bpc),
        5 => render_type5_lattice(pixmap, shading, shading_to_device, alpha, active_clip, colors, intent, bpc),
        6 => render_type6_coons(pixmap, shading, shading_to_device, alpha, active_clip, colors, intent, bpc),
        7 => render_type7_tensor(pixmap, shading, shading_to_device, alpha, active_clip, colors, intent, bpc),
        _ => {}
    }
}

fn fill_clip_solid(pixmap: &mut Pixmap, clip: &ClipMask, color: Rgba8) {
    let Some((x0, y0, x1, y1)) = clip.bounds(pixmap.width(), pixmap.height()) else {
        return;
    };
    let paint = Paint::Solid(color);
    for y in y0..y1 {
        for x in x0..x1 {
            let cov = clip.coverage_at(x, y).unwrap_or(255);
            if cov > 0 {
                pixmap.blend_paint(x, y, paint, cov);
            }
        }
    }
}

/// Evaluate a shading's color at parameter(s) `params`, mapping through `ColorContext`.
#[inline]
fn eval_shading_color(
    shading: &Shading,
    params: &[f64],
    alpha: f64,
    colors: &mut ColorContext,
    intent: PdfRenderingIntent,
    bpc: bool,
) -> Option<Rgba8> {
    let comps = shading.function.as_ref()?.eval(params);
    let rgb = colors.to_srgb(&shading.space, &comps, intent, bpc);
    Some(Rgba8::from_rgb_f64(rgb, alpha))
}

/// Clamp normalized parameter `s` according to `/Extend [e0 e1]`.
#[inline]
fn extend_param(s: f64, extend: [bool; 2]) -> Option<f64> {
    if !s.is_finite() {
        return None;
    }
    if s < 0.0 {
        extend[0].then_some(0.0)
    } else if s > 1.0 {
        extend[1].then_some(1.0)
    } else {
        Some(s)
    }
}

// ------------------------------------------------ Type 1: Function-based

#[allow(clippy::too_many_arguments)]
fn render_type1(
    pixmap: &mut Pixmap,
    shading: &Shading,
    shading_to_device: &Matrix,
    alpha: f64,
    clip: &ClipMask,
    colors: &mut ColorContext,
    intent: PdfRenderingIntent,
    bpc: bool,
) {
    if shading.domain.len() < 4 || shading.function.is_none() {
        return;
    }
    let domain_to_dev = shading.matrix.then(shading_to_device);
    let Some(dev_to_domain) = invert(&domain_to_dev) else {
        return;
    };
    let Some((x0, y0, x1, y1)) = clip.bounds(pixmap.width(), pixmap.height()) else {
        return;
    };
    let (u0, u1, v0, v1) = (shading.domain[0], shading.domain[1], shading.domain[2], shading.domain[3]);
    let [a, b, c, d, e, f] = dev_to_domain.0;

    for py in y0..y1 {
        let fy = py as f64 + 0.5;
        for px in x0..x1 {
            let cov = clip.coverage_at(px, py).unwrap_or(255);
            if cov == 0 {
                continue;
            }
            let fx = px as f64 + 0.5;
            let u = a * fx + c * fy + e;
            let v = b * fx + d * fy + f;
            if u < u0 || u > u1 || v < v0 || v > v1 {
                continue;
            }
            if let Some(rgba) = eval_shading_color(shading, &[u, v], alpha, colors, intent, bpc) {
                pixmap.blend_paint(px, py, Paint::Solid(rgba), cov);
            }
        }
    }
}

// ------------------------------------------------ Type 2: Axial shading

#[allow(clippy::too_many_arguments)]
fn render_type2_axial(
    pixmap: &mut Pixmap,
    shading: &Shading,
    shading_to_device: &Matrix,
    alpha: f64,
    clip: &ClipMask,
    colors: &mut ColorContext,
    intent: PdfRenderingIntent,
    bpc: bool,
) {
    if shading.coords.len() < 4 || shading.domain.len() < 2 || shading.function.is_none() {
        return;
    }
    let [sx0, sy0, sx1, sy1] = [shading.coords[0], shading.coords[1], shading.coords[2], shading.coords[3]];
    let (dx, dy) = (sx1 - sx0, sy1 - sy0);
    let len2 = dx * dx + dy * dy;
    if !len2.is_finite() || len2 <= 1e-18 {
        return;
    }
    let Some(dev_to_sh) = invert(shading_to_device) else {
        return;
    };
    let Some((x0, y0, x1, y1)) = clip.bounds(pixmap.width(), pixmap.height()) else {
        return;
    };
    let (t0, t1) = (shading.domain[0], shading.domain[1]);
    let [a, b, c, d, e, f] = dev_to_sh.0;

    // Precompute linear increments of normalized parameter s along device X and Y:
    // s(px, py) = s_x * (px + 0.5) + s_y * (py + 0.5) + s_0
    let inv_len2 = 1.0 / len2;
    let s_dx = (dx * a + dy * b) * inv_len2;
    let s_dy = (dx * c + dy * d) * inv_len2;
    let s_const = (dx * (e - sx0) + dy * (f - sy0)) * inv_len2;

    for py in y0..y1 {
        let row_s = s_dy * (py as f64 + 0.5) + s_const;
        for px in x0..x1 {
            let cov = clip.coverage_at(px, py).unwrap_or(255);
            if cov == 0 {
                continue;
            }
            let raw_s = s_dx * (px as f64 + 0.5) + row_s;
            let Some(s) = extend_param(raw_s, shading.extend) else {
                continue;
            };
            let t = t0 + (t1 - t0) * s;
            if let Some(rgba) = eval_shading_color(shading, &[t], alpha, colors, intent, bpc) {
                pixmap.blend_paint(px, py, Paint::Solid(rgba), cov);
            }
        }
    }
}

// ------------------------------------------------ Type 3: Radial shading

#[allow(clippy::too_many_arguments)]
fn render_type3_radial(
    pixmap: &mut Pixmap,
    shading: &Shading,
    shading_to_device: &Matrix,
    alpha: f64,
    clip: &ClipMask,
    colors: &mut ColorContext,
    intent: PdfRenderingIntent,
    bpc: bool,
) {
    if shading.coords.len() < 6 || shading.domain.len() < 2 || shading.function.is_none() {
        return;
    }
    let [cx0, cy0, r0, cx1, cy1, r1] = [
        shading.coords[0],
        shading.coords[1],
        shading.coords[2],
        shading.coords[3],
        shading.coords[4],
        shading.coords[5],
    ];
    if r0 < 0.0 || r1 < 0.0 || !r0.is_finite() || !r1.is_finite() {
        return;
    }
    let Some(dev_to_sh) = invert(shading_to_device) else {
        return;
    };
    let Some((x0, y0, x1, y1)) = clip.bounds(pixmap.width(), pixmap.height()) else {
        return;
    };
    let (t0, t1) = (shading.domain[0], shading.domain[1]);
    let (cdx, cdy, dr) = (cx1 - cx0, cy1 - cy0, r1 - r0);
    let qa = cdx * cdx + cdy * cdy - dr * dr;
    let [a, b, c, d, e, f] = dev_to_sh.0;

    for py in y0..y1 {
        let fy = py as f64 + 0.5;
        for px in x0..x1 {
            let cov = clip.coverage_at(px, py).unwrap_or(255);
            if cov == 0 {
                continue;
            }
            let fx = px as f64 + 0.5;
            let sx = a * fx + c * fy + e;
            let sy = b * fx + d * fy + f;
            let pdx = sx - cx0;
            let pdy = sy - cy0;
            let qb = pdx * cdx + pdy * cdy + r0 * dr;
            let qc = pdx * pdx + pdy * pdy - r0 * r0;

            let Some(s) = solve_radial_s(qa, qb, qc, r0, dr, shading.extend) else {
                continue;
            };
            let t = t0 + (t1 - t0) * s;
            if let Some(rgba) = eval_shading_color(shading, &[t], alpha, colors, intent, bpc) {
                pixmap.blend_paint(px, py, Paint::Solid(rgba), cov);
            }
        }
    }
}

/// Solve `qa * s^2 - 2 * qb * s + qc = 0` for the largest valid `s` with `r(s) >= 0`
/// (ISO 32000-2 §8.7.4.5.4).
#[inline]
pub fn solve_radial_s(qa: f64, qb: f64, qc: f64, r0: f64, dr: f64, extend: [bool; 2]) -> Option<f64> {
    let mut cand = [f64::NAN; 2];
    let mut n = 0usize;
    if qa.abs() < 1e-12 {
        if qb.abs() > 1e-12 {
            cand[0] = qc / (2.0 * qb);
            n = 1;
        }
    } else {
        let disc = qb * qb - qa * qc;
        if disc >= 0.0 {
            let sq = disc.sqrt();
            let s1 = (qb + sq) / qa;
            let s2 = (qb - sq) / qa;
            if s1 >= s2 {
                cand = [s1, s2];
            } else {
                cand = [s2, s1];
            }
            n = 2;
        }
    }

    for &s in &cand[..n] {
        if !s.is_finite() {
            continue;
        }
        // Radius along the cone must be non-negative.
        if r0 + s * dr < -1e-9 {
            continue;
        }
        if let Some(clamped) = extend_param(s, extend) {
            return Some(clamped);
        }
    }
    None
}

// ------------------------------------------------ Mesh Bitstream Reader

/// MSB-first bit reader for Shading Types 4–7 streams (ISO 32000-2 §§8.7.4.5.5–8.7.4.5.8).
struct MeshBitReader<'a> {
    data: &'a [u8],
    bit_pos: usize,
}

impl<'a> MeshBitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        MeshBitReader { data, bit_pos: 0 }
    }

    fn remaining_bits(&self) -> usize {
        self.data.len().saturating_mul(8).saturating_sub(self.bit_pos)
    }

    fn read_bits(&mut self, count: u32) -> Option<u32> {
        if count == 0 || count > 32 || (count as usize) > self.remaining_bits() {
            return None;
        }
        let mut out = 0u32;
        for _ in 0..count {
            let byte = self.data[self.bit_pos / 8];
            let bit = (byte >> (7 - (self.bit_pos % 8))) & 1;
            out = (out << 1) | (bit as u32);
            self.bit_pos += 1;
        }
        Some(out)
    }

    /// Advance to the next whole byte boundary (ISO 32000-2 §8.7.4.5.5).
    fn align_byte(&mut self) {
        let rem = self.bit_pos % 8;
        if rem != 0 {
            self.bit_pos += 8 - rem;
        }
    }

    fn read_decoded(&mut self, bits: u32, lo: f64, hi: f64) -> Option<f64> {
        let raw = self.read_bits(bits)? as f64;
        let max_val = if bits == 32 { 4_294_967_295.0 } else { ((1u64 << bits) - 1) as f64 };
        if max_val <= 0.0 {
            return Some(lo);
        }
        Some(lo + (raw / max_val) * (hi - lo))
    }
}

/// Number of color values encoded per mesh vertex: 1 if `/Function` is present,
/// otherwise the shading color space's component count.
fn mesh_color_count(shading: &Shading) -> usize {
    if shading.function.is_some() {
        1
    } else {
        shading.space.components()
    }
}

fn valid_mesh_bits(bpc: u32, bpcomp: u32) -> bool {
    matches!(bpc, 1 | 2 | 4 | 8 | 12 | 16 | 24 | 32)
        && matches!(bpcomp, 1 | 2 | 4 | 8 | 12 | 16)
}

#[derive(Clone, Debug)]
struct MeshVertex {
    pt: Point,
    /// Either 1 parametric value (when `shading.function.is_some()`) or `n` color components.
    comps: Vec<f64>,
}

fn read_point(reader: &mut MeshBitReader<'_>, bpc: u32, decode: &[f64]) -> Option<Point> {
    let x = reader.read_decoded(bpc, decode[0], decode[1])?;
    let y = reader.read_decoded(bpc, decode[2], decode[3])?;
    Some(Point::new(x, y))
}

fn read_color(reader: &mut MeshBitReader<'_>, bpcomp: u32, decode: &[f64], n_colors: usize) -> Option<Vec<f64>> {
    let mut comps = Vec::with_capacity(n_colors);
    for i in 0..n_colors {
        let lo = decode[4 + 2 * i];
        let hi = decode[4 + 2 * i + 1];
        comps.push(reader.read_decoded(bpcomp, lo, hi)?);
    }
    Some(comps)
}

// ------------------------------------------------ Type 4: Free-form triangle mesh

#[allow(clippy::too_many_arguments)]
fn render_type4_freeform(
    pixmap: &mut Pixmap,
    shading: &Shading,
    shading_to_device: &Matrix,
    alpha: f64,
    clip: &ClipMask,
    colors: &mut ColorContext,
    intent: PdfRenderingIntent,
    bpc: bool,
) {
    let n_colors = mesh_color_count(shading);
    if !valid_mesh_bits(shading.bits_per_coordinate, shading.bits_per_component)
        || !matches!(shading.bits_per_flag, 2 | 4 | 8)
        || shading.decode.len() < 4 + 2 * n_colors
    {
        return;
    }

    let mut reader = MeshBitReader::new(&shading.data);
    let mut tri: [Option<MeshVertex>; 3] = [None, None, None];
    let mut count = 0usize;

    while count < MAX_MESH_ELEMENTS {
        let Some(flag_raw) = reader.read_bits(shading.bits_per_flag) else {
            break;
        };
        let flag = flag_raw & 0x3;
        let Some(pt) = read_point(&mut reader, shading.bits_per_coordinate, &shading.decode) else {
            break;
        };
        let Some(comps) = read_color(&mut reader, shading.bits_per_component, &shading.decode, n_colors) else {
            break;
        };
        reader.align_byte();
        let v = MeshVertex { pt: transform_point(shading_to_device, pt), comps };
        count += 1;

        match flag {
            0 => {
                // Start a brand-new triangle: read vb and vc (their edge flags are ignored, §8.7.4.5.5).
                let read_next = |r: &mut MeshBitReader<'_>| -> Option<MeshVertex> {
                    let _ = r.read_bits(shading.bits_per_flag)?;
                    let p = read_point(r, shading.bits_per_coordinate, &shading.decode)?;
                    let c = read_color(r, shading.bits_per_component, &shading.decode, n_colors)?;
                    r.align_byte();
                    Some(MeshVertex { pt: transform_point(shading_to_device, p), comps: c })
                };
                let Some(vb) = read_next(&mut reader) else { break };
                let Some(vc) = read_next(&mut reader) else { break };
                count += 2;
                rasterize_gouraud_triangle(pixmap, shading, &v, &vb, &vc, alpha, clip, colors, intent, bpc);
                tri = [Some(v), Some(vb), Some(vc)];
            }
            1 => {
                // Connect to (vb, vc): new triangle is (vb, vc, vd).
                if let (Some(vb), Some(vc)) = (tri[1].clone(), tri[2].clone()) {
                    rasterize_gouraud_triangle(pixmap, shading, &vb, &vc, &v, alpha, clip, colors, intent, bpc);
                    tri = [Some(vb), Some(vc), Some(v)];
                }
            }
            2 => {
                // Connect to (va, vc): new triangle is (va, vc, vd).
                if let (Some(va), Some(vc)) = (tri[0].clone(), tri[2].clone()) {
                    rasterize_gouraud_triangle(pixmap, shading, &va, &vc, &v, alpha, clip, colors, intent, bpc);
                    tri = [Some(va), Some(vc), Some(v)];
                }
            }
            _ => break,
        }
    }
}

// ------------------------------------------------ Type 5: Lattice-form triangle mesh

#[allow(clippy::too_many_arguments)]
fn render_type5_lattice(
    pixmap: &mut Pixmap,
    shading: &Shading,
    shading_to_device: &Matrix,
    alpha: f64,
    clip: &ClipMask,
    colors: &mut ColorContext,
    intent: PdfRenderingIntent,
    bpc: bool,
) {
    let n_colors = mesh_color_count(shading);
    let cols = shading.vertices_per_row;
    if cols < 2
        || !valid_mesh_bits(shading.bits_per_coordinate, shading.bits_per_component)
        || shading.decode.len() < 4 + 2 * n_colors
    {
        return;
    }

    let mut reader = MeshBitReader::new(&shading.data);
    let mut rows: Vec<Vec<MeshVertex>> = Vec::new();
    let mut total = 0usize;

    while total < MAX_MESH_ELEMENTS {
        let mut row = Vec::with_capacity(cols);
        for _ in 0..cols {
            let Some(pt) = read_point(&mut reader, shading.bits_per_coordinate, &shading.decode) else {
                break;
            };
            let Some(comps) = read_color(&mut reader, shading.bits_per_component, &shading.decode, n_colors) else {
                break;
            };
            reader.align_byte();
            row.push(MeshVertex { pt: transform_point(shading_to_device, pt), comps });
            total += 1;
        }
        if row.len() < cols {
            break;
        }
        rows.push(row);
    }

    for r in 0..rows.len().saturating_sub(1) {
        let top = &rows[r];
        let bot = &rows[r + 1];
        for c in 0..(cols - 1) {
            rasterize_gouraud_triangle(pixmap, shading, &top[c], &top[c + 1], &bot[c], alpha, clip, colors, intent, bpc);
            rasterize_gouraud_triangle(pixmap, shading, &top[c + 1], &bot[c + 1], &bot[c], alpha, clip, colors, intent, bpc);
        }
    }
}

// ------------------------------------------------ Types 6 & 7: Coons & Tensor-product patch meshes

/// 4×4 bicubic tensor-product control grid `p[col][row]` (`u` along col, `v` along row)
/// plus 4 corner colors `c[0]=p00, c[1]=p03, c[2]=p33, c[3]=p30`.
#[derive(Clone)]
struct TensorPatch {
    /// Control points indexed `grid[i][j]` for `i in 0..4 (u)`, `j in 0..4 (v)`.
    grid: [[Point; 4]; 4],
    /// Stream-ordered 12 boundary points (0..12) kept for flag 1/2/3 edge inheritance.
    boundary: [Point; 12],
    /// Corner colors: `c[0]=(0,0), c[1]=(0,1), c[2]=(1,1), c[3]=(1,0)`.
    corners: [Vec<f64>; 4],
}

impl TensorPatch {
    /// Build a TensorPatch from Coons patch 12 boundary points (ISO 32000-2 §8.7.4.5.8).
    fn from_coons(pts: [Point; 12], corners: [Vec<f64>; 4]) -> TensorPatch {
        let mut g = [[Point::new(0.0, 0.0); 4]; 4];
        // Left edge D1: p00..p03 = pts[0..=3]
        g[0][0] = pts[0];
        g[0][1] = pts[1];
        g[0][2] = pts[2];
        g[0][3] = pts[3];
        // Top edge C2: p03..p33 = pts[3..=6]
        g[1][3] = pts[4];
        g[2][3] = pts[5];
        g[3][3] = pts[6];
        // Right edge D2: p33..p30 = pts[6..=9]
        g[3][2] = pts[7];
        g[3][1] = pts[8];
        g[3][0] = pts[9];
        // Bottom edge C1: p30..p00 = pts[9..=11], pts[0]
        g[2][0] = pts[10];
        g[1][0] = pts[11];

        // Exact Coons-to-tensor internal control points (ISO 32000-2 §8.7.4.5.8):
        let comb = |a: Point, b1: Point, b2: Point, c1: Point, c2: Point, d1: Point, d2: Point, e: Point| -> Point {
            Point::new(
                (-4.0 * a.x + 6.0 * (b1.x + b2.x) - 2.0 * (c1.x + c2.x) + 3.0 * (d1.x + d2.x) - e.x) / 9.0,
                (-4.0 * a.y + 6.0 * (b1.y + b2.y) - 2.0 * (c1.y + c2.y) + 3.0 * (d1.y + d2.y) - e.y) / 9.0,
            )
        };
        g[1][1] = comb(g[0][0], g[0][1], g[1][0], g[0][3], g[3][0], g[3][1], g[1][3], g[3][3]);
        g[1][2] = comb(g[0][3], g[0][2], g[1][3], g[0][0], g[3][3], g[3][2], g[1][0], g[3][0]);
        g[2][1] = comb(g[3][0], g[3][1], g[2][0], g[3][3], g[0][0], g[0][1], g[2][3], g[0][3]);
        g[2][2] = comb(g[3][3], g[3][2], g[2][3], g[3][0], g[0][3], g[0][2], g[2][0], g[0][0]);

        TensorPatch { grid: g, boundary: pts, corners }
    }

    /// Build a TensorPatch from 16 stream-ordered control points (ISO 32000-2 §8.7.4.5.8).
    fn from_tensor(pts: [Point; 16], corners: [Vec<f64>; 4]) -> TensorPatch {
        let mut boundary = [Point::new(0.0, 0.0); 12];
        boundary.copy_from_slice(&pts[..12]);
        let mut g = [[Point::new(0.0, 0.0); 4]; 4];
        g[0][0] = pts[0];
        g[0][1] = pts[1];
        g[0][2] = pts[2];
        g[0][3] = pts[3];
        g[1][3] = pts[4];
        g[2][3] = pts[5];
        g[3][3] = pts[6];
        g[3][2] = pts[7];
        g[3][1] = pts[8];
        g[3][0] = pts[9];
        g[2][0] = pts[10];
        g[1][0] = pts[11];
        // Internal 4 points in exact ISO 32000-2 §8.7.4.5.8 order (13..16 -> idx 12..15):
        g[1][1] = pts[12]; // point 13
        g[1][2] = pts[13]; // point 14
        g[2][2] = pts[14]; // point 15
        g[2][1] = pts[15]; // point 16
        TensorPatch { grid: g, boundary, corners }
    }

    /// Evaluate bicubic surface point `S(u, v)` using cubic Bernstein polynomials.
    #[inline]
    fn eval_point(&self, u: f64, v: f64) -> Point {
        let bu = bernstein3(u);
        let bv = bernstein3(v);
        let mut x = 0.0;
        let mut y = 0.0;
        for (i, &bui) in bu.iter().enumerate() {
            for (j, &bvj) in bv.iter().enumerate() {
                let w = bui * bvj;
                x += self.grid[i][j].x * w;
                y += self.grid[i][j].y * w;
            }
        }
        Point::new(x, y)
    }

    /// Bilinear color interpolation across the unit square (ISO 32000-2 §8.7.4.5.7).
    #[inline]
    fn eval_color(&self, u: f64, v: f64) -> Vec<f64> {
        let w00 = (1.0 - u) * (1.0 - v);
        let w01 = (1.0 - u) * v;
        let w11 = u * v;
        let w10 = u * (1.0 - v);
        let n = self.corners[0].len();
        let mut out = Vec::with_capacity(n);
        for k in 0..n {
            out.push(
                w00 * self.corners[0][k]
                    + w01 * self.corners[1][k]
                    + w11 * self.corners[2][k]
                    + w10 * self.corners[3][k],
            );
        }
        out
    }
}

#[inline]
fn bernstein3(t: f64) -> [f64; 4] {
    let mt = 1.0 - t;
    [mt * mt * mt, 3.0 * t * mt * mt, 3.0 * t * t * mt, t * t * t]
}

/// Inherit edge points and corner colors for patch flag 1, 2, or 3 (Tables 84 & 85).
fn inherit_patch_edge(prev: &TensorPatch, flag: u32) -> ([Point; 4], [Vec<f64>; 2]) {
    let b = &prev.boundary;
    match flag {
        1 => ([b[3], b[4], b[5], b[6]], [prev.corners[1].clone(), prev.corners[2].clone()]),
        2 => ([b[6], b[7], b[8], b[9]], [prev.corners[2].clone(), prev.corners[3].clone()]),
        _ => ([b[9], b[10], b[11], b[0]], [prev.corners[3].clone(), prev.corners[0].clone()]),
    }
}

#[allow(clippy::too_many_arguments)]
fn render_type6_coons(
    pixmap: &mut Pixmap,
    shading: &Shading,
    shading_to_device: &Matrix,
    alpha: f64,
    clip: &ClipMask,
    colors: &mut ColorContext,
    intent: PdfRenderingIntent,
    bpc: bool,
) {
    render_patch_mesh(pixmap, shading, shading_to_device, alpha, clip, colors, intent, bpc, false);
}

#[allow(clippy::too_many_arguments)]
fn render_type7_tensor(
    pixmap: &mut Pixmap,
    shading: &Shading,
    shading_to_device: &Matrix,
    alpha: f64,
    clip: &ClipMask,
    colors: &mut ColorContext,
    intent: PdfRenderingIntent,
    bpc: bool,
) {
    render_patch_mesh(pixmap, shading, shading_to_device, alpha, clip, colors, intent, bpc, true);
}

#[allow(clippy::too_many_arguments)]
fn render_patch_mesh(
    pixmap: &mut Pixmap,
    shading: &Shading,
    shading_to_device: &Matrix,
    alpha: f64,
    clip: &ClipMask,
    colors: &mut ColorContext,
    intent: PdfRenderingIntent,
    bpc: bool,
    is_tensor: bool,
) {
    let n_colors = mesh_color_count(shading);
    if !valid_mesh_bits(shading.bits_per_coordinate, shading.bits_per_component)
        || !matches!(shading.bits_per_flag, 2 | 4 | 8)
        || shading.decode.len() < 4 + 2 * n_colors
    {
        return;
    }

    let mut reader = MeshBitReader::new(&shading.data);
    let mut prev: Option<TensorPatch> = None;
    let mut patches_drawn = 0usize;

    while patches_drawn < MAX_MESH_ELEMENTS {
        let Some(flag_raw) = reader.read_bits(shading.bits_per_flag) else {
            break;
        };
        let flag = flag_raw & 0x3;
        let total_pts = if is_tensor { 16 } else { 12 };
        let mut pts = Vec::with_capacity(total_pts);
        let mut c_list: Vec<Vec<f64>> = Vec::with_capacity(4);

        if flag == 0 {
            for _ in 0..total_pts {
                let Some(p) = read_point(&mut reader, shading.bits_per_coordinate, &shading.decode) else {
                    return;
                };
                pts.push(transform_point(shading_to_device, p));
            }
            for _ in 0..4 {
                let Some(c) = read_color(&mut reader, shading.bits_per_component, &shading.decode, n_colors) else {
                    return;
                };
                c_list.push(c);
            }
        } else {
            let Some(ref last) = prev else { break };
            let (edge_pts, edge_cols) = inherit_patch_edge(last, flag);
            pts.extend_from_slice(&edge_pts);
            for _ in 4..total_pts {
                let Some(p) = read_point(&mut reader, shading.bits_per_coordinate, &shading.decode) else {
                    return;
                };
                pts.push(transform_point(shading_to_device, p));
            }
            c_list.extend(edge_cols);
            for _ in 0..2 {
                let Some(c) = read_color(&mut reader, shading.bits_per_component, &shading.decode, n_colors) else {
                    return;
                };
                c_list.push(c);
            }
        }
        reader.align_byte();

        let corners: [Vec<f64>; 4] = [
            c_list[0].clone(),
            c_list[1].clone(),
            c_list[2].clone(),
            c_list[3].clone(),
        ];
        let patch = if is_tensor {
            let arr: [Point; 16] = pts.try_into().unwrap();
            TensorPatch::from_tensor(arr, corners)
        } else {
            let arr: [Point; 12] = pts.try_into().unwrap();
            TensorPatch::from_coons(arr, corners)
        };

        tessellate_and_rasterize_patch(pixmap, shading, &patch, alpha, clip, colors, intent, bpc);
        prev = Some(patch);
        patches_drawn += 1;
    }
}

/// Tessellate a device-space bicubic `TensorPatch` into Gouraud triangles sized
/// dynamically to the patch's pixel extent.
#[allow(clippy::too_many_arguments)]
fn tessellate_and_rasterize_patch(
    pixmap: &mut Pixmap,
    shading: &Shading,
    patch: &TensorPatch,
    alpha: f64,
    clip: &ClipMask,
    colors: &mut ColorContext,
    intent: PdfRenderingIntent,
    bpc: bool,
) {
    // Estimate device-pixel span along u and v to pick a smooth subdivision count.
    let mut max_span = 0.0f64;
    for col in &patch.grid {
        for j in 0..3 {
            let p = col[j];
            let q = col[j + 1];
            max_span = max_span.max((q.x - p.x).hypot(q.y - p.y) * 3.0);
        }
    }
    for j in 0..4 {
        for i in 0..3 {
            let p = patch.grid[i][j];
            let q = patch.grid[i + 1][j];
            max_span = max_span.max((q.x - p.x).hypot(q.y - p.y) * 3.0);
        }
    }
    let steps = ((max_span / 8.0).ceil() as usize).clamp(4, MAX_PATCH_STEPS);
    let inv = 1.0 / (steps as f64);

    // Evaluate (steps + 1) x (steps + 1) grid of device vertices + colors.
    let stride = steps + 1;
    let mut verts = Vec::with_capacity(stride * stride);
    for iv in 0..=steps {
        let v = iv as f64 * inv;
        for iu in 0..=steps {
            let u = iu as f64 * inv;
            verts.push(MeshVertex {
                pt: patch.eval_point(u, v),
                comps: patch.eval_color(u, v),
            });
        }
    }

    for iv in 0..steps {
        for iu in 0..steps {
            let v00 = &verts[iv * stride + iu];
            let v10 = &verts[iv * stride + iu + 1];
            let v01 = &verts[(iv + 1) * stride + iu];
            let v11 = &verts[(iv + 1) * stride + iu + 1];
            rasterize_gouraud_triangle(pixmap, shading, v00, v10, v01, alpha, clip, colors, intent, bpc);
            rasterize_gouraud_triangle(pixmap, shading, v10, v11, v01, alpha, clip, colors, intent, bpc);
        }
    }
}

// ------------------------------------------------ Gouraud Triangle Rasterizer

/// Rasterize one device-space Gouraud triangle `(a, b, c)` with barycentric color
/// interpolation and top-left edge tie-breaking so adjacent mesh triangles have
/// zero seam cracks.
#[allow(clippy::too_many_arguments)]
fn rasterize_gouraud_triangle(
    pixmap: &mut Pixmap,
    shading: &Shading,
    va: &MeshVertex,
    vb: &MeshVertex,
    vc: &MeshVertex,
    alpha: f64,
    clip: &ClipMask,
    colors: &mut ColorContext,
    intent: PdfRenderingIntent,
    bpc: bool,
) {
    if !va.pt.is_finite() || !vb.pt.is_finite() || !vc.pt.is_finite() {
        return;
    }
    let Some((cx0, cy0, cx1, cy1)) = clip.bounds(pixmap.width(), pixmap.height()) else {
        return;
    };

    // Ensure positive signed area (counter-clockwise in Y-down screen coordinates)
    // so edge functions >= 0 define the triangle interior consistently.
    let area = edge_fn(va.pt, vb.pt, vc.pt);
    if area.abs() < 1e-9 {
        return;
    }
    let (v0, v1, v2, inv_area) = if area > 0.0 {
        (va, vb, vc, 1.0 / area)
    } else {
        (va, vc, vb, -1.0 / area)
    };

    let min_x = v0.pt.x.min(v1.pt.x).min(v2.pt.x).floor().max(cx0 as f64) as u32;
    let min_y = v0.pt.y.min(v1.pt.y).min(v2.pt.y).floor().max(cy0 as f64) as u32;
    let max_x = v0.pt.x.max(v1.pt.x).max(v2.pt.x).ceil().min(cx1 as f64) as u32;
    let max_y = v0.pt.y.max(v1.pt.y).max(v2.pt.y).ceil().min(cy1 as f64) as u32;
    if min_x >= max_x || min_y >= max_y {
        return;
    }

    let n = v0.comps.len();
    let mut interp = vec![0.0f64; n];

    // Top-left bias prevents 1-px cracks or double-blending along shared mesh edges.
    let bias0 = if is_top_left(v1.pt, v2.pt) { 0.0 } else { -1e-9 };
    let bias1 = if is_top_left(v2.pt, v0.pt) { 0.0 } else { -1e-9 };
    let bias2 = if is_top_left(v0.pt, v1.pt) { 0.0 } else { -1e-9 };

    for py in min_y..max_y {
        let p_y = py as f64 + 0.5;
        for px in min_x..max_x {
            let cov = clip.coverage_at(px, py).unwrap_or(255);
            if cov == 0 {
                continue;
            }
            let p = Point::new(px as f64 + 0.5, p_y);
            let e0 = edge_fn(v1.pt, v2.pt, p);
            let e1 = edge_fn(v2.pt, v0.pt, p);
            let e2 = edge_fn(v0.pt, v1.pt, p);
            if e0 + bias0 < 0.0 || e1 + bias1 < 0.0 || e2 + bias2 < 0.0 {
                continue;
            }
            let w0 = (e0 * inv_area).clamp(0.0, 1.0);
            let w1 = (e1 * inv_area).clamp(0.0, 1.0);
            let w2 = (1.0 - w0 - w1).clamp(0.0, 1.0);
            for k in 0..n {
                interp[k] = w0 * v0.comps[k] + w1 * v1.comps[k] + w2 * v2.comps[k];
            }
            let rgb = if let Some(func) = &shading.function {
                let evaluated = func.eval(&interp);
                colors.to_srgb(&shading.space, &evaluated, intent, bpc)
            } else {
                colors.to_srgb(&shading.space, &interp, intent, bpc)
            };
            let rgba = Rgba8::from_rgb_f64(rgb, alpha);
            pixmap.blend_paint(px, py, Paint::Solid(rgba), cov);
        }
    }
}

#[inline]
fn edge_fn(a: Point, b: Point, p: Point) -> f64 {
    (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)
}

#[inline]
fn is_top_left(a: Point, b: Point) -> bool {
    let dy = b.y - a.y;
    let dx = b.x - a.x;
    dy < 0.0 || (dy == 0.0 && dx > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radial_solver_picks_largest_valid_root_and_rejects_negative_radius() {
        // Concentric circles at origin: r0 = 0, r1 = 100 -> at (30, 40) dist = 50 -> s = 0.5.
        let s = solve_radial_s(-10000.0, 0.0, 2500.0, 0.0, 100.0, [false, false]);
        assert!((s.unwrap() - 0.5).abs() < 1e-9);
        // Outside r1 = 100 without extend -> None; with extend[1] -> 1.0.
        assert_eq!(solve_radial_s(-10000.0, 0.0, 22500.0, 0.0, 100.0, [false, false]), None);
        assert_eq!(solve_radial_s(-10000.0, 0.0, 22500.0, 0.0, 100.0, [false, true]), Some(1.0));
    }

    #[test]
    fn coons_to_tensor_bilinear_square_evaluates_exact_midpoint() {
        // Unit square Coons patch (0,0)-(100,100) with straight edges
        let pts = [
            Point::new(0.0, 0.0), Point::new(0.0, 33.3333), Point::new(0.0, 66.6667), Point::new(0.0, 100.0),
            Point::new(33.3333, 100.0), Point::new(66.6667, 100.0), Point::new(100.0, 100.0),
            Point::new(100.0, 66.6667), Point::new(100.0, 33.3333), Point::new(100.0, 0.0),
            Point::new(66.6667, 0.0), Point::new(33.3333, 0.0),
        ];
        let cols = [vec![1.0, 0.0, 0.0], vec![0.0, 1.0, 0.0], vec![0.0, 0.0, 1.0], vec![1.0, 1.0, 0.0]];
        let patch = TensorPatch::from_coons(pts, cols);
        let mid = patch.eval_point(0.5, 0.5);
        assert!((mid.x - 50.0).abs() < 1e-2 && (mid.y - 50.0).abs() < 1e-2);
        let c = patch.eval_color(0.5, 0.5);
        assert!((c[0] - 0.5).abs() < 1e-9 && (c[1] - 0.5).abs() < 1e-9 && (c[2] - 0.25).abs() < 1e-9);
    }
}
