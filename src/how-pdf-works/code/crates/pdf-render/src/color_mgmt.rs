//! Chapters 7 and 8: CIE/ICC color management, rendering intents, black point
//! compensation (ISO 18619 / PDF 2.0 `UseBlackPtComp`), and overprint preview.

use crate::pixmap::Rgba8;
use moxcms::{
    ColorProfile, DataColorSpace, Layout, RenderingIntent, Transform8BitExecutor,
    TransformF32Executor, TransformOptions,
};
use pdf_core::color::ColorSpace;
use pdf_core::interp::{Color, GraphicsState};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// Standard CIE D65 reference white point (2° observer, Y = 1.0).
pub const D65_WHITE: [f64; 3] = [0.95047, 1.0, 1.08883];

/// Standard CIE D50 PCS reference white point (Y = 1.0).
pub const D50_WHITE: [f64; 3] = [0.96422, 1.0, 0.82521];

/// PDF rendering intent (ISO 32000-2, §8.6.5.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PdfRenderingIntent {
    AbsoluteColorimetric,
    RelativeColorimetric,
    Saturation,
    Perceptual,
}

impl PdfRenderingIntent {
    pub fn from_pdf(name: &str) -> PdfRenderingIntent {
        match name {
            "AbsoluteColorimetric" => PdfRenderingIntent::AbsoluteColorimetric,
            "Saturation" => PdfRenderingIntent::Saturation,
            "Perceptual" => PdfRenderingIntent::Perceptual,
            _ => PdfRenderingIntent::RelativeColorimetric,
        }
    }

    pub fn to_moxcms(self) -> RenderingIntent {
        match self {
            PdfRenderingIntent::AbsoluteColorimetric => RenderingIntent::AbsoluteColorimetric,
            PdfRenderingIntent::RelativeColorimetric => RenderingIntent::RelativeColorimetric,
            PdfRenderingIntent::Saturation => RenderingIntent::Saturation,
            PdfRenderingIntent::Perceptual => RenderingIntent::Perceptual,
        }
    }
}

/// Paint operation resolved from a PDF color + graphics state (fill or stroke).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Paint {
    /// Completely invisible (`/Separation /None` or all-`/None` `DeviceN`).
    None,
    /// Standard straight sRGB8 color composited with Porter-Duff `source-over`.
    Solid(Rgba8),
    /// Subtractive CMYK overprint preview (`ISO 32000-2 §8.6.7`).
    /// `channels[i] = Some(v)` overwrites channel `i` (`0=C, 1=M, 2=Y, 3=K`),
    /// while `None` leaves the backdrop's existing channel undisturbed.
    CmykOverprint { channels: [Option<f32>; 4], alpha: u8 },
    /// Named spot-ink overprint preview: multiplies backdrop RGB by the spot
    /// ink's RGB transmittance, blended by coverage and `alpha`.
    SpotOverprint(Rgba8),
}

/// Cache key for a compiled ICC-to-sRGB transform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct IccCacheKey {
    hash: u64,
    len: usize,
    intent: PdfRenderingIntent,
    bpc: bool,
}

/// Compiled `moxcms` transform pair (f32 for vector colors, u8 for image rows)
/// plus optional ISO 18619 black point compensation scale/offset in linear sRGB.
struct CompiledIcc {
    channels: usize,
    data_space: DataColorSpace,
    transform_f32: Arc<TransformF32Executor>,
    transform_u8: Option<Arc<Transform8BitExecutor>>,
    /// When `Some((scale, offset))`, apply linear sRGB BPC `v' = v * scale + offset`.
    bpc_linear: Option<(f64, f64)>,
}

/// Stateful color management context owned by `RasterDevice` (caches compiled
/// `moxcms` ICC transforms across draw calls on a page).
pub struct ColorContext {
    srgb: ColorProfile,
    icc_cache: HashMap<IccCacheKey, Option<CompiledIcc>>,
    /// Default value for `/UseBlackPtComp /Default` (true for display rendering).
    pub default_bpc: bool,
    /// Enable subtractive CMYK / spot overprint preview (`ISO 32000-2 §8.6.7`).
    pub overprint_preview: bool,
}

