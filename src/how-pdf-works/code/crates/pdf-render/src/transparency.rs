//! Chapters 16–17: PDF transparency groups (ISO 32000-2 §11.4, §11.6.6, Table 145)
//! and graphics-state soft masks (§11.5, §11.6.5.1, Table 142).
//!
//! Implements:
//! - Isolated (`/I true`) and non-isolated (`/I false`) transparency groups,
//!   including ISO 32000-2 §11.4.8 backdrop removal (`C = C_n + (C_n - C_0) * (α_0 / α_g - α_0)`).
//! - Knockout (`/K true`) and non-knockout (`/K false`) groups with separate
//!   per-pixel shape `f_g` and group alpha `α_g` tracking.
//! - Graphics-state soft masks (`/SMask` in `ExtGState`): `/S /Alpha` and
//!   `/S /Luminosity` with `/BC` backdrop color, `/TR` transfer function,
//!   out-of-BBox fill value, and `gs`-time CTM capture.

use crate::blend::{blend_rgb, composite_premul, lum, BlendMode};
use crate::clip::ClipMask;
use crate::color_mgmt::{ColorContext, Paint, PdfRenderingIntent};
use crate::device::RasterDevice;
use crate::geom::{transform_point, Point, Subpath};
use crate::pixmap::{Pixmap, Rgba8};
use crate::rasterize::rasterize_mask;
use pdf_core::color::ColorSpace;
use pdf_core::content::Matrix;
use pdf_core::document::Document;
use pdf_core::functions::Function;
use pdf_core::interp::{FillRule, GraphicsState, Interpreter};
use pdf_core::object::{Dictionary, ObjRef, Object};
use pdf_core::text::Rect;
use std::rc::Rc;

/// Maximum nested transparency group depth (guards against hostile nesting / OOM).
pub const MAX_GROUP_DEPTH: usize = 16;
/// Maximum nested soft-mask evaluation depth (guards against self-referencing `/SMask`).
pub const MAX_SMASK_DEPTH: usize = 4;

/// Parsed transparency group attributes from `/Group << /S /Transparency ... >>`
/// (ISO 32000-2 §11.6.6, Table 145).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupAttributes {
    pub isolated: bool,
    pub knockout: bool,
}

/// Inspect a Form XObject dictionary for `/Group << /S /Transparency ... >>`.
pub fn parse_transparency_group(doc: &Document, form: &Dictionary) -> Option<GroupAttributes> {
    let g_obj = form.get("Group")?;
    let resolved = doc.resolve(g_obj).ok()?;
    let g_dict = resolved.as_dict()?;
    let subtype = g_dict.get("S").and_then(Object::as_name)?;
    if subtype.0 != b"Transparency" {
        return None;
    }
    let isolated = matches!(
        g_dict.get("I").and_then(|o| doc.resolve(o).ok()),
        Some(Object::Boolean(true))
    );
    let knockout = matches!(
        g_dict.get("K").and_then(|o| doc.resolve(o).ok()),
        Some(Object::Boolean(true))
    );
    Some(GroupAttributes { isolated, knockout })
}

/// Evaluated graphics-state soft mask (`/SMask` in `ExtGState`, Table 142).
#[derive(Debug, Clone)]
pub struct SoftMask {
    pub x0: u32,
    pub y0: u32,
    pub width: u32,
    pub height: u32,
    /// Row-major `width * height` mask bytes in `0..=255`.
    pub alpha: Vec<u8>,
    /// Mask value outside `[x0..x0+width, y0..y0+height]`:
    /// `TR(0.0)` for `/Alpha`, or `TR(Lum(BC))` for `/Luminosity` (§11.6.5.1).
    pub outside: u8,
}

impl SoftMask {
    pub fn constant(value: u8) -> SoftMask {
        SoftMask { x0: 0, y0: 0, width: 0, height: 0, alpha: Vec::new(), outside: value }
    }

    #[inline]
    pub fn at(&self, x: u32, y: u32) -> u8 {
        if x < self.x0 || y < self.y0 {
            return self.outside;
        }
        let lx = x - self.x0;
        let ly = y - self.y0;
        if lx >= self.width || ly >= self.height {
            return self.outside;
        }
        self.alpha[(ly as usize) * (self.width as usize) + (lx as usize)]
    }
}

