//! Chapter 20: patterns, shadings and transparency. This module reads the
//! dictionaries and evaluates what can be evaluated without a rasterizer:
//! the color of an axial or radial shading at a point, a function-based
//! shading at a point, and the separable blend modes. Painting them onto
//! pixels is Volume 2's job. `Inventory` is a device that lists every
//! pattern, shading, soft mask and transparency group a page uses.

use crate::color::ColorSpace;
use crate::content::Matrix;
use crate::document::Document;
use crate::functions::Function;
use crate::interp::{Device, FillRule, GraphicsState, ImageSource, Path};
use crate::object::{Dictionary, Object, ObjRef};
use std::collections::BTreeMap;

fn f64s(o: Option<&Object>) -> Option<Vec<f64>> {
    o?.as_array()?.iter().map(Object::as_f64).collect()
}

fn bools(o: Option<&Object>) -> [bool; 2] {
    match o.and_then(Object::as_array) {
        Some([a, b]) => [*a == Object::Boolean(true), *b == Object::Boolean(true)],
        _ => [false, false],
    }
}

pub const SHADING_TYPES: [&str; 7] = [
    "function-based",
    "axial",
    "radial",
    "free-form triangle mesh",
    "lattice-form triangle mesh",
    "Coons patch mesh",
    "tensor-product patch mesh",
];

#[derive(Debug, Clone)]
pub struct Shading {
    pub kind: i64,
    pub space: ColorSpace,
    pub function: Option<Function>,
    pub coords: Vec<f64>,
    pub domain: Vec<f64>,
    pub extend: [bool; 2],
    pub matrix: Matrix,
    pub background: Option<Vec<f64>>,
    pub bbox: Option<Vec<f64>>,
    pub anti_alias: bool,
    /// Mesh shadings (Types 4–7): bit widths and coordinate/color decode ranges.
    pub bits_per_coordinate: u32,
    pub bits_per_component: u32,
    pub bits_per_flag: u32,
    pub vertices_per_row: usize,
    pub decode: Vec<f64>,
    /// Mesh shadings: decoded vertex/patch data stream bytes.
    pub data: Vec<u8>,
    /// Mesh shadings: bytes of vertex data.
    pub mesh_bytes: usize,
}

impl Shading {
    pub fn load(doc: &Document, obj: &Object) -> Result<Shading, String> {
        let obj = doc.resolve(obj).map_err(|e| e.to_string())?;
        let (d, data) = match &obj {
            Object::Dictionary(d) => (d.clone(), Vec::new()),
            Object::Stream(s) => (s.dict.clone(), crate::filters::decode_stream(s).unwrap_or_default()),
            o => return Err(format!("a shading cannot be a {}", o.kind())),
        };
        let r = |k: &str| d.get(k).and_then(|o| doc.resolve(o).ok());
        let kind = d.get("ShadingType").and_then(Object::as_i64).ok_or("no /ShadingType")?;
        if !(1..=7).contains(&kind) {
            return Err(format!("ShadingType {kind} is not 1 to 7"));
        }
        let space = ColorSpace::load(doc, &r("ColorSpace").ok_or("shading has no /ColorSpace")?, None)?;
        let function = match d.get("Function") {
            Some(f) => Some(Function::load(doc, f)?),
            None if kind <= 3 => return Err(format!("shading type {kind} needs /Function")),
            None => None,
        };
        let default_domain = if kind == 1 { vec![0.0, 1.0, 0.0, 1.0] } else { vec![0.0, 1.0] };
        let mesh_bytes = data.len();
        Ok(Shading {
            kind,
            space,
            function,
            coords: f64s(r("Coords").as_ref()).unwrap_or_default(),
            domain: f64s(r("Domain").as_ref()).unwrap_or(default_domain),
            extend: bools(r("Extend").as_ref()),
            matrix: r("Matrix").and_then(|m| m.as_array().and_then(Matrix::from_operands)).unwrap_or(Matrix::IDENTITY),
            background: f64s(r("Background").as_ref()),
            bbox: f64s(r("BBox").as_ref()),
            anti_alias: r("AntiAlias") == Some(Object::Boolean(true)),
            bits_per_coordinate: d.get("BitsPerCoordinate").and_then(Object::as_i64).and_then(|v| u32::try_from(v).ok()).unwrap_or(0),
            bits_per_component: d.get("BitsPerComponent").and_then(Object::as_i64).and_then(|v| u32::try_from(v).ok()).unwrap_or(0),
            bits_per_flag: d.get("BitsPerFlag").and_then(Object::as_i64).and_then(|v| u32::try_from(v).ok()).unwrap_or(0),
            vertices_per_row: d.get("VerticesPerRow").and_then(Object::as_i64).and_then(|v| usize::try_from(v).ok()).unwrap_or(0),
            decode: f64s(r("Decode").as_ref()).unwrap_or_default(),
            data,
            mesh_bytes,
        })
    }

