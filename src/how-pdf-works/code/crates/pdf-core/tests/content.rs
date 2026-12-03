//! Chapters 17 to 20. text-fonts.pdf and graphics.pdf are written by
//! tools/part6_fixtures.py, so every expected value follows from how they
//! were built; text was cross-checked with `pdftotext -raw` and images with
//! `pdfimages -png` (Poppler 24.02.0) when this was written.

use pdf_core::extract::{coverage, lines, TextDevice};
use pdf_core::interp::{Device, GraphicsState, ImageSource, Interpreter, ShownGlyph, TraceDevice};
use pdf_core::pages::page;
use pdf_core::paint::{Inventory, Shading};
use pdf_core::raster::{decode, Pixels};
use pdf_core::{Dictionary, Document};
use std::path::PathBuf;

fn open(name: &str) -> Document {
    Document::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)).unwrap()
}

fn text_of(doc: &Document, n: usize) -> Vec<String> {
    let p = page(doc, n).unwrap().unwrap();
    let mut it = Interpreter::new(doc, TextDevice::default());
    it.run_page(&p).unwrap();
    lines(&it.device.chars)
}

#[test]
fn text_matches_pdftotext() {
    let doc = open("text-fonts.pdf");
    let expected = [
        "Hello, World!", "World kerned", "a b", "squeezed", "line one", "line two", "line three", "spaced out up", "invisible text",
        "fi\u{201C}\u{20AC}A", "\u{25A0}\u{25B2}", "\u{03A9}\u{03BC}\u{03AD}\u{03B3}\u{03B1} \u{03B1}\u{03B2}", "ABC\u{03A9}", "In a form",
    ];
    assert_eq!(text_of(&doc, 0), expected);
}

/// Glyph origins, to check the text-space arithmetic of 9.4.4.
struct Origins(Vec<(String, f64, f64)>);
impl Device for Origins {
    fn show_glyph(&mut self, g: &ShownGlyph, _gs: &GraphicsState) {
        let (x, y) = g.trm.apply(0.0, 0.0);
        self.0.push((g.glyph.text.clone(), x, y));
    }
}

#[test]
fn glyph_positions() {
    let doc = open("text-fonts.pdf");
    let p = page(&doc, 0).unwrap().unwrap();
    let mut it = Interpreter::new(&doc, Origins(Vec::new()));
    it.run_page(&p).unwrap();
    let g = &it.device.0;
    let at = |i: usize| (g[i].1 * 1000.0).round() / 1000.0;
    // Line 2: [(W) 120 (orld)]. Helvetica W is 944 units wide: 72 + 11.328,
    // then the 120 moves back 1.44.
    let w = g.iter().position(|c| c.0 == "W" && c.2 == 700.0).unwrap();
    assert_eq!(at(w), 72.0);
    assert_eq!(at(w + 1), 72.0 + 11.328 - 1.44);
    // Line 3: 10 Tw (a b). a = 556, space = 278 plus Tw on code 32.
    let a = g.iter().position(|c| c.0 == "a" && c.2 == 680.0).unwrap();
    assert_eq!(at(a + 2), 72.0 + 6.672 + 3.336 + 10.0);
    // Line 4: 50 Tz halves every advance: s = 500 units.
    let s = g.iter().position(|c| c.0 == "s" && c.2 == 660.0).unwrap();
    assert_eq!(at(s + 1), 72.0 + 3.0);
    // " sets Tw 2 and Tc 1: each glyph gains 1, the space 3. Then 5 Ts.
    // Baselines: 720, 700, 680, 660, 640, then 14 TL: 626, 612, 598.
    let sp = g.iter().position(|c| c.0 == "s" && c.2 == 598.0).unwrap();
    assert_eq!(at(sp + 1), 72.0 + 6.0 + 1.0); // s = 500 units, plus Tc
    assert!(g.iter().any(|c| c.0 == "u" && c.2 == 603.0)); // 5 Ts raises "up"
    // The form's text is scaled by its /Matrix [2 0 0 2 72 300].
    let f = g.iter().rposition(|c| c.0 == "I").unwrap();
    assert_eq!((g[f].1, g[f].2), (72.0, 320.0));
}

#[test]
fn where_text_comes_from() {
    let doc = open("text-fonts.pdf");
    let p = page(&doc, 0).unwrap().unwrap();
    let mut it = Interpreter::new(&doc, TextDevice::default());
    it.run_page(&p).unwrap();
    let (to_unicode, names, none) = coverage(&it.device.chars);
    // F4 (8 glyphs) and F5 (4) have ToUnicode; everything else maps by name.
    assert_eq!((to_unicode, none), (12, 0));
    assert!(names > 90);
    assert!(it.device.chars.iter().any(|c| c.invisible && c.text == "v"));
}

