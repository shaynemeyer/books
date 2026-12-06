//! Chapter 19: viewport tile rendering, parallel multi-core rendering via
//! `std::thread::scope` + shared `Arc<[u8]>`, and cancellable progressive
//! rendering for interactive viewers like Quire.

use crate::annot_draw::draw_page_annotations;
use crate::device::RasterDevice;
use crate::geom::page_transform;
use crate::pixmap::{Pixmap, PixmapError, Rgba8};
use crate::{RenderError, RenderOptions, RenderOutput};
use pdf_core::content::Matrix;
use pdf_core::document::Document;
use pdf_core::interp::Interpreter;
use pdf_core::pages::{page, Page};
use pdf_core::source::MemSource;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

/// A pixel-space sub-rectangle `[x..x+width, y..y+height]` within a rendered page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Compute the full rendered pixel dimensions `(width, height)` of `p` at `options.dpi`.
pub fn page_pixel_size(p: &Page, options: &RenderOptions) -> Result<(u32, u32), RenderError> {
    if !options.dpi.is_finite() || options.dpi <= 0.0 || options.dpi > 2400.0 {
        return Err(RenderError::InvalidDpi(options.dpi));
    }
    let box_rect = if options.use_crop_box { p.crop_box } else { p.media_box };
    let (_, w, h) = page_transform(box_rect, p.rotate, options.dpi);
    Ok((w, h))
}

/// Render only the pixel sub-rectangle `region` of `p` without allocating a
/// full-page framebuffer.
///
/// Shifts `page_matrix` by `(-region.x, -region.y)` and allocates a pixmap of
/// exact size `region.width × region.height`. For any sub-rectangle inside the
/// page, pixels match cropping a full-page render.
pub fn render_page_region(
    doc: &Document,
    p: &Page,
    region: TileRect,
    options: &RenderOptions,
) -> Result<RenderOutput, RenderError> {
    if !options.dpi.is_finite() || options.dpi <= 0.0 || options.dpi > 2400.0 {
        return Err(RenderError::InvalidDpi(options.dpi));
    }
    if region.width == 0 || region.height == 0 {
        return Err(RenderError::Pixmap(PixmapError::ZeroDimensions));
    }
    let box_rect = if options.use_crop_box { p.crop_box } else { p.media_box };
    let (base_mat, _, _) = page_transform(box_rect, p.rotate, options.dpi);
    let tile_mat = base_mat.then(&Matrix::translate(-(region.x as f64), -(region.y as f64)));

    let pixmap = Pixmap::new(region.width, region.height, Rgba8::TRANSPARENT)?;
    let mut dev = RasterDevice::new(doc, pixmap, tile_mat);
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

/// Partition `(page_w, page_h)` into a row-major grid of `tile_size × tile_size`
/// tiles (edge tiles clamped to the page boundary).
pub fn tile_grid(page_w: u32, page_h: u32, tile_size: u32) -> Vec<TileRect> {
    let step = tile_size.max(32);
    let mut tiles = Vec::new();
    let mut y = 0u32;
    while y < page_h {
        let th = step.min(page_h - y);
        let mut x = 0u32;
        while x < page_w {
            let tw = step.min(page_w - x);
            tiles.push(TileRect { x, y, width: tw, height: th });
            x = x.saturating_add(step);
        }
        y = y.saturating_add(step);
    }
    tiles
}

/// Copy a rendered tile pixmap into `dst` at `(rect.x, rect.y)`.
pub fn blit_tile_into(dst: &mut Pixmap, rect: TileRect, tile: &Pixmap) {
    let copy_w = tile.width().min(dst.width().saturating_sub(rect.x)) as usize;
    let copy_h = tile.height().min(dst.height().saturating_sub(rect.y)) as usize;
    let src_stride = (tile.width() as usize) * 4;
    let dst_stride = (dst.width() as usize) * 4;
    let src_data = tile.data();
    let dst_data = dst.data_mut();
    for row in 0..copy_h {
        let s_off = row * src_stride;
        let d_off = ((rect.y as usize) + row) * dst_stride + (rect.x as usize) * 4;
        dst_data[d_off..d_off + copy_w * 4].copy_from_slice(&src_data[s_off..s_off + copy_w * 4]);
    }
}

/// Render one page across `threads` OS worker threads by splitting it into
/// `tile_size × tile_size` tiles and sharing a single read-only `Arc<[u8]>`
/// PDF buffer across workers (zero byte duplication, zero mutex contention on
/// `pdf-core`'s single-threaded `Rc`/`RefCell` caches).
pub fn render_page_tiled_parallel(
    pdf_bytes: Arc<[u8]>,
    page_index: usize,
    tile_size: u32,
    threads: usize,
    options: &RenderOptions,
) -> Result<Pixmap, RenderError> {
    let main_doc = Document::from_source(Box::new(MemSource::new(Arc::clone(&pdf_bytes))))?;
    let p = page(&main_doc, page_index)?.ok_or(RenderError::PageOutOfRange { index: page_index })?;
    let (page_w, page_h) = page_pixel_size(&p, options)?;
    let tiles = tile_grid(page_w, page_h, tile_size);
    let n_tiles = tiles.len();
    let workers = threads.max(1).min(n_tiles.max(1));

    if workers == 1 {
        let mut full = Pixmap::new(page_w, page_h, Rgba8::TRANSPARENT)?;
        for rect in tiles {
            let out = render_page_region(&main_doc, &p, rect, options)?;
            blit_tile_into(&mut full, rect, &out.pixmap);
        }
        return Ok(full);
    }

    let next_idx = AtomicUsize::new(0);
    let tiles_ref = &tiles;
    let bytes_ref = &pdf_bytes;

    let rendered_chunks: Vec<Result<Vec<(TileRect, Pixmap)>, RenderError>> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                s.spawn(|| -> Result<Vec<(TileRect, Pixmap)>, RenderError> {
                    let doc = Document::from_source(Box::new(MemSource::new(Arc::clone(bytes_ref))))?;
                    let local_page = page(&doc, page_index)?.ok_or(RenderError::PageOutOfRange { index: page_index })?;
                    let mut local = Vec::new();
                    loop {
                        let idx = next_idx.fetch_add(1, Ordering::Relaxed);
                        if idx >= n_tiles {
                            break;
                        }
                        let rect = tiles_ref[idx];
                        let out = render_page_region(&doc, &local_page, rect, options)?;
                        local.push((rect, out.pixmap));
                    }
                    Ok(local)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("tile worker panicked")).collect()
    });

    let mut full = Pixmap::new(page_w, page_h, Rgba8::TRANSPARENT)?;
    for chunk in rendered_chunks {
        for (rect, pm) in chunk? {
            blit_tile_into(&mut full, rect, &pm);
        }
    }
    Ok(full)
}