    pub fn name(&self) -> &'static str {
        SHADING_TYPES[(self.kind - 1) as usize]
    }

    fn color(&self, t: f64) -> Option<[f64; 3]> {
        let comps = self.function.as_ref()?.eval(&[t]);
        Some(self.space.to_rgb(&comps))
    }

    /// The color at a point in shading space, or None where nothing is
    /// painted. Types 1 to 3 only; mesh shadings need a rasterizer.
    pub fn color_at(&self, x: f64, y: f64) -> Option<[f64; 3]> {
        match self.kind {
            1 => {
                // Matrix maps the domain to shading space; invert it.
                let (u, v) = invert(&self.matrix)?.apply(x, y);
                let d = &self.domain;
                if u < d[0] || u > d[1] || v < d[2] || v > d[3] {
                    return None;
                }
                let comps = self.function.as_ref()?.eval(&[u, v]);
                Some(self.space.to_rgb(&comps))
            }
            2 => {
                let [x0, y0, x1, y1] = <[f64; 4]>::try_from(self.coords.get(..4)?).ok()?;
                let (dx, dy) = (x1 - x0, y1 - y0);
                let len2 = dx * dx + dy * dy;
                if len2 == 0.0 {
                    return None;
                }
                // x' from ISO 32000-1 8.7.4.5.3.
                let s = (dx * (x - x0) + dy * (y - y0)) / len2;
                let s = self.extend_s(s)?;
                self.color(self.domain[0] + (self.domain[1] - self.domain[0]) * s)
            }
            3 => {
                let [x0, y0, r0, x1, y1, r1] = <[f64; 6]>::try_from(self.coords.get(..6)?).ok()?;
                // The largest s whose circle contains the point wins, since
                // later circles cover earlier ones (8.7.4.5.4). Solve
                // |p - c(s)| = r(s) for s, a quadratic.
                let (cdx, cdy, dr) = (x1 - x0, y1 - y0, r1 - r0);
                let (pdx, pdy) = (x - x0, y - y0);
                let a = cdx * cdx + cdy * cdy - dr * dr;
                let b = pdx * cdx + pdy * cdy + r0 * dr;
                let c = pdx * pdx + pdy * pdy - r0 * r0;
                let mut roots = Vec::new();
                if a.abs() < 1e-12 {
                    if b.abs() > 1e-12 {
                        roots.push(c / (2.0 * b));
                    }
                } else {
                    let disc = b * b - a * c;
                    if disc >= 0.0 {
                        let sq = disc.sqrt();
                        roots.extend([(b + sq) / a, (b - sq) / a]);
                    }
                }
                roots.sort_by(|p, q| q.partial_cmp(p).unwrap_or(std::cmp::Ordering::Equal));
                for s in roots {
                    if r0 + s * dr < 0.0 {
                        continue;
                    }
                    if let Some(s) = self.extend_s(s) {
                        return self.color(self.domain[0] + (self.domain[1] - self.domain[0]) * s);
                    }
                }
                None
            }
            _ => None,
        }
    }

    /// Clamp s to [0, 1] where /Extend allows, or None outside.
    fn extend_s(&self, s: f64) -> Option<f64> {
        if s < 0.0 {
            self.extend[0].then_some(0.0)
        } else if s > 1.0 {
            self.extend[1].then_some(1.0)
        } else {
            Some(s)
        }
    }
}

pub fn invert(m: &Matrix) -> Option<Matrix> {
    let [a, b, c, d, e, f] = m.0;
    let det = a * d - b * c;
    if det.abs() < 1e-12 {
        return None;
    }
    Some(Matrix([d / det, -b / det, -c / det, a / det, (c * f - d * e) / det, (b * e - a * f) / det]))
}

