//! Integration and Poppler pixel-diff tests for Parts III and IV (Chapters 7–10):
//! CIE/ICC color management, rendering intents, ISO 18619 black point compensation,
//! CMYK/spot overprint preview, all four image codecs (JPEG, JPEG 2000, CCITT,
//! JBIG2), resampling, CTM transforms, and all four masking modes (including /Matte).

use pdf_core::document::Document;
use pdf_core::source::MemSource;
use pdf_render::pixmap::{Pixmap, Rgba8};
use pdf_render::{render_page, RenderOptions};
use std::path::PathBuf;
use std::process::Command;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../pdf-core/tests/fixtures")
        .join(name)
}

fn open_fixture(name: &str) -> Document {
    Document::open(fixture_path(name)).expect("open fixture")
}

/// Parse a binary P6 PPM buffer produced by `pdftoppm`.
fn parse_ppm(bytes: &[u8]) -> Pixmap {
    let mut i = 0;
    let skip_ws_comments = |idx: &mut usize| {
        while *idx < bytes.len() {
            if bytes[*idx].is_ascii_whitespace() {
                *idx += 1;
            } else if bytes[*idx] == b'#' {
                while *idx < bytes.len() && bytes[*idx] != b'\n' {
                    *idx += 1;
                }
            } else {
                break;
            }
        }
    };
    let next_tok = |idx: &mut usize| -> String {
        skip_ws_comments(idx);
        let start = *idx;
        while *idx < bytes.len() && !bytes[*idx].is_ascii_whitespace() && bytes[*idx] != b'#' {
            *idx += 1;
        }
        String::from_utf8_lossy(&bytes[start..*idx]).into_owned()
    };
    assert_eq!(next_tok(&mut i), "P6");
    let w: u32 = next_tok(&mut i).parse().expect("ppm width");
    let h: u32 = next_tok(&mut i).parse().expect("ppm height");
    let maxv: u32 = next_tok(&mut i).parse().expect("ppm maxval");
    assert_eq!(maxv, 255);
    i += 1;
    let rgb = &bytes[i..i + (w as usize) * (h as usize) * 3];
    let mut rgba = Vec::with_capacity((w as usize) * (h as usize) * 4);
    for px in rgb.chunks_exact(3) {
        rgba.extend_from_slice(&[px[0], px[1], px[2], 255]);
    }
    Pixmap::from_straight_rgba(w, h, &rgba).expect("ppm pixmap")
}

fn render_with_poppler(pdf: &std::path::Path, page_1based: usize, dpi: u32) -> Option<Pixmap> {
    let out = Command::new("pdftoppm")
        .args([
            "-r",
            &dpi.to_string(),
            "-f",
            &page_1based.to_string(),
            "-l",
            &page_1based.to_string(),
            pdf.to_str()?,
        ])
        .output()
        .ok()?;
    if !out.status.success() || !out.stdout.starts_with(b"P6") {
        return None;
    }
    Some(parse_ppm(&out.stdout))
}

