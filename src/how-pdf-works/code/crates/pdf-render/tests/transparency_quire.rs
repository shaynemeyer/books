//! Parts VII & VIII integration tests:
//! - All 16 PDF blend modes, Isolated/Non-Isolated & Knockout/Non-Knockout groups,
//!   and /SMask (/Alpha, /Luminosity, /BC, /TR).
//! - Annotations & AcroForm widgets (/AP /N, /AS, Hidden/NoView/Print flags,
//!   appearance-less fallbacks).
//! - Viewport tile rendering, parallel tiled & multi-page rendering, and
//!   cancellable progressive rendering.
//! - Full Volume 1 + Volume 2 Poppler `pdftoppm` SSIM & RMSE regression sweep.
//! - Hostile-input hardening for deep groups, cyclic SMasks, bad /TR, giant tiles,
//!   and malformed annotations.

use pdf_core::document::Document;
use pdf_core::pages::page;
use pdf_core::source::MemSource;
use pdf_render::metrics::{compare_pixmap_with_rgb, compare_pixmaps, ImageMetrics};
use pdf_render::pixmap::Pixmap;
use pdf_render::tile::{
    blit_tile_into, page_pixel_size, render_page_progressive, render_page_region,
    render_page_tiled_parallel, render_pages_parallel, ProgressiveUpdate, TileRect,
};
use pdf_render::{render_page, RenderOptions};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

static TMP_SEQ: AtomicUsize = AtomicUsize::new(1);

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../pdf-core/tests/fixtures")
        .join(name)
}

fn load_png_rgb(path: &Path) -> Option<(u32, u32, Vec<u8>)> {
    let out = Command::new("python3")
        .arg("-c")
        .arg(
            "import sys; from PIL import Image; im = Image.open(sys.argv[1]).convert('RGB'); \
             sys.stdout.buffer.write(im.width.to_bytes(4,'big') + im.height.to_bytes(4,'big') + im.tobytes())",
        )
        .arg(path)
        .output()
        .ok()?;
    if !out.status.success() || out.stdout.len() < 8 {
        return None;
    }
    let w = u32::from_be_bytes(out.stdout[0..4].try_into().ok()?);
    let h = u32::from_be_bytes(out.stdout[4..8].try_into().ok()?);
    Some((w, h, out.stdout[8..].to_vec()))
}