#[test]
fn type3_glyphs_run_their_procedures() {
    let doc = open("text-fonts.pdf");
    let p = page(&doc, 0).unwrap().unwrap();
    let mut it = Interpreter::new(&doc, TraceDevice::default());
    it.run_page(&p).unwrap();
    let fills: Vec<&String> = it.device.lines.iter().filter(|l| l.starts_with("fill")).collect();
    // The square uses d1, so its `1 0 0 rg` is ignored: black. The triangle
    // uses d0 and is red. Glyph space is scaled by FontMatrix x Trm: 24 pt.
    assert_eq!(fills.len(), 2);
    assert!(fills[0].starts_with("fill NonZero #000000") && fills[0].contains("M72.0,480.0 L96.0,480.0"), "{}", fills[0]);
    // 1100 units at 24 pt is 26.4, plus the Tc of 1 set by `"` in the
    // first text object: text state outlives BT/ET.
    assert!(fills[1].starts_with("fill NonZero #ff0000") && fills[1].contains("M99.4,480.0"), "{}", fills[1]);
    assert!(it.report.warnings.is_empty(), "{:?}", it.report.warnings);
}

#[test]
fn colour_spaces_layers_and_forms() {
    let doc = open("graphics.pdf");
    let p = page(&doc, 0).unwrap().unwrap();
    let mut it = Interpreter::new(&doc, TraceDevice::default());
    it.run_page(&p).unwrap();
    let l = &it.device.lines;
    let fill = |colour: &str, at: &str| l.iter().any(|x| x.starts_with(&format!("fill NonZero {colour}")) && x.contains(at));
    assert!(fill("#0080ff", "M200.0,690.0")); // Indexed, entry 1
    assert!(fill("#ff8080", "M260.0,690.0")); // Separation 0.5 -> CMYK 0 .5 .5 0
    assert!(fill("#cc4dff", "M320.0,690.0")); // DeviceN, PostScript function
    assert!(fill("#7f6daa", "M380.0,690.0")); // Lab 50 20 -30 (scikit-image agrees)
    assert!(fill("#0080ff", "M440.0,690.0")); // ICCBased via /Alternate
    assert!(l.iter().any(|x| x.starts_with("fill NonZero #ff0000 alpha 0.5 Multiply")));
    // The OFF layer's square and image are skipped; the ON layer's drawn.
    assert!(!fill("#00ff00", "M72.0,330.0"));
    assert!(fill("#ffff00", "M140.0,330.0"));
    assert!(!l.iter().any(|x| x.starts_with("image")));
    // Fm1 -> Fm2 -> Fm1 is stopped, with a warning.
    assert_eq!(l.iter().filter(|x| x.starts_with("form")).count(), 2);
    assert!(l.contains(&"form 16 0 R ctm [0.5 0 0 0.5 425 325]".to_string()), "{l:#?}");
    assert_eq!(it.report.warnings, vec!["form 14 0 R draws itself; skipped".to_string()]);
}

struct Images(Vec<Result<Pixels, String>>);
impl Device for Images {
    fn draw_image(&mut self, doc: &Document, img: &ImageSource, res: &Dictionary, gs: &GraphicsState) {
        self.0.push(decode(doc, img, res, gs.fill.rgb()));
    }
}

fn rgba(p: &Pixels) -> Vec<[u8; 4]> {
    p.rgba.chunks(4).map(|c| [c[0], c[1], c[2], c[3]]).collect()
}

#[test]
fn image_samples() {
    let doc = open("graphics.pdf");
    let p = page(&doc, 1).unwrap().unwrap();
    let mut it = Interpreter::new(&doc, Images(Vec::new()));
    it.run_page(&p).unwrap();
    let im: Vec<Vec<[u8; 4]>> = it.device.0.iter().map(|r| rgba(r.as_ref().unwrap())).collect();
    const W: [u8; 4] = [255, 255, 255, 255];
    const K: [u8; 4] = [0, 0, 0, 255];
    assert_eq!(im.len(), 13);
    assert_eq!(im[0], [W, K, W, K, W, K, W, K, W, W, W, W, K, K, K, K]); // 1-bit gray
    assert_eq!(im[1], [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], W]); // 2-bit Indexed
    assert_eq!(im[2], [K, W]); // 4-bit
    assert_eq!(im[3], [[0, 255, 255, 255], [255, 0, 255, 255]]); // Decode [1 0 ...] inverts
    assert_eq!(im[4], [K, [128, 128, 128, 255]]); // 16-bit 0x8000
    assert_eq!(im[5], [K, [0, 255, 255, 255]]); // CMYK, naive conversion
    assert_eq!(im[6][..4], [[255, 0, 0, 0]; 4]); // stencil: 1 bits unpainted
    assert_eq!(im[6][4..], [[255, 0, 0, 255]; 4]); // 0 bits in the fill colour
    assert_eq!(im[7], [[0, 0, 255, 0], [0, 255, 0, 255]]); // colour key masks pure blue
    assert_eq!(im[8], [[255, 0, 0, 0], [0, 0, 255, 255]]); // explicit /Mask
    assert_eq!(im[9], [[255, 0, 0, 0], [0, 0, 255, 128]]); // /SMask
    assert_eq!(im[10], [W]); // Lab L*=100
    assert_eq!(im[11], [[255, 128, 0, 255], [0, 128, 255, 255]]); // inline, abbreviated keys
    assert_eq!(im[12], [K, W]); // inline, /AHx filter
}

