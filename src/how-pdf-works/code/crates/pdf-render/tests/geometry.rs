//! Volume 2, Parts I and II integration tests: pipeline, anti-aliased fills,
//! stroking, clipping, debug devices, Poppler pixel diffs, and hostile inputs.

use pdf_core::document::Document;
use pdf_core::interp::{FillRule, Interpreter};
use pdf_core::object::{Dictionary, Name, Object, Stream};
use pdf_core::pages::page;
use pdf_render::device::{DrawCall, TestDevice};
use pdf_render::pixmap::{Pixmap, PixmapError, Rgba8};
use pdf_render::{render_page, render_page_svg, RenderError, RenderOptions};
use std::path::PathBuf;
use std::process::Command;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../pdf-core/tests/fixtures").join(name)
}

fn open(name: &str) -> Document {
    Document::open(fixture(name)).unwrap_or_else(|e| panic!("open {name}: {e}"))
}

fn is_close(a: Rgba8, b: Rgba8, tol: u8) -> bool {
    a.r.abs_diff(b.r) <= tol && a.g.abs_diff(b.g) <= tol && a.b.abs_diff(b.b) <= tol && a.a.abs_diff(b.a) <= tol
}

#[test]
fn geometry_paths_page1_fills_strokes_and_clips() {
    let doc = open("geometry-paths.pdf");
    let opts = RenderOptions { dpi: 144.0, ..RenderOptions::default() }; // scale = 2.0 (1080 x 880)
    let out = render_page(&doc, 0, &opts).unwrap();
    let pm = &out.pixmap;
    assert_eq!((pm.width(), pm.height()), (1080, 880));
    assert_eq!(out.stats.paths_filled, 10);
    assert_eq!(out.stats.paths_stroked, 26);
    assert_eq!(out.stats.clips_applied, 2);

    // Helper: PDF (x, y) -> pixel (2*x, (440 - y)*2)
    let at_pdf = |x: f64, y: f64| pm.pixel((x * 2.0).round() as u32, ((440.0 - y) * 2.0).round() as u32);

    // 1. NonZero star center is teal; Even-Odd star center is white!
    let teal = Rgba8::from_rgb_f64([0.06, 0.46, 0.43], 1.0);
    let red = Rgba8::from_rgb_f64([0.70, 0.15, 0.12], 1.0);
    assert!(is_close(at_pdf(72.0, 365.0), teal, 2), "NonZero star center {:?}", at_pdf(72.0, 365.0));
    assert!(is_close(at_pdf(174.0, 365.0), Rgba8::WHITE, 2), "Even-Odd star center {:?}", at_pdf(174.0, 365.0));
    // Even-Odd star top point is red:
    assert!(is_close(at_pdf(174.0, 396.0), red, 2), "Even-Odd star tip {:?}", at_pdf(174.0, 396.0));

    // 2. Nested circles: NonZero disc center is blue; Even-Odd ring center is white, ring rim is orange.
    let blue = Rgba8::from_rgb_f64([0.18, 0.44, 0.87], 1.0);
    let orange = Rgba8::from_rgb_f64([0.84, 0.48, 0.10], 1.0);
    assert!(is_close(at_pdf(276.0, 365.0), blue, 2));
    assert!(is_close(at_pdf(376.0, 365.0), Rgba8::WHITE, 2));
    assert!(is_close(at_pdf(406.0, 365.0), orange, 2));

    // 3. Caps at x=44 (bars go x=44..164, w=14 -> half_w=7):
    //    Butt (y=268) stops at x=44 -> x=40 is white.
    //    Round (y=236) extends to x=37 -> x=40 is dark ink.
    //    Square (y=204) extends to corner (37, 211) -> (39, 209) is dark ink; Round at (39, 241) is outside circle (dx=-5, dy=5 -> dist=7.07 > 7)!
    let dark = Rgba8::from_rgb_f64([0.12, 0.15, 0.22], 1.0);
    assert!(is_close(at_pdf(40.0, 268.0), Rgba8::WHITE, 2), "butt overhang");
    assert!(is_close(at_pdf(40.0, 236.0), dark, 2), "round cap tip");
    assert!(is_close(at_pdf(38.0, 242.0), Rgba8::WHITE, 2), "round cap corner must be empty");
    assert!(is_close(at_pdf(38.0, 210.0), dark, 2), "square cap corner must be filled");

    // 4. Joins: Miter apex (x=244) rises well above y=282; Bevel (x=394) & Miter-limit=2 fallback (x=469) are clipped flat!
    assert!(is_close(at_pdf(244.0, 286.0), teal, 2), "miter apex should reach y=286");
    assert!(is_close(at_pdf(394.0, 286.0), Rgba8::WHITE, 2), "bevel apex must not reach y=286");
    assert!(is_close(at_pdf(469.0, 286.0), Rgba8::WHITE, 2), "miter_limit=2 fallback must bevel");

    // 5. Dashed line [12 6] 0 d at y=146 starting x=36: x=42 is on, x=51 is gap, x=60 is on.
    assert!(is_close(at_pdf(42.0, 146.0), dark, 2));
    assert!(is_close(at_pdf(51.0, 146.0), Rgba8::WHITE, 2));
    assert!(is_close(at_pdf(60.0, 146.0), dark, 2));

    // 6. Nested clip: center of diamond hole (428, 96) stays teal (unmasked by inner Even-Odd W* diamond ring),
    //    diamond ring (428, 128) is dark charcoal, outside circle (370, 130) is white, restored right bar (500, 96) is red!
    let charcoal = Rgba8::from_rgb_f64([0.11, 0.13, 0.19], 1.0);
    assert!(is_close(at_pdf(428.0, 96.0), teal, 2), "Even-Odd W* inner hole should remain teal");
    assert!(is_close(at_pdf(428.0, 128.0), charcoal, 2), "diamond clip ring should be charcoal");
    assert!(is_close(at_pdf(370.0, 130.0), Rgba8::WHITE, 2), "outside outer circle clip must be white");
    assert!(is_close(at_pdf(500.0, 96.0), red, 2), "bar after Q must not be clipped");
}