impl Default for ColorContext {
    fn default() -> ColorContext {
        ColorContext::new(true, true)
    }
}

impl ColorContext {
    pub fn new(default_bpc: bool, overprint_preview: bool) -> ColorContext {
        ColorContext {
            srgb: ColorProfile::new_srgb(),
            icc_cache: HashMap::new(),
            default_bpc,
            overprint_preview,
        }
    }

    /// Resolve whether ISO 18619 Black Point Compensation is active for the
    /// current graphics state (ISO 32000-2 §8.6.5.9).
    #[inline]
    pub fn effective_bpc(&self, gs: &GraphicsState) -> bool {
        let intent = PdfRenderingIntent::from_pdf(&gs.rendering_intent);
        if intent == PdfRenderingIntent::AbsoluteColorimetric {
            // ISO 32000-2 §8.6.5.9: BPC is never applied with AbsoluteColorimetric.
            return false;
        }
        match gs.black_point_compensation.as_str() {
            "ON" => true,
            "OFF" => false,
            _ => self.default_bpc,
        }
    }

    /// Resolve a fill or stroke `Color` + `GraphicsState` into a `Paint`.
    pub fn resolve_paint(&mut self, color: &Color, alpha: f64, overprint: bool, gs: &GraphicsState) -> Paint {
        let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
        if a == 0 {
            return Paint::None;
        }
        if is_none_color(&color.space) {
            return Paint::None;
        }
        let intent = PdfRenderingIntent::from_pdf(&gs.rendering_intent);
        let bpc = self.effective_bpc(gs);

        if self.overprint_preview && overprint {
            if let Some(op_paint) = self.try_overprint_paint(color, a, gs.overprint_mode, intent, bpc) {
                return op_paint;
            }
        }

        let rgb = self.to_srgb(&color.space, &color.components, intent, bpc);
        Paint::Solid(Rgba8::from_rgb_f64(rgb, alpha))
    }

    /// Convert a single color in `cs` to sRGB `[0.0, 1.0]^3`.
    pub fn to_srgb(&mut self, cs: &ColorSpace, c: &[f64], intent: PdfRenderingIntent, bpc: bool) -> [f64; 3] {
        let g = |i: usize| c.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        match cs {
            ColorSpace::DeviceGray => {
                let v = g(0);
                [v, v, v]
            }
            ColorSpace::DeviceRGB => [g(0), g(1), g(2)],
            ColorSpace::DeviceCMYK => cmyk_to_srgb(g(0), g(1), g(2), g(3)),
            ColorSpace::CalGray { white, black, gamma } => {
                cal_gray_to_srgb(g(0), *white, *black, *gamma, intent, bpc)
            }
            ColorSpace::CalRGB { white, black, gamma, matrix } => {
                cal_rgb_to_srgb([g(0), g(1), g(2)], *white, *black, *gamma, *matrix, intent, bpc)
            }
            ColorSpace::Lab { white, black, range } => {
                let l = c.first().copied().unwrap_or(0.0).clamp(0.0, 100.0);
                let a = clamp_range(c.get(1).copied().unwrap_or(0.0), range[0], range[1]);
                let b = clamp_range(c.get(2).copied().unwrap_or(0.0), range[2], range[3]);
                lab_to_srgb(l, a, b, *white, *black, intent, bpc)
            }
            ColorSpace::ICCBased { n, alternate, range, profile } => {
                if let Some(bytes) = profile {
                    if let Some(rgb) = self.eval_icc_single(bytes, *n, range, c, intent, bpc) {
                        return rgb;
                    }
                }
                self.to_srgb(alternate, c, intent, bpc)
            }
            ColorSpace::Indexed { base, hival, lookup } => {
                let idx = c.first().copied().unwrap_or(0.0).round().clamp(0.0, *hival as f64) as usize;
                let m = base.components();
                let dec = base.default_decode(8);
                let comps: Vec<f64> = (0..m)
                    .map(|j| {
                        let byte = lookup.get(idx * m + j).copied().unwrap_or(0) as f64;
                        pdf_core::functions::interpolate(byte, 0.0, 255.0, dec[2 * j], dec[2 * j + 1])
                    })
                    .collect();
                self.to_srgb(base, &comps, intent, bpc)
            }
            ColorSpace::Separation { name, alternate, tint } => {
                if name == "None" {
                    return [1.0, 1.0, 1.0];
                }
                let t = c.first().copied().unwrap_or(1.0).clamp(0.0, 1.0);
                let alt_c = tint.eval(&[t]);
                self.to_srgb(alternate, &alt_c, intent, bpc)
            }
            ColorSpace::DeviceN { names, alternate, tint } => {
                if !names.is_empty() && names.iter().all(|n| n == "None") {
                    return [1.0, 1.0, 1.0];
                }
                let alt_c = tint.eval(c);
                self.to_srgb(alternate, &alt_c, intent, bpc)
            }
            ColorSpace::Pattern(Some(u)) => self.to_srgb(u, c, intent, bpc),
            ColorSpace::Pattern(None) => [0.0, 0.0, 0.0],
        }
    }

