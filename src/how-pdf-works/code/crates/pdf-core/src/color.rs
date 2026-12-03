//! Chapter 18: color spaces (ISO 32000-1, 8.6). Each space knows how many
//! components it takes, what color it starts with, and how to turn its
//! components into RGB for a screen. The device spaces are converted with
//! the simple formulas most viewers use; ICC profiles are not applied
//! (ICCBased spaces use their /Alternate), which is a choice of this
//! library, not of the standard.

use crate::document::Document;
use crate::functions::Function;
use crate::object::{Dictionary, Object};
use std::rc::Rc;

#[derive(Debug, Clone)]
pub enum ColorSpace {
    DeviceGray,
    DeviceRGB,
    DeviceCMYK,
    CalGray,
    CalRGB,
    Lab { white: [f64; 3], range: [f64; 4] },
    /// N components, the space to use instead of the profile, and Range.
    ICCBased { n: usize, alternate: Rc<ColorSpace>, range: Vec<f64> },
    Indexed { base: Rc<ColorSpace>, hival: usize, lookup: Vec<u8> },
    Separation { name: String, alternate: Rc<ColorSpace>, tint: Rc<Function> },
    DeviceN { names: Vec<String>, alternate: Rc<ColorSpace>, tint: Rc<Function> },
    /// The pattern color space; the underlying space for uncolored
    /// tiling patterns, if given.
    Pattern(Option<Rc<ColorSpace>>),
}

const MAX_DEPTH: usize = crate::limits::COLOR_SPACE_DEPTH;

/// Clamp that tolerates a damaged range with min > max.
fn clampr(v: f64, lo: f64, hi: f64) -> f64 {
    if lo <= hi { v.clamp(lo, hi) } else { lo }
}

fn name_of(o: &Object) -> Option<String> {
    o.as_name().map(|n| String::from_utf8_lossy(&n.0).into_owned())
}

impl ColorSpace {
    /// Read a color space from its name or array. Names other than the
    /// device families are looked up in the /ColorSpace resource
    /// dictionary, if one is given.
    pub fn load(doc: &Document, obj: &Object, resources: Option<&Dictionary>) -> Result<ColorSpace, String> {
        Self::load_depth(doc, obj, resources, 0)
    }