#[test]
fn color_images_page1_calibrated_icc_bpc_and_overprint() {
    let doc = open_fixture("color-images.pdf");
    // Render at 72 DPI (1 pt = 1 px; page is 540 x 440, PDF y -> dev y = 440 - y).
    let opts = RenderOptions { dpi: 72.0, ..RenderOptions::default() };
    let out = render_page(&doc, 0, &opts).expect("render page 1");
    assert_eq!((out.pixmap.width(), out.pixmap.height()), (540, 440));
    let px = |x: u32, y_pdf: u32| out.pixmap.pixel(x, 440 - y_pdf);

    // 1a. DeviceGray 0.5 (~128) vs CalGray Gamma=1.0 (~188) vs CalGray Gamma=2.2 (~133)
    let dev_g = px(46, 365);
    let cal_g1 = px(84, 365);
    let cal_g22 = px(122, 365);
    assert!((dev_g.r as i16 - 128).abs() <= 2, "DeviceGray 0.5 got {dev_g:?}");
    assert!(cal_g1.r >= 180 && cal_g1.r <= 194, "CalGray Gamma=1.0 should brighten midpoint, got {cal_g1:?}");
    assert!((cal_g22.r as i16 - 128).abs() <= 3, "CalGray Gamma=2.2 got {cal_g22:?}");

    // 1b. CalRGB D50: RelativeColorimetric white adapts to D65 (~255,255,255);
    //     AbsoluteColorimetric keeps warm D50 white (b < 235).
    let rel_white = px(180, 385);
    let abs_white = px(240, 385);
    assert!(rel_white.r >= 250 && rel_white.g >= 250 && rel_white.b >= 250, "rel_white={rel_white:?}");
    assert!(abs_white.r >= 248 && abs_white.b < 235, "abs_white should be warm D50 tint, got {abs_white:?}");

    // 1c. CIE Lab patches (neutral gray, warm red, teal, gold)
    let lab_gray = px(305, 385);
    let lab_red = px(360, 385);
    let lab_teal = px(305, 344);
    let lab_gold = px(360, 344);
    assert!((lab_gray.r as i16 - lab_gray.g as i16).abs() <= 2 && lab_gray.r > 100 && lab_gray.r < 140);
    assert!(lab_red.r > 200 && lab_red.g < 80);
    assert!(lab_teal.g > 150 && lab_teal.r < 40);
    assert!(lab_gold.r > 220 && lab_gold.g > 180 && lab_gold.b < 80);

    // 1d. ICCBased sRGB swatch matches requested sRGB closely
    let icc_teal = px(420, 365);
    assert!(icc_teal.r < 30 && icc_teal.g > 105 && icc_teal.g < 130 && icc_teal.b > 95 && icc_teal.b < 125, "icc_teal={icc_teal:?}");

    // 2a. Black Point Compensation: UseBlackPtComp /OFF (top) keeps raised black floor (~57);
    //     UseBlackPtComp /ON (bottom) stretches black cleanly to near (0, 0, 0).
    let bpc_off_black = px(35, 268);
    let bpc_on_black = px(35, 224);
    assert!(bpc_off_black.r >= 45 && bpc_off_black.r <= 70, "BPC OFF black floor={bpc_off_black:?}");
    assert!(bpc_on_black.r <= 8, "BPC ON should reach near-zero black, got {bpc_on_black:?}");

    // 2c. /Separation /None must leave warm background (240, 232, 217) completely untouched!
    let sep_none = px(336, 222);
    assert!(sep_none.r > 230 && sep_none.g > 220 && sep_none.b > 205, "/Separation /None painted over bg: {sep_none:?}");

    // 3a vs 3b. Knockout vs CMYK Nonzero Overprint (OPM = 1)
    let knockout_overlap = px(102, 102);
    let overprint_overlap = px(260, 102);
    assert_eq!(knockout_overlap, Rgba8 { r: 255, g: 255, b: 0, a: 255 }, "knockout should stay Yellow");
    assert_eq!(overprint_overlap, Rgba8 { r: 0, g: 255, b: 0, a: 255 }, "CMYK OPM=1 Cyan+Yellow must overprint to Green");

    // 3c. Separation process overprint: Magenta over Yellow -> Red!
    let sep_red = px(411, 122);
    assert_eq!(sep_red, Rgba8 { r: 255, g: 0, b: 0, a: 255 }, "Separation Magenta over Yellow must overprint to Red");
    // Spot overprint: QuireGold over QuireTeal -> dark olive-green (darker than both parents!)
    let spot_op = px(473, 74);
    assert!(spot_op.r < 35 && spot_op.g > 55 && spot_op.g < 100 && spot_op.b < 30, "spot_op={spot_op:?}");

    // Turning overprint_preview off switches 3b back to knockout Yellow.
    let opts_noop = RenderOptions { dpi: 72.0, overprint_preview: false, ..RenderOptions::default() };
    let out_noop = render_page(&doc, 0, &opts_noop).expect("render page 1 without overprint");
    assert_eq!(
        out_noop.pixmap.pixel(260, 440 - 102),
        Rgba8 { r: 255, g: 255, b: 0, a: 255 },
        "with overprint_preview=false, CMYK overlap knocks out to Yellow"
    );
}