#[test]
fn geometry_paths_page2_rotation_and_cropbox() {
    let doc = open("geometry-paths.pdf");
    let opts = RenderOptions { dpi: 144.0, ..RenderOptions::default() }; // CropBox 320x200 rotated 90 CW -> 400 x 640 px
    let out = render_page(&doc, 1, &opts).unwrap();
    let pm = &out.pixmap;
    assert_eq!((pm.width(), pm.height()), (400, 640));

    // PDF bottom-left red square (32..60, 32..60) rotates 90 CW to top-left pixel (24..80, 24..80).
    let red = Rgba8::from_rgb_f64([0.70, 0.15, 0.12], 1.0);
    assert!(is_close(pm.pixel(50, 50), red, 2), "rotated red square {:?}", pm.pixel(50, 50));

    // Arrow pointing PDF +Y now points right (+X): shaft center around pixel (200, 320), tip around (340, 320).
    let teal = Rgba8::from_rgb_f64([0.06, 0.46, 0.43], 1.0);
    assert!(is_close(pm.pixel(200, 320), teal, 2), "arrow shaft");
    assert!(is_close(pm.pixel(340, 320), teal, 2), "arrow tip pointing right");
}

#[test]
fn graphics_pdf_page1_renders_layers_alpha_clip_and_forms() {
    let doc = open("graphics.pdf");
    let opts = RenderOptions { dpi: 110.0, ..RenderOptions::default() };
    let out = render_page(&doc, 0, &opts).unwrap();
    let pm = &out.pixmap;
    assert_eq!((pm.width(), pm.height()), (935, 1210));
    assert_eq!(out.stats.forms_entered, 2);
    assert_eq!(out.stats.clips_applied, 3); // 1 explicit clip + 2 Form XObject /BBox clips

    // Half-alpha red square on white background -> ~ (255, 128, 128).
    let s = 110.0 / 72.0;
    let at_pdf = |x: f64, y: f64| pm.pixel((x * s).round() as u32, ((792.0 - y) * s).round() as u32);
    let salmon = at_pdf(350.0, 550.0);
    assert_eq!(salmon.r, 255);
    assert!((salmon.g as i16 - 127).abs() <= 2, "salmon={salmon:?}");
    assert!((salmon.b as i16 - 127).abs() <= 2, "salmon={salmon:?}");

    // Hidden layer green square at (72..122, 330..380) must be white; visible yellow square at (140..190, 330..380) is yellow.
    assert!(is_close(at_pdf(95.0, 355.0), Rgba8::WHITE, 2));
    assert!(is_close(at_pdf(165.0, 355.0), Rgba8 { r: 255, g: 255, b: 0, a: 255 }, 2));

    // Form XObject Fm1 (gray) -> Fm2 (red center) at (450, 350).
    assert!(is_close(at_pdf(450.0, 350.0), Rgba8 { r: 255, g: 0, b: 0, a: 255 }, 2));
    assert!(is_close(at_pdf(410.0, 350.0), Rgba8 { r: 128, g: 128, b: 128, a: 255 }, 2));
}