    fn load_depth(doc: &Document, obj: &Object, res: Option<&Dictionary>, depth: usize) -> Result<ColorSpace, String> {
        if depth > MAX_DEPTH {
            return Err("color spaces nested too deeply".into());
        }
        let obj = doc.resolve(obj).map_err(|e| e.to_string())?;
        let sub = |o: &Object| Self::load_depth(doc, o, res, depth + 1).map(Rc::new);
        match &obj {
            Object::Name(n) => match n.0.as_slice() {
                b"DeviceGray" | b"G" => Ok(ColorSpace::DeviceGray),
                b"DeviceRGB" | b"RGB" => Ok(ColorSpace::DeviceRGB),
                b"DeviceCMYK" | b"CMYK" => Ok(ColorSpace::DeviceCMYK),
                b"Pattern" => Ok(ColorSpace::Pattern(None)),
                // Abbreviations used in inline images (Table 93) that name
                // the Indexed family need an array, so are not handled here.
                other => {
                    let named = res
                        .and_then(|r| r.get("ColorSpace"))
                        .and_then(|cs| doc.resolve(cs).ok())
                        .and_then(|cs| cs.as_dict().and_then(|d| d.get(&String::from_utf8_lossy(other))).cloned());
                    match named {
                        Some(o) => Self::load_depth(doc, &o, None, depth + 1),
                        None => Err(format!("color space /{} not found", String::from_utf8_lossy(other))),
                    }
                }
            },
            Object::Array(a) if !a.is_empty() => {
                let family = name_of(&a[0]).ok_or("color space array does not start with a name")?;
                let dict = |i: usize| a.get(i).and_then(|o| doc.resolve(o).ok());
                match family.as_str() {
                    "DeviceGray" | "G" => Ok(ColorSpace::DeviceGray),
                    "DeviceRGB" | "RGB" => Ok(ColorSpace::DeviceRGB),
                    "DeviceCMYK" | "CMYK" => Ok(ColorSpace::DeviceCMYK),
                    "CalGray" => Ok(ColorSpace::CalGray),
                    "CalRGB" => Ok(ColorSpace::CalRGB),
                    "Lab" => {
                        let d = dict(1).and_then(|o| o.as_dict().cloned()).unwrap_or_default();
                        let f = |k: &str, n: usize, def: &[f64]| -> Vec<f64> {
                            d.get(k).and_then(Object::as_array).map(|v| v.iter().filter_map(Object::as_f64).collect::<Vec<_>>()).filter(|v| v.len() == n).unwrap_or(def.to_vec())
                        };
                        let w = f("WhitePoint", 3, &[0.9505, 1.0, 1.089]);
                        let r = f("Range", 4, &[-100.0, 100.0, -100.0, 100.0]);
                        Ok(ColorSpace::Lab { white: [w[0], w[1], w[2]], range: [r[0], r[1], r[2], r[3]] })
                    }
                    "ICCBased" => {
                        let s = dict(1).ok_or("ICCBased has no stream")?;
                        let d = match &s {
                            Object::Stream(st) => st.dict.clone(),
                            _ => return Err("ICCBased operand is not a stream".into()),
                        };
                        let n = d.get("N").and_then(Object::as_i64).unwrap_or(0) as usize;
                        let alternate = match d.get("Alternate") {
                            Some(alt) => sub(alt)?,
                            None => Rc::new(match n {
                                1 => ColorSpace::DeviceGray,
                                3 => ColorSpace::DeviceRGB,
                                4 => ColorSpace::DeviceCMYK,
                                _ => return Err(format!("ICCBased /N {n} is not 1, 3 or 4")),
                            }),
                        };
                        let range = d.get("Range").and_then(Object::as_array).map(|v| v.iter().filter_map(Object::as_f64).collect()).unwrap_or_else(|| [0.0, 1.0].repeat(n));
                        Ok(ColorSpace::ICCBased { n, alternate, range })
                    }
                    "Indexed" | "I" => {
                        let base = sub(a.get(1).ok_or("Indexed has no base")?)?;
                        let hival = a.get(2).and_then(Object::as_i64).ok_or("Indexed has no hival")?.clamp(0, 255) as usize;
                        let lookup = match dict(3) {
                            Some(Object::String(s)) => s.bytes,
                            Some(Object::Stream(s)) => crate::filters::decode_stream(&s).map_err(|e| e.to_string())?,
                            _ => return Err("Indexed lookup is missing".into()),
                        };
                        Ok(ColorSpace::Indexed { base, hival, lookup })
                    }
                    "Separation" => Ok(ColorSpace::Separation {
                        name: a.get(1).and_then(name_of).unwrap_or_default(),
                        alternate: sub(a.get(2).ok_or("Separation has no alternate space")?)?,
                        tint: Rc::new(Function::load(doc, a.get(3).ok_or("Separation has no tint transform")?)?),
                    }),
                    "DeviceN" => {
                        let names = dict(1).and_then(|o| o.as_array().map(|v| v.iter().filter_map(name_of).collect())).unwrap_or_default();
                        Ok(ColorSpace::DeviceN {
                            names,
                            alternate: sub(a.get(2).ok_or("DeviceN has no alternate space")?)?,
                            tint: Rc::new(Function::load(doc, a.get(3).ok_or("DeviceN has no tint transform")?)?),
                        })
                    }
                    "Pattern" => Ok(ColorSpace::Pattern(match a.get(1) {
                        Some(u) => Some(sub(u)?),
                        None => None,
                    })),
                    other => Err(format!("unknown color space family {other}")),
                }
            }
            o => Err(format!("a color space cannot be a {}", o.kind())),
        }
    }

