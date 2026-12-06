//! Parts V & VI integration tests: glyph outlines (TrueType, bare CFF, Type 1,
//! Type 0 CIDToGIDMap), glyph caching, hinting, Tr 0..7, Type 3, Standard 14
//! fallback, all 7 shading types, tiling patterns, Poppler diffs, and hardening.

use pdf_core::document::Document;
use pdf_core::source::MemSource;
use pdf_render::font::{FontResolver, HintMode};
use pdf_render::pixmap::Pixmap;
use pdf_render::text::TextContext;
use pdf_render::{render_page, RenderOptions};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static POP_SEQ: AtomicUsize = AtomicUsize::new(1);

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../pdf-core/tests/fixtures")
        .join(name)
}

fn px(pm: &Pixmap, x: u32, y: u32) -> [u8; 4] {
    let i = ((y as usize) * (pm.width() as usize) + (x as usize)) * 4;
    let d = pm.data();
    [d[i], d[i + 1], d[i + 2], d[i + 3]]
}

/// Count non-white pixels inside `[x0..x1, y0..y1]`.
fn count_ink(pm: &Pixmap, x0: u32, y0: u32, x1: u32, y1: u32) -> usize {
    let mut n = 0;
    for y in y0..y1.min(pm.height()) {
        for x in x0..x1.min(pm.width()) {
            let [r, g, b, _] = px(pm, x, y);
            if r < 245 || g < 245 || b < 245 {
                n += 1;
            }
        }
    }
    n
}

