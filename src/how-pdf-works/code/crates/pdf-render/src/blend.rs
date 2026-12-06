//! Chapter 16: PDF blend modes (ISO 32000-2 §11.3.5, Tables 134–135) and
//! general alpha compositing on premultiplied RGBA8 pixels (§11.3.3).
//!
//! Covers all 16 standard PDF blend modes:
//! - 12 separable modes (`Normal`/`Compatible`, `Multiply`, `Screen`, `Overlay`,
//!   `Darken`, `Lighten`, `ColorDodge`, `ColorBurn`, `HardLight`, `SoftLight`,
//!   `Difference`, `Exclusion`), including the PDF 2.0 continuous edge cases
//!   for `ColorDodge(0, 1) = 0` and `ColorBurn(1, 0) = 1`.
//! - 4 non-separable HSL modes (`Hue`, `Saturation`, `Color`, `Luminosity`)
//!   using exact ISO 32000-2 `Lum`, `Sat`, `ClipColor`, `SetLum`, and `SetSat`.

use crate::pixmap::Rgba8;

/// All 16 standard PDF blend modes (ISO 32000-2 Tables 134 and 135).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BlendMode {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
    Hue,
    Saturation,
    Color,
    Luminosity,
}

impl BlendMode {
    /// All 16 standard PDF blend modes in ISO 32000-2 Table 134 + Table 135 order.
    pub const ALL: [BlendMode; 16] = [
        BlendMode::Normal,
        BlendMode::Multiply,
        BlendMode::Screen,
        BlendMode::Overlay,
        BlendMode::Darken,
        BlendMode::Lighten,
        BlendMode::ColorDodge,
        BlendMode::ColorBurn,
        BlendMode::HardLight,
        BlendMode::SoftLight,
        BlendMode::Difference,
        BlendMode::Exclusion,
        BlendMode::Hue,
        BlendMode::Saturation,
        BlendMode::Color,
        BlendMode::Luminosity,
    ];

    /// Parse a PDF `/BM` name into a `BlendMode`.
    /// Unknown names and legacy `/Compatible` map to `BlendMode::Normal`
    /// (ISO 32000-2 §11.3.5.2, Table 134).
    pub fn from_pdf(name: &str) -> BlendMode {
        match name {
            "Normal" | "Compatible" => BlendMode::Normal,
            "Multiply" => BlendMode::Multiply,
            "Screen" => BlendMode::Screen,
            "Overlay" => BlendMode::Overlay,
            "Darken" => BlendMode::Darken,
            "Lighten" => BlendMode::Lighten,
            "ColorDodge" => BlendMode::ColorDodge,
            "ColorBurn" => BlendMode::ColorBurn,
            "HardLight" => BlendMode::HardLight,
            "SoftLight" => BlendMode::SoftLight,
            "Difference" => BlendMode::Difference,
            "Exclusion" => BlendMode::Exclusion,
            "Hue" => BlendMode::Hue,
            "Saturation" => BlendMode::Saturation,
            "Color" => BlendMode::Color,
            "Luminosity" => BlendMode::Luminosity,
            _ => BlendMode::Normal,
        }
    }

    /// Canonical PDF name for this blend mode.
    pub fn pdf_name(self) -> &'static str {
        match self {
            BlendMode::Normal => "Normal",
            BlendMode::Multiply => "Multiply",
            BlendMode::Screen => "Screen",
            BlendMode::Overlay => "Overlay",
            BlendMode::Darken => "Darken",
            BlendMode::Lighten => "Lighten",
            BlendMode::ColorDodge => "ColorDodge",
            BlendMode::ColorBurn => "ColorBurn",
            BlendMode::HardLight => "HardLight",
            BlendMode::SoftLight => "SoftLight",
            BlendMode::Difference => "Difference",
            BlendMode::Exclusion => "Exclusion",
            BlendMode::Hue => "Hue",
            BlendMode::Saturation => "Saturation",
            BlendMode::Color => "Color",
            BlendMode::Luminosity => "Luminosity",
        }
    }

    #[inline]
    pub fn is_separable(self) -> bool {
        !matches!(
            self,
            BlendMode::Hue | BlendMode::Saturation | BlendMode::Color | BlendMode::Luminosity
        )
    }
}