    pub fn family(&self) -> &'static str {
        match self {
            ColorSpace::DeviceGray => "DeviceGray",
            ColorSpace::DeviceRGB => "DeviceRGB",
            ColorSpace::DeviceCMYK => "DeviceCMYK",
            ColorSpace::CalGray => "CalGray",
            ColorSpace::CalRGB => "CalRGB",
            ColorSpace::Lab { .. } => "Lab",
            ColorSpace::ICCBased { .. } => "ICCBased",
            ColorSpace::Indexed { .. } => "Indexed",
            ColorSpace::Separation { .. } => "Separation",
            ColorSpace::DeviceN { .. } => "DeviceN",
            ColorSpace::Pattern(_) => "Pattern",
        }
    }

    /// Components per color (for Pattern, those of the underlying space).
    pub fn components(&self) -> usize {
        match self {
            ColorSpace::DeviceGray | ColorSpace::CalGray | ColorSpace::Indexed { .. } | ColorSpace::Separation { .. } => 1,
            ColorSpace::DeviceRGB | ColorSpace::CalRGB | ColorSpace::Lab { .. } => 3,
            ColorSpace::DeviceCMYK => 4,
            ColorSpace::ICCBased { n, .. } => *n,
            ColorSpace::DeviceN { names, .. } => names.len(),
            ColorSpace::Pattern(u) => u.as_ref().map_or(0, |u| u.components()),
        }
    }

    /// The color set by CS/cs (ISO 32000-1, 8.6.5 to 8.6.6).
    pub fn initial(&self) -> Vec<f64> {
        match self {
            ColorSpace::DeviceCMYK => vec![0.0, 0.0, 0.0, 1.0],
            ColorSpace::Separation { .. } | ColorSpace::DeviceN { .. } => vec![1.0; self.components()],
            ColorSpace::Lab { range, .. } => vec![0.0, clampr(0.0f64, range[0], range[1]), clampr(0.0f64, range[2], range[3])],
            ColorSpace::ICCBased { range, n, .. } => (0..*n).map(|i| clampr(0.0f64, range[2 * i], range[2 * i + 1])).collect(),
            ColorSpace::Pattern(_) => vec![],
            _ => vec![0.0; self.components()],
        }
    }

    /// The image Decode array to use when an image gives none (8.9.5.2).
    pub fn default_decode(&self, bpc: u32) -> Vec<f64> {
        match self {
            ColorSpace::Indexed { .. } => vec![0.0, (2f64).powi(bpc as i32) - 1.0],
            ColorSpace::Lab { range, .. } => vec![0.0, 100.0, range[0], range[1], range[2], range[3]],
            ColorSpace::ICCBased { range, .. } => range.clone(),
            _ => [0.0, 1.0].repeat(self.components()),
        }
    }

    /// Convert to RGB in 0..=1.
    pub fn to_rgb(&self, c: &[f64]) -> [f64; 3] {
        let g = |i: usize| c.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        match self {
            ColorSpace::DeviceGray | ColorSpace::CalGray => [g(0), g(0), g(0)],
            ColorSpace::DeviceRGB | ColorSpace::CalRGB => [g(0), g(1), g(2)],
            // The naive conversion: each ink removes its complement.
            ColorSpace::DeviceCMYK => {
                let k = g(3);
                [1.0 - (g(0) + k).min(1.0), 1.0 - (g(1) + k).min(1.0), 1.0 - (g(2) + k).min(1.0)]
            }
            ColorSpace::Lab { white, range } => {
                let l = c.first().copied().unwrap_or(0.0).clamp(0.0, 100.0);
                let a = clampr(c.get(1).copied().unwrap_or(0.0), range[0], range[1]);
                let b = clampr(c.get(2).copied().unwrap_or(0.0), range[2], range[3]);
                lab_to_rgb(l, a, b, *white)
            }
            ColorSpace::ICCBased { alternate, .. } => alternate.to_rgb(c),
            ColorSpace::Indexed { base, hival, lookup } => {
                let i = c.first().copied().unwrap_or(0.0).round().clamp(0.0, *hival as f64) as usize;
                let m = base.components();
                let dec = base.default_decode(8);
                let comps: Vec<f64> = (0..m)
                    .map(|j| {
                        let byte = lookup.get(i * m + j).copied().unwrap_or(0) as f64;
                        crate::functions::interpolate(byte, 0.0, 255.0, dec[2 * j], dec[2 * j + 1])
                    })
                    .collect();
                base.to_rgb(&comps)
            }
            ColorSpace::Separation { name, alternate, tint } => {
                if name == "None" {
                    return [1.0, 1.0, 1.0];
                }
                alternate.to_rgb(&tint.eval(&c[..c.len().min(1)]))
            }
            ColorSpace::DeviceN { alternate, tint, .. } => alternate.to_rgb(&tint.eval(c)),
            ColorSpace::Pattern(Some(u)) => u.to_rgb(c),
            ColorSpace::Pattern(None) => [0.0, 0.0, 0.0],
        }
    }
}