#[test]
fn svg_and_test_devices_record_structure() {
    let doc = open("geometry-paths.pdf");
    let opts = RenderOptions { dpi: 72.0, ..RenderOptions::default() };
    let svg = render_page_svg(&doc, 0, &opts).unwrap();
    assert!(svg.starts_with("<svg "));
    assert!(svg.contains("<clipPath id=\"clip-1\">"));
    assert!(svg.contains("<clipPath id=\"clip-2\">"));
    assert!(svg.contains("fill-rule=\"evenodd\""));
    assert!(svg.contains("stroke-dasharray="));
    assert!(svg.trim_end().ends_with("</svg>"));

    let p = page(&doc, 0).unwrap().unwrap();
    let mut interp = Interpreter::new(&doc, TestDevice::default());
    interp.run_page(&p).unwrap();
    let fills = interp.device.calls.iter().filter(|c| matches!(c, DrawCall::Fill { .. })).count();
    let strokes = interp.device.calls.iter().filter(|c| matches!(c, DrawCall::Stroke { .. })).count();
    let clips = interp.device.calls.iter().filter(|c| matches!(c, DrawCall::Clip { rule: FillRule::EvenOdd, .. })).count();
    assert_eq!(fills, 10);
    assert_eq!(strokes, 26);
    assert_eq!(clips, 1);
}

#[test]
fn matches_poppler_pdftoppm_closely_when_installed() {
    if Command::new("pdftoppm").arg("-v").output().is_err() {
        return; // Poppler optional on Windows runners.
    }
    let tmp = std::env::temp_dir().join("pdf-render-poppler-diff");
    let _ = std::fs::create_dir_all(&tmp);
    let prefix = tmp.join("pop");
    let status = Command::new("pdftoppm")
        .args(["-r", "144", "-cropbox", fixture("geometry-paths.pdf").to_str().unwrap(), prefix.to_str().unwrap()])
        .status()
        .unwrap();
    assert!(status.success());

    let doc = open("geometry-paths.pdf");
    let opts = RenderOptions { dpi: 144.0, ..RenderOptions::default() };
    for (idx, max_rmse) in [(0usize, 4.5f64), (1usize, 1.5f64)] {
        let ours = render_page(&doc, idx, &opts).unwrap().pixmap;
        let ppm_bytes = std::fs::read(tmp.join(format!("pop-{}.ppm", idx + 1))).unwrap();
        let pop = parse_ppm_p6(&ppm_bytes);
        let diff = ours.diff(&pop, 10).unwrap();
        assert!(
            diff.rmse < max_rmse,
            "page {} RMSE {:.3} exceeded {max_rmse} (over tol: {:.2}%)",
            idx + 1,
            diff.rmse,
            diff.percent_over_tolerance()
        );
    }
    let _ = std::fs::remove_dir_all(&tmp);
}

/// Minimal P6 binary PPM parser (zero dependencies, used only to read `pdftoppm -ppm`).
fn parse_ppm_p6(data: &[u8]) -> Pixmap {
    let mut i = 0;
    let next_tok = |idx: &mut usize| -> String {
        while *idx < data.len() {
            if data[*idx] == b'#' {
                while *idx < data.len() && data[*idx] != b'\n' {
                    *idx += 1;
                }
            } else if data[*idx].is_ascii_whitespace() {
                *idx += 1;
            } else {
                break;
            }
        }
        let start = *idx;
        while *idx < data.len() && !data[*idx].is_ascii_whitespace() {
            *idx += 1;
        }
        String::from_utf8(data[start..*idx].to_vec()).unwrap()
    };
    assert_eq!(next_tok(&mut i), "P6");
    let w: u32 = next_tok(&mut i).parse().unwrap();
    let h: u32 = next_tok(&mut i).parse().unwrap();
    let maxv: u32 = next_tok(&mut i).parse().unwrap();
    assert_eq!(maxv, 255);
    i += 1; // single whitespace byte after header
    let rgb = &data[i..i + (w as usize) * (h as usize) * 3];
    let mut rgba = Vec::with_capacity((w as usize) * (h as usize) * 4);
    for px in rgb.chunks_exact(3) {
        rgba.extend_from_slice(&[px[0], px[1], px[2], 255]);
    }
    Pixmap::from_straight_rgba(w, h, &rgba).unwrap()
}