    /// Bulk-convert an 8-bit interleaved pixel buffer (`src`, `n` bytes/pixel)
    /// from an `ICCBased` profile directly to 8-bit RGB (`dst`, 3 bytes/pixel).
    /// Returns `true` if handled via the fast `moxcms` 8-bit path; `false` if
    /// the caller should fall back to per-pixel `to_srgb`.
    pub fn convert_icc_u8_slice(
        &mut self,
        profile: &Rc<Vec<u8>>,
        n: usize,
        src: &[u8],
        dst: &mut [u8],
        intent: PdfRenderingIntent,
        bpc: bool,
    ) -> bool {
        let Some(entry) = self.get_or_compile_icc(profile, n, intent, bpc) else {
            return false;
        };
        // Only use the fast 8-bit LUT path when the input isn't Lab (Lab range
        // remapping varies) and no linear-light BPC post-pass is needed (or we
        // apply BPC cleanly below).
        if entry.data_space == DataColorSpace::Lab {
            return false;
        }
        let Some(exec) = &entry.transform_u8 else {
            return false;
        };
        if exec.transform(src, dst).is_err() {
            return false;
        }
        if let Some((scale, offset)) = entry.bpc_linear {
            for px in dst.chunks_exact_mut(3) {
                for ch in px.iter_mut() {
                    let lin = srgb_to_linear(*ch as f64 / 255.0);
                    let adj = (lin * scale + offset).clamp(0.0, 1.0);
                    *ch = (linear_to_srgb(adj) * 255.0).round() as u8;
                }
            }
        }
        true
    }

    fn try_overprint_paint(
        &mut self,
        color: &Color,
        alpha: u8,
        opm: i64,
        intent: PdfRenderingIntent,
        bpc: bool,
    ) -> Option<Paint> {
        match color.space.as_ref() {
            ColorSpace::DeviceCMYK if opm == 1 => {
                // ISO 32000-2 §8.6.7 (nonzero overprint mode): any component equal
                // to 0.0 leaves that channel undisturbed in the backdrop.
                let mut channels = [None; 4];
                for (i, slot) in channels.iter_mut().enumerate() {
                    let v = color.components.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
                    if v > 1e-6 {
                        *slot = Some(v as f32);
                    }
                }
                if channels.iter().all(Option::is_none) {
                    // All-zero CMYK with OPM == 1 paints nothing over the backdrop!
                    return Some(Paint::None);
                }
                Some(Paint::CmykOverprint { channels, alpha })
            }
            ColorSpace::Separation { name, .. } => {
                let tint = color.components.first().copied().unwrap_or(1.0).clamp(0.0, 1.0) as f32;
                if let Some(idx) = process_cmyk_index(name) {
                    let mut channels = [None; 4];
                    channels[idx] = Some(tint);
                    return Some(Paint::CmykOverprint { channels, alpha });
                }
                if name == "All" || name == "None" {
                    return None;
                }
                let rgb = self.to_srgb(&color.space, &color.components, intent, bpc);
                Some(Paint::SpotOverprint(Rgba8::from_rgb_f64(rgb, alpha as f64 / 255.0)))
            }
            ColorSpace::DeviceN { names, .. } => {
                // If all non-"None" colorants are CMYK process inks, map directly
                // into the exact CMYK channel overprint mask.
                let mut channels = [None; 4];
                let mut all_process = true;
                for (i, name) in names.iter().enumerate() {
                    if name == "None" {
                        continue;
                    }
                    if let Some(idx) = process_cmyk_index(name) {
                        let v = color.components.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
                        if opm != 1 || v > 1e-6 {
                            channels[idx] = Some(v as f32);
                        }
                    } else {
                        all_process = false;
                        break;
                    }
                }
                if all_process {
                    if channels.iter().all(Option::is_none) {
                        return Some(Paint::None);
                    }
                    return Some(Paint::CmykOverprint { channels, alpha });
                }
                let rgb = self.to_srgb(&color.space, &color.components, intent, bpc);
                Some(Paint::SpotOverprint(Rgba8::from_rgb_f64(rgb, alpha as f64 / 255.0)))
            }
            _ => None,
        }
    }

