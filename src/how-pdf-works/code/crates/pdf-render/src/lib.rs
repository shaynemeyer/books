//! `pdf-render`: the pure-Rust 2D PDF rendering engine built in
//! *How PDF Rendering Works* (Volume 2).
//!
//! - Part I (Chapters 1–2): rendering pipeline, `Device`, `Pixmap`, coverage and anti-aliasing.
//! - Part II (Chapters 3–6): Bézier flattening, scanline filling, stroking and clipping.
//! - Part III (Chapters 7–8): CIE/ICC color management, rendering intents, BPC, and overprint.
//! - Part IV (Chapters 9–10): JPEG, JPEG 2000, JBIG2, CCITT codecs, resampling, and masking.
//! - Part V (Chapters 11–13): TrueType/CFF/Type 1 glyph outlines, caching, hinting, `Tr 0–7`, Type 3, and Standard 14 fallback.
//! - Part VI (Chapters 14–15): Shading Types 1–7 and colored/uncolored tiling patterns.
//! - Part VII (Chapters 16–17): 16 PDF blend modes, isolated/non-isolated/knockout transparency groups, and graphics-state soft masks.
//! - Part VIII (Chapters 18–21): annotations & form widgets, viewport tiling, parallel/progressive rendering, and SSIM regression testing.

pub mod annot_draw;
pub mod blend;
pub mod clip;
pub mod color_mgmt;
pub mod device;
pub mod font;
pub mod geom;
pub mod image_decode;
pub mod image_draw;
pub mod metrics;
pub mod pattern;
pub mod pixmap;
pub mod rasterize;
pub mod shading;
pub mod stroke;
pub mod text;
pub mod tile;
pub mod transparency;

use crate::annot_draw::draw_page_annotations;

use crate::device::{RasterDevice, RenderStats, SvgDevice};
use crate::font::HintMode;
use crate::geom::{page_transform, DEFAULT_TOLERANCE};
use crate::pixmap::{Pixmap, PixmapError, Rgba8};
use pdf_core::document::{DocError, Document};
use pdf_core::interp::{InterpReport, Interpreter};
use pdf_core::pages::{page, Page};
use std::fmt;

/// Options controlling how a page is rasterized.
#[derive(Debug, Clone, Copy)]
pub struct RenderOptions {
    /// Dots per inch (PDF default user space is 72 points per inch).
    pub dpi: f64,
    /// Canvas background color (defaults to opaque white).
    pub background: Rgba8,
    /// Curve flattening tolerance in device pixels.
    pub tolerance: f64,
    /// Render `/CropBox` (default, matching PDF viewers) or full `/MediaBox`.
    pub use_crop_box: bool,
    /// Enable subtractive overprint preview for CMYK (`OPM = 1`) and spot inks.
    pub overprint_preview: bool,
    /// Default value for `/UseBlackPtComp /Default` (true matches screen viewers).
    pub default_bpc: bool,
    /// Glyph hinting strategy (`None`, `Auto`, or `Native`).
    pub hint_mode: HintMode,
    /// Draw visible page annotations and form widget appearances (default `true`).
    pub render_annotations: bool,
    /// When true, filter annotations using the PDF `Print` flag instead of screen flags.
    pub print_mode: bool,
}

impl Default for RenderOptions {
    fn default() -> RenderOptions {
        RenderOptions {
            dpi: 150.0,
            background: Rgba8::WHITE,
            tolerance: DEFAULT_TOLERANCE,
            use_crop_box: true,
            overprint_preview: true,
            default_bpc: true,
            hint_mode: HintMode::None,
            render_annotations: true,
            print_mode: false,
        }
    }
}

/// Output of rendering one PDF page.
#[derive(Debug, Clone)]
pub struct RenderOutput {
    pub pixmap: Pixmap,
    pub stats: RenderStats,
    pub interp: InterpReport,
}

#[derive(Debug)]
pub enum RenderError {
    Doc(DocError),
    PageOutOfRange { index: usize },
    InvalidDpi(f64),
    Pixmap(PixmapError),
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenderError::Doc(e) => write!(f, "document error: {e}"),
            RenderError::PageOutOfRange { index } => write!(f, "page index {index} is out of range"),
            RenderError::InvalidDpi(d) => write!(f, "invalid DPI {d}"),
            RenderError::Pixmap(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for RenderError {}

impl From<DocError> for RenderError {
    fn from(e: DocError) -> Self {
        RenderError::Doc(e)
    }
}

impl From<PixmapError> for RenderError {
    fn from(e: PixmapError) -> Self {
        RenderError::Pixmap(e)
    }
}

/// Render 0-based `page_index` of `doc` into an RGBA8 `Pixmap`.
pub fn render_page(doc: &Document, page_index: usize, options: &RenderOptions) -> Result<RenderOutput, RenderError> {
    let p = page(doc, page_index)?.ok_or(RenderError::PageOutOfRange { index: page_index })?;
    render_loaded_page(doc, &p, options)
}

/// Render an already-resolved `Page` into an RGBA8 `Pixmap`.
pub fn render_loaded_page(doc: &Document, p: &Page, options: &RenderOptions) -> Result<RenderOutput, RenderError> {
    if !options.dpi.is_finite() || options.dpi <= 0.0 || options.dpi > 2400.0 {
        return Err(RenderError::InvalidDpi(options.dpi));
    }
    let box_rect = if options.use_crop_box { p.crop_box } else { p.media_box };
    let (page_mat, width, height) = page_transform(box_rect, p.rotate, options.dpi);
    // ISO 32000-2 §11.4.7: render the page group on an isolated transparent surface,
    // then composite onto the output medium backdrop (`options.background`) at the end.
    let pixmap = Pixmap::new(width, height, Rgba8::TRANSPARENT)?;
    let mut dev = RasterDevice::new(doc, pixmap, page_mat);
    dev.tolerance = options.tolerance;
    dev.colors.overprint_preview = options.overprint_preview;
    dev.colors.default_bpc = options.default_bpc;
    dev.text.hint_mode = options.hint_mode;
    let mut interp = Interpreter::new(doc, dev);
    interp.run_page(p)?;
    if options.render_annotations {
        draw_page_annotations(doc, p, &mut interp, options.print_mode);
    }
    interp.device.finalize_stats();
    let RasterDevice { mut pixmap, stats, .. } = interp.device;
    pixmap.composite_over_background(options.background);
    Ok(RenderOutput { pixmap, stats, interp: interp.report })
}

/// Render 0-based `page_index` of `doc` to a standalone debug SVG string.
pub fn render_page_svg(doc: &Document, page_index: usize, options: &RenderOptions) -> Result<String, RenderError> {
    if !options.dpi.is_finite() || options.dpi <= 0.0 || options.dpi > 2400.0 {
        return Err(RenderError::InvalidDpi(options.dpi));
    }
    let p = page(doc, page_index)?.ok_or(RenderError::PageOutOfRange { index: page_index })?;
    let box_rect = if options.use_crop_box { p.crop_box } else { p.media_box };
    let (page_mat, width, height) = page_transform(box_rect, p.rotate, options.dpi);
    let dev = SvgDevice::new(width, height, page_mat);
    let mut interp = Interpreter::new(doc, dev);
    interp.run_page(&p)?;
    Ok(interp.device.finish())
}