/// Evaluate a separable blend function `B(cb, cs)` on single channel values in `[0.0, 1.0]`
/// (ISO 32000-2 §11.3.5.2, Table 134).
#[inline]
pub fn blend_separable(mode: BlendMode, cb: f32, cs: f32) -> f32 {
    match mode {
        BlendMode::Normal => cs,
        BlendMode::Multiply => cb * cs,
        BlendMode::Screen => cb + cs - cb * cs,
        BlendMode::Overlay => hard_light(cs, cb),
        BlendMode::Darken => cb.min(cs),
        BlendMode::Lighten => cb.max(cs),
        // ISO 32000-2:2020 Table 134: cb == 0 always yields 0 (even when cs == 1).
        BlendMode::ColorDodge => {
            if cb <= 0.0 {
                0.0
            } else if cb >= 1.0 - cs {
                1.0
            } else {
                (cb / (1.0 - cs)).clamp(0.0, 1.0)
            }
        }
        // ISO 32000-2:2020 Table 134: cb == 1 always yields 1 (even when cs == 0).
        BlendMode::ColorBurn => {
            if cb >= 1.0 {
                1.0
            } else if 1.0 - cb >= cs {
                0.0
            } else {
                (1.0 - (1.0 - cb) / cs).clamp(0.0, 1.0)
            }
        }
        BlendMode::HardLight => hard_light(cb, cs),
        BlendMode::SoftLight => soft_light(cb, cs),
        BlendMode::Difference => (cb - cs).abs(),
        BlendMode::Exclusion => cb + cs - 2.0 * cb * cs,
        // Non-separable modes should go through `blend_rgb`.
        BlendMode::Hue | BlendMode::Saturation | BlendMode::Color | BlendMode::Luminosity => cs,
    }
}

#[inline]
fn hard_light(cb: f32, cs: f32) -> f32 {
    if cs <= 0.5 {
        cb * (2.0 * cs)
    } else {
        let s = 2.0 * cs - 1.0;
        cb + s - cb * s
    }
}

#[inline]
fn soft_light(cb: f32, cs: f32) -> f32 {
    if cs <= 0.5 {
        cb - (1.0 - 2.0 * cs) * cb * (1.0 - cb)
    } else {
        let d = if cb <= 0.25 {
            ((16.0 * cb - 12.0) * cb + 4.0) * cb
        } else {
            cb.sqrt()
        };
        cb + (2.0 * cs - 1.0) * (d - cb)
    }
}

/// ISO 32000-2 §11.3.5.3 luminosity `Lum(C) = 0.30*R + 0.59*G + 0.11*B`.
#[inline]
pub fn lum(c: [f32; 3]) -> f32 {
    0.30 * c[0] + 0.59 * c[1] + 0.11 * c[2]
}

/// ISO 32000-2 §11.3.5.3 saturation `Sat(C) = max(R, G, B) - min(R, G, B)`.
#[inline]
pub fn sat(c: [f32; 3]) -> f32 {
    c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2])
}

/// ISO 32000-2 §11.3.5.3 `ClipColor(C)`: brings out-of-gamut RGB components
/// back into `[0, 1]` while preserving `Lum(C)` and hue.
#[inline]
pub fn clip_color(mut c: [f32; 3]) -> [f32; 3] {
    let l = lum(c);
    let n = c[0].min(c[1]).min(c[2]);
    let x = c[0].max(c[1]).max(c[2]);
    if n < 0.0 && l > n {
        let scale = l / (l - n);
        c[0] = l + (c[0] - l) * scale;
        c[1] = l + (c[1] - l) * scale;
        c[2] = l + (c[2] - l) * scale;
    }
    if x > 1.0 && x > l {
        let scale = (1.0 - l) / (x - l);
        c[0] = l + (c[0] - l) * scale;
        c[1] = l + (c[1] - l) * scale;
        c[2] = l + (c[2] - l) * scale;
    }
    [c[0].clamp(0.0, 1.0), c[1].clamp(0.0, 1.0), c[2].clamp(0.0, 1.0)]
}

/// ISO 32000-2 §11.3.5.3 `SetLum(C, l)`.
#[inline]
pub fn set_lum(c: [f32; 3], l: f32) -> [f32; 3] {
    let d = l - lum(c);
    clip_color([c[0] + d, c[1] + d, c[2] + d])
}

/// ISO 32000-2 §11.3.5.3 `SetSat(C, s)`.
#[inline]
pub fn set_sat(c: [f32; 3], s: f32) -> [f32; 3] {
    // Sort the 3 channel indices in ascending order: c[min_i] <= c[mid_i] <= c[max_i].
    let mut idx = [0usize, 1, 2];
    if c[idx[0]] > c[idx[1]] {
        idx.swap(0, 1);
    }
    if c[idx[1]] > c[idx[2]] {
        idx.swap(1, 2);
    }
    if c[idx[0]] > c[idx[1]] {
        idx.swap(0, 1);
    }
    let (min_i, mid_i, max_i) = (idx[0], idx[1], idx[2]);
    let mut out = [0.0f32; 3];
    let span = c[max_i] - c[min_i];
    if span > 0.0 {
        out[mid_i] = ((c[mid_i] - c[min_i]) * s) / span;
        out[max_i] = s;
    }
    out[min_i] = 0.0;
    out
}