/// L*a*b* to sRGB: the two stages of ISO 32000-1 8.6.5.4 to get XYZ, then
/// the standard XYZ (D65) to linear sRGB matrix and sRGB gamma. The white
/// point is adapted by scaling (von Kries without a cone space), a
/// simplification.
pub fn lab_to_rgb(l: f64, a: f64, b: f64, white: [f64; 3]) -> [f64; 3] {
    let gfun = |x: f64| if x >= 6.0 / 29.0 { x * x * x } else { 108.0 / 841.0 * (x - 4.0 / 29.0) };
    let m = (l + 16.0) / 116.0;
    let lx = m + a / 500.0;
    let nz = m - b / 200.0;
    let (x, y, z) = (white[0] * gfun(lx), white[1] * gfun(m), white[2] * gfun(nz));
    // Scale to D65.
    let (x, y, z) = (x * 0.9505 / white[0], y / white[1], z * 1.089 / white[2]);
    let r = 3.2406 * x - 1.5372 * y - 0.4986 * z;
    let g = -0.9689 * x + 1.8758 * y + 0.0415 * z;
    let bl = 0.0557 * x - 0.2040 * y + 1.0570 * z;
    let gamma = |v: f64| {
        let v = v.clamp(0.0, 1.0);
        if v <= 0.0031308 { 12.92 * v } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
    };
    [gamma(r), gamma(g), gamma(bl)]
}

/// RGB in 0..=1 to 8-bit.
pub fn to_bytes(rgb: [f64; 3]) -> [u8; 3] {
    rgb.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_spaces() {
        assert_eq!(to_bytes(ColorSpace::DeviceGray.to_rgb(&[0.5])), [128, 128, 128]);
        assert_eq!(to_bytes(ColorSpace::DeviceCMYK.to_rgb(&[0.0, 0.0, 0.0, 1.0])), [0, 0, 0]);
        assert_eq!(to_bytes(ColorSpace::DeviceCMYK.to_rgb(&[1.0, 0.0, 0.0, 0.0])), [0, 255, 255]);
        assert_eq!(ColorSpace::DeviceCMYK.initial(), vec![0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn indexed() {
        let cs = ColorSpace::Indexed { base: Rc::new(ColorSpace::DeviceRGB), hival: 1, lookup: vec![255, 0, 0, 0, 0, 255] };
        assert_eq!(to_bytes(cs.to_rgb(&[1.0])), [0, 0, 255]);
        assert_eq!(to_bytes(cs.to_rgb(&[7.0])), [0, 0, 255]); // clamped to hival
        assert_eq!(cs.default_decode(4), vec![0.0, 15.0]);
    }

    #[test]
    fn lab_white_and_black() {
        let d50 = [0.9642, 1.0, 0.8249];
        assert_eq!(to_bytes(lab_to_rgb(100.0, 0.0, 0.0, d50)), [255, 255, 255]);
        assert_eq!(to_bytes(lab_to_rgb(0.0, 0.0, 0.0, d50)), [0, 0, 0]);
    }
}