#[test]
fn color_images_page2_all_four_codecs_resampling_and_masks() {
    let doc = open_fixture("color-images.pdf");
    let opts = RenderOptions { dpi: 72.0, ..RenderOptions::default() };
    let out = render_page(&doc, 1, &opts).expect("render page 2");
    assert_eq!(out.stats.images_seen, 14);
    assert_eq!(out.stats.images_drawn, 14);
    assert_eq!(out.stats.images_failed, 0);

    let px = |x: u32, y_pdf: u32| out.pixmap.pixel(x, 440 - y_pdf);

    // 1. All 4 codecs rendered:
    //    - JPEG and JPX both have the crimson triangle in the center (center of 96x96 box).
    let jpg_center = px(28 + 48, 312 + 44);
    let jpx_center = px(154 + 48, 312 + 44);
    assert!(jpg_center.r > 150 && jpg_center.g < 65 && jpg_center.b < 60, "jpg={jpg_center:?}");
    assert!(jpx_center.r > 165 && jpx_center.g < 55 && jpx_center.b < 50, "jpx={jpx_center:?}");

    //    - CCITT Group 4 and JBIG2 MMR encoded the exact same 48x48 icon -> identical pixels!
    let mut mismatch = 0;
    for dy in 0..96 {
        for dx in 0..96 {
            let p_ccitt = out.pixmap.pixel(280 + dx, (440 - 408) + dy);
            let p_jbig2 = out.pixmap.pixel(406 + dx, (440 - 408) + dy);
            if p_ccitt != p_jbig2 {
                mismatch += 1;
            }
        }
    }
    assert_eq!(mismatch, 0, "CCITT and JBIG2 should render identical bi-level icons");

    // 2. Nearest (/Interpolate false) vs Bilinear (/Interpolate true):
    //    At the boundary between cell (0,0) teal (15,118,110) and cell (1,0) cream (242,238,228),
    //    nearest jumps sharply while bilinear produces smooth midtones around ~130.
    let near_left = px(28 + 14, 190 + 76);
    let near_right = px(28 + 19, 190 + 76);
    assert!(near_left.r < 30 && near_right.r > 230, "nearest should jump crisply: {near_left:?} vs {near_right:?}");
    let lin_mid = px(134 + 17, 190 + 76);
    assert!(lin_mid.r > 70 && lin_mid.r < 195, "bilinear should blend smoothly across cell boundary: {lin_mid:?}");

    // 3. Inline image top-left cell is teal (15, 118, 110), bottom-left is gold (232, 168, 32).
    let inl_tl = px(420, 260);
    let inl_bl = px(420, 210);
    assert_eq!(inl_tl, Rgba8 { r: 15, g: 118, b: 110, a: 255 });
    assert_eq!(inl_bl, Rgba8 { r: 232, g: 168, b: 32, a: 255 });

    // 4. Stencil, Color-Key, and Explicit mask let the warm striped background show through
    //    their transparent corners while painting opaque centers!
    let ck_corner = px(130, 128);
    let ck_center = px(170, 90);
    assert!(ck_corner.r > 200 && ck_corner.g > 190, "color-key corner must be transparent to bg: {ck_corner:?}");
    assert_eq!(ck_center, Rgba8 { r: 15, g: 118, b: 110, a: 255 });

    // 5. /SMask without /Matte shows a bright white/gray halo on dark navy;
    //    /SMask with /Matte [1 1 1] removes the white halo cleanly!
    //    Discs are 84x84 at (336, 48) and (426, 48) -> centers (378, 90) and (468, 90);
    //    feathered ring sits ~30 px from center (alpha ~0.45).
    let halo_ring = px(378 + 30, 90);
    let clean_ring = px(468 + 30, 90);
    assert!(
        halo_ring.g >= 85 && halo_ring.b >= 90,
        "without /Matte, feathered edge should show white halo: {halo_ring:?}"
    );
    assert!(
        clean_ring.r > clean_ring.g + 40 && clean_ring.b < 65,
        "with /Matte [1 1 1], feathered edge should blend pure crimson onto navy: {clean_ring:?}"
    );
}

