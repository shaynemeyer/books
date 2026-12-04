//! Chapter 10: mapping decoded PDF images from the unit square `[0, 1] x [0, 1]`
//! through the current transformation matrix into device pixels, with analytic
//! edge anti-aliasing, nearest-neighbor (`/Interpolate false`), premultiplied
//! bilinear interpolation (`/Interpolate true`), and box-filtered minification.

use crate::clip::ClipMask;
use crate::geom::{transform_point, Point, Subpath};
use crate::image_decode::DecodedImage;
use crate::pixmap::{Pixmap, Rgba8};
use crate::rasterize::rasterize_mask;
use pdf_core::content::Matrix;
use pdf_core::interp::FillRule;

/// Draw `image` onto `pixmap`, mapping the PDF image unit square `[0, 1] x [0, 1]`
/// (with sample row 0 at `y = 1` and row `H - 1` at `y = 0`) through `total_ctm`
/// into device pixels, clipped by `clip` and modulated by `fill_alpha`.
pub fn draw_decoded_image(
    pixmap: &mut Pixmap,
    image: &DecodedImage,
    total_ctm: &Matrix,
    fill_alpha: f64,
    clip: &ClipMask,
) {
    if image.width == 0 || image.height == 0 || matches!(clip, ClipMask::Empty) {
        return;
    }
    let alpha_u8 = (fill_alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    if alpha_u8 == 0 {
        return;
    }
    let Some(inv) = invert_matrix(total_ctm) else {
        return; // Singular CTM: zero area on screen.
    };

    // Rasterize the transformed unit square with our Part II analytic rasterizer
    // so rotated, sheared, or subpixel-aligned image edges are cleanly anti-aliased
    // and tightly bounded to the active clip.
    let unit_quad = Subpath {
        points: vec![
            transform_point(total_ctm, Point::new(0.0, 0.0)),
            transform_point(total_ctm, Point::new(1.0, 0.0)),
            transform_point(total_ctm, Point::new(1.0, 1.0)),
            transform_point(total_ctm, Point::new(0.0, 1.0)),
        ],
        closed: true,
    };
    let clip_bounds = clip.bounds(pixmap.width(), pixmap.height());
    let edge_mask = rasterize_mask(&[unit_quad], FillRule::NonZero, pixmap.width(), pixmap.height(), clip_bounds);
    if edge_mask.is_empty() {
        return;
    }

    let w_f = image.width as f64;
    let h_f = image.height as f64;

    // Estimate how many source texels span one device pixel along each axis so
    // strong minification (e.g. a 600px photo scaled to 40px) uses box filtering
    // rather than aliasing.
    let [a, b, c, d, e, f] = inv.0;
    let texels_x = (a * w_f).hypot(c * w_f);
    let texels_y = (b * h_f).hypot(d * h_f);
    let minify = texels_x > 1.75 || texels_y > 1.75;

    for ly in 0..edge_mask.height {
        let py = edge_mask.y0 + ly;
        let row_off = (ly as usize) * (edge_mask.width as usize);
        let py_c = py as f64 + 0.5;
        for lx in 0..edge_mask.width {
            let mut cov = edge_mask.alpha[row_off + (lx as usize)];
            if cov == 0 {
                continue;
            }
            let px = edge_mask.x0 + lx;
            if let Some(cc) = clip.coverage_at(px, py) {
                if cc == 0 {
                    continue;
                }
                if cc < 255 {
                    cov = ((cov as u16 * cc as u16 + 127) / 255) as u8;
                }
            }
            if alpha_u8 < 255 {
                cov = ((cov as u16 * alpha_u8 as u16 + 127) / 255) as u8;
            }
            if cov == 0 {
                continue;
            }

            let px_c = px as f64 + 0.5;
            let u = (a * px_c + c * py_c + e).clamp(0.0, 1.0);
            let v = (b * px_c + d * py_c + f).clamp(0.0, 1.0);

            // ISO 32000-2 §8.9.3–8.9.4: row 0 sits at v = 1.0 (top), row H-1 at v = 0.0 (bottom).
            let sx = u * w_f;
            let sy = (1.0 - v) * h_f;

            let sample = if minify {
                sample_box(image, sx, sy, texels_x, texels_y)
            } else if image.interpolate {
                sample_bilinear(image, sx, sy)
            } else {
                sample_nearest(image, sx, sy)
            };

            pixmap.blend_pixel(px, py, sample, cov);
        }
    }
}

/// Invert a 2D affine PDF `Matrix` (`[a b c d e f]`). Returns `None` if singular.
pub fn invert_matrix(m: &Matrix) -> Option<Matrix> {
    let [a, b, c, d, e, f] = m.0;
    let det = a * d - b * c;
    if !det.is_finite() || det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    Some(Matrix([
        d * inv,
        -b * inv,
        -c * inv,
        a * inv,
        (c * f - d * e) * inv,
        (b * e - a * f) * inv,
    ]))
}

#[inline]
fn fetch(img: &DecodedImage, x: usize, y: usize) -> Rgba8 {
    let idx = (y * (img.width as usize) + x) * 4;
    Rgba8 {
        r: img.rgba[idx],
        g: img.rgba[idx + 1],
        b: img.rgba[idx + 2],
        a: img.rgba[idx + 3],
    }
}

#[inline]
fn sample_nearest(img: &DecodedImage, sx: f64, sy: f64) -> Rgba8 {
    let max_x = (img.width as isize) - 1;
    let max_y = (img.height as isize) - 1;
    let ix = (sx.floor() as isize).clamp(0, max_x) as usize;
    let iy = (sy.floor() as isize).clamp(0, max_y) as usize;
    fetch(img, ix, iy)
}

/// Premultiplied bilinear resampling (ISO 32000-2 §8.9.5.3 `/Interpolate true`).
/// Interpolating premultiplied channels prevents dark or bright halos around
/// transparent mask edges.
#[inline]
fn sample_bilinear(img: &DecodedImage, sx: f64, sy: f64) -> Rgba8 {
    let max_x = (img.width as isize) - 1;
    let max_y = (img.height as isize) - 1;
    let fx = (sx - 0.5).clamp(0.0, max_x as f64);
    let fy = (sy - 0.5).clamp(0.0, max_y as f64);
    let x0 = fx.floor() as usize;
    let y0 = fy.floor() as usize;
    let x1 = (x0 + 1).min(max_x as usize);
    let y1 = (y0 + 1).min(max_y as usize);
    let tx = fx - (x0 as f64);
    let ty = fy - (y0 as f64);

    let p00 = fetch(img, x0, y0).premultiply();
    let p10 = fetch(img, x1, y0).premultiply();
    let p01 = fetch(img, x0, y1).premultiply();
    let p11 = fetch(img, x1, y1).premultiply();

    let w00 = (1.0 - tx) * (1.0 - ty);
    let w10 = tx * (1.0 - ty);
    let w01 = (1.0 - tx) * ty;
    let w11 = tx * ty;

    let mut pm = [0.0f64; 4];
    for c in 0..4 {
        pm[c] = p00[c] as f64 * w00 + p10[c] as f64 * w10 + p01[c] as f64 * w01 + p11[c] as f64 * w11;
    }
    unpremultiply_f64(pm)
}

/// Area-averaging box filter (clamped to at most 8x8 samples per output pixel)
/// used when strongly downscaling an image into a smaller viewport footprint.
fn sample_box(img: &DecodedImage, sx: f64, sy: f64, span_x: f64, span_y: f64) -> Rgba8 {
    let taps_x = (span_x.ceil() as usize).clamp(1, 8);
    let taps_y = (span_y.ceil() as usize).clamp(1, 8);
    let half_x = 0.5 * span_x;
    let half_y = 0.5 * span_y;
    let max_x = (img.width as isize) - 1;
    let max_y = (img.height as isize) - 1;

    let mut acc = [0.0f64; 4];
    let count = (taps_x * taps_y) as f64;
    for ty in 0..taps_y {
        let fy = (sy - half_y + (ty as f64 + 0.5) * span_y / taps_y as f64).floor() as isize;
        let iy = fy.clamp(0, max_y) as usize;
        for tx in 0..taps_x {
            let fx = (sx - half_x + (tx as f64 + 0.5) * span_x / taps_x as f64).floor() as isize;
            let ix = fx.clamp(0, max_x) as usize;
            let pm = fetch(img, ix, iy).premultiply();
            for c in 0..4 {
                acc[c] += pm[c] as f64;
            }
        }
    }
    for c in &mut acc {
        *c /= count;
    }
    unpremultiply_f64(acc)
}

#[inline]
fn unpremultiply_f64(pm: [f64; 4]) -> Rgba8 {
    let a = pm[3].round().clamp(0.0, 255.0) as u8;
    if a == 0 {
        return Rgba8::TRANSPARENT;
    }
    if a == 255 {
        return Rgba8 {
            r: pm[0].round().clamp(0.0, 255.0) as u8,
            g: pm[1].round().clamp(0.0, 255.0) as u8,
            b: pm[2].round().clamp(0.0, 255.0) as u8,
            a: 255,
        };
    }
    let inv = 255.0 / pm[3];
    Rgba8 {
        r: (pm[0] * inv).round().clamp(0.0, 255.0) as u8,
        g: (pm[1] * inv).round().clamp(0.0, 255.0) as u8,
        b: (pm[2] * inv).round().clamp(0.0, 255.0) as u8,
        a,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_by_two(interpolate: bool) -> DecodedImage {
        // Row 0 (top): Red, Green
        // Row 1 (bottom): Blue, White
        DecodedImage {
            width: 2,
            height: 2,
            rgba: vec![
                255, 0, 0, 255, 0, 255, 0, 255,
                0, 0, 255, 255, 255, 255, 255, 255,
            ],
            interpolate,
        }
    }

    #[test]
    fn nearest_vs_bilinear_and_row_orientation() {
        // Map unit square [0,1]^2 onto device [0, 20] x [0, 20] with PDF bottom-up page flip:
        // (0, 1) user -> (0, 0) dev (top-left), (1, 0) user -> (20, 20) dev (bottom-right).
        let ctm = Matrix([20.0, 0.0, 0.0, -20.0, 0.0, 20.0]);
        let mut pm_near = Pixmap::new(20, 20, Rgba8::BLACK).unwrap();
        draw_decoded_image(&mut pm_near, &two_by_two(false), &ctm, 1.0, &ClipMask::Unclipped);
        // Top-left quadrant is Red (row 0, col 0), bottom-left is Blue (row 1, col 0).
        assert_eq!(pm_near.pixel(2, 2), Rgba8 { r: 255, g: 0, b: 0, a: 255 });
        assert_eq!(pm_near.pixel(17, 2), Rgba8 { r: 0, g: 255, b: 0, a: 255 });
        assert_eq!(pm_near.pixel(2, 17), Rgba8 { r: 0, g: 0, b: 255, a: 255 });
        assert_eq!(pm_near.pixel(17, 17), Rgba8 { r: 255, g: 255, b: 255, a: 255 });

        let mut pm_lin = Pixmap::new(20, 20, Rgba8::BLACK).unwrap();
        draw_decoded_image(&mut pm_lin, &two_by_two(true), &ctm, 1.0, &ClipMask::Unclipped);
        // Exact center blends all 4 corners smoothly (~128, 128, 128).
        let mid = pm_lin.pixel(10, 10);
        assert!(mid.r > 80 && mid.r < 180 && mid.g > 80 && mid.g < 180 && mid.b > 80 && mid.b < 180, "mid={mid:?}");
    }
}
