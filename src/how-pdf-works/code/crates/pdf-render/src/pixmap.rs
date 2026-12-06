//! Chapters 1 and 2: pixel buffers, premultiplied RGBA8 compositing, PNG output,
//! and pixel-diff metrics against reference renderers.

use crate::blend::{composite_premul, BlendMode};
use crate::color_mgmt::Paint;
use pdf_core::raster::{to_png, Pixels};
use std::fmt;

/// Maximum pixel count for one rendered page (~256 MB RGBA8). Prevents a
/// hostile `/MediaBox` or huge DPI from exhausting memory.
pub const MAX_RENDER_PIXELS: u64 = 64_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PixmapError {
    ZeroDimensions,
    TooLarge { width: u32, height: u32, limit: u64 },
    SizeMismatch { left: (u32, u32), right: (u32, u32) },
}

impl fmt::Display for PixmapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PixmapError::ZeroDimensions => write!(f, "pixmap width and height must be non-zero"),
            PixmapError::TooLarge { width, height, limit } => {
                write!(f, "pixmap {width}x{height} exceeds limit of {limit} pixels")
            }
            PixmapError::SizeMismatch { left, right } => {
                write!(f, "pixmap size mismatch: {}x{} vs {}x{}", left.0, left.1, right.0, right.1)
            }
        }
    }
}

impl std::error::Error for PixmapError {}

/// Straight (unpremultiplied) 8-bit RGBA color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba8 {
    pub const WHITE: Rgba8 = Rgba8 { r: 255, g: 255, b: 255, a: 255 };
    pub const BLACK: Rgba8 = Rgba8 { r: 0, g: 0, b: 0, a: 255 };
    pub const TRANSPARENT: Rgba8 = Rgba8 { r: 0, g: 0, b: 0, a: 0 };

    pub fn from_rgb_f64(rgb: [f64; 3], alpha: f64) -> Rgba8 {
        let to_u8 = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Rgba8 { r: to_u8(rgb[0]), g: to_u8(rgb[1]), b: to_u8(rgb[2]), a: to_u8(alpha) }
    }

    /// Convert to premultiplied RGBA8 `[r*a, g*a, b*a, a]`.
    #[inline]
    pub fn premultiply(self) -> [u8; 4] {
        if self.a == 255 {
            [self.r, self.g, self.b, 255]
        } else if self.a == 0 {
            [0, 0, 0, 0]
        } else {
            let a = self.a as u16;
            [
                ((self.r as u16 * a + 127) / 255) as u8,
                ((self.g as u16 * a + 127) / 255) as u8,
                ((self.b as u16 * a + 127) / 255) as u8,
                self.a,
            ]
        }
    }
}

/// Top-to-bottom 8-bit premultiplied RGBA pixel buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pixmap {
    width: u32,
    height: u32,
    /// Four bytes per pixel: premultiplied `[r, g, b, a]`.
    data: Vec<u8>,
}

impl Pixmap {
    pub fn new(width: u32, height: u32, background: Rgba8) -> Result<Pixmap, PixmapError> {
        if width == 0 || height == 0 {
            return Err(PixmapError::ZeroDimensions);
        }
        let pixels = (width as u64).saturating_mul(height as u64);
        if pixels > MAX_RENDER_PIXELS {
            return Err(PixmapError::TooLarge { width, height, limit: MAX_RENDER_PIXELS });
        }
        let pm = background.premultiply();
        let mut data = vec![0u8; (pixels as usize) * 4];
        if pm != [0, 0, 0, 0] {
            for px in data.chunks_exact_mut(4) {
                px.copy_from_slice(&pm);
            }
        }
        Ok(Pixmap { width, height, data })
    }

    pub fn from_straight_rgba(width: u32, height: u32, rgba: &[u8]) -> Result<Pixmap, PixmapError> {
        let mut pm = Pixmap::new(width, height, Rgba8::TRANSPARENT)?;
        if rgba.len() != pm.data.len() {
            return Err(PixmapError::ZeroDimensions);
        }
        for (dst, src) in pm.data.chunks_exact_mut(4).zip(rgba.chunks_exact(4)) {
            let c = Rgba8 { r: src[0], g: src[1], b: src[2], a: src[3] };
            dst.copy_from_slice(&c.premultiply());
        }
        Ok(pm)
    }

    #[inline]
    pub fn width(&self) -> u32 {
        self.width
    }

    #[inline]
    pub fn height(&self) -> u32 {
        self.height
    }

    #[inline]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    #[inline]
    pub fn data_mut(&mut self) -> &mut [u8] {
        &mut self.data
    }