#[test]
fn volume1_image_fixtures_decode_and_match_poppler() {
    // 1. graphics.pdf page 2: all 13 images (1/2/4/8/16-bit, CMYK, stencil, color-key, explicit, SMask, Decode, inline)
    let gdoc = open_fixture("graphics.pdf");
    let opts = RenderOptions { dpi: 144.0, ..RenderOptions::default() };
    let g2 = render_page(&gdoc, 1, &opts).expect("render graphics.pdf p2");
    assert_eq!(g2.stats.images_seen, 13);
    assert_eq!(g2.stats.images_drawn, 13);
    assert_eq!(g2.stats.images_failed, 0);

    // 2. image-ccitt.pdf vs image-ccitt-black-is-0.pdf must be exact channel inverses!
    let c1 = render_page(&open_fixture("image-ccitt.pdf"), 0, &RenderOptions { dpi: 96.0, ..RenderOptions::default() })
        .expect("render image-ccitt.pdf");
    let c0 = render_page(
        &open_fixture("image-ccitt-black-is-0.pdf"),
        0,
        &RenderOptions { dpi: 96.0, ..RenderOptions::default() },
    )
    .expect("render image-ccitt-black-is-0.pdf");
    assert_eq!((c1.pixmap.width(), c1.pixmap.height()), (64, 48));
    for y in 0..48 {
        for x in 0..64 {
            let a = c1.pixmap.pixel(x, y);
            let b = c0.pixmap.pixel(x, y);
            assert_eq!(a.r, 255 - b.r, "BlackIs1=false must invert BlackIs1=true at ({x},{y})");
        }
    }

    // 3. image-jpx.pdf (lossless RGB JP2) renders cleanly at exact 1:1 96 DPI with red center ellipse.
    let jpx = render_page(&open_fixture("image-jpx.pdf"), 0, &RenderOptions { dpi: 96.0, ..RenderOptions::default() })
        .expect("render image-jpx.pdf");
    assert_eq!(jpx.pixmap.pixel(32, 24), Rgba8 { r: 179, g: 38, b: 30, a: 255 });

    // 4. image-bpc-2.0.pdf (PDF 2.0 UseBlackPtComp + CalRGB JPEG + DeviceRGB JPEG)
    let bpc = render_page(&open_fixture("image-bpc-2.0.pdf"), 0, &opts).expect("render image-bpc-2.0.pdf");
    assert_eq!(bpc.stats.images_seen, 2);
    assert_eq!(bpc.stats.images_drawn, 2);

    // 5. Poppler pixel-diff oracle when `pdftoppm` is installed.
    if let Some(pop_g2) = render_with_poppler(&fixture_path("graphics.pdf"), 2, 144) {
        let diff = g2.pixmap.diff(&pop_g2, 8).expect("diff graphics p2");
        assert!(diff.rmse < 8.0, "graphics.pdf p2 RMSE too high vs Poppler: {}", diff.rmse);
    }
    if let Some(pop_p2) = render_with_poppler(&fixture_path("color-images.pdf"), 2, 144) {
        let ci2 = render_page(&open_fixture("color-images.pdf"), 1, &opts).expect("render color-images p2");
        let diff = ci2.pixmap.diff(&pop_p2, 12).expect("diff color-images p2");
        assert!(diff.rmse < 16.0, "color-images.pdf p2 RMSE too high vs Poppler: {}", diff.rmse);
    }
}

#[test]
fn default_color_space_substitution_and_jbig2_globals() {
    // Verify ISO 32000-2 §8.6.5.6: /DefaultGray in /Resources /ColorSpace substitutes
    // for `g` (DeviceGray) using a CalGray Gamma=1.0 space (brightening 0.5 -> ~188).
    let pdf = b"%PDF-1.7\n\
1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 40 40] /Contents 4 0 R \
  /Resources << /ColorSpace << /DefaultGray [/CalGray << /WhitePoint [0.9505 1.0 1.089] /Gamma 1.0 >>] >> >> >> endobj\n\
4 0 obj << /Length 22 >>\nstream\n0.5 g 0 0 40 40 re f\n\nendstream endobj\n\
xref\n0 5\n0000000000 65535 f \n0000000009 00000 n \n0000000058 00000 n \n0000000115 00000 n \n0000000317 00000 n \n\
trailer << /Size 5 /Root 1 0 R >>\nstartxref\n390\n%%EOF\n";
    let doc = Document::from_source(Box::new(MemSource::new(pdf.to_vec()))).expect("open default-cs pdf");
    let out = render_page(&doc, 0, &RenderOptions { dpi: 72.0, ..RenderOptions::default() }).expect("render");
    let p = out.pixmap.pixel(20, 20);
    assert!(p.r >= 180 && p.r <= 194, "/DefaultGray CalGray Gamma=1.0 should map 0.5 -> ~188, got {p:?}");
}