fn poppler_metrics(pdf: &Path, page_1based: usize, dpi: f64, ours: &Pixmap) -> Option<ImageMetrics> {
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let base = if cfg!(unix) { PathBuf::from("/tmp") } else { std::env::temp_dir() };
    let tmp = base.join(format!("pdf-render-pop-m4-{}-{seq}-p{page_1based}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let prefix = tmp.join("p");
    let status = Command::new("pdftoppm")
        .args([
            "-cropbox",
            "-r",
            &format!("{dpi}"),
            "-png",
            "-f",
            &format!("{page_1based}"),
            "-l",
            &format!("{page_1based}"),
        ])
        .arg(pdf)
        .arg(&prefix)
        .status()
        .ok()?;
    if !status.success() {
        let _ = std::fs::remove_dir_all(&tmp);
        return None;
    }
    let png = std::fs::read_dir(&tmp)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.extension().and_then(|e| e.to_str()) == Some("png"))?;
    let (w, h, rgb) = load_png_rgb(&png)?;
    let _ = std::fs::remove_dir_all(&tmp);
    compare_pixmap_with_rgb(ours, w, h, &rgb, 12).ok()
}

#[test]
fn transparency_annots_page1_blend_modes_groups_and_smasks() {
    let path = fixture("transparency-annots.pdf");
    let doc = Document::open(&path).unwrap();
    let opts = RenderOptions { dpi: 144.0, ..RenderOptions::default() };
    let out = render_page(&doc, 0, &opts).unwrap();
    let pm = &out.pixmap;
    assert_eq!((pm.width(), pm.height()), (1080, 880));
    assert_eq!(out.stats.groups_entered, 4);
    assert_eq!(out.stats.soft_masks_applied, 3);

    // Helper mapping PDF user coords (x, y) on 540x440 at 144 DPI (2 px/pt) to pixel coords.
    let at = |x_pt: u32, y_pt: u32| pm.pixel(x_pt * 2, (440 - y_pt) * 2);

    // 1. Blend mode swatches (row 1: Normal=0, Multiply=1, Screen=2, ..., row 2: Hue=12..Luminosity=15).
    // Sample inside the magenta disc over the teal left backdrop at (tx+20, ty+36).
    let swatch = |idx: u32| {
        let col = idx % 8;
        let row = idx / 8;
        let tx = 22 + col * 62;
        let ty = 348 - row * 78;
        at(tx + 20, ty + 36)
    };
    let c_norm = swatch(0);
    let c_mul = swatch(1);
    let c_scr = swatch(2);
    let c_diff = swatch(10);
    let c_color = swatch(14);
    let c_lum = swatch(15);
    // Multiply must be darker than Normal; Screen must be brighter than Normal.
    assert!(c_mul.r < c_norm.r && c_mul.g < c_norm.g, "mul={c_mul:?} norm={c_norm:?}");
    assert!(c_scr.g > c_norm.g && c_scr.b > c_norm.b, "scr={c_scr:?} norm={c_norm:?}");
    // Difference, Color, and Luminosity all produce distinct outputs.
    assert_ne!(c_diff, c_norm);
    assert_ne!(c_color, c_lum);

    // 2. 2x2 Isolation & Knockout groups (y = 148..234):
    // Non-Isolated Multiply (gx=150) darkens the cream/blue backdrop compared to Isolated Multiply (gx=24).
    let iso_red = at(24 + 26, 148 + 54);
    let niso_red = at(150 + 26, 148 + 54);
    assert!(niso_red.r < iso_red.r - 8, "Non-isolated should multiply into backdrop: iso={iso_red:?} niso={niso_red:?}");

    // Isolated Knockout (gx=276): triple-overlap (56, 44) equals amber-only (56, 18) — red & teal knocked out!
    let isok_all3 = at(276 + 56, 148 + 44);
    let isok_amber = at(276 + 56, 148 + 18);
    assert!(
        isok_all3.r.abs_diff(isok_amber.r) <= 2
            && isok_all3.g.abs_diff(isok_amber.g) <= 2
            && isok_all3.b.abs_diff(isok_amber.b) <= 2,
        "IsoK overlap should equal amber-only: all3={isok_all3:?} amber={isok_amber:?}"
    );

    // Non-Isolated Knockout (gx=402): triple-overlap equals amber-only (knocks out siblings, multiplies backdrop!).
    let nisok_all3 = at(402 + 56, 148 + 44);
    let nisok_amber = at(402 + 56, 148 + 18);
    assert!(
        nisok_all3.r.abs_diff(nisok_amber.r) <= 2
            && nisok_all3.g.abs_diff(nisok_amber.g) <= 2
            && nisok_all3.b.abs_diff(nisok_amber.b) <= 2,
        "NIsoK overlap should equal amber-only: all3={nisok_all3:?} amber={nisok_amber:?}"
    );
    assert!(nisok_all3.r < isok_all3.r - 8, "NIsoK should multiply backdrop unlike IsoK");

    // 3. Soft masks (y = 28..116):
    // SMask /Alpha vignette: center (99, 72) is much darker/stronger than outer corner (30, 34).
    let sm_a_center = at(99, 72);
    let sm_a_corner = at(30, 34);
    assert!(sm_a_corner.r > sm_a_center.r + 30, "Alpha vignette should fade toward corners");

    // SMask /Luminosity (194..344): left is light warm paper (mask~0), right is strong indigo (mask~1).
    let sm_l_left = at(204, 72);
    let sm_l_right = at(334, 72);
    assert!(sm_l_left.r > 220 && sm_l_right.r < 70 && sm_l_right.b > 180, "SMLum left={sm_l_left:?} right={sm_l_right:?}");

    // SMask /Luminosity + /TR invert (364..514): reversed! Left is deep teal (mask~1), right is warm paper (mask~0).
    let sm_i_left = at(374, 72);
    let sm_i_right = at(504, 72);
    assert!(sm_i_left.r < 60 && sm_i_left.g > 100 && sm_i_right.r > 220, "SMLumInv left={sm_i_left:?} right={sm_i_right:?}");

    // Reference check vs Poppler (when installed). Note Poppler Splash ignores /K true, so SSIM stays > 0.95.
    if let Some(m) = poppler_metrics(&path, 1, 144.0, pm) {
        assert!(m.ssim > 0.95, "transparency-annots p1 SSIM={} RMSE={}", m.ssim, m.rmse);
        assert!(m.rmse < 10.0, "transparency-annots p1 RMSE={}", m.rmse);
    }
}

#[test]
fn transparency_annots_page2_appearances_flags_and_fallbacks() {
    let path = fixture("transparency-annots.pdf");
    let doc = Document::open(&path).unwrap();

    // 1. Screen mode (default): draws visible annotations, hides Hidden (/F 2) and NoView (/F 36).
    let screen_opts = RenderOptions { dpi: 144.0, ..RenderOptions::default() };
    let screen = render_page(&doc, 1, &screen_opts).unwrap();
    assert_eq!(screen.stats.annotations_drawn, 9);
    let at_s = |x_pt: u32, y_pt: u32| screen.pixmap.pixel(x_pt * 2, (320 - y_pt) * 2);

    // Highlight with /AP /N (yellow over white paper, Multiply keeps text crisp).
    let hl_bg = at_s(280, 235);
    assert!(hl_bg.r > 240 && hl_bg.g > 225 && hl_bg.b < 110, "AP highlight yellow={hl_bg:?}");

    // Fallback Highlight without /AP (mint green via QuadPoints + Multiply).
    let fb_hl = at_s(300, 199);
    assert!(fb_hl.g > 220 && fb_hl.r < 170, "Fallback highlight mint={fb_hl:?}");

    // Checkbox /AS /Yes has teal ink inside (114..130, 144..160), while /AS /Off is white inside (212..228).
    let mut yes_teal = 0usize;
    let mut off_ink = 0usize;
    for y in 147..157 {
        for x in 117..127 {
            let p = at_s(x, y);
            if p.r < 100 && p.g > 80 {
                yes_teal += 1;
            }
        }
        for x in 215..225 {
            let p = at_s(x, y);
            if p.r < 240 || p.g < 240 || p.b < 240 {
                off_ink += 1;
            }
        }
    }
    assert!(yes_teal >= 10, "checked box should contain teal checkmark, got {yes_teal}");
    assert_eq!(off_ink, 0, "unchecked box interior should be blank white, got {off_ink}");

    // Fallback Circle interior at (308, 100) has light blue fill.
    let circ = at_s(308, 100);
    assert!(circ.b > 245 && circ.r < 235, "Fallback circle fill={circ:?}");

    // Hidden (/F 2) bright red box at (280, 150) MUST NOT appear!
    let hidden_px = at_s(280, 150);
    assert!(hidden_px.r > 245 && hidden_px.g > 245 && hidden_px.b > 245, "Hidden annot leaked: {hidden_px:?}");

    // NoView + Print (/F 36) yellow badge at (450, 48) MUST NOT appear on screen!
    let noview_screen = at_s(450, 48);
    assert!(noview_screen.r > 245 && noview_screen.g > 245 && noview_screen.b > 245, "NoView annot leaked on screen: {noview_screen:?}");

    // 2. Print mode: NoView + Print (/F 36) badge MUST appear, Hidden (/F 2) STILL hidden!
    let print_opts = RenderOptions { dpi: 144.0, print_mode: true, ..RenderOptions::default() };
    let printed = render_page(&doc, 1, &print_opts).unwrap();
    assert_eq!(printed.stats.annotations_drawn, 10);
    let at_p = |x_pt: u32, y_pt: u32| printed.pixmap.pixel(x_pt * 2, (320 - y_pt) * 2);
    let noview_print = at_p(402, 42);
    assert!(noview_print.r > 230 && noview_print.g > 200 && noview_print.b < 100, "Print-only badge missing in print mode: {noview_print:?}");
    let hidden_print = at_p(280, 150);
    assert!(hidden_print.r > 245 && hidden_print.g > 245 && hidden_print.b > 245, "Hidden annot leaked in print mode: {hidden_print:?}");

    // 3. --no-annots mode: draws zero annotations!
    let no_annots_opts = RenderOptions { dpi: 144.0, render_annotations: false, ..RenderOptions::default() };
    let bare = render_page(&doc, 1, &no_annots_opts).unwrap();
    assert_eq!(bare.stats.annotations_drawn, 0);
    let bare_hl = bare.pixmap.pixel(280 * 2, (320 - 235) * 2);
    assert!(bare_hl.r > 245 && bare_hl.g > 245 && bare_hl.b > 245, "Highlight appeared when render_annotations=false: {bare_hl:?}");
}

#[test]
fn tiling_parallel_and_progressive_rendering_match_full_page() {
    let bytes: Arc<[u8]> = Arc::from(std::fs::read(fixture("transparency-annots.pdf")).unwrap());
    let doc = Document::from_source(Box::new(MemSource::new(Arc::clone(&bytes)))).unwrap();
    let p0 = page(&doc, 0).unwrap().unwrap();
    let opts = RenderOptions { dpi: 144.0, ..RenderOptions::default() };

    let full = render_page(&doc, 0, &opts).unwrap();
    let (pw, ph) = page_pixel_size(&p0, &opts).unwrap();
    assert_eq!((pw, ph), (full.pixmap.width(), full.pixmap.height()));

    // 1. Viewport sub-region matches cropping the full render bit-for-bit!
    let region = TileRect { x: 240, y: 180, width: 320, height: 260 };
    let sub = render_page_region(&doc, &p0, region, &opts).unwrap();
    let cropped = full.pixmap.copy_region(region.x, region.y, region.width, region.height).unwrap();
    let m_sub = compare_pixmaps(&sub.pixmap, &cropped, 0).unwrap();
    assert_eq!(m_sub.max_channel_diff, 0, "region tile differed from full render: {m_sub:?}");
    assert!((m_sub.ssim - 1.0).abs() < 1e-12);

    // 2. Parallel tiled render across 4 threads matches single-threaded render bit-for-bit!
    let tiled = render_page_tiled_parallel(Arc::clone(&bytes), 0, 256, 4, &opts).unwrap();
    let m_par = compare_pixmaps(&tiled, &full.pixmap, 0).unwrap();
    assert_eq!(m_par.max_channel_diff, 0, "parallel tiled render differed: {m_par:?}");

    // 3. Parallel multi-page render across 2 threads matches both pages bit-for-bit!
    let full_p1 = render_page(&doc, 1, &opts).unwrap();
    let multi = render_pages_parallel(Arc::clone(&bytes), &[0, 1], 2, &opts).unwrap();
    assert_eq!(multi.len(), 2);
    assert_eq!(compare_pixmaps(&multi[0].pixmap, &full.pixmap, 0).unwrap().max_channel_diff, 0);
    assert_eq!(compare_pixmaps(&multi[1].pixmap, &full_p1.pixmap, 0).unwrap().max_channel_diff, 0);

    // 4. Progressive render emits Preview first, then full-DPI tiles, and stitches cleanly.
    let cancel = AtomicBool::new(false);
    let mut saw_preview = false;
    let mut tile_count = 0usize;
    let mut stitched = Pixmap::new(pw, ph, pdf_render::pixmap::Rgba8::TRANSPARENT).unwrap();
    let completed = render_page_progressive(&doc, &p0, &opts, 36.0, 320, &cancel, |upd| match upd {
        ProgressiveUpdate::Preview(prev) => {
            assert!(!saw_preview && tile_count == 0, "preview must arrive first");
            assert!(prev.width() < pw && prev.height() < ph);
            saw_preview = true;
        }
        ProgressiveUpdate::Tile { rect, pixmap } => {
            assert!(saw_preview, "tiles must follow preview");
            blit_tile_into(&mut stitched, rect, &pixmap);
            tile_count += 1;
        }
    })
    .unwrap();
    assert!(completed && saw_preview && tile_count >= 4);
    assert_eq!(compare_pixmaps(&stitched, &full.pixmap, 0).unwrap().max_channel_diff, 0);

    // 5. Cancellation aborts progressive rendering after 1 tile!
    let cancel2 = AtomicBool::new(false);
    let mut tiles_before_cancel = 0usize;
    let completed2 = render_page_progressive(&doc, &p0, &opts, 36.0, 256, &cancel2, |upd| {
        if matches!(upd, ProgressiveUpdate::Tile { .. }) {
            tiles_before_cancel += 1;
            cancel2.store(true, Ordering::Relaxed);
        }
    })
    .unwrap();
    assert!(!completed2);
    assert_eq!(tiles_before_cancel, 1);
}

#[test]
fn reference_poppler_ssim_and_rmse_sweep() {
    // Full Volume 1 & Volume 2 visual regression suite against Poppler `pdftoppm`.
    let cases: &[(&str, usize, f64, f64, f64)] = &[
        // (fixture_name, 0-based page, dpi, min_ssim, max_rmse)
        ("geometry-paths.pdf", 0, 144.0, 0.96, 12.0),
        ("geometry-paths.pdf", 1, 144.0, 0.96, 12.0),
        ("color-images.pdf", 0, 144.0, 0.96, 30.0), // pdftoppm defaults to overprint=off; SSIM > 0.97
        ("color-images.pdf", 1, 144.0, 0.94, 25.0),
        ("text-render.pdf", 0, 144.0, 0.90, 26.0),
        ("text-render.pdf", 1, 144.0, 0.85, 32.0),
        ("paint-shadings.pdf", 0, 144.0, 0.96, 12.0),
        ("paint-shadings.pdf", 1, 144.0, 0.87, 28.0), // rotated tiling phase differs slightly in Poppler Splash
        ("transparency-annots.pdf", 0, 144.0, 0.95, 10.0),
        ("transparency-annots.pdf", 1, 144.0, 0.93, 18.0),
        ("graphics.pdf", 0, 144.0, 0.95, 14.0),
        ("graphics.pdf", 1, 144.0, 0.94, 18.0),
        ("graphics.pdf", 2, 144.0, 0.95, 14.0),
        ("text-fonts.pdf", 0, 144.0, 0.90, 22.0),
        ("chrome-graphics.pdf", 0, 144.0, 0.94, 15.0),
        ("form.pdf", 0, 144.0, 0.91, 40.0), // appearance-less AcroForm widgets synthesized independently
        ("annots-actions.pdf", 0, 144.0, 0.90, 22.0),
    ];

    let mut checked = 0usize;
    let mut failures = Vec::new();
    for &(name, p_idx, dpi, min_ssim, max_rmse) in cases {
        let path = fixture(name);
        let doc = Document::open(&path).unwrap();
        let opts = RenderOptions { dpi, ..RenderOptions::default() };
        let out = render_page(&doc, p_idx, &opts).unwrap();
        if let Some(m) = poppler_metrics(&path, p_idx + 1, dpi, &out.pixmap) {
            eprintln!(
                "SWEEP {:24} p{:<2} {:4}x{:<4}  SSIM={:.4}  RMSE={:5.2}  >12={:5.2}%",
                name,
                p_idx + 1,
                out.pixmap.width(),
                out.pixmap.height(),
                m.ssim,
                m.rmse,
                m.pct_over_tolerance
            );
            if m.ssim < min_ssim || m.rmse > max_rmse {
                failures.push(format!("{name} p{}: SSIM={:.4} (min {min_ssim}), RMSE={:.2} (max {max_rmse})", p_idx + 1, m.ssim, m.rmse));
            }
            checked += 1;
        }
    }
    assert!(failures.is_empty(), "sweep failures:\n{}", failures.join("\n"));
    if checked > 0 {
        assert_eq!(checked, cases.len());
    }
}

/// Build a minimal valid 1-page PDF from raw object bodies (index 0 = obj 1).
fn build_minimal_pdf(objs: &[&str]) -> Vec<u8> {
    let mut buf = b"%PDF-2.0\n".to_vec();
    let mut offsets = Vec::with_capacity(objs.len() + 1);
    offsets.push(0usize);
    for (i, body) in objs.iter().enumerate() {
        offsets.push(buf.len());
        buf.extend_from_slice(format!("{} 0 obj\n{}\nendobj\n", i + 1, body).as_bytes());
    }
    let xref_pos = buf.len();
    buf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for &off in &offsets[1..] {
        buf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    buf.extend_from_slice(
        format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n", objs.len() + 1).as_bytes(),
    );
    buf
}

#[test]
fn hostile_transparency_tiling_and_annot_inputs_never_panic() {
    // 1. Deeply nested transparency groups (22 levels, exceeding MAX_GROUP_DEPTH = 16).
    let mut objs: Vec<String> = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 100] /Contents 4 0 R /Resources << /XObject << /F0 5 0 R >> >> >>".into(),
        "<< /Length 7 >>\nstream\n/F0 Do\nendstream".into(),
    ];
    for level in 0..22 {
        let next_obj = 6 + level;
        let body = if level < 21 {
            format!(
                "<< /Type /XObject /Subtype /Form /BBox [0 0 100 100] /Group << /S /Transparency /I false /K true >> \
                 /Resources << /XObject << /F {next_obj} 0 R >> >> /Length 6 >>\nstream\n/F Do\nendstream"
            )
        } else {
            "<< /Type /XObject /Subtype /Form /BBox [0 0 100 100] /Group << /S /Transparency /I true >> \
             /Length 20 >>\nstream\n1 0 0 rg 10 10 80 80 re f\nendstream"
                .into()
        };
        objs.push(body);
    }
    let refs: Vec<&str> = objs.iter().map(String::as_str).collect();
    let pdf_deep = build_minimal_pdf(&refs);
    let doc_deep = Document::from_source(Box::new(MemSource::new(pdf_deep))).unwrap();
    let res_deep = render_page(&doc_deep, 0, &RenderOptions { dpi: 72.0, ..RenderOptions::default() }).unwrap();
    assert!(res_deep.stats.groups_entered <= pdf_render::transparency::MAX_GROUP_DEPTH);

    // 2. Self-referencing /SMask + invalid /TR function + malformed /Annots.
    let pdf_hostile = build_minimal_pdf(&[
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 100] /Contents 4 0 R \
         /Resources << /ExtGState << /G1 5 0 R >> >> \
         /Annots [42 << /Subtype /Highlight /Rect [10 10 10 10] >> << /Subtype /Square /Rect [0 0 50 50] /AP << /N 99 0 R >> >>] >>",
        "<< /Length 34 >>\nstream\n/G1 gs 0 0 1 rg 10 10 80 80 re f\nendstream",
        "<< /Type /ExtGState /SMask << /S /Luminosity /G 6 0 R /BC [0.2] /TR << /FunctionType 99 >> >> >>",
        "<< /Type /XObject /Subtype /Form /BBox [0 0 100 100] /Group << /S /Transparency /I true >> \
         /Resources << /ExtGState << /G1 5 0 R >> >> /Length 34 >>\nstream\n/G1 gs 1 1 1 rg 0 0 100 100 re f\nendstream",
    ]);
    let doc_hostile = Document::from_source(Box::new(MemSource::new(pdf_hostile))).unwrap();
    let _ = render_page(&doc_hostile, 0, &RenderOptions { dpi: 72.0, ..RenderOptions::default() }).unwrap();

    // 3. Hostile TileRect sizes: zero dims, giant exceeding MAX_RENDER_PIXELS, off-page coords.
    let p0 = page(&doc_hostile, 0).unwrap().unwrap();
    let opts = RenderOptions { dpi: 72.0, ..RenderOptions::default() };
    assert!(render_page_region(&doc_hostile, &p0, TileRect { x: 0, y: 0, width: 0, height: 10 }, &opts).is_err());
    assert!(render_page_region(&doc_hostile, &p0, TileRect { x: 0, y: 0, width: 50_000, height: 50_000 }, &opts).is_err());
    let offpage = render_page_region(&doc_hostile, &p0, TileRect { x: 100_000, y: 100_000, width: 16, height: 16 }, &opts).unwrap();
    assert_eq!((offpage.pixmap.width(), offpage.pixmap.height()), (16, 16));
}