#[derive(Debug, Clone)]
pub enum Pattern {
    Tiling {
        paint_type: i64,
        tiling_type: i64,
        bbox: Vec<f64>,
        x_step: f64,
        y_step: f64,
        matrix: Matrix,
        resources: Dictionary,
        data: Vec<u8>,
    },
    Shading {
        shading: Box<Shading>,
        matrix: Matrix,
        has_ext_gstate: bool,
        ext_gstate: Option<Dictionary>,
    },
}

impl Pattern {
    pub fn load(doc: &Document, obj: &Object) -> Result<Pattern, String> {
        let obj = doc.resolve(obj).map_err(|e| e.to_string())?;
        let (d, stream_data) = match &obj {
            Object::Dictionary(d) => (d.clone(), Vec::new()),
            Object::Stream(s) => (s.dict.clone(), crate::filters::decode_stream(s).unwrap_or_default()),
            o => return Err(format!("a pattern cannot be a {}", o.kind())),
        };
        let r = |k: &str| d.get(k).and_then(|o| doc.resolve(o).ok());
        let matrix = r("Matrix").and_then(|m| m.as_array().and_then(Matrix::from_operands)).unwrap_or(Matrix::IDENTITY);
        match d.get("PatternType").and_then(Object::as_i64) {
            Some(1) => Ok(Pattern::Tiling {
                paint_type: d.get("PaintType").and_then(Object::as_i64).unwrap_or(1),
                tiling_type: d.get("TilingType").and_then(Object::as_i64).unwrap_or(1),
                bbox: f64s(r("BBox").as_ref()).unwrap_or_default(),
                x_step: r("XStep").and_then(|o| o.as_f64()).unwrap_or(0.0),
                y_step: r("YStep").and_then(|o| o.as_f64()).unwrap_or(0.0),
                matrix,
                resources: r("Resources").and_then(|o| o.as_dict().cloned()).unwrap_or_default(),
                data: stream_data,
            }),
            Some(2) => {
                let ext_gstate = r("ExtGState").and_then(|o| o.as_dict().cloned());
                Ok(Pattern::Shading {
                    shading: Box::new(Shading::load(doc, d.get("Shading").ok_or("shading pattern has no /Shading")?)?),
                    matrix,
                    has_ext_gstate: d.get("ExtGState").is_some(),
                    ext_gstate,
                })
            }
            other => Err(format!("unknown PatternType {other:?}")),
        }
    }

    pub fn describe(&self) -> String {
        match self {
            Pattern::Tiling { paint_type, tiling_type, x_step, y_step, .. } => format!(
                "tiling, {}, spacing type {tiling_type}, step {x_step} x {y_step}",
                if *paint_type == 2 { "uncolored" } else { "colored" }
            ),
            Pattern::Shading { shading, has_ext_gstate, .. } => {
                format!("shading: {} in {}{}", shading.name(), shading.space.family(), if *has_ext_gstate { ", with ExtGState" } else { "" })
            }
        }
    }
}

// ----------------------------------------------------------- blend modes

pub const SEPARABLE: [&str; 13] =
    ["Normal", "Compatible", "Multiply", "Screen", "Overlay", "Darken", "Lighten", "ColorDodge", "ColorBurn", "HardLight", "SoftLight", "Difference", "Exclusion"];
pub const NON_SEPARABLE: [&str; 4] = ["Hue", "Saturation", "Color", "Luminosity"];

fn hard_light(cb: f64, cs: f64) -> f64 {
    if cs <= 0.5 { cb * 2.0 * cs } else { let s = 2.0 * cs - 1.0; cb + s - cb * s }
}