#[test]
fn paint_inventory_and_shading_colours() {
    let doc = open("graphics.pdf");
    let p = page(&doc, 2).unwrap().unwrap();
    let mut it = Interpreter::new(&doc, Inventory::device(&doc));
    it.run_page(&p).unwrap();
    let items: Vec<&String> = it.device.inv.items.keys().collect();
    for want in [
        "sh: axial in DeviceRGB",
        "sh: function-based in DeviceRGB",
        "sh: free-form triangle mesh in DeviceRGB",
        "pattern /PRad: shading: radial in DeviceRGB",
        "pattern /PTile: tiling, coloured, spacing type 1, step 20 x 20",
        "pattern /PUncol: tiling, uncoloured, spacing type 1, step 20 x 20",
        "soft mask (Luminosity)",
        "blend mode Screen",
        "constant alpha 0.6",
    ] {
        assert!(items.iter().any(|i| *i == want), "missing {want}: {items:#?}");
    }
    assert_eq!(it.device.inv.groups.len(), 1);

    // The axial shading runs red -> yellow -> blue across x = 72..272.
    let res = p.dict.get("Resources").unwrap().as_dict().unwrap();
    let sh = |name: &str| {
        let d = doc.resolve(res.get("Shading").unwrap()).unwrap();
        Shading::load(&doc, d.as_dict().unwrap().get(name).unwrap()).unwrap()
    };
    let ax = sh("ShAx");
    assert_eq!(ax.colour_at(72.0, 0.0), Some([1.0, 0.0, 0.0]));
    assert_eq!(ax.colour_at(122.0, 0.0), Some([1.0, 0.5, 0.0]));
    assert_eq!(ax.colour_at(172.0, 0.0), Some([1.0, 1.0, 0.0]));
    assert_eq!(ax.colour_at(400.0, 0.0), Some([0.0, 0.0, 1.0])); // /Extend
    // The function-based shading samples a 2x2 grid over a 100 pt square.
    let f = sh("ShFn");
    assert_eq!(f.colour_at(320.0, 500.0), Some([1.0, 0.0, 0.0]));
    assert_eq!(f.colour_at(420.0, 600.0), Some([1.0, 1.0, 0.0]));
    assert_eq!(f.colour_at(10.0, 10.0), None);
}

#[test]
fn chrome_output() {
    let doc = open("chrome-graphics.pdf");
    let t = text_of(&doc, 0);
    assert_eq!(t[0], "Paint and text");
    assert_eq!(t[2], "Text in a serif face: caf\u{e9}, na\u{ef}ve, \u{201C}quoted\u{201D}.");
    // Chrome's ToUnicode maps the second Chinese glyph to U+2F42, a Kangxi
    // radical, but wraps it in /Span << /ActualText (U+6587) >> BDC, which
    // wins. pdftotext prints U+6587 too.
    assert_eq!(t[3], "Greek: \u{03A9}\u{03BC}\u{03AD}\u{03B3}\u{03B1}. Chinese: \u{4E2D}\u{6587}.");
}

#[test]
fn damaged_content_never_panics() {
    // Every 7th prefix of every page's content, and the same with every
    // 11th byte replaced, through every device in this Part.
    for name in ["text-fonts.pdf", "graphics.pdf", "chrome-graphics.pdf"] {
        let doc = open(name);
        let (ps, _) = pdf_core::pages::pages(&doc).unwrap();
        for p in &ps {
            let data = pdf_core::interp::page_contents(&doc, &p.dict).unwrap();
            let res = p.dict.get("Resources").and_then(|r| doc.resolve(r).ok()).and_then(|r| r.as_dict().cloned()).unwrap_or_default();
            for cut in (0..data.len()).step_by(7) {
                let mut bad = data[..cut].to_vec();
                Interpreter::new(&doc, TraceDevice::default()).run(&bad, &res);
                for i in (0..bad.len()).step_by(11) {
                    bad[i] = b"[(<{/%0.-"[i % 9];
                }
                Interpreter::new(&doc, TextDevice::default()).run(&bad, &res);
                Interpreter::new(&doc, Images(Vec::new())).run(&bad, &res);
                Interpreter::new(&doc, Inventory::device(&doc)).run(&bad, &res);
            }
        }
    }
}
