//! Chapter 20: perceptual and numerical image-quality metrics for regression
//! testing against reference PDF renderers (`pdftoppm`, Chrome/PDFium).
//!
//! Implements the Structural Similarity Index Measure (SSIM, Wang et al. 2004,
//! IEEE Transactions on Image Processing 13(4)) alongside RMSE, MAE, and
//! max-channel-diff using O(W × H) 2D summed-area tables.

use crate::pixmap::{Pixmap, PixmapError};

/// Combined numerical and perceptual comparison between two same-sized images.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageMetrics {
    /// Structural Similarity Index Measure in `[-1.0, 1.0]` (`1.0` = identical).
    pub ssim: f64,
    /// Root mean square error across RGB channels in `[0.0, 255.0]`.
    pub rmse: f64,
    /// Mean absolute error across RGB channels in `[0.0, 255.0]`.
    pub mean_abs_error: f64,
    /// Maximum single-channel absolute difference in `0..=255`.
    pub max_channel_diff: u8,
    /// Percentage of pixels whose max RGB delta exceeds `tolerance`.
    pub pct_over_tolerance: f64,
}

/// Compare two `Pixmap`s and return SSIM, RMSE, MAE, max delta, and % over tolerance.
pub fn compare_pixmaps(a: &Pixmap, b: &Pixmap, tolerance: u8) -> Result<ImageMetrics, PixmapError> {
    let diff = a.diff(b, tolerance)?;
    let ssim_val = ssim(a, b)?;
    Ok(ImageMetrics {
        ssim: ssim_val,
        rmse: diff.rmse,
        mean_abs_error: diff.mean_abs_error,
        max_channel_diff: diff.max_channel_diff,
        pct_over_tolerance: diff.percent_over_tolerance(),
    })
}

/// Compute mean SSIM (Wang et al. 2004) over an 8×8 sliding window on Rec. 601
/// luminance `Y = 0.299*R + 0.587*G + 0.114*B` for two same-sized `Pixmap`s.
pub fn ssim(a: &Pixmap, b: &Pixmap) -> Result<f64, PixmapError> {
    if (a.width(), a.height()) != (b.width(), b.height()) {
        return Err(PixmapError::SizeMismatch {
            left: (a.width(), a.height()),
            right: (b.width(), b.height()),
        });
    }
    let pa = a.to_pixels();
    let pb = b.to_pixels();
    let w = a.width() as usize;
    let h = a.height() as usize;
    let ya = luma_from_rgba(&pa.rgba);
    let yb = luma_from_rgba(&pb.rgba);
    Ok(ssim_luma(w, h, &ya, &yb))
}

/// Compare a rendered `Pixmap` against raw tightly-packed 8-bit RGB bytes
/// (such as decoded `pdftoppm` PNG output) and return full `ImageMetrics`.
pub fn compare_pixmap_with_rgb(
    ours: &Pixmap,
    ref_w: u32,
    ref_h: u32,
    ref_rgb: &[u8],
    tolerance: u8,
) -> Result<ImageMetrics, PixmapError> {
    if (ours.width(), ours.height()) != (ref_w, ref_h) {
        return Err(PixmapError::SizeMismatch {
            left: (ours.width(), ours.height()),
            right: (ref_w, ref_h),
        });
    }
    let n_px = (ref_w as usize) * (ref_h as usize);
    if ref_rgb.len() != n_px * 3 {
        return Err(PixmapError::ZeroDimensions);
    }
    let p = ours.to_pixels();
    let mut sq = 0.0f64;
    let mut abs_sum = 0u64;
    let mut max_d = 0u8;
    let mut over = 0usize;
    let mut ya = Vec::with_capacity(n_px);
    let mut yb = Vec::with_capacity(n_px);

    for i in 0..n_px {
        let (ra, ga, ba) = (p.rgba[i * 4], p.rgba[i * 4 + 1], p.rgba[i * 4 + 2]);
        let (rb, gb, bb) = (ref_rgb[i * 3], ref_rgb[i * 3 + 1], ref_rgb[i * 3 + 2]);
        let dr = ra.abs_diff(rb);
        let dg = ga.abs_diff(gb);
        let db = ba.abs_diff(bb);
        let m = dr.max(dg).max(db);
        if m > max_d {
            max_d = m;
        }
        if m > tolerance {
            over += 1;
        }
        sq += (dr as f64).powi(2) + (dg as f64).powi(2) + (db as f64).powi(2);
        abs_sum += dr as u64 + dg as u64 + db as u64;
        ya.push(0.299 * ra as f64 + 0.587 * ga as f64 + 0.114 * ba as f64);
        yb.push(0.299 * rb as f64 + 0.587 * gb as f64 + 0.114 * bb as f64);
    }

    let channels = (n_px * 3).max(1) as f64;
    let ssim_val = ssim_luma(ref_w as usize, ref_h as usize, &ya, &yb);
    Ok(ImageMetrics {
        ssim: ssim_val,
        rmse: (sq / channels).sqrt(),
        mean_abs_error: abs_sum as f64 / channels,
        max_channel_diff: max_d,
        pct_over_tolerance: (over as f64) * 100.0 / (n_px.max(1) as f64),
    })
}

fn luma_from_rgba(rgba: &[u8]) -> Vec<f64> {
    rgba.chunks_exact(4)
        .map(|p| 0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64)
        .collect()
}