/// A separable blend function B(cb, cs) from ISO 32000-1 Table 136, per
/// color component in 0..=1. None for unknown or non-separable modes.
pub fn blend(mode: &str, cb: f64, cs: f64) -> Option<f64> {
    Some(match mode {
        "Normal" | "Compatible" => cs,
        "Multiply" => cb * cs,
        "Screen" => cb + cs - cb * cs,
        "Overlay" => hard_light(cs, cb),
        "Darken" => cb.min(cs),
        "Lighten" => cb.max(cs),
        "ColorDodge" => if cs < 1.0 { (cb / (1.0 - cs)).min(1.0) } else { 1.0 },
        "ColorBurn" => if cs > 0.0 { 1.0 - ((1.0 - cb) / cs).min(1.0) } else { 0.0 },
        "HardLight" => hard_light(cb, cs),
        "SoftLight" => {
            if cs <= 0.5 {
                cb - (1.0 - 2.0 * cs) * cb * (1.0 - cb)
            } else {
                let d = if cb <= 0.25 { ((16.0 * cb - 12.0) * cb + 4.0) * cb } else { cb.sqrt() };
                cb + (2.0 * cs - 1.0) * (d - cb)
            }
        }
        "Difference" => (cb - cs).abs(),
        "Exclusion" => cb + cs - 2.0 * cb * cs,
        _ => return None,
    })
}

/// Composite one component (11.3.3, simplified for an opaque backdrop):
/// Cr = (1 - as) Cb + as B(Cb, Cs).
pub fn composite(mode: &str, cb: f64, cs: f64, alpha: f64) -> f64 {
    let b = blend(mode, cb, cs).unwrap_or(cs);
    (1.0 - alpha) * cb + alpha * b
}

// -------------------------------------------------------------- inventory

/// Everything about paint a page uses, by kind.
#[derive(Debug, Default)]
pub struct Inventory {
    /// "what" -> count
    pub items: BTreeMap<String, usize>,
    pub groups: Vec<String>,
    seen_groups: std::collections::HashSet<Option<ObjRef>>,
}

impl Inventory {
    fn add(&mut self, what: String) {
        *self.items.entry(what).or_default() += 1;
    }

    fn paint(&mut self, doc: &Document, gs: &GraphicsState, stroke: bool) {
        let c = if stroke { &gs.stroke } else { &gs.fill };
        match &c.pattern {
            Some((name, obj)) => match Pattern::load(doc, obj) {
                Ok(p) => self.add(format!("pattern /{name}: {}", p.describe())),
                Err(e) => self.add(format!("pattern /{name}: {e}")),
            },
            None => self.add(format!("{} {}", if stroke { "stroke" } else { "fill" }, c.space.family())),
        }
        let alpha = if stroke { gs.stroke_alpha } else { gs.fill_alpha };
        if alpha < 1.0 {
            self.add(format!("constant alpha {alpha}"));
        }
        if gs.blend_mode != "Normal" {
            self.add(format!("blend mode {}", gs.blend_mode));
        }
        if let Some(sm) = &gs.soft_mask {
            let kind = doc.resolve(sm).ok().and_then(|d| d.as_dict().and_then(|d| d.get("S")).and_then(Object::as_name).map(|n| String::from_utf8_lossy(&n.0).into_owned()));
            self.add(format!("soft mask ({})", kind.unwrap_or_else(|| "?".into())));
        }
    }

    /// Needs the document, so the device holds a reference to it.
    pub fn device(doc: &Document) -> InventoryDevice<'_> {
        InventoryDevice { doc, inv: Inventory::default() }
    }
}

pub struct InventoryDevice<'a> {
    pub doc: &'a Document,
    pub inv: Inventory,
}