/// Per-pixel transparency accumulators for the active drawing surface (`Pixmap`).
///
/// The page root uses `ActiveLayer::page_root()` (isolated, non-knockout, zero
/// extra allocations). Non-isolated and knockout transparency groups allocate
/// only the buffers required by ISO 32000-2 §11.4.8.
pub struct ActiveLayer {
    pub isolated: bool,
    pub knockout: bool,
    /// Initial parent backdrop `(C_0, α_0)` for non-isolated groups (also used
    /// as the knockout compositing backdrop `b = 0`).
    pub initial_backdrop: Option<Pixmap>,
    /// Group alpha `α_g` accumulated separately from initial backdrop `α_0`
    /// in non-isolated groups.
    pub group_alpha: Option<Vec<f32>>,
    /// Group shape `f_g` tracked whenever this group or its parent is knockout.
    pub group_shape: Option<Vec<f32>>,
}

impl ActiveLayer {
    /// Default isolated non-knockout page root (zero auxiliary buffers).
    pub fn page_root() -> ActiveLayer {
        ActiveLayer {
            isolated: true,
            knockout: false,
            initial_backdrop: None,
            group_alpha: None,
            group_shape: None,
        }
    }

    /// Construct an active layer for a transparency group XObject.
    pub fn for_group(
        width: u32,
        height: u32,
        isolated: bool,
        knockout: bool,
        parent_is_knockout: bool,
        initial_backdrop: Option<Pixmap>,
    ) -> ActiveLayer {
        let pixels = (width as usize).saturating_mul(height as usize);
        let group_alpha = if !isolated { Some(vec![0.0f32; pixels]) } else { None };
        let group_shape = if knockout || parent_is_knockout {
            Some(vec![0.0f32; pixels])
        } else {
            None
        };
        ActiveLayer {
            isolated,
            knockout,
            initial_backdrop,
            group_alpha,
            group_shape,
        }
    }

    /// True when painting into this layer requires §11.4.8 auxiliary tracking
    /// (`initial_backdrop`, `group_alpha`, or `group_shape`) instead of direct
    /// `Pixmap::blend_pixel`.
    #[inline]
    pub fn needs_tracking(&self) -> bool {
        !self.isolated || self.knockout || self.group_shape.is_some()
    }