    /// Read raw premultiplied RGBA8 bytes at `(x, y)`.
    #[inline]
    pub fn premul_pixel(&self, x: u32, y: u32) -> [u8; 4] {
        if x >= self.width || y >= self.height {
            return [0, 0, 0, 0];
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        [self.data[idx], self.data[idx + 1], self.data[idx + 2], self.data[idx + 3]]
    }

    /// Write raw premultiplied RGBA8 bytes at `(x, y)`.
    #[inline]
    pub fn set_premul_pixel(&mut self, x: u32, y: u32, px: [u8; 4]) {
        if x >= self.width || y >= self.height {
            return;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        self.data[idx] = px[0];
        self.data[idx + 1] = px[1];
        self.data[idx + 2] = px[2];
        self.data[idx + 3] = px[3];
    }

    /// Copy a sub-rectangle `[x0..x0+width, y0..y0+height]` of this pixmap
    /// (used to seed non-isolated transparency groups from the parent backdrop).
    pub fn copy_region(&self, x0: u32, y0: u32, width: u32, height: u32) -> Result<Pixmap, PixmapError> {
        let mut out = Pixmap::new(width, height, Rgba8::TRANSPARENT)?;
        let copy_w = width.min(self.width.saturating_sub(x0)) as usize;
        let copy_h = height.min(self.height.saturating_sub(y0)) as usize;
        let src_stride = (self.width as usize) * 4;
        let dst_stride = (width as usize) * 4;
        for row in 0..copy_h {
            let s_off = (y0 as usize + row) * src_stride + (x0 as usize) * 4;
            let d_off = row * dst_stride;
            out.data[d_off..d_off + copy_w * 4].copy_from_slice(&self.data[s_off..s_off + copy_w * 4]);
        }
        Ok(out)
    }

    /// Composite the entire premultiplied pixmap over an opaque or translucent
    /// page backdrop color `bg` (ISO 32000-2 §11.4.7: `C = (1 - α_g) * W + α_g * C_g`).
    pub fn composite_over_background(&mut self, bg: Rgba8) {
        if bg.a == 0 {
            return;
        }
        let bg_pm = bg.premultiply();
        for px in self.data.chunks_exact_mut(4) {
            let a = px[3] as u16;
            if a == 255 {
                continue;
            }
            if a == 0 {
                px.copy_from_slice(&bg_pm);
                continue;
            }
            let inv = 255 - a;
            px[0] = (px[0] as u16 + (bg_pm[0] as u16 * inv + 127) / 255).min(255) as u8;
            px[1] = (px[1] as u16 + (bg_pm[1] as u16 * inv + 127) / 255).min(255) as u8;
            px[2] = (px[2] as u16 + (bg_pm[2] as u16 * inv + 127) / 255).min(255) as u8;
            px[3] = (a + (bg_pm[3] as u16 * inv + 127) / 255).min(255) as u8;
        }
    }

    /// Composite straight `src` with coverage `cov` and blend `mode` onto `(x, y)`.
    #[inline]
    pub fn blend_pixel_mode(&mut self, x: u32, y: u32, src: Rgba8, cov: u8, mode: BlendMode) {
        if x >= self.width || y >= self.height || cov == 0 || src.a == 0 {
            return;
        }
        if mode == BlendMode::Normal {
            self.blend_pixel(x, y, src, cov);
            return;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        let dst = [self.data[idx], self.data[idx + 1], self.data[idx + 2], self.data[idx + 3]];
        let out = composite_premul(dst, src, cov, mode);
        self.data[idx] = out[0];
        self.data[idx + 1] = out[1];
        self.data[idx + 2] = out[2];
        self.data[idx + 3] = out[3];
    }

    /// Read a pixel as straight (unpremultiplied) RGBA8.
    pub fn pixel(&self, x: u32, y: u32) -> Rgba8 {
        if x >= self.width || y >= self.height {
            return Rgba8::TRANSPARENT;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        unpremultiply([self.data[idx], self.data[idx + 1], self.data[idx + 2], self.data[idx + 3]])
    }

    /// Composite a straight source color with analytic coverage `cov` (`0..=255`)
    /// onto `(x, y)` using Porter-Duff `source-over`.
    #[inline]
    pub fn blend_pixel(&mut self, x: u32, y: u32, src: Rgba8, cov: u8) {
        if x >= self.width || y >= self.height || cov == 0 || src.a == 0 {
            return;
        }
        let sa = if cov == 255 {
            src.a
        } else if src.a == 255 {
            cov
        } else {
            ((src.a as u16 * cov as u16 + 127) / 255) as u8
        };
        if sa == 0 {
            return;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        if sa == 255 {
            self.data[idx] = src.r;
            self.data[idx + 1] = src.g;
            self.data[idx + 2] = src.b;
            self.data[idx + 3] = 255;
            return;
        }
        let sa16 = sa as u16;
        let inv = 255 - sa16;
        let sr = (src.r as u16 * sa16 + 127) / 255;
        let sg = (src.g as u16 * sa16 + 127) / 255;
        let sb = (src.b as u16 * sa16 + 127) / 255;

        let dr = self.data[idx] as u16;
        let dg = self.data[idx + 1] as u16;
        let db = self.data[idx + 2] as u16;
        let da = self.data[idx + 3] as u16;

        self.data[idx] = (sr + (dr * inv + 127) / 255).min(255) as u8;
        self.data[idx + 1] = (sg + (dg * inv + 127) / 255).min(255) as u8;
        self.data[idx + 2] = (sb + (db * inv + 127) / 255).min(255) as u8;
        self.data[idx + 3] = (sa16 + (da * inv + 127) / 255).min(255) as u8;
    }

    /// Composite a resolved `Paint` (solid sRGB, CMYK channel overprint, or
    /// subtractive spot-ink overprint) with coverage `cov` onto `(x, y)`.
    #[inline]
    pub fn blend_paint(&mut self, x: u32, y: u32, paint: Paint, cov: u8) {
        if cov == 0 || x >= self.width || y >= self.height {
            return;
        }
        match paint {
            Paint::None => {}
            Paint::Solid(src) => self.blend_pixel(x, y, src, cov),
            Paint::CmykOverprint { channels, alpha } => {
                if alpha == 0 {
                    return;
                }
                let dst = self.pixel(x, y);
                let (c_d, m_d, y_d, k_d) = if dst.a == 0 {
                    (0.0f32, 0.0f32, 0.0f32, 0.0f32)
                } else {
                    let dr = dst.r as f32 / 255.0;
                    let dg = dst.g as f32 / 255.0;
                    let db = dst.b as f32 / 255.0;
                    let k = 1.0 - dr.max(dg).max(db);
                    (
                        (1.0 - dr - k).clamp(0.0, 1.0),
                        (1.0 - dg - k).clamp(0.0, 1.0),
                        (1.0 - db - k).clamp(0.0, 1.0),
                        k.clamp(0.0, 1.0),
                    )
                };
                let c = channels[0].unwrap_or(c_d);
                let m = channels[1].unwrap_or(m_d);
                let yv = channels[2].unwrap_or(y_d);
                let k = channels[3].unwrap_or(k_d);
                let out = Rgba8 {
                    r: ((1.0 - (c + k).min(1.0)) * 255.0).round().clamp(0.0, 255.0) as u8,
                    g: ((1.0 - (m + k).min(1.0)) * 255.0).round().clamp(0.0, 255.0) as u8,
                    b: ((1.0 - (yv + k).min(1.0)) * 255.0).round().clamp(0.0, 255.0) as u8,
                    a: alpha,
                };
                self.blend_pixel(x, y, out, cov);
            }
            Paint::SpotOverprint(spot) => {
                if spot.a == 0 {
                    return;
                }
                let dst = self.pixel(x, y);
                if dst.a == 0 {
                    self.blend_pixel(x, y, spot, cov);
                } else {
                    let out = Rgba8 {
                        r: ((dst.r as u16 * spot.r as u16 + 127) / 255) as u8,
                        g: ((dst.g as u16 * spot.g as u16 + 127) / 255) as u8,
                        b: ((dst.b as u16 * spot.b as u16 + 127) / 255) as u8,
                        a: spot.a,
                    };
                    self.blend_pixel(x, y, out, cov);
                }
            }
        }
    }

    /// Convert to straight RGBA8 `pdf_core::raster::Pixels`.
    pub fn to_pixels(&self) -> Pixels {
        let mut rgba = Vec::with_capacity(self.data.len());
        for p in self.data.chunks_exact(4) {
            let s = unpremultiply([p[0], p[1], p[2], p[3]]);
            rgba.extend_from_slice(&[s.r, s.g, s.b, s.a]);
        }
        Pixels { width: self.width as usize, height: self.height as usize, rgba }
    }

    /// Encode this pixmap as a PNG byte vector (using `pdf-core`'s PNG writer).
    pub fn to_png(&self) -> Vec<u8> {
        to_png(&self.to_pixels())
    }

    /// Compare two same-sized pixmaps channel-by-channel (RGB + A).
    pub fn diff(&self, other: &Pixmap, tolerance: u8) -> Result<PixelDiff, PixmapError> {
        if (self.width, self.height) != (other.width, other.height) {
            return Err(PixmapError::SizeMismatch {
                left: (self.width, self.height),
                right: (other.width, other.height),
            });
        }
        let total = (self.width as usize) * (self.height as usize);
        let mut max_channel_diff: u8 = 0;
        let mut sum_sq: f64 = 0.0;
        let mut sum_abs: u64 = 0;
        let mut pixels_over_tolerance: usize = 0;

        for (a, b) in self.data.chunks_exact(4).zip(other.data.chunks_exact(4)) {
            let ua = unpremultiply([a[0], a[1], a[2], a[3]]);
            let ub = unpremultiply([b[0], b[1], b[2], b[3]]);
            let dr = ua.r.abs_diff(ub.r);
            let dg = ua.g.abs_diff(ub.g);
            let db = ua.b.abs_diff(ub.b);
            let da = ua.a.abs_diff(ub.a);
            let m = dr.max(dg).max(db).max(da);
            if m > max_channel_diff {
                max_channel_diff = m;
            }
            if m > tolerance {
                pixels_over_tolerance += 1;
            }
            for d in [dr, dg, db] {
                let df = d as f64;
                sum_sq += df * df;
                sum_abs += d as u64;
            }
        }
        let channels = (total * 3).max(1) as f64;
        Ok(PixelDiff {
            total_pixels: total,
            pixels_over_tolerance,
            max_channel_diff,
            rmse: (sum_sq / channels).sqrt(),
            mean_abs_error: sum_abs as f64 / channels,
        })
    }

    /// Build a visual diff heatmap (white where identical, red intensity proportional
    /// to channel difference * `amplify`).
    pub fn diff_heatmap(&self, other: &Pixmap, amplify: u8) -> Result<Pixmap, PixmapError> {
        if (self.width, self.height) != (other.width, other.height) {
            return Err(PixmapError::SizeMismatch {
                left: (self.width, self.height),
                right: (other.width, other.height),
            });
        }
        let mut out = Pixmap::new(self.width, self.height, Rgba8::WHITE)?;
        let amp = amplify.max(1) as u16;
        for (i, (a, b)) in self.data.chunks_exact(4).zip(other.data.chunks_exact(4)).enumerate() {
            let ua = unpremultiply([a[0], a[1], a[2], a[3]]);
            let ub = unpremultiply([b[0], b[1], b[2], b[3]]);
            let d = ua.r.abs_diff(ub.r).max(ua.g.abs_diff(ub.g)).max(ua.b.abs_diff(ub.b));
            if d > 0 {
                let intensity = ((d as u16) * amp).min(255) as u8;
                let off = i * 4;
                out.data[off] = 255;
                out.data[off + 1] = 255 - intensity;
                out.data[off + 2] = 255 - intensity;
                out.data[off + 3] = 255;
            }
        }
        Ok(out)
    }
}

/// Summary statistics from comparing two rendered images.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PixelDiff {
    pub total_pixels: usize,
    pub pixels_over_tolerance: usize,
    pub max_channel_diff: u8,
    pub rmse: f64,
    pub mean_abs_error: f64,
}

impl PixelDiff {
    pub fn percent_over_tolerance(&self) -> f64 {
        if self.total_pixels == 0 {
            0.0
        } else {
            (self.pixels_over_tolerance as f64) * 100.0 / (self.total_pixels as f64)
        }
    }
}

#[inline]
fn unpremultiply(p: [u8; 4]) -> Rgba8 {
    let a = p[3];
    if a == 255 {
        Rgba8 { r: p[0], g: p[1], b: p[2], a: 255 }
    } else if a == 0 {
        Rgba8::TRANSPARENT
    } else {
        let a16 = a as u16;
        let half = a16 / 2;
        Rgba8 {
            r: (((p[0] as u16) * 255 + half) / a16).min(255) as u8,
            g: (((p[1] as u16) * 255 + half) / a16).min(255) as u8,
            b: (((p[2] as u16) * 255 + half) / a16).min(255) as u8,
            a,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_over_blends_half_alpha_on_white() {
        let mut pm = Pixmap::new(2, 2, Rgba8::WHITE).unwrap();
        pm.blend_pixel(0, 0, Rgba8 { r: 255, g: 0, b: 0, a: 128 }, 255);
        let p = pm.pixel(0, 0);
        assert_eq!(p.r, 255);
        assert!((p.g as i16 - 127).abs() <= 1, "g={}", p.g);
        assert!((p.b as i16 - 127).abs() <= 1, "b={}", p.b);
        assert_eq!(p.a, 255);
    }

    #[test]
    fn premultiply_round_trip_on_transparent_canvas() {
        let mut pm = Pixmap::new(1, 1, Rgba8::TRANSPARENT).unwrap();
        pm.blend_pixel(0, 0, Rgba8 { r: 40, g: 120, b: 220, a: 128 }, 255);
        let p = pm.pixel(0, 0);
        assert!((p.r as i16 - 40).abs() <= 2);
        assert!((p.g as i16 - 120).abs() <= 2);
        assert!((p.b as i16 - 220).abs() <= 2);
        assert_eq!(p.a, 128);
    }

    #[test]
    fn refuses_giant_pixmap() {
        let err = Pixmap::new(20_000, 20_000, Rgba8::WHITE).unwrap_err();
        assert!(matches!(err, PixmapError::TooLarge { .. }));
    }
}