impl Device for InventoryDevice<'_> {
    fn fill_path(&mut self, _p: &Path, _r: FillRule, gs: &GraphicsState) {
        self.inv.paint(self.doc, gs, false);
    }
    fn stroke_path(&mut self, _p: &Path, gs: &GraphicsState) {
        self.inv.paint(self.doc, gs, true);
    }
    fn shade(&mut self, doc: &Document, sh: &Object, gs: &GraphicsState) {
        match Shading::load(doc, sh) {
            Ok(s) => self.inv.add(format!("sh: {} in {}", s.name(), s.space.family())),
            Err(e) => self.inv.add(format!("sh: {e}")),
        }
        if gs.fill_alpha < 1.0 {
            self.inv.add(format!("constant alpha {}", gs.fill_alpha));
        }
    }
    fn draw_image(&mut self, _doc: &Document, img: &ImageSource, _res: &Dictionary, gs: &GraphicsState) {
        let d = match img {
            ImageSource::XObject { stream, .. } => &stream.dict,
            ImageSource::Inline { dict, .. } => dict,
        };
        self.inv.add(if d.get("SMask").is_some() { "image with /SMask".into() } else { "image".into() });
        if gs.fill_alpha < 1.0 {
            self.inv.add(format!("constant alpha {}", gs.fill_alpha));
        }
    }
    fn begin_form(&mut self, id: Option<ObjRef>, form: &Dictionary, gs: &GraphicsState) {
        // A group drawn with alpha or a blend mode applies it to the
        // group's result as a whole.
        if form.get("Group").is_some() {
            if gs.fill_alpha < 1.0 {
                self.inv.add(format!("group drawn with alpha {}", gs.fill_alpha));
            }
            if gs.blend_mode != "Normal" {
                self.inv.add(format!("group drawn with blend mode {}", gs.blend_mode));
            }
            if gs.soft_mask.is_some() {
                self.inv.add("group drawn with a soft mask".into());
            }
        }
        let Some(g) = form.get("Group").and_then(|g| self.doc.resolve(g).ok()) else { return };
        let Some(g) = g.as_dict() else { return };
        if !self.inv.seen_groups.insert(id) {
            return;
        }
        let flag = |k: &str| g.get(k) == Some(&Object::Boolean(true));
        let cs = g.get("CS").and_then(|c| ColorSpace::load(self.doc, c, None).ok()).map(|c| c.family().to_string()).unwrap_or_else(|| "inherited".into());
        self.inv.groups.push(format!(
            "{} group, color space {cs}, isolated {}, knockout {}",
            id.map(|i| i.to_string()).unwrap_or_else(|| "direct".into()),
            flag("I"),
            flag("K")
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_modes() {
        let near = |a: Option<f64>, b: f64| (a.unwrap() - b).abs() < 1e-12;
        assert_eq!(blend("Multiply", 0.5, 0.5), Some(0.25));
        assert_eq!(blend("Screen", 0.5, 0.5), Some(0.75));
        assert_eq!(blend("ColorDodge", 0.25, 0.5), Some(0.5));
        assert_eq!(blend("ColorDodge", 0.0, 1.0), Some(1.0));
        assert_eq!(blend("ColorBurn", 0.75, 0.5), Some(0.5));
        assert!(near(blend("Difference", 0.2, 0.7), 0.5));
        // Painting with black leaves the backdrop under ColorDodge (Note 10).
        assert_eq!(blend("ColorDodge", 0.3, 0.0), Some(0.3));
        // Painting with white leaves the backdrop under ColorBurn (Note 11).
        assert!(near(blend("ColorBurn", 0.3, 1.0), 0.3));
        assert_eq!(blend("Hue", 0.1, 0.2), None);
        assert_eq!(composite("Normal", 1.0, 0.0, 0.25), 0.75);
    }

    fn axial(extend: [bool; 2]) -> Shading {
        Shading {
            kind: 2,
            space: ColorSpace::DeviceGray,
            function: Some(Function::Exponential { domain: vec![0.0, 1.0], range: None, c0: vec![0.0], c1: vec![1.0], n: 1.0 }),
            coords: vec![0.0, 0.0, 100.0, 0.0],
            domain: vec![0.0, 1.0],
            extend,
            matrix: Matrix::IDENTITY,
            background: None,
            bbox: None,
            anti_alias: false,
            bits_per_coordinate: 0,
            bits_per_component: 0,
            bits_per_flag: 0,
            vertices_per_row: 0,
            decode: Vec::new(),
            data: Vec::new(),
            mesh_bytes: 0,
        }
    }

    #[test]
    fn axial_colors() {
        let s = axial([false, true]);
        assert_eq!(s.color_at(25.0, 40.0), Some([0.25; 3]));
        assert_eq!(s.color_at(-5.0, 0.0), None);
        assert_eq!(s.color_at(150.0, 0.0), Some([1.0; 3]));
    }

    #[test]
    fn radial_colors() {
        let mut s = axial([false, false]);
        s.kind = 3;
        s.coords = vec![0.0, 0.0, 0.0, 0.0, 0.0, 100.0];
        let c = s.color_at(30.0, 40.0).unwrap(); // distance 50
        assert!((c[0] - 0.5).abs() < 1e-9);
        assert_eq!(s.color_at(100.0, 100.0), None);
    }

    #[test]
    fn matrix_inverse() {
        let m = Matrix([2.0, 0.0, 0.0, 4.0, 10.0, 20.0]);
        let i = invert(&m).unwrap();
        assert_eq!(m.then(&i), Matrix::IDENTITY);
    }
}