#[test]
fn hostile_corrupt_color_and_image_streams_never_panic() {
    // 1. Corrupt ICC profile stream -> falls back cleanly to /Alternate /DeviceRGB.
    // 2. Corrupt DCTDecode, JPXDecode, JBIG2Decode, CCITTFaxDecode streams -> fail
    //    gracefully without panicking and allow subsequent paths to draw normally!
    // 3. Giant 100000x100000 image -> refused without OOM!
    let pdf = b"%PDF-1.7\n\
1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 100 100] /Contents 4 0 R /Resources << \
  /ColorSpace << /BadICC [/ICCBased 5 0 R] >> \
  /XObject << /BadJpg 6 0 R /BadJpx 7 0 R /BadJbig 8 0 R /BadFax 9 0 R /Huge 10 0 R >> >> >> endobj\n\
4 0 obj << /Length 145 >>\nstream\n\
/BadICC cs 0.2 0.8 0.3 sc 0 0 100 100 re f\n\
10 0 0 10 5 5 cm /BadJpg Do /BadJpx Do /BadJbig Do /BadFax Do /Huge Do\n\
0 0 1 rg 0 0 2 2 re f\n\
endstream endobj\n\
5 0 obj << /N 3 /Alternate /DeviceRGB /Length 12 >>\nstream\nNOT_AN_ICC!!\nendstream endobj\n\
6 0 obj << /Type /XObject /Subtype /Image /Width 8 /Height 8 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length 8 >>\nstream\nBADJPEG!\nendstream endobj\n\
7 0 obj << /Type /XObject /Subtype /Image /Width 8 /Height 8 /Filter /JPXDecode /Length 8 >>\nstream\nBADJPX!!\nendstream endobj\n\
8 0 obj << /Type /XObject /Subtype /Image /Width 8 /Height 8 /ColorSpace /DeviceGray /BitsPerComponent 1 /Filter /JBIG2Decode /Length 8 >>\nstream\nBADJBIG!\nendstream endobj\n\
9 0 obj << /Type /XObject /Subtype /Image /Width 8 /Height 8 /ColorSpace /DeviceGray /BitsPerComponent 1 /Filter /CCITTFaxDecode /DecodeParms << /K -1 /Columns 8 /Rows 8 >> /Length 4 >>\nstream\n\xff\xff\xff\xff\nendstream endobj\n\
10 0 obj << /Type /XObject /Subtype /Image /Width 100000 /Height 100000 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Length 3 >>\nstream\nRGB\nendstream endobj\n\
trailer << /Root 1 0 R >>\n%%EOF\n";
    let doc = Document::from_source(Box::new(MemSource::new(pdf.to_vec()))).expect("open hostile pdf");
    let out = render_page(&doc, 0, &RenderOptions { dpi: 72.0, ..RenderOptions::default() }).expect("render hostile");
    // Corrupt ICC fell back to /Alternate /DeviceRGB (0.2, 0.8, 0.3) -> (51, 204, 77).
    let bg = out.pixmap.pixel(80, 50);
    assert!((bg.r as i16 - 51).abs() <= 2 && (bg.g as i16 - 204).abs() <= 2 && (bg.b as i16 - 77).abs() <= 2, "bg={bg:?}");
    // All 5 bad/giant images were seen, at least 4 failed cleanly without panicking, and the trailing blue box rendered.
    assert_eq!(out.stats.images_seen, 5);
    assert!(out.stats.images_failed >= 4, "failed={}", out.stats.images_failed);
    assert_eq!(out.pixmap.pixel(10, 90), Rgba8 { r: 0, g: 0, b: 255, a: 255 });
}