#[test]
fn hostile_geometry_never_panics_or_ooms() {
    // 1. Giant MediaBox refused cleanly before allocation.
    let mut doc = Document::new("2.0");
    let content_id = doc.add(Object::Stream(Stream::new(Dictionary::new(), b"0 0 100 100 re f".to_vec())));
    let mut page_d = Dictionary::new();
    page_d.insert(Name::new("Type"), Object::Name(Name::new("Page")));
    page_d.insert(
        Name::new("MediaBox"),
        Object::Array(vec![Object::Integer(0), Object::Integer(0), Object::Integer(100_000), Object::Integer(100_000)]),
    );
    page_d.insert(Name::new("Contents"), Object::Reference(content_id));
    let page_id = doc.add(Object::Dictionary(page_d));
    let mut pages_d = Dictionary::new();
    pages_d.insert(Name::new("Type"), Object::Name(Name::new("Pages")));
    pages_d.insert(Name::new("Kids"), Object::Array(vec![Object::Reference(page_id)]));
    pages_d.insert(Name::new("Count"), Object::Integer(1));
    let pages_id = doc.add(Object::Dictionary(pages_d));
    let mut cat = Dictionary::new();
    cat.insert(Name::new("Type"), Object::Name(Name::new("Catalog")));
    cat.insert(Name::new("Pages"), Object::Reference(pages_id));
    let cat_id = doc.add(Object::Dictionary(cat));
    doc.trailer_mut().insert(Name::new("Root"), Object::Reference(cat_id));

    let err = render_page(&doc, 0, &RenderOptions::default()).unwrap_err();
    assert!(matches!(err, RenderError::Pixmap(PixmapError::TooLarge { .. })));

    // 2. Invalid DPI rejected cleanly.
    let ok_doc = open("geometry-paths.pdf");
    for bad in [0.0, -72.0, f64::NAN, f64::INFINITY, 10_000.0] {
        let e = render_page(&ok_doc, 0, &RenderOptions { dpi: bad, ..RenderOptions::default() }).unwrap_err();
        assert!(matches!(e, RenderError::InvalidDpi(_)));
    }

    // 3. Hostile content stream: zero-length strokes with all caps, tiny dash, extreme coords, deep q/Q.
    let hostile_stream = b"\
        0 J 5 w 10 10 m 10 10 l S \
        1 J 5 w 20 20 m 20 20 l S \
        2 J 5 w 30 30 m 30 30 l S \
        [0.00001] 0 d 0 0 m 500 500 l S \
        [] 0 d -5 w 0 0 10 10 re S \
        1e20 1e20 m 1e20 -1e20 l -1e20 0 l f \
        W n 0 0 50 50 re f \
    ";
    let mut hdoc = Document::new("2.0");
    let hc = hdoc.add(Object::Stream(Stream::new(Dictionary::new(), hostile_stream.to_vec())));
    let mut hp = Dictionary::new();
    hp.insert(Name::new("Type"), Object::Name(Name::new("Page")));
    hp.insert(Name::new("MediaBox"), Object::Array(vec![Object::Integer(0), Object::Integer(0), Object::Integer(100), Object::Integer(100)]));
    hp.insert(Name::new("Contents"), Object::Reference(hc));
    let hpid = hdoc.add(Object::Dictionary(hp));
    let mut hpages = Dictionary::new();
    hpages.insert(Name::new("Type"), Object::Name(Name::new("Pages")));
    hpages.insert(Name::new("Kids"), Object::Array(vec![Object::Reference(hpid)]));
    hpages.insert(Name::new("Count"), Object::Integer(1));
    let hpages_id = hdoc.add(Object::Dictionary(hpages));
    let mut hcat = Dictionary::new();
    hcat.insert(Name::new("Type"), Object::Name(Name::new("Catalog")));
    hcat.insert(Name::new("Pages"), Object::Reference(hpages_id));
    let hcat_id = hdoc.add(Object::Dictionary(hcat));
    hdoc.trailer_mut().insert(Name::new("Root"), Object::Reference(hcat_id));

    let res = render_page(&hdoc, 0, &RenderOptions { dpi: 72.0, ..RenderOptions::default() }).unwrap();
    assert_eq!((res.pixmap.width(), res.pixmap.height()), (100, 100));
}