/// Evaluate `B(C_b, C_s)` for any of the 16 standard PDF blend modes on
/// straight RGB colors in `[0.0, 1.0]`.
#[inline]
pub fn blend_rgb(mode: BlendMode, cb: [f32; 3], cs: [f32; 3]) -> [f32; 3] {
    match mode {
        BlendMode::Normal => cs,
        BlendMode::Hue => set_lum(set_sat(cs, sat(cb)), lum(cb)),
        BlendMode::Saturation => set_lum(set_sat(cb, sat(cs)), lum(cb)),
        BlendMode::Color => set_lum(cs, lum(cb)),
        BlendMode::Luminosity => set_lum(cb, lum(cs)),
        separable => [
            blend_separable(separable, cb[0], cs[0]),
            blend_separable(separable, cb[1], cs[1]),
            blend_separable(separable, cb[2], cs[2]),
        ],
    }
}

/// Composite straight `src` (modulated by coverage `cov`) onto premultiplied
/// `dst` using `mode` (ISO 32000-2 §11.3.3).
///
/// Uses the fast integer Porter-Duff `source-over` path when `mode == BlendMode::Normal`.
#[inline]
pub fn composite_premul(dst: [u8; 4], src: Rgba8, cov: u8, mode: BlendMode) -> [u8; 4] {
    if cov == 0 || src.a == 0 {
        return dst;
    }
    let sa_u8 = if cov == 255 {
        src.a
    } else if src.a == 255 {
        cov
    } else {
        ((src.a as u16 * cov as u16 + 127) / 255) as u8
    };
    if sa_u8 == 0 {
        return dst;
    }

    // Fast integer Porter-Duff source-over for Normal blend mode (or transparent backdrop).
    if mode == BlendMode::Normal || dst[3] == 0 {
        if sa_u8 == 255 {
            return [src.r, src.g, src.b, 255];
        }
        let sa16 = sa_u8 as u16;
        let inv = 255 - sa16;
        let sr = (src.r as u16 * sa16 + 127) / 255;
        let sg = (src.g as u16 * sa16 + 127) / 255;
        let sb = (src.b as u16 * sa16 + 127) / 255;
        return [
            (sr + (dst[0] as u16 * inv + 127) / 255).min(255) as u8,
            (sg + (dst[1] as u16 * inv + 127) / 255).min(255) as u8,
            (sb + (dst[2] as u16 * inv + 127) / 255).min(255) as u8,
            (sa16 + (dst[3] as u16 * inv + 127) / 255).min(255) as u8,
        ];
    }

    // General ISO 32000-2 §11.3.3 compositing in premultiplied float:
    //   α_r = α_b + α_s - α_b * α_s
    //   α_r * C_r = (1 - α_s) * (α_b * C_b) + α_s * ((1 - α_b) * C_s + α_b * B(C_b, C_s))
    let alpha_s = (src.a as f32 / 255.0) * (cov as f32 / 255.0);
    let alpha_b = dst[3] as f32 / 255.0;
    let pb = [dst[0] as f32 / 255.0, dst[1] as f32 / 255.0, dst[2] as f32 / 255.0];
    let inv_ab = 1.0 / alpha_b;
    let cb = [
        (pb[0] * inv_ab).clamp(0.0, 1.0),
        (pb[1] * inv_ab).clamp(0.0, 1.0),
        (pb[2] * inv_ab).clamp(0.0, 1.0),
    ];
    let cs = [src.r as f32 / 255.0, src.g as f32 / 255.0, src.b as f32 / 255.0];
    let b = blend_rgb(mode, cb, cs);

    let alpha_r = (alpha_b + alpha_s - alpha_b * alpha_s).clamp(0.0, 1.0);
    let one_minus_as = 1.0 - alpha_s;
    let one_minus_ab = 1.0 - alpha_b;
    let pr = one_minus_as * pb[0] + alpha_s * (one_minus_ab * cs[0] + alpha_b * b[0]);
    let pg = one_minus_as * pb[1] + alpha_s * (one_minus_ab * cs[1] + alpha_b * b[1]);
    let pb_out = one_minus_as * pb[2] + alpha_s * (one_minus_ab * cs[2] + alpha_b * b[2]);

    let a_out = (alpha_r * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
    [
        (pr * 255.0 + 0.5).clamp(0.0, a_out as f32) as u8,
        (pg * 255.0 + 0.5).clamp(0.0, a_out as f32) as u8,
        (pb_out * 255.0 + 0.5).clamp(0.0, a_out as f32) as u8,
        a_out,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_sixteen_blend_modes_parse_and_round_trip() {
        for mode in BlendMode::ALL {
            assert_eq!(BlendMode::from_pdf(mode.pdf_name()), mode);
        }
        assert_eq!(BlendMode::from_pdf("Compatible"), BlendMode::Normal);
        assert_eq!(BlendMode::from_pdf("UnknownFutureMode"), BlendMode::Normal);
    }

    #[test]
    fn separable_edge_cases_match_pdf_2_0_table_134() {
        // ISO 32000-2:2020 continuous edge cases:
        assert_eq!(blend_separable(BlendMode::ColorDodge, 0.0, 1.0), 0.0);
        assert_eq!(blend_separable(BlendMode::ColorBurn, 1.0, 0.0), 1.0);

        // Normal, Multiply, Screen, Darken, Lighten, Difference, Exclusion:
        assert!((blend_separable(BlendMode::Multiply, 0.5, 0.4) - 0.2).abs() < 1e-6);
        assert!((blend_separable(BlendMode::Screen, 0.5, 0.5) - 0.75).abs() < 1e-6);
        assert!((blend_separable(BlendMode::Difference, 0.3, 0.8) - 0.5).abs() < 1e-6);
        assert!((blend_separable(BlendMode::Exclusion, 0.5, 0.5) - 0.5).abs() < 1e-6);

        // Overlay(cb, cs) == HardLight(cs, cb)
        for &cb in &[0.1f32, 0.4, 0.7, 0.9] {
            for &cs in &[0.2f32, 0.5, 0.8] {
                let ov = blend_separable(BlendMode::Overlay, cb, cs);
                let hl = blend_separable(BlendMode::HardLight, cs, cb);
                assert!((ov - hl).abs() < 1e-6, "cb={cb} cs={cs} ov={ov} hl={hl}");
            }
        }

        // SoftLight at cs = 0.5 is identity: B(cb, 0.5) = cb
        for &cb in &[0.0f32, 0.15, 0.25, 0.6, 1.0] {
            assert!((blend_separable(BlendMode::SoftLight, cb, 0.5) - cb).abs() < 1e-6);
        }
    }

    #[test]
    fn non_separable_hsl_modes_preserve_luminosity_and_gamut() {
        let cb = [0.2, 0.5, 0.8];
        let cs = [0.9, 0.2, 0.1];
        let c_color = blend_rgb(BlendMode::Color, cb, cs);
        let c_lum = blend_rgb(BlendMode::Luminosity, cb, cs);
        let c_hue = blend_rgb(BlendMode::Hue, cb, cs);
        let c_sat = blend_rgb(BlendMode::Saturation, cb, cs);

        // Color keeps backdrop's luminosity; Luminosity adopts source's luminosity.
        assert!((lum(c_color) - lum(cb)).abs() < 1e-4, "lum(Color)={} vs {}", lum(c_color), lum(cb));
        assert!((lum(c_lum) - lum(cs)).abs() < 1e-4, "lum(Lum)={} vs {}", lum(c_lum), lum(cs));
        assert!((lum(c_hue) - lum(cb)).abs() < 1e-4);
        assert!((lum(c_sat) - lum(cb)).abs() < 1e-4);

        // All channels stay inside [0, 1].
        for c in [c_color, c_lum, c_hue, c_sat] {
            for ch in c {
                assert!((0.0..=1.0).contains(&ch), "out of gamut: {c:?}");
            }
        }

        // ClipColor preserves luminosity even when pushing bright yellow high.
        let clipped = set_lum([1.0, 1.0, 0.0], 0.95);
        assert!((lum(clipped) - 0.95).abs() < 1e-4);
        assert!(clipped.iter().all(|&v| (0.0..=1.0).contains(&v)));
    }

    #[test]
    fn multiply_compositing_on_opaque_and_transparent_backdrop() {
        // Pure red over pure blue with Multiply -> black
        let dst = [0, 0, 255, 255];
        let out = composite_premul(dst, Rgba8 { r: 255, g: 0, b: 0, a: 255 }, 255, BlendMode::Multiply);
        assert_eq!(out, [0, 0, 0, 255]);

        // Over transparent backdrop -> pure source color (no backdrop to multiply)
        let out_t = composite_premul([0, 0, 0, 0], Rgba8 { r: 255, g: 0, b: 0, a: 255 }, 255, BlendMode::Multiply);
        assert_eq!(out_t, [255, 0, 0, 255]);

        // Screen of pure red and pure green -> yellow
        let out_s = composite_premul([255, 0, 0, 255], Rgba8 { r: 0, g: 255, b: 0, a: 255 }, 255, BlendMode::Screen);
        assert_eq!(out_s, [255, 255, 0, 255]);
    }
}