/// Fast O(W × H) sliding-window SSIM using 2D summed-area tables (integral images).
fn ssim_luma(w: usize, h: usize, x: &[f64], y: &[f64]) -> f64 {
    if w == 0 || h == 0 {
        return 1.0;
    }
    const C1: f64 = (0.01 * 255.0) * (0.01 * 255.0); // 6.5025
    const C2: f64 = (0.03 * 255.0) * (0.03 * 255.0); // 58.5225

    // Window size: 8×8 on normal images, shrunk for tiny test pixmaps.
    let win = 8usize.min(w).min(h);
    let inv_n = 1.0 / ((win * win) as f64);

    let stride = w + 1;
    let mut sat_x = vec![0.0f64; (h + 1) * stride];
    let mut sat_y = vec![0.0f64; (h + 1) * stride];
    let mut sat_xx = vec![0.0f64; (h + 1) * stride];
    let mut sat_yy = vec![0.0f64; (h + 1) * stride];
    let mut sat_xy = vec![0.0f64; (h + 1) * stride];

    for row in 0..h {
        let mut rx = 0.0;
        let mut ry = 0.0;
        let mut rxx = 0.0;
        let mut ryy = 0.0;
        let mut rxy = 0.0;
        let src_row = row * w;
        let cur = (row + 1) * stride;
        let prev = row * stride;
        for col in 0..w {
            let vx = x[src_row + col];
            let vy = y[src_row + col];
            rx += vx;
            ry += vy;
            rxx += vx * vx;
            ryy += vy * vy;
            rxy += vx * vy;
            sat_x[cur + col + 1] = sat_x[prev + col + 1] + rx;
            sat_y[cur + col + 1] = sat_y[prev + col + 1] + ry;
            sat_xx[cur + col + 1] = sat_xx[prev + col + 1] + rxx;
            sat_yy[cur + col + 1] = sat_yy[prev + col + 1] + ryy;
            sat_xy[cur + col + 1] = sat_xy[prev + col + 1] + rxy;
        }
    }

    let rect_sum = |sat: &[f64], r0: usize, c0: usize, r1: usize, c1: usize| -> f64 {
        sat[r1 * stride + c1] - sat[r0 * stride + c1] - sat[r1 * stride + c0] + sat[r0 * stride + c0]
    };

    let rows = h - win + 1;
    let cols = w - win + 1;
    let mut ssim_sum = 0.0f64;
    for r0 in 0..rows {
        let r1 = r0 + win;
        for c0 in 0..cols {
            let c1 = c0 + win;
            let mu_x = rect_sum(&sat_x, r0, c0, r1, c1) * inv_n;
            let mu_y = rect_sum(&sat_y, r0, c0, r1, c1) * inv_n;
            let var_x = (rect_sum(&sat_xx, r0, c0, r1, c1) * inv_n - mu_x * mu_x).max(0.0);
            let var_y = (rect_sum(&sat_yy, r0, c0, r1, c1) * inv_n - mu_y * mu_y).max(0.0);
            let cov_xy = if var_x == 0.0 || var_y == 0.0 {
                0.0
            } else {
                let raw = rect_sum(&sat_xy, r0, c0, r1, c1) * inv_n - mu_x * mu_y;
                let bound = (var_x * var_y).sqrt();
                raw.clamp(-bound, bound)
            };

            let num = (2.0 * mu_x * mu_y + C1) * (2.0 * cov_xy + C2);
            let den = (mu_x * mu_x + mu_y * mu_y + C1) * (var_x + var_y + C2);
            ssim_sum += num / den;
        }
    }
    ssim_sum / ((rows * cols) as f64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixmap::Rgba8;

    #[test]
    fn identical_images_have_unit_ssim_and_zero_rmse() {
        let mut a = Pixmap::new(32, 32, Rgba8::WHITE).unwrap();
        for y in 4..28 {
            for x in 4..28 {
                a.blend_pixel(x, y, Rgba8 { r: (x * 8) as u8, g: (y * 8) as u8, b: 120, a: 255 }, 255);
            }
        }
        let m = compare_pixmaps(&a, &a, 0).unwrap();
        assert!((m.ssim - 1.0).abs() < 1e-12, "ssim={}", m.ssim);
        assert_eq!(m.rmse, 0.0);
        assert_eq!(m.max_channel_diff, 0);
    }

    #[test]
    fn contrasting_images_drop_ssim_sharply() {
        let a = Pixmap::new(32, 32, Rgba8::WHITE).unwrap();
        let b = Pixmap::new(32, 32, Rgba8::BLACK).unwrap();
        let m = compare_pixmaps(&a, &b, 0).unwrap();
        assert!(m.ssim < 0.01, "expected near-zero SSIM for white vs black, got {}", m.ssim);
        assert!((m.rmse - 255.0).abs() < 1e-6);
    }

    #[test]
    fn subtle_aa_shift_keeps_high_ssim_while_rmse_rises() {
        // Horizontal black bar shifted by 1 px: moderate RMSE, high SSIM.
        let mut a = Pixmap::new(40, 40, Rgba8::WHITE).unwrap();
        let mut b = Pixmap::new(40, 40, Rgba8::WHITE).unwrap();
        for y in 16..24 {
            for x in 4..36 {
                a.blend_pixel(x, y, Rgba8::BLACK, 255);
                b.blend_pixel(x, y + 1, Rgba8::BLACK, 255);
            }
        }
        let m = compare_pixmaps(&a, &b, 2).unwrap();
        assert!(m.rmse > 40.0, "expected noticeable RMSE, got {}", m.rmse);
        assert!(m.ssim > 0.70, "expected structural similarity > 0.70, got {}", m.ssim);
    }
}