fn load_png_rgb(path: &std::path::Path) -> Option<(u32, u32, Vec<u8>)> {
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

fn poppler_rmse(pdf: &std::path::Path, page_1based: usize, dpi: f64, ours: &Pixmap) -> Option<(f64, f64)> {
    let base = if cfg!(unix) { PathBuf::from("/tmp") } else { std::env::temp_dir() };
    let seq = POP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = base.join(format!(
        "pdf-render-pop-m3-{}-{seq}-p{page_1based}",
        std::process::id()
    ));
    let _ = std::fs::create_dir_all(&tmp);
    let prefix = tmp.join("p");
    let status = Command::new("pdftoppm")
        .args([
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
        return None;
    }
    let png = std::fs::read_dir(&tmp)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.extension().and_then(|e| e.to_str()) == Some("png"))?;
    let (w, h, rgb) = load_png_rgb(&png)?;
    let _ = std::fs::remove_dir_all(&tmp);
    if w != ours.width() || h != ours.height() {
        return None;
    }
    let mut sq = 0.0f64;
    let mut over12 = 0usize;
    let n_px = (w as usize) * (h as usize);
    let d = ours.data();
    for i in 0..n_px {
        let dr = (d[i * 4] as i32 - rgb[i * 3] as i32).abs();
        let dg = (d[i * 4 + 1] as i32 - rgb[i * 3 + 1] as i32).abs();
        let db = (d[i * 4 + 2] as i32 - rgb[i * 3 + 2] as i32).abs();
        sq += (dr * dr + dg * dg + db * db) as f64;
        if dr.max(dg).max(db) > 12 {
            over12 += 1;
        }
    }
    let rmse = (sq / (n_px as f64 * 3.0)).sqrt();
    let pct = 100.0 * (over12 as f64) / (n_px as f64);
    Some((rmse, pct))
}

#[test]
fn text_render_page1_outlines_modes_and_type3() {
    let pdf = fixture("text-render.pdf");
    let doc = Document::open(&pdf).expect("open text-render.pdf");
    let opts = RenderOptions { dpi: 144.0, ..RenderOptions::default() };
    let out = render_page(&doc, 0, &opts).expect("render page 1");
    let pm = &out.pixmap;
    assert_eq!((pm.width(), pm.height()), (1080, 880));

    // All four embedded outline formats drew real ink in Row 1 (y_pdf 370..410 -> y_dev 60..140):
    assert!(count_ink(pm, 56, 60, 310, 140) > 800, "TrueType glyf text missing");
    assert!(count_ink(pm, 350, 50, 520, 145) > 800, "Bare CFF Type1C glyphs missing");
    assert!(count_ink(pm, 575, 50, 690, 145) > 500, "PostScript Type 1 FontFile glyphs missing");
    assert!(count_ink(pm, 730, 55, 970, 145) > 800, "Type 0 CIDToGIDMap glyphs missing");

    // Tr 3 invisible text inside dashed box (x_pdf 390..456, y_pdf 272..300 -> x_dev 780..912, y_dev 280..336):
    assert_eq!(count_ink(pm, 780, 280, 912, 336), 0, "Tr 3 invisible text must not paint");

    // Tr 4..7 multi-glyph text clip shading (y_pdf 206..240 -> y_dev 400..470):
    for (x0, x1, label) in [(56, 200, "Tr4"), (300, 440, "Tr5"), (550, 690, "Tr6"), (795, 940, "Tr7")] {
        assert!(count_ink(pm, x0, 400, x1, 470) > 400, "{label} text clip shading missing");
    }

    // Type 3 d0 emblem center is gold (x_pdf ~ 402, y_pdf ~ 114 -> x_dev ~ 804, y_dev ~ 652):
    let [r, g, b, _] = px(pm, 804, 652);
    assert!(r > 200 && g > 140 && b < 70, "Type 3 d0 center should be gold, got {:?}", [r, g, b]);
    // Type 3 d1 diamond #1 is teal (x_pdf ~ 442, y_pdf ~ 114 -> x_dev ~ 884, y_dev ~ 652):
    let [r, g, b, _] = px(pm, 884, 652);
    assert!(r < 50 && g > 95 && b > 90, "Type 3 d1 #1 should be teal, got {:?}", [r, g, b]);
    // Type 3 d1 diamond #2 is crimson (x_pdf ~ 486, y_pdf ~ 114 -> x_dev ~ 972, y_dev ~ 652):
    let [r, g, b, _] = px(pm, 972, 652);
    assert!(r > 150 && g < 60 && b < 50, "Type 3 d1 #2 should be crimson, got {:?}", [r, g, b]);

    // Repeated letters ("TrueType", "Regular", "Squeezed", labels) hit the glyph cache!
    assert!(out.stats.glyph_cache_hits > 10, "expected glyph cache hits, got {}", out.stats.glyph_cache_hits);
    assert!(out.stats.type3_glyphs == 3, "expected 3 Type 3 glyphs, got {}", out.stats.type3_glyphs);

    // Hinting mode runs cleanly and stays close to unhinted output.
    let hinted = render_page(&doc, 0, &RenderOptions { dpi: 144.0, hint_mode: HintMode::Auto, ..opts })
        .expect("hinted render");
    let diff = pm.diff(&hinted.pixmap, 12).expect("diff");
    assert!(diff.rmse < 12.0, "hinted vs unhinted drifted too far: RMSE={:.2}", diff.rmse);

    // Cross-check against Poppler when installed.
    if let Some((rmse, pct)) = poppler_rmse(&pdf, 1, 144.0, pm) {
        assert!(rmse < 12.0 && pct < 3.0, "text-render p1 vs Poppler: RMSE={rmse:.3}, over12={pct:.2}%");
    }
}

#[test]
fn text_render_page2_standard14_and_missing_font_fallback() {
    let pdf = fixture("text-render.pdf");
    let doc = Document::open(&pdf).expect("open text-render.pdf");
    let out = render_page(&doc, 1, &RenderOptions { dpi: 144.0, ..RenderOptions::default() })
        .expect("render page 2");
    let pm = &out.pixmap;
    assert_eq!((pm.width(), pm.height()), (1080, 640));
    assert!(out.stats.glyphs_drawn > 100);
    // Verify each of the 5 rows drew visible ink (Helvetica, Times, Courier, Symbol/Zapf, Differences):
    for (y0, y1, name) in [
        (60, 110, "Helvetica"),
        (135, 185, "Times"),
        (210, 260, "Courier"),
        (285, 340, "Symbol/ZapfDingbats"),
        (365, 420, "Differences"),
    ] {
        assert!(count_ink(pm, 50, y0, 950, y1) > 400, "Row {name} has no ink");
    }

    // Verify empty FontResolver triggers synthetic .notdef fallback cleanly without panicking.
    struct EmptyResolver;
    impl FontResolver for EmptyResolver {
        fn resolve(&self, _: &pdf_core::fonts::Font) -> Option<(Vec<u8>, u32)> {
            None
        }
    }
    let mut ctx = TextContext::new(Box::new(EmptyResolver), HintMode::None);
    let page = pdf_core::pages::page(&doc, 1).unwrap().unwrap();
    let res = page.dict.get("Resources").and_then(|o| doc.resolve(o).ok()).and_then(|o| o.as_dict().cloned()).unwrap();
    let f_dict = res.get("Font").and_then(|o| doc.resolve(o).ok()).and_then(|o| o.as_dict().cloned()).unwrap();
    let fh = doc.resolve(f_dict.get("FH").unwrap()).unwrap();
    let pdf_font = pdf_core::fonts::Font::load(&doc, fh.as_dict().unwrap());
    assert!(ctx.load_font(&pdf_font).is_none());
}

#[test]
fn volume1_text_fonts_renders_and_matches_poppler() {
    let pdf = fixture("text-fonts.pdf");
    let doc = Document::open(&pdf).expect("open text-fonts.pdf");
    let out = render_page(&doc, 0, &RenderOptions { dpi: 144.0, ..RenderOptions::default() })
        .expect("render text-fonts.pdf");
    let pm = &out.pixmap;
    assert!(out.stats.glyphs_drawn > 80);
    assert_eq!(out.stats.type3_glyphs, 2);

    // Type 3 d1 black square (ignoring internal `1 0 0 rg`!) at x_pdf ~ 84, y_pdf ~ 492 -> (168, 600):
    let [r, g, b, _] = px(pm, 168, 600);
    assert!(r < 20 && g < 20 && b < 20, "Type 3 d1 square must stay black, got {:?}", [r, g, b]);
    // Type 3 d0 red triangle at x_pdf ~ 110, y_pdf ~ 490 -> (220, 604):
    let [r, g, b, _] = px(pm, 220, 604);
    assert!(r > 230 && g < 20 && b < 20, "Type 3 d0 triangle must be red, got {:?}", [r, g, b]);

    if let Some((rmse, pct)) = poppler_rmse(&pdf, 1, 144.0, pm) {
        assert!(rmse < 8.0 && pct < 1.5, "text-fonts vs Poppler: RMSE={rmse:.3}, over12={pct:.2}%");
    }
}

#[test]
fn paint_shadings_page1_all_seven_types_and_poppler_diff() {
    let pdf = fixture("paint-shadings.pdf");
    let doc = Document::open(&pdf).expect("open paint-shadings.pdf");
    let out = render_page(&doc, 0, &RenderOptions { dpi: 144.0, ..RenderOptions::default() })
        .expect("render paint-shadings p1");
    let pm = &out.pixmap;
    assert_eq!((pm.width(), pm.height()), (1080, 880));
    assert_eq!(out.stats.shadings_drawn, 6);
    assert_eq!(out.stats.patterns_drawn, 1);

    // Type 1 (Function-based wave) at (x_pdf 100, y_pdf 360 -> 200, 160): colorful interior
    let [r, g, b, _] = px(pm, 200, 160);
    assert!(r != g || g != b, "Type 1 shading should be colorful, got {:?}", [r, g, b]);

    // Type 2 (Axial with Extend [false true]): bottom-left corner (x_pdf 200, y_pdf 312 -> 400, 256)
    // is behind the start point with Extend[0]=false -> must stay white!
    let [r, g, b, _] = px(pm, 400, 256);
    assert!(r > 245 && g > 245 && b > 245, "Type 2 Extend[0]=false corner must be white, got {:?}", [r, g, b]);

    // Type 3 (Radial inside PatternType 2 with dark navy /Background):
    // Corner outside outer circle (x_pdf 370, y_pdf 404 -> 740, 72) must be dark navy!
    let [r, g, b, _] = px(pm, 740, 72);
    assert!(r < 45 && g < 55 && b > 45 && b < 80, "Type 3 /Background navy expected, got {:?}", [r, g, b]);
    // Highlight center near inner circle (x_pdf 422, y_pdf 374 -> 844, 132) must be bright warm white!
    let [r, g, b, _] = px(pm, 844, 132);
    assert!(r > 235 && g > 230 && b > 195, "Type 3 radial highlight expected, got {:?}", [r, g, b]);

    // Type 4 (Free-form Gouraud diamond center at x_pdf 138, y_pdf 224 -> 276, 432)
    let [r, g, b, _] = px(pm, 276, 432);
    assert!(r > 220 && g > 210 && b > 150, "Type 4 center highlight expected, got {:?}", [r, g, b]);

    // Type 5 (Lattice 3x3 center at x_pdf 396, y_pdf 232 -> 792, 416)
    let [r, g, b, _] = px(pm, 792, 416);
    assert!(r > 230 && g > 230 && b > 220, "Type 5 center white expected, got {:?}", [r, g, b]);

    // Type 6 (Coons 2-patch seam at x_pdf 146, y_pdf 90 -> 292, 700): painted (non-white!)
    let [r, g, b, _] = px(pm, 292, 700);
    assert!(r < 245 || g < 245 || b < 245, "Type 6 Coons patch seam should be painted");

    // Type 7 (Tensor-product patch interior at x_pdf 400, y_pdf 88 -> 800, 704): painted
    let [r, g, b, _] = px(pm, 800, 704);
    assert!(r < 245 || g < 245 || b < 245, "Type 7 Tensor patch interior should be painted");

    if let Some((rmse, pct)) = poppler_rmse(&pdf, 1, 144.0, pm) {
        assert!(rmse < 12.0 && pct < 1.5, "paint-shadings p1 vs Poppler: RMSE={rmse:.3}, over12={pct:.2}%");
    }
}

#[test]
fn paint_shadings_page2_tiling_and_pattern_text() {
    let pdf = fixture("paint-shadings.pdf");
    let doc = Document::open(&pdf).expect("open paint-shadings.pdf");
    let out = render_page(&doc, 1, &RenderOptions { dpi: 144.0, ..RenderOptions::default() })
        .expect("render paint-shadings p2");
    let pm = &out.pixmap;
    assert_eq!((pm.width(), pm.height()), (1080, 640));
    assert!(out.stats.patterns_drawn >= 10);

    // Colored tiling pattern box (x_dev 60..275, y_dev 75..315)
    assert!(count_ink(pm, 60, 75, 275, 315) > 20_000, "Colored tiling pattern missing");
    // Rotated colored tiling pattern box (x_dev 312..525, y_dev 75..315)
    assert!(count_ink(pm, 312, 75, 525, 315) > 20_000, "Rotated tiling pattern missing");
    // Uncolored tiling pattern in crimson (x_dev 565..780, y_dev 75..315): find crimson pixels
    let mut red_px = 0;
    for y in 80..310 {
        for x in 570..775 {
            let [r, g, b, _] = px(pm, x, y);
            if r > 150 && g < 60 && b < 50 {
                red_px += 1;
            }
        }
    }
    assert!(red_px > 10_000, "Uncolored crimson tiling pattern missing (red_px={red_px})");

    // Uncolored tiling pattern in teal (x_dev 815..1020, y_dev 75..315): find teal pixels
    let mut teal_px = 0;
    for y in 80..310 {
        for x in 815..1015 {
            let [r, g, b, _] = px(pm, x, y);
            if r < 40 && g > 100 && b > 90 {
                teal_px += 1;
            }
        }
    }
    assert!(teal_px > 10_000, "Uncolored teal tiling pattern missing (teal_px={teal_px})");

    // Pattern-filled display text "PATTERN" (x_dev 60..440, y_dev 420..520): teal on left, blue on right!
    let mut left_teal = 0;
    let mut right_blue = 0;
    for y in 425..515 {
        for x in 60..160 {
            let [r, g, b, _] = px(pm, x, y);
            if r < 60 && g > 90 && b > 90 {
                left_teal += 1;
            }
        }
        for x in 340..440 {
            let [r, g, b, _] = px(pm, x, y);
            if r < 90 && g > 80 && b > 170 {
                right_blue += 1;
            }
        }
    }
    assert!(left_teal > 200 && right_blue > 200, "Pattern-filled text gradient missing ({left_teal}, {right_blue})");
}

#[test]
fn hostile_text_shading_and_pattern_inputs_never_panic() {
    // Hand-built hostile PDF with:
    // - Corrupt FontFile2 bytes
    // - Self-referencing recursive tiling pattern
    // - Tiny XStep=0.0001 DoS tiling pattern
    // - Truncated Type 4, 5, 6, 7 mesh shadings
    let content = b"BT /FBad 12 Tf 10 10 Td (Crash?) Tj ET\n\
                    q /Pattern cs /PRec scn 0 0 80 80 re f Q\n\
                    q /Pattern cs /PTiny scn 0 0 80 80 re f Q\n\
                    q /ShBad4 sh /ShBad5 sh /ShBad6 sh /ShBad7 sh Q\n";
    let pdf_str = format!(
        "%PDF-1.7\n\
         1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
         2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
         3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 100 100] /Contents 4 0 R /Resources << \
           /Font << /FBad 5 0 R >> \
           /Pattern << /PRec 7 0 R /PTiny 8 0 R >> \
           /Shading << /ShBad4 9 0 R /ShBad5 10 0 R /ShBad6 11 0 R /ShBad7 12 0 R >> \
         >> >> endobj\n\
         4 0 obj << /Length {} >> stream\n{}\nendstream endobj\n\
         5 0 obj << /Type /Font /Subtype /TrueType /BaseFont /Corrupt /FontDescriptor 6 0 R >> endobj\n\
         6 0 obj << /Type /FontDescriptor /FontName /Corrupt /FontFile2 13 0 R >> endobj\n\
         7 0 obj << /Type /Pattern /PatternType 1 /PaintType 1 /TilingType 1 /BBox [0 0 20 20] /XStep 20 /YStep 20 /Resources << /Pattern << /PRec 7 0 R >> >> /Length 36 >> stream\n/Pattern cs /PRec scn 0 0 20 20 re f\nendstream endobj\n\
         8 0 obj << /Type /Pattern /PatternType 1 /PaintType 1 /TilingType 1 /BBox [0 0 1 1] /XStep 0.0001 /YStep 0.0001 /Resources << >> /Length 12 >> stream\n0 0 1 1 re f\nendstream endobj\n\
         9 0 obj << /ShadingType 4 /ColorSpace /DeviceRGB /BitsPerCoordinate 16 /BitsPerComponent 8 /BitsPerFlag 8 /Decode [0 100 0 100 0 1 0 1 0 1] /Length 3 >> stream\n\x00\x01\x02\nendstream endobj\n\
         10 0 obj << /ShadingType 5 /ColorSpace /DeviceRGB /BitsPerCoordinate 16 /BitsPerComponent 8 /VerticesPerRow 1 /Decode [0 100 0 100 0 1 0 1 0 1] /Length 2 >> stream\n\x00\x01\nendstream endobj\n\
         11 0 obj << /ShadingType 6 /ColorSpace /DeviceRGB /BitsPerCoordinate 16 /BitsPerComponent 8 /BitsPerFlag 8 /Decode [0 100 0 100 0 1 0 1 0 1] /Length 5 >> stream\n\x01\x00\x00\x00\x00\nendstream endobj\n\
         12 0 obj << /ShadingType 7 /ColorSpace /DeviceRGB /BitsPerCoordinate 16 /BitsPerComponent 8 /BitsPerFlag 8 /Decode [0 100 0 100 0 1 0 1 0 1] /Length 4 >> stream\n\x00\x00\x00\x00\nendstream endobj\n\
         13 0 obj << /Length 10 >> stream\nNOT_A_FONT\nendstream endobj\n\
         trailer << /Root 1 0 R >>\n%%EOF\n",
        content.len(),
        String::from_utf8_lossy(content),
    );
    let doc = Document::from_source(Box::new(MemSource::new(pdf_str.into_bytes()))).expect("parse hostile pdf");
    let out = render_page(&doc, 0, &RenderOptions { dpi: 72.0, ..RenderOptions::default() })
        .expect("hostile pdf must render cleanly without panicking");
    assert_eq!((out.pixmap.width(), out.pixmap.height()), (100, 100));
}