    fn eval_icc_single(
        &mut self,
        profile: &Rc<Vec<u8>>,
        n: usize,
        range: &[f64],
        c: &[f64],
        intent: PdfRenderingIntent,
        bpc: bool,
    ) -> Option<[f64; 3]> {
        let entry = self.get_or_compile_icc(profile, n, intent, bpc)?;
        let mut src = [0.0f32; 4];
        for (i, slot) in src.iter_mut().take(entry.channels).enumerate() {
            let lo = range.get(2 * i).copied().unwrap_or(0.0);
            let hi = range.get(2 * i + 1).copied().unwrap_or(1.0);
            let v = clamp_range(c.get(i).copied().unwrap_or(0.0), lo, hi);
            let norm = if entry.data_space == DataColorSpace::Lab {
                match i {
                    0 => v / 100.0,
                    _ => (v + 128.0) / 255.0,
                }
            } else if (hi - lo).abs() > 1e-12 {
                (v - lo) / (hi - lo)
            } else {
                0.0
            };
            *slot = norm.clamp(0.0, 1.0) as f32;
        }
        let mut dst = [0.0f32; 3];
        entry.transform_f32.transform(&src[..entry.channels], &mut dst).ok()?;
        let mut rgb = [
            (dst[0] as f64).clamp(0.0, 1.0),
            (dst[1] as f64).clamp(0.0, 1.0),
            (dst[2] as f64).clamp(0.0, 1.0),
        ];
        if let Some((scale, offset)) = entry.bpc_linear {
            for ch in &mut rgb {
                let lin = srgb_to_linear(*ch);
                *ch = linear_to_srgb((lin * scale + offset).clamp(0.0, 1.0));
            }
        }
        Some(rgb)
    }

    fn get_or_compile_icc(
        &mut self,
        profile: &Rc<Vec<u8>>,
        n: usize,
        intent: PdfRenderingIntent,
        bpc: bool,
    ) -> Option<&CompiledIcc> {
        let key = IccCacheKey {
            hash: fnv1a64(profile),
            len: profile.len(),
            intent,
            bpc,
        };
        if !self.icc_cache.contains_key(&key) {
            let compiled = compile_icc(profile, n, &self.srgb, intent, bpc);
            self.icc_cache.insert(key, compiled);
        }
        self.icc_cache.get(&key)?.as_ref()
    }
}