/// Chapter 19 reproducible wall-clock scaling benchmark (run with
/// `cargo test --release -p pdf-render --test transparency_quire bench_tiling_and_parallel_scaling -- --ignored --nocapture`).
#[test]
#[ignore]
fn bench_tiling_and_parallel_scaling() {
    use std::time::Instant;
    let bytes: Arc<[u8]> = Arc::from(std::fs::read(fixture("transparency-annots.pdf")).unwrap());
    let doc = Document::from_source(Box::new(MemSource::new(Arc::clone(&bytes)))).unwrap();
    let p0 = page(&doc, 0).unwrap().unwrap();
    // 288 DPI = 4x zoom (2160 x 1760 px = 3.8M pixels, 15.2 MB full RGBA framebuffer).
    let opts = RenderOptions { dpi: 288.0, ..RenderOptions::default() };

    let t0 = Instant::now();
    let full = render_page(&doc, 0, &opts).unwrap();
    let full_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t_prev = Instant::now();
    let _prev = render_page(&doc, 0, &RenderOptions { dpi: 36.0, ..opts }).unwrap();
    let prev_ms = t_prev.elapsed().as_secs_f64() * 1000.0;

    let tile_rect = TileRect { x: 512, y: 512, width: 512, height: 512 };
    let t_tile = Instant::now();
    let _tile = render_page_region(&doc, &p0, tile_rect, &opts).unwrap();
    let tile_ms = t_tile.elapsed().as_secs_f64() * 1000.0;

    eprintln!(
        "BENCH 288 DPI ({}x{}): full_page={:.2} ms ({:.1} MB), preview_36dpi={:.2} ms, single_512_tile={:.2} ms ({:.1} MB)",
        full.pixmap.width(),
        full.pixmap.height(),
        full_ms,
        full.pixmap.data().len() as f64 / (1024.0 * 1024.0),
        prev_ms,
        tile_ms,
        (512 * 512 * 4) as f64 / (1024.0 * 1024.0)
    );

    // Parallel tiled scaling across 1, 2, 4, 8 threads (median of 5 runs).
    for &threads in &[1usize, 2, 4, 8] {
        let mut samples = Vec::new();
        for _ in 0..5 {
            let t = Instant::now();
            let _ = render_page_tiled_parallel(Arc::clone(&bytes), 0, 512, threads, &opts).unwrap();
            samples.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        samples.sort_by(|a, b| a.total_cmp(b));
        eprintln!("BENCH tiled_512 threads={threads}: median={:.2} ms (min={:.2} ms)", samples[2], samples[0]);
    }

    // Multi-page parallel scaling on 16 copies of transparency-annots pages (0,1 repeated 8x).
    let indices: Vec<usize> = (0..16).map(|i| i % 2).collect();
    for &threads in &[1usize, 2, 4, 8] {
        let mut samples = Vec::new();
        for _ in 0..3 {
            let t = Instant::now();
            let _ = render_pages_parallel(Arc::clone(&bytes), &indices, threads, &RenderOptions { dpi: 144.0, ..opts }).unwrap();
            samples.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        samples.sort_by(|a, b| a.total_cmp(b));
        eprintln!("BENCH multipage_16p@144dpi threads={threads}: median={:.2} ms", samples[1]);
    }
}