/// Render multiple pages in parallel across `threads` worker threads, returning
/// outputs in the same order as `page_indices`.
pub fn render_pages_parallel(
    pdf_bytes: Arc<[u8]>,
    page_indices: &[usize],
    threads: usize,
    options: &RenderOptions,
) -> Result<Vec<RenderOutput>, RenderError> {
    let n = page_indices.len();
    if n == 0 {
        return Ok(Vec::new());
    }
    let workers = threads.max(1).min(n);
    let next_idx = AtomicUsize::new(0);
    let bytes_ref = &pdf_bytes;

    let chunks: Vec<Result<Vec<(usize, RenderOutput)>, RenderError>> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                s.spawn(|| -> Result<Vec<(usize, RenderOutput)>, RenderError> {
                    let doc = Document::from_source(Box::new(MemSource::new(Arc::clone(bytes_ref))))?;
                    let mut local = Vec::new();
                    loop {
                        let slot = next_idx.fetch_add(1, Ordering::Relaxed);
                        if slot >= n {
                            break;
                        }
                        let p_idx = page_indices[slot];
                        let out = crate::render_page(&doc, p_idx, options)?;
                        local.push((slot, out));
                    }
                    Ok(local)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("page worker panicked")).collect()
    });

    let mut ordered: Vec<Option<RenderOutput>> = (0..n).map(|_| None).collect();
    for chunk in chunks {
        for (slot, out) in chunk? {
            ordered[slot] = Some(out);
        }
    }
    Ok(ordered.into_iter().map(|o| o.expect("all page slots filled")).collect())
}

/// Updates emitted during progressive page rendering.
#[derive(Debug, Clone)]
pub enum ProgressiveUpdate {
    /// Fast low-DPI full-page preview rendered first so the viewport paints immediately.
    Preview(Pixmap),
    /// One full-resolution tile ready to composite onto the viewport.
    Tile { rect: TileRect, pixmap: Pixmap },
}

/// Render a page progressively: first emit a fast low-DPI preview (`preview_dpi`),
/// then stream full-DPI tiles of size `tile_size`, checking `cancel` before each
/// step so a zoom or scroll gesture can abort stale work immediately.
///
/// Returns `Ok(true)` if all tiles finished, or `Ok(false)` if cancelled early.
pub fn render_page_progressive(
    doc: &Document,
    p: &Page,
    options: &RenderOptions,
    preview_dpi: f64,
    tile_size: u32,
    cancel: &AtomicBool,
    mut on_update: impl FnMut(ProgressiveUpdate),
) -> Result<bool, RenderError> {
    if !options.dpi.is_finite() || options.dpi <= 0.0 || options.dpi > 2400.0 {
        return Err(RenderError::InvalidDpi(options.dpi));
    }
    if cancel.load(Ordering::Relaxed) {
        return Ok(false);
    }

    // Phase 1: quick low-DPI preview.
    let p_dpi = preview_dpi.clamp(12.0, options.dpi);
    let mut preview_opts = *options;
    preview_opts.dpi = p_dpi;
    let preview = crate::render_loaded_page(doc, p, &preview_opts)?;
    on_update(ProgressiveUpdate::Preview(preview.pixmap));

    // Phase 2: stream full-resolution tiles with cooperative cancellation.
    let (page_w, page_h) = page_pixel_size(p, options)?;
    for rect in tile_grid(page_w, page_h, tile_size) {
        if cancel.load(Ordering::Relaxed) {
            return Ok(false);
        }
        let tile = render_page_region(doc, p, rect, options)?;
        on_update(ProgressiveUpdate::Tile { rect, pixmap: tile.pixmap });
    }
    Ok(true)
}