fn compile_icc(
    bytes: &[u8],
    expected_n: usize,
    srgb: &ColorProfile,
    intent: PdfRenderingIntent,
    bpc: bool,
) -> Option<CompiledIcc> {
    let src = ColorProfile::new_from_slice(bytes).ok()?;
    let (layout, channels) = match src.color_space {
        DataColorSpace::Gray => (Layout::Gray, 1),
        DataColorSpace::Rgb | DataColorSpace::Lab | DataColorSpace::Xyz => (Layout::Rgb, 3),
        DataColorSpace::Cmyk => (Layout::Rgba, 4),
        _ => return None,
    };
    if expected_n != 0 && channels != expected_n {
        return None;
    }
    let opts = TransformOptions {
        rendering_intent: intent.to_moxcms(),
        ..TransformOptions::default()
    };
    let transform_f32 = src.create_transform_f32(layout, srgb, Layout::Rgb, opts).ok()?;
    let transform_u8 = src.create_transform_8bit(layout, srgb, Layout::Rgb, opts).ok();

    let bpc_linear = if bpc && intent != PdfRenderingIntent::AbsoluteColorimetric {
        // Measure the source profile's darkest color mapped to linear sRGB luminance.
        let darkest: &[f32] = match src.color_space {
            DataColorSpace::Gray => &[0.0],
            DataColorSpace::Cmyk => &[1.0, 1.0, 1.0, 1.0],
            DataColorSpace::Lab => &[0.0, 128.0 / 255.0, 128.0 / 255.0],
            _ => &[0.0, 0.0, 0.0],
        };
        let mut out = [0.0f32; 3];
        if transform_f32.transform(darkest, &mut out).is_ok() {
            let r = srgb_to_linear((out[0] as f64).clamp(0.0, 1.0));
            let g = srgb_to_linear((out[1] as f64).clamp(0.0, 1.0));
            let b = srgb_to_linear((out[2] as f64).clamp(0.0, 1.0));
            let y_bp = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            // Apply ISO 18619 linear scale/offset only when the source black point
            // is measurably raised above zero (and safely below mid-gray).
            if y_bp > 1e-4 && y_bp < 0.35 {
                let scale = 1.0 / (1.0 - y_bp);
                let offset = 1.0 - scale;
                Some((scale, offset))
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    Some(CompiledIcc {
        channels,
        data_space: src.color_space,
        transform_f32,
        transform_u8,
        bpc_linear,
    })
}

/// True when the color space never produces visible marks (`/Separation /None`
/// or a `DeviceN` space whose colorants are all `/None`).
pub fn is_none_color(cs: &ColorSpace) -> bool {
    match cs {
        ColorSpace::Separation { name, .. } => name == "None",
        ColorSpace::DeviceN { names, .. } => !names.is_empty() && names.iter().all(|n| n == "None"),
        _ => false,
    }
}

fn process_cmyk_index(name: &str) -> Option<usize> {
    match name {
        "Cyan" => Some(0),
        "Magenta" => Some(1),
        "Yellow" => Some(2),
        "Black" => Some(3),
        _ => None,
    }
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

#[inline]
fn clamp_range(v: f64, lo: f64, hi: f64) -> f64 {
    if lo <= hi { v.clamp(lo, hi) } else { lo }
}

/// Standard PDF device CMYK-to-RGB conversion (ISO 32000-2 §10.3.5).
#[inline]
pub fn cmyk_to_srgb(c: f64, m: f64, y: f64, k: f64) -> [f64; 3] {
    [
        1.0 - (c + k).min(1.0),
        1.0 - (m + k).min(1.0),
        1.0 - (y + k).min(1.0),
    ]
}

// ------------------------------------------------ CIE / Bradford / sRGB math

/// IEC 61966-2-1 sRGB companding (linear `[0, 1]` -> sRGB `[0, 1]`).
#[inline]
pub fn linear_to_srgb(v: f64) -> f64 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.0031308 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

/// Inverse IEC 61966-2-1 sRGB transfer function (sRGB `[0, 1]` -> linear `[0, 1]`).
#[inline]
pub fn srgb_to_linear(v: f64) -> f64 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// Bradford cone-response matrix (`M_BFD`) and its exact inverse.
const M_BFD: [[f64; 3]; 3] = [
    [0.8951, 0.2664, -0.1614],
    [-0.7502, 1.7135, 0.0367],
    [0.0389, -0.0685, 1.0296],
];

const M_BFD_INV: [[f64; 3]; 3] = [
    [0.9869929054667123, -0.14705425642099013, 0.15996265166373125],
    [0.43230526972339456, 0.5183602715367776, 0.0492912282128556],
    [-0.008528664575177328, 0.04004282165408487, 0.9684866957875502],
];

#[inline]
fn mul3(m: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// Chromatically adapt CIE XYZ from `src_white` to `dst_white` using the
/// Bradford transform. Returns `xyz` unchanged if `src_white` is invalid.
pub fn bradford_adapt(xyz: [f64; 3], src_white: [f64; 3], dst_white: [f64; 3]) -> [f64; 3] {
    if (src_white[0] - dst_white[0]).abs() < 1e-6
        && (src_white[1] - dst_white[1]).abs() < 1e-6
        && (src_white[2] - dst_white[2]).abs() < 1e-6
    {
        return xyz;
    }
    let src_cone = mul3(&M_BFD, src_white);
    let dst_cone = mul3(&M_BFD, dst_white);
    if src_cone.iter().any(|&v| !v.is_finite() || v.abs() < 1e-9) {
        return xyz;
    }
    let c = mul3(&M_BFD, xyz);
    let adapted = [
        c[0] * (dst_cone[0] / src_cone[0]),
        c[1] * (dst_cone[1] / src_cone[1]),
        c[2] * (dst_cone[2] / src_cone[2]),
    ];
    mul3(&M_BFD_INV, adapted)
}

/// Convert CIE XYZ (with `white` reference white point) to sRGB `[0, 1]^3`,
/// applying Bradford chromatic adaptation unless `intent == AbsoluteColorimetric`,
/// plus optional ISO 18619 black point compensation when `black` is non-zero.
pub fn xyz_to_srgb(
    xyz: [f64; 3],
    white: [f64; 3],
    black: [f64; 3],
    intent: PdfRenderingIntent,
    bpc: bool,
) -> [f64; 3] {
    let mut d65 = if intent == PdfRenderingIntent::AbsoluteColorimetric {
        xyz
    } else {
        bradford_adapt(xyz, white, D65_WHITE)
    };

    if bpc && intent != PdfRenderingIntent::AbsoluteColorimetric {
        let bp_d65 = bradford_adapt(black, white, D65_WHITE);
        let y_bp = bp_d65[1];
        if y_bp > 1e-4 && y_bp < 0.35 {
            let scale = 1.0 / (1.0 - y_bp);
            for (ch, w) in d65.iter_mut().zip(D65_WHITE.iter()) {
                *ch = (*ch - w * y_bp) * scale;
            }
        }
    }

    let r = 3.2404542 * d65[0] - 1.5371385 * d65[1] - 0.4985314 * d65[2];
    let g = -0.9692660 * d65[0] + 1.8760108 * d65[1] + 0.0415560 * d65[2];
    let b = 0.0556434 * d65[0] - 0.2040259 * d65[1] + 1.0572252 * d65[2];
    [linear_to_srgb(r), linear_to_srgb(g), linear_to_srgb(b)]
}

/// ISO 32000-2 §8.6.5.2 (Table 62): `CalGray` -> CIE XYZ -> sRGB.
pub fn cal_gray_to_srgb(
    a: f64,
    white: [f64; 3],
    black: [f64; 3],
    gamma: f64,
    intent: PdfRenderingIntent,
    bpc: bool,
) -> [f64; 3] {
    let ag = a.clamp(0.0, 1.0).powf(gamma.max(1e-6));
    let xyz = [white[0] * ag, white[1] * ag, white[2] * ag];
    xyz_to_srgb(xyz, white, black, intent, bpc)
}

/// ISO 32000-2 §8.6.5.3 (Table 63): `CalRGB` -> CIE XYZ -> sRGB.
pub fn cal_rgb_to_srgb(
    abc: [f64; 3],
    white: [f64; 3],
    black: [f64; 3],
    gamma: [f64; 3],
    m: [f64; 9],
    intent: PdfRenderingIntent,
    bpc: bool,
) -> [f64; 3] {
    let ag = abc[0].clamp(0.0, 1.0).powf(gamma[0].max(1e-6));
    let bg = abc[1].clamp(0.0, 1.0).powf(gamma[1].max(1e-6));
    let cg = abc[2].clamp(0.0, 1.0).powf(gamma[2].max(1e-6));
    // PDF Matrix is [XA YA ZA XB YB ZB XC YC ZC].
    let xyz = [
        m[0] * ag + m[3] * bg + m[6] * cg,
        m[1] * ag + m[4] * bg + m[7] * cg,
        m[2] * ag + m[5] * bg + m[8] * cg,
    ];
    xyz_to_srgb(xyz, white, black, intent, bpc)
}

/// ISO 32000-2 §8.6.5.4 (Table 64): CIE `L*a*b*` -> CIE XYZ -> sRGB.
pub fn lab_to_srgb(
    l: f64,
    a: f64,
    b: f64,
    white: [f64; 3],
    black: [f64; 3],
    intent: PdfRenderingIntent,
    bpc: bool,
) -> [f64; 3] {
    let gfun = |x: f64| {
        if x >= 6.0 / 29.0 {
            x * x * x
        } else {
            (108.0 / 841.0) * (x - 4.0 / 29.0)
        }
    };
    let m = (l + 16.0) / 116.0;
    let lx = m + a / 500.0;
    let nz = m - b / 200.0;
    let xyz = [white[0] * gfun(lx), white[1] * gfun(m), white[2] * gfun(nz)];
    xyz_to_srgb(xyz, white, black, intent, bpc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cal_gray_linear_gamma_brightens_midpoint() {
        // With Gamma 1.0, A = 0.5 is linear luminance 0.5 -> sRGB ~0.735 (187).
        let rgb = cal_gray_to_srgb(0.5, D65_WHITE, [0.0; 3], 1.0, PdfRenderingIntent::RelativeColorimetric, false);
        let u = (rgb[0] * 255.0).round() as u8;
        assert!((u as i16 - 188).abs() <= 2, "got {u}");
    }

    #[test]
    fn cal_rgb_d50_adapts_white_relative_vs_absolute() {
        // Matrix whose column sums equal D50 white point.
        let m = [0.43607, 0.22250, 0.01393, 0.38506, 0.71689, 0.09710, 0.14308, 0.06061, 0.71417];
        let rel = cal_rgb_to_srgb([1.0, 1.0, 1.0], D50_WHITE, [0.0; 3], [2.2, 2.2, 2.2], m, PdfRenderingIntent::RelativeColorimetric, false);
        let abs = cal_rgb_to_srgb([1.0, 1.0, 1.0], D50_WHITE, [0.0; 3], [2.2, 2.2, 2.2], m, PdfRenderingIntent::AbsoluteColorimetric, false);
        // RelativeColorimetric adapts D50 white cleanly to D65 [1, 1, 1].
        assert!((rel[0] - 1.0).abs() < 0.01 && (rel[1] - 1.0).abs() < 0.01 && (rel[2] - 1.0).abs() < 0.01, "rel={rel:?}");
        // AbsoluteColorimetric preserves D50's warmer (lower blue) white point on D65 display.
        assert!(abs[2] < 0.92, "expected warm white without adaptation, abs={abs:?}");
    }

    #[test]
    fn icc_srgb_round_trips_through_moxcms() {
        let srgb_bytes = ColorProfile::new_srgb().encode().expect("encode sRGB ICC");
        let mut ctx = ColorContext::default();
        let cs = ColorSpace::ICCBased {
            n: 3,
            alternate: Rc::new(ColorSpace::DeviceRGB),
            range: vec![0.0, 1.0, 0.0, 1.0, 0.0, 1.0],
            profile: Some(Rc::new(srgb_bytes)),
        };
        let out = ctx.to_srgb(&cs, &[0.2, 0.6, 0.9], PdfRenderingIntent::RelativeColorimetric, true);
        assert!((out[0] - 0.2).abs() < 0.02, "out={out:?}");
        assert!((out[1] - 0.6).abs() < 0.02, "out={out:?}");
        assert!((out[2] - 0.9).abs() < 0.02, "out={out:?}");
    }

    #[test]
    fn bpc_disabled_under_absolute_colorimetric() {
        let ctx = ColorContext::default();
        let mut gs = GraphicsState::new(pdf_core::content::Matrix::IDENTITY);
        gs.black_point_compensation = "ON".into();
        gs.rendering_intent = "RelativeColorimetric".into();
        assert!(ctx.effective_bpc(&gs));
        gs.rendering_intent = "AbsoluteColorimetric".into();
        assert!(!ctx.effective_bpc(&gs));
    }
}