    /// Composite a single source sample `(src_rgb, f_s, alpha_s)` onto `(pixmap, self)`
    /// at `(x, y)` using exact ISO 32000-2 §11.4.8 group compositing formulas.
    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub fn composite_pixel(
        &mut self,
        pixmap: &mut Pixmap,
        x: u32,
        y: u32,
        src_rgb: [f32; 3],
        f_s: f32,
        alpha_s: f32,
        mode: BlendMode,
    ) {
        if x >= pixmap.width() || y >= pixmap.height() {
            return;
        }
        let f_s = f_s.clamp(0.0, 1.0);
        let alpha_s = alpha_s.clamp(0.0, f_s);
        if f_s <= 0.0 && alpha_s <= 0.0 {
            return;
        }

        // Fast path: isolated, non-knockout, no parent-knockout shape tracking.
        if !self.needs_tracking() {
            let a_u8 = (alpha_s * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
            if a_u8 == 0 {
                return;
            }
            let src = Rgba8 {
                r: (src_rgb[0].clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
                g: (src_rgb[1].clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
                b: (src_rgb[2].clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
                a: a_u8,
            };
            let dst = pixmap.premul_pixel(x, y);
            pixmap.set_premul_pixel(x, y, composite_premul(dst, src, 255, mode));
            return;
        }

        let w = pixmap.width() as usize;
        let idx = (y as usize) * w + (x as usize);

        // Previous accumulated pixel P_{i-1} = α_{i-1} * C_{i-1} and α_{i-1}.
        let prev_u8 = pixmap.premul_pixel(x, y);
        let p_prev = [
            prev_u8[0] as f32 / 255.0,
            prev_u8[1] as f32 / 255.0,
            prev_u8[2] as f32 / 255.0,
        ];
        let a_prev = prev_u8[3] as f32 / 255.0;

        let a_g_prev = match &self.group_alpha {
            Some(ga) => ga[idx],
            None => a_prev,
        };

        // Initial group backdrop (P_0, α_0). Zero for isolated groups.
        let (p0, a0) = match &self.initial_backdrop {
            Some(bg) => {
                let b_u8 = bg.premul_pixel(x, y);
                (
                    [b_u8[0] as f32 / 255.0, b_u8[1] as f32 / 255.0, b_u8[2] as f32 / 255.0],
                    b_u8[3] as f32 / 255.0,
                )
            }
            None => ([0.0, 0.0, 0.0], 0.0),
        };

        // Select backdrop b: initial backdrop (0) for knockout, immediate (i-1) otherwise.
        let (p_b, a_b, a_gb) = if self.knockout {
            (p0, a0, 0.0)
        } else {
            (p_prev, a_prev, a_g_prev)
        };

        let c_b = if a_b > 1e-6 {
            let inv = 1.0 / a_b;
            [
                (p_b[0] * inv).clamp(0.0, 1.0),
                (p_b[1] * inv).clamp(0.0, 1.0),
                (p_b[2] * inv).clamp(0.0, 1.0),
            ]
        } else {
            [0.0, 0.0, 0.0]
        };

        let blended = if a_b > 1e-6 {
            blend_rgb(mode, c_b, src_rgb)
        } else {
            src_rgb
        };

        // ISO 32000-2 §11.4.8:
        //   α_gi = (1 - f_si) * α_g(i-1) + (f_si - α_si) * α_gb + α_si
        //   α_i  = Union(α_0, α_gi)
        //   C_t  = (f_si - α_si) * α_b * C_b + α_si * ((1 - α_b) * C_si + α_b * B(C_b, C_si))
        //   α_i * C_i = (1 - f_si) * (α_{i-1} * C_{i-1}) + C_t
        let a_g_new = ((1.0 - f_s) * a_g_prev + (f_s - alpha_s) * a_gb + alpha_s).clamp(0.0, 1.0);
        let a_new = (a0 + a_g_new - a0 * a_g_new).clamp(0.0, 1.0);
        let f_minus_a = f_s - alpha_s;
        let one_minus_ab = 1.0 - a_b;
        let one_minus_fs = 1.0 - f_s;

        let mut p_new = [0.0f32; 3];
        for c in 0..3 {
            let ct = f_minus_a * p_b[c] + alpha_s * (one_minus_ab * src_rgb[c] + a_b * blended[c]);
            p_new[c] = one_minus_fs * p_prev[c] + ct;
        }

        let a_out = (a_new * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        pixmap.set_premul_pixel(
            x,
            y,
            [
                (p_new[0] * 255.0 + 0.5).clamp(0.0, a_out as f32) as u8,
                (p_new[1] * 255.0 + 0.5).clamp(0.0, a_out as f32) as u8,
                (p_new[2] * 255.0 + 0.5).clamp(0.0, a_out as f32) as u8,
                a_out,
            ],
        );

        if let Some(ga) = &mut self.group_alpha {
            ga[idx] = a_g_new;
        }
        if let Some(gs) = &mut self.group_shape {
            let f_prev = gs[idx];
            gs[idx] = (f_prev + f_s - f_prev * f_s).clamp(0.0, 1.0);
        }
    }

    /// Composite an element pixmap (with optional explicit shape buffer `elem_shape`)
    /// placed at `(ox, oy)` onto `(dst, self)` with constant `opacity`, `mode`,
    /// optional `soft_mask`, `alpha_is_shape`, and `clip`.
    #[allow(clippy::too_many_arguments)]
    pub fn composite_element_pixmap(
        &mut self,
        dst: &mut Pixmap,
        ox: u32,
        oy: u32,
        elem: &Pixmap,
        elem_shape: Option<&[f32]>,
        opacity: f32,
        mode: BlendMode,
        soft_mask: Option<&SoftMask>,
        alpha_is_shape: bool,
        clip: &ClipMask,
    ) {
        let opacity = opacity.clamp(0.0, 1.0);
        if opacity <= 0.0 || matches!(clip, ClipMask::Empty) {
            return;
        }
        let ew = elem.width();
        let eh = elem.height();
        let dw = dst.width();
        let dh = dst.height();
        let max_lx = ew.min(dw.saturating_sub(ox));
        let max_ly = eh.min(dh.saturating_sub(oy));
        let elem_bytes = elem.data();
        let e_stride = ew as usize;

        for ly in 0..max_ly {
            let py = oy + ly;
            let row_idx = (ly as usize) * e_stride;
            for lx in 0..max_lx {
                let px = ox + lx;
                let clip_cov = clip.coverage_at(px, py).unwrap_or(255);
                if clip_cov == 0 {
                    continue;
                }
                let p_idx = (row_idx + lx as usize) * 4;
                let ea_u8 = elem_bytes[p_idx + 3];
                let elem_a = ea_u8 as f32 / 255.0;
                let elem_f = elem_shape
                    .map(|s| s[row_idx + lx as usize])
                    .unwrap_or(elem_a);
                if elem_f <= 0.0 && elem_a <= 0.0 {
                    continue;
                }
                let m = soft_mask.map_or(1.0f32, |sm| sm.at(px, py) as f32 / 255.0);
                if m <= 0.0 {
                    continue;
                }

                let src_rgb = if ea_u8 == 255 {
                    [
                        elem_bytes[p_idx] as f32 / 255.0,
                        elem_bytes[p_idx + 1] as f32 / 255.0,
                        elem_bytes[p_idx + 2] as f32 / 255.0,
                    ]
                } else if ea_u8 > 0 {
                    let inv = 1.0 / (ea_u8 as f32);
                    [
                        (elem_bytes[p_idx] as f32 * inv).clamp(0.0, 1.0),
                        (elem_bytes[p_idx + 1] as f32 * inv).clamp(0.0, 1.0),
                        (elem_bytes[p_idx + 2] as f32 * inv).clamp(0.0, 1.0),
                    ]
                } else {
                    [0.0, 0.0, 0.0]
                };

                let clip_f = clip_cov as f32 / 255.0;
                let (f_s, alpha_s) = if alpha_is_shape {
                    let scale = clip_f * opacity * m;
                    (elem_f * scale, elem_a * scale)
                } else {
                    (elem_f * clip_f, elem_a * clip_f * opacity * m)
                };

                self.composite_pixel(dst, px, py, src_rgb, f_s, alpha_s, mode);
            }
        }
    }

    /// Finalize a transparency group layer, applying ISO 32000-2 §11.4.8 backdrop
    /// removal for non-isolated groups:
    /// `C_g = C_n + (C_n - C_0) * (α_0 / α_gn - α_0)`
    ///
    /// Returns the group's premultiplied `(C_g * α_gn, α_gn)` pixmap and optional
    /// per-pixel shape buffer `f_gn`.
    pub fn finish_group(self, canvas: Pixmap) -> (Pixmap, Option<Vec<f32>>) {
        if self.isolated {
            return (canvas, self.group_shape);
        }
        let Some(ga) = self.group_alpha else {
            return (canvas, self.group_shape);
        };
        let Some(bg) = self.initial_backdrop else {
            return (canvas, self.group_shape);
        };
        let w = canvas.width();
        let h = canvas.height();
        let Ok(mut out) = Pixmap::new(w, h, Rgba8::TRANSPARENT) else {
            return (canvas, self.group_shape);
        };
        let cn_bytes = canvas.data();
        let c0_bytes = bg.data();
        let out_bytes = out.data_mut();

        for (i, &a_gn_raw) in ga.iter().enumerate() {
            let a_gn = a_gn_raw.clamp(0.0, 1.0);
            if a_gn <= 1e-6 {
                continue;
            }
            let off = i * 4;
            let an_u8 = cn_bytes[off + 3];
            if an_u8 == 0 {
                continue;
            }
            let a_n = an_u8 as f32 / 255.0;
            let inv_an = 1.0 / a_n;
            let cn = [
                (cn_bytes[off] as f32 / 255.0 * inv_an).clamp(0.0, 1.0),
                (cn_bytes[off + 1] as f32 / 255.0 * inv_an).clamp(0.0, 1.0),
                (cn_bytes[off + 2] as f32 / 255.0 * inv_an).clamp(0.0, 1.0),
            ];
            let a0_u8 = c0_bytes[off + 3];
            let a0 = a0_u8 as f32 / 255.0;
            let cg = if a0 > 1e-6 {
                let inv_a0 = 1.0 / a0;
                let c0 = [
                    (c0_bytes[off] as f32 / 255.0 * inv_a0).clamp(0.0, 1.0),
                    (c0_bytes[off + 1] as f32 / 255.0 * inv_a0).clamp(0.0, 1.0),
                    (c0_bytes[off + 2] as f32 / 255.0 * inv_a0).clamp(0.0, 1.0),
                ];
                let factor = a0 / a_gn - a0;
                [
                    (cn[0] + (cn[0] - c0[0]) * factor).clamp(0.0, 1.0),
                    (cn[1] + (cn[1] - c0[1]) * factor).clamp(0.0, 1.0),
                    (cn[2] + (cn[2] - c0[2]) * factor).clamp(0.0, 1.0),
                ]
            } else {
                cn
            };
            let a_out = (a_gn * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
            out_bytes[off] = (cg[0] * a_gn * 255.0 + 0.5).clamp(0.0, a_out as f32) as u8;
            out_bytes[off + 1] = (cg[1] * a_gn * 255.0 + 0.5).clamp(0.0, a_out as f32) as u8;
            out_bytes[off + 2] = (cg[2] * a_gn * 255.0 + 0.5).clamp(0.0, a_out as f32) as u8;
            out_bytes[off + 3] = a_out;
        }
        (out, self.group_shape)
    }
    /// Paint `subpaths` using `paint` with blend `mode`, optional `soft_mask`,
    /// `alpha_is_shape`, and active `clip` onto `(pixmap, self)`.
    #[allow(clippy::too_many_arguments)]
    pub fn fill_subpaths_transparent(
        &mut self,
        pixmap: &mut Pixmap,
        subpaths: &[Subpath],
        rule: FillRule,
        paint: Paint,
        alpha: f64,
        mode: BlendMode,
        soft_mask: Option<&SoftMask>,
        alpha_is_shape: bool,
        clip: &ClipMask,
    ) {
        if matches!(paint, Paint::None) || matches!(clip, ClipMask::Empty) {
            return;
        }
        let ca = alpha.clamp(0.0, 1.0) as f32;
        if ca <= 0.0 {
            return;
        }
        let clip_bounds = clip.bounds(pixmap.width(), pixmap.height());
        let mask = rasterize_mask(subpaths, rule, pixmap.width(), pixmap.height(), clip_bounds);
        if mask.is_empty() {
            return;
        }
        self.composite_coverage_mask(
            pixmap,
            mask.x0,
            mask.y0,
            mask.width,
            mask.height,
            &mask.alpha,
            paint,
            ca,
            mode,
            soft_mask,
            alpha_is_shape,
            clip,
        );
    }

    /// Composite a row-major `alpha_buf` (`width x height`) anchored at `(x0, y0)`
    /// onto `(pixmap, self)` with `paint`, constant `ca`, `mode`, `soft_mask`,
    /// `alpha_is_shape`, and `clip`.
    #[allow(clippy::too_many_arguments)]
    pub fn composite_coverage_mask(
        &mut self,
        pixmap: &mut Pixmap,
        x0: u32,
        y0: u32,
        width: u32,
        height: u32,
        alpha_buf: &[u8],
        paint: Paint,
        ca: f32,
        mode: BlendMode,
        soft_mask: Option<&SoftMask>,
        alpha_is_shape: bool,
        clip: &ClipMask,
    ) {
        let pw = pixmap.width();
        let ph = pixmap.height();
        let max_lx = width.min(pw.saturating_sub(x0));
        let max_ly = height.min(ph.saturating_sub(y0));
        match paint {
            Paint::None => {}
            Paint::Solid(src) => {
                let src_rgb = [src.r as f32 / 255.0, src.g as f32 / 255.0, src.b as f32 / 255.0];
                for ly in 0..max_ly {
                    let y = y0 + ly;
                    let row_off = (ly as usize) * (width as usize);
                    for lx in 0..max_lx {
                        let cov = alpha_buf[row_off + (lx as usize)];
                        if cov == 0 {
                            continue;
                        }
                        let x = x0 + lx;
                        let clip_cov = clip.coverage_at(x, y).unwrap_or(255);
                        if clip_cov == 0 {
                            continue;
                        }
                        let m = soft_mask.map_or(1.0f32, |sm| sm.at(x, y) as f32 / 255.0);
                        if m <= 0.0 {
                            continue;
                        }
                        let geom_cov = (cov as f32 / 255.0) * (clip_cov as f32 / 255.0);
                        let (f_s, alpha_s) = if alpha_is_shape {
                            let s = geom_cov * ca * m;
                            (s, s)
                        } else {
                            (geom_cov, geom_cov * ca * m)
                        };
                        self.composite_pixel(pixmap, x, y, src_rgb, f_s, alpha_s, mode);
                    }
                }
            }
            Paint::CmykOverprint { .. } | Paint::SpotOverprint(_) => {
                for ly in 0..max_ly {
                    let y = y0 + ly;
                    let row_off = (ly as usize) * (width as usize);
                    for lx in 0..max_lx {
                        let mut cov = alpha_buf[row_off + (lx as usize)];
                        if cov == 0 {
                            continue;
                        }
                        let x = x0 + lx;
                        if let Some(c) = clip.coverage_at(x, y) {
                            if c == 0 {
                                continue;
                            }
                            if c < 255 {
                                cov = ((cov as u16 * c as u16 + 127) / 255) as u8;
                            }
                        }
                        if let Some(sm) = soft_mask {
                            let mv = sm.at(x, y);
                            if mv == 0 {
                                continue;
                            }
                            if mv < 255 {
                                cov = ((cov as u16 * mv as u16 + 127) / 255) as u8;
                            }
                        }
                        if cov > 0 {
                            pixmap.blend_paint(x, y, paint, cov);
                        }
                    }
                }
            }
        }
    }
}

/// Saved parent state pushed when entering a transparency group XObject.
pub struct GroupFrame {
    pub parent_pixmap: Pixmap,
    pub parent_page_matrix: Matrix,
    pub parent_clip: Rc<ClipMask>,
    pub parent_layer: ActiveLayer,
    pub origin_x: u32,
    pub origin_y: u32,
    pub blend_mode: BlendMode,
    pub alpha: f32,
    pub alpha_is_shape: bool,
    pub soft_mask: Option<Rc<SoftMask>>,
}

/// Evaluate a graphics-state `/SMask` dictionary (ISO 32000-2 §11.6.5.1, Table 142)
/// into a device-space `SoftMask` buffer.
#[allow(clippy::too_many_arguments)]
pub fn render_soft_mask(
    doc: &Document,
    smask_obj: &Object,
    gs: &GraphicsState,
    page_matrix: &Matrix,
    view_w: u32,
    view_h: u32,
    colors: &mut ColorContext,
    tolerance: f64,
    smask_depth: usize,
) -> Option<Rc<SoftMask>> {
    if smask_depth >= MAX_SMASK_DEPTH || view_w == 0 || view_h == 0 {
        return None;
    }
    let resolved = doc.resolve(smask_obj).ok()?;
    let dict = resolved.as_dict()?;

    let subtype = dict
        .get("S")
        .and_then(|o| doc.resolve(o).ok())
        .and_then(|o| o.as_name().map(|n| n.0.clone()))
        .unwrap_or_else(|| b"Alpha".to_vec());
    let is_luminosity = subtype.as_slice() == b"Luminosity";

    let g_entry = dict.get("G")?;
    let g_id: Option<ObjRef> = g_entry.as_reference();
    let g_resolved = doc.resolve(g_entry).ok()?;
    let Object::Stream(g_stream) = g_resolved else {
        return None;
    };

    // Optional transfer function /TR (Function or /Identity).
    let tr_fn = dict.get("TR").and_then(|tr_obj| {
        let r = doc.resolve(tr_obj).ok()?;
        if r.as_name().is_some_and(|n| n.0 == b"Identity") {
            None
        } else {
            Function::load(doc, &r).ok()
        }
    });

    // Optional backdrop color /BC (used only for /Luminosity; default is black).
    let bc_rgb: [f64; 3] = if is_luminosity {
        resolve_smask_bc(doc, dict, &g_stream.dict, colors, gs)
    } else {
        [0.0, 0.0, 0.0]
    };

    // Mask value outside /G's /BBox (ISO 32000-2 §11.6.5.1).
    let outside_raw = if is_luminosity {
        lum([bc_rgb[0] as f32, bc_rgb[1] as f32, bc_rgb[2] as f32]) as f64
    } else {
        0.0
    };
    let outside_val = apply_tr(tr_fn.as_ref(), outside_raw);
    let outside_u8 = (outside_val * 255.0 + 0.5).clamp(0.0, 255.0) as u8;

    // Determine tight device bounds of /G's /BBox under /Matrix * soft_mask_ctm * page_matrix.
    let g_matrix = g_stream
        .dict
        .get("Matrix")
        .and_then(|m| doc.resolve(m).ok())
        .and_then(|m| m.as_array().and_then(Matrix::from_operands))
        .unwrap_or(Matrix::IDENTITY);
    let g_to_dev = g_matrix.then(&gs.soft_mask_ctm).then(page_matrix);
    let bbox = g_stream
        .dict
        .get("BBox")
        .and_then(|b| doc.resolve(b).ok())
        .and_then(|b| Rect::from_object(&b));
    let (mx0, my0, mx1, my1) = if let Some(b) = bbox {
        let corners = [
            transform_point(&g_to_dev, Point::new(b.x0, b.y0)),
            transform_point(&g_to_dev, Point::new(b.x1, b.y0)),
            transform_point(&g_to_dev, Point::new(b.x1, b.y1)),
            transform_point(&g_to_dev, Point::new(b.x0, b.y1)),
        ];
        if !corners.iter().all(|p| p.is_finite()) {
            return Some(Rc::new(SoftMask::constant(outside_u8)));
        }
        let x0 = corners.iter().map(|p| p.x).fold(f64::INFINITY, f64::min).floor().max(0.0) as u32;
        let y0 = corners.iter().map(|p| p.y).fold(f64::INFINITY, f64::min).floor().max(0.0) as u32;
        let x1 = corners.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max).ceil().clamp(0.0, view_w as f64) as u32;
        let y1 = corners.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max).ceil().clamp(0.0, view_h as f64) as u32;
        (x0, y0, x1, y1)
    } else {
        (0, 0, view_w, view_h)
    };

    if mx0 >= mx1 || my0 >= my1 {
        return Some(Rc::new(SoftMask::constant(outside_u8)));
    }
    let mw = mx1 - mx0;
    let mh = my1 - my0;

    let bg_color = if is_luminosity {
        Rgba8::from_rgb_f64(bc_rgb, 1.0)
    } else {
        Rgba8::TRANSPARENT
    };
    let mask_canvas = Pixmap::new(mw, mh, bg_color).ok()?;
    let shift = Matrix::translate(-(mx0 as f64), -(my0 as f64));
    let shifted_page_mat = page_matrix.then(&shift);

    // ISO 32000-2 §11.6.5.1: spot colorants are disabled inside soft-mask groups.
    let mask_dev = RasterDevice::new_for_smask(
        doc,
        mask_canvas,
        shifted_page_mat,
        colors.default_bpc,
        tolerance,
        smask_depth + 1,
    );
    let mut interp = Interpreter::new(doc, mask_dev);
    let empty_res = Dictionary::new();
    interp.draw_form_at(g_id, &g_stream, gs.soft_mask_ctm, &empty_res);

    let rendered = &interp.device.pixmap;
    let bytes = rendered.data();
    let mut alpha = Vec::with_capacity((mw as usize) * (mh as usize));
    for px in bytes.chunks_exact(4) {
        let raw = if is_luminosity {
            let a = px[3];
            if a == 255 {
                lum([px[0] as f32 / 255.0, px[1] as f32 / 255.0, px[2] as f32 / 255.0]) as f64
            } else if a == 0 {
                0.0
            } else {
                let inv = 1.0 / (a as f32);
                lum([
                    (px[0] as f32 * inv).clamp(0.0, 1.0),
                    (px[1] as f32 * inv).clamp(0.0, 1.0),
                    (px[2] as f32 * inv).clamp(0.0, 1.0),
                ]) as f64
            }
        } else {
            px[3] as f64 / 255.0
        };
        let mapped = apply_tr(tr_fn.as_ref(), raw);
        alpha.push((mapped * 255.0 + 0.5).clamp(0.0, 255.0) as u8);
    }

    Some(Rc::new(SoftMask {
        x0: mx0,
        y0: my0,
        width: mw,
        height: mh,
        alpha,
        outside: outside_u8,
    }))
}

#[inline]
fn apply_tr(tr: Option<&Function>, val: f64) -> f64 {
    let v = val.clamp(0.0, 1.0);
    match tr {
        None => v,
        Some(f) => f
            .eval(&[v])
            .first()
            .copied()
            .filter(|x| x.is_finite())
            .unwrap_or(v)
            .clamp(0.0, 1.0),
    }
}

fn resolve_smask_bc(
    doc: &Document,
    smask_dict: &Dictionary,
    g_dict: &Dictionary,
    colors: &mut ColorContext,
    gs: &GraphicsState,
) -> [f64; 3] {
    let Some(bc_arr) = smask_dict
        .get("BC")
        .and_then(|o| doc.resolve(o).ok())
        .and_then(|o| o.as_array().map(|a| a.iter().filter_map(Object::as_f64).collect::<Vec<_>>()))
    else {
        return [0.0, 0.0, 0.0]; // Table 142 default: black.
    };
    if bc_arr.is_empty() {
        return [0.0, 0.0, 0.0];
    }

    // Try group /CS first, falling back to DeviceGray / DeviceRGB / DeviceCMYK by arity.
    let group_cs = g_dict
        .get("Group")
        .and_then(|o| doc.resolve(o).ok())
        .and_then(|o| o.as_dict().and_then(|d| d.get("CS")).cloned())
        .and_then(|cs_obj| ColorSpace::load(doc, &cs_obj, None).ok());

    let cs = group_cs.unwrap_or(match bc_arr.len() {
        1 => ColorSpace::DeviceGray,
        3 => ColorSpace::DeviceRGB,
        4 => ColorSpace::DeviceCMYK,
        _ => ColorSpace::DeviceRGB,
    });
    let intent = PdfRenderingIntent::from_pdf(&gs.rendering_intent);
    let bpc = colors.effective_bpc(gs);
    colors.to_srgb(&cs, &bc_arr, intent, bpc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_isolated_backdrop_removal_avoids_double_counting_backdrop() {
        // Opaque red backdrop (1, 0, 0, 1).
        let backdrop = Pixmap::new(4, 4, Rgba8 { r: 255, g: 0, b: 0, a: 255 }).unwrap();
        let mut canvas = backdrop.clone();
        let mut layer = ActiveLayer::for_group(4, 4, false, false, false, Some(backdrop));

        // Paint 50% alpha blue square with Multiply over opaque red:
        // Multiply(red, blue) = black; blended at 50% -> dark red (0.5, 0, 0) in canvas.
        layer.composite_pixel(&mut canvas, 1, 1, [0.0, 0.0, 1.0], 1.0, 0.5, BlendMode::Multiply);
        let mid = canvas.pixel(1, 1);
        assert!((mid.r as i16 - 128).abs() <= 1, "mid={mid:?}");

        // Backdrop removal recovers pure black with α_g = 0.5!
        let (group_pm, _) = layer.finish_group(canvas);
        let g = group_pm.pixel(1, 1);
        assert!(g.r <= 2 && g.g <= 2 && g.b <= 2, "expected removed backdrop ~black, got {g:?}");
        assert!((g.a as i16 - 128).abs() <= 1, "expected α_g ~128, got {g:?}");
    }

    #[test]
    fn knockout_group_replaces_earlier_sibling_instead_of_blending() {
        // Isolated knockout group: draw red at 50% alpha, then green at 50% alpha on top.
        let mut canvas = Pixmap::new(4, 4, Rgba8::TRANSPARENT).unwrap();
        let mut layer = ActiveLayer::for_group(4, 4, true, true, false, None);

        layer.composite_pixel(&mut canvas, 2, 2, [1.0, 0.0, 0.0], 1.0, 0.5, BlendMode::Normal);
        layer.composite_pixel(&mut canvas, 2, 2, [0.0, 1.0, 0.0], 1.0, 0.5, BlendMode::Normal);

        // Topmost green (shape = 1.0) completely knocks out red!
        let p = canvas.pixel(2, 2);
        assert_eq!(p.r, 0, "red should be knocked out, got {p:?}");
        assert!((p.g as i16 - 255).abs() <= 2, "green should survive, got {p:?}");
        assert!((p.a as i16 - 128).abs() <= 1, "alpha should stay 0.5, got {p:?}");
    }
}
