//! Chapters 11 and 13: loading embedded font programs (TrueType `glyf`,
//! OpenType/bare CFF/CFF2, PostScript Type 1) via `skrifa`, resolving PDF
//! character codes and CIDs to glyph IDs (ISO 32000-2 §§9.6.5, 9.7.4),
//! Standard 14 & missing-font substitution, and extracting outlines through
//! `skrifa::PathSink`.

use pdf_core::encodings::glyph_to_unicode;
use pdf_core::fonts::{CidToGidMap, Font as PdfFont, FontKind, Glyph, SYMBOLIC};
use pdf_core::interp::{Path, Segment};
use skrifa::font::charmap::{Encoding, EncodingKind};
use skrifa::font::glyph::outline::OutlineSource;
use skrifa::font::Font as SkrifaFont;
use skrifa::{DrawMemory, GlyphId, HintOptions, PathSink, RasterTarget, ScalerFont};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

/// Hinting mode for glyph outline extraction (Chapter 12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum HintMode {
    /// Unhinted pure vector outlines (best matches Poppler/macOS Quartz for PDF).
    #[default]
    None,
    /// `skrifa` automatic hinter targeting smooth grayscale anti-aliasing.
    Auto,
    /// Native TrueType / PostScript hinting interpreter with smooth target.
    Native,
}

/// Pluggable fallback resolver for unembedded PDF fonts (Chapter 13).
///
/// Applications such as Quire can supply bundled permissive fonts (for example
/// Liberation or URW Base 35) without touching the host filesystem.
pub trait FontResolver {
    /// Given an unembedded `PdfFont`, return raw TTF/OTF/TTC/CFF/Type1 bytes
    /// and the face index inside the font collection (`0` for single-face files).
    fn resolve(&self, font: &PdfFont) -> Option<(Vec<u8>, u32)>;
}

/// Default OS font resolver searching standard macOS, Linux, and Windows
/// directories for metrics-compatible substitutes for the Standard 14 fonts
/// (ISO 32000-2 §9.6.2.2) and common unembedded families.
#[derive(Debug, Default)]
pub struct SystemFontResolver {
    /// Cached file reads so each OS font file is loaded at most once.
    files: std::cell::RefCell<HashMap<PathBuf, Option<Rc<Vec<u8>>>>>,
}

impl SystemFontResolver {
    pub fn new() -> Self {
        Self::default()
    }

    fn read_cached(&self, path: &str) -> Option<Rc<Vec<u8>>> {
        let pb = PathBuf::from(path);
        let mut cache = self.files.borrow_mut();
        if let Some(existing) = cache.get(&pb) {
            return existing.clone();
        }
        let loaded = std::fs::read(&pb).ok().map(Rc::new);
        cache.insert(pb, loaded.clone());
        loaded
    }

    fn load_candidate(&self, path: &str, want_bold: bool, want_italic: bool) -> Option<(Vec<u8>, u32)> {
        let bytes = self.read_cached(path)?;
        let raw = (*bytes).clone();
        // For font collections (.ttc / .otc), pick the face matching bold/italic.
        if raw.starts_with(b"ttcf") {
            let mut best_idx = 0u32;
            let mut best_score = i32::MIN;
            for idx in 0..16u32 {
                let Some(f) = SkrifaFont::new(raw.clone(), idx) else {
                    break;
                };
                let attrs = f.default_attributes();
                let is_bold = attrs.weight.value() >= 600.0;
                let is_italic = attrs.style != skrifa::font::attribute::Style::Normal;
                let is_condensed = attrs.width.ratio() < 0.92;
                let mut score = 0;
                if is_bold == want_bold {
                    score += 4;
                }
                if is_italic == want_italic {
                    score += 4;
                }
                if !is_condensed {
                    score += 2;
                }
                if score > best_score {
                    best_score = score;
                    best_idx = idx;
                }
            }
            return Some((raw, best_idx));
        }
        Some((raw, 0))
    }
}

/// Canonical Standard 14 classification for fallback font search.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StdFamily {
    Sans,
    Serif,
    Mono,
    Symbol,
    Dingbats,
}

fn classify_font(font: &PdfFont) -> (StdFamily, bool, bool) {
    if let Some(std) = font.standard {
        return match std {
            "Helvetica" => (StdFamily::Sans, false, false),
            "Helvetica-Bold" => (StdFamily::Sans, true, false),
            "Helvetica-Oblique" => (StdFamily::Sans, false, true),
            "Helvetica-BoldOblique" => (StdFamily::Sans, true, true),
            "Times-Roman" => (StdFamily::Serif, false, false),
            "Times-Bold" => (StdFamily::Serif, true, false),
            "Times-Italic" => (StdFamily::Serif, false, true),
            "Times-BoldItalic" => (StdFamily::Serif, true, true),
            "Courier" => (StdFamily::Mono, false, false),
            "Courier-Bold" => (StdFamily::Mono, true, false),
            "Courier-Oblique" => (StdFamily::Mono, false, true),
            "Courier-BoldOblique" => (StdFamily::Mono, true, true),
            "Symbol" => (StdFamily::Symbol, false, false),
            "ZapfDingbats" => (StdFamily::Dingbats, false, false),
            _ => (StdFamily::Sans, false, false),
        };
    }
    let name = font.base_font.to_ascii_lowercase();
    let bold = name.contains("bold") || name.contains("black") || name.contains("heavy") || (font.flags & (1 << 18) != 0);
    let italic = name.contains("italic") || name.contains("oblique") || font.italic_angle.abs() > 1.0 || (font.flags & (1 << 6) != 0);
    let fixed_pitch = font.flags & 1 != 0;
    let serif = font.flags & (1 << 1) != 0;
    let fam = if name.contains("symbol") {
        StdFamily::Symbol
    } else if name.contains("dingbat") || name.contains("wingding") {
        StdFamily::Dingbats
    } else if fixed_pitch || name.contains("courier") || name.contains("mono") || name.contains("consolas") {
        StdFamily::Mono
    } else if serif || name.contains("times") || name.contains("serif") || name.contains("georgia") || name.contains("garamond") {
        StdFamily::Serif
    } else {
        StdFamily::Sans
    };
    (fam, bold, italic)
}

fn candidate_paths(fam: StdFamily, bold: bool, italic: bool) -> &'static [&'static str] {
    match (fam, bold, italic) {
        (StdFamily::Sans, false, false) => &[
            "/System/Library/Fonts/Helvetica.ttc",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/truetype/liberation2/LiberationSans-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/opentype/urw-base35/NimbusSans-Regular.otf",
            "C:\\Windows\\Fonts\\arial.ttf",
        ],
        (StdFamily::Sans, true, false) => &[
            "/System/Library/Fonts/Helvetica.ttc",
            "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
            "/usr/share/fonts/truetype/liberation2/LiberationSans-Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "C:\\Windows\\Fonts\\arialbd.ttf",
        ],
        (StdFamily::Sans, false, true) => &[
            "/System/Library/Fonts/Helvetica.ttc",
            "/System/Library/Fonts/Supplemental/Arial Italic.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Italic.ttf",
            "/usr/share/fonts/truetype/liberation2/LiberationSans-Italic.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Oblique.ttf",
            "C:\\Windows\\Fonts\\ariali.ttf",
        ],
        (StdFamily::Sans, true, true) => &[
            "/System/Library/Fonts/Helvetica.ttc",
            "/System/Library/Fonts/Supplemental/Arial Bold Italic.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-BoldItalic.ttf",
            "/usr/share/fonts/truetype/liberation2/LiberationSans-BoldItalic.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-BoldOblique.ttf",
            "C:\\Windows\\Fonts\\arialbi.ttf",
        ],
        (StdFamily::Serif, false, false) => &[
            "/System/Library/Fonts/Times.ttc",
            "/System/Library/Fonts/Supplemental/Times New Roman.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf",
            "/usr/share/fonts/truetype/liberation2/LiberationSerif-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
            "C:\\Windows\\Fonts\\times.ttf",
        ],
        (StdFamily::Serif, true, false) => &[
            "/System/Library/Fonts/Times.ttc",
            "/System/Library/Fonts/Supplemental/Times New Roman Bold.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSerif-Bold.ttf",
            "/usr/share/fonts/truetype/liberation2/LiberationSerif-Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf",
            "C:\\Windows\\Fonts\\timesbd.ttf",
        ],
        (StdFamily::Serif, false, true) => &[
            "/System/Library/Fonts/Times.ttc",
            "/System/Library/Fonts/Supplemental/Times New Roman Italic.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf",
            "/usr/share/fonts/truetype/liberation2/LiberationSerif-Italic.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Italic.ttf",
            "C:\\Windows\\Fonts\\timesi.ttf",
        ],
        (StdFamily::Serif, true, true) => &[
            "/System/Library/Fonts/Times.ttc",
            "/System/Library/Fonts/Supplemental/Times New Roman Bold Italic.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSerif-BoldItalic.ttf",
            "/usr/share/fonts/truetype/liberation2/LiberationSerif-BoldItalic.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSerif-BoldItalic.ttf",
            "C:\\Windows\\Fonts\\timesbi.ttf",
        ],
        (StdFamily::Mono, false, false) => &[
            "/System/Library/Fonts/Courier.ttc",
            "/System/Library/Fonts/Supplemental/Courier New.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
            "/usr/share/fonts/truetype/liberation2/LiberationMono-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            "C:\\Windows\\Fonts\\cour.ttf",
        ],
        (StdFamily::Mono, true, false) => &[
            "/System/Library/Fonts/Courier.ttc",
            "/System/Library/Fonts/Supplemental/Courier New Bold.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationMono-Bold.ttf",
            "/usr/share/fonts/truetype/liberation2/LiberationMono-Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf",
            "C:\\Windows\\Fonts\\courbd.ttf",
        ],
        (StdFamily::Mono, false, true) => &[
            "/System/Library/Fonts/Courier.ttc",
            "/System/Library/Fonts/Supplemental/Courier New Italic.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationMono-Italic.ttf",
            "/usr/share/fonts/truetype/liberation2/LiberationMono-Italic.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Oblique.ttf",
            "C:\\Windows\\Fonts\\couri.ttf",
        ],
        (StdFamily::Mono, true, true) => &[
            "/System/Library/Fonts/Courier.ttc",
            "/System/Library/Fonts/Supplemental/Courier New Bold Italic.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationMono-BoldItalic.ttf",
            "/usr/share/fonts/truetype/liberation2/LiberationMono-BoldItalic.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-BoldOblique.ttf",
            "C:\\Windows\\Fonts\\courbi.ttf",
        ],
        (StdFamily::Symbol, _, _) => &[
            "/System/Library/Fonts/Symbol.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "C:\\Windows\\Fonts\\symbol.ttf",
        ],
        (StdFamily::Dingbats, _, _) => &[
            "/System/Library/Fonts/ZapfDingbats.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "C:\\Windows\\Fonts\\wingding.ttf",
        ],
    }
}

impl FontResolver for SystemFontResolver {
    fn resolve(&self, font: &PdfFont) -> Option<(Vec<u8>, u32)> {
        let (fam, bold, italic) = classify_font(font);
        for path in candidate_paths(fam, bold, italic) {
            if let Some(found) = self.load_candidate(path, bold, italic) {
                return Some(found);
            }
        }
        // Final fallback: regular sans-serif if a specialized family is absent.
        if fam != StdFamily::Sans || bold || italic {
            for path in candidate_paths(StdFamily::Sans, false, false) {
                if let Some(found) = self.load_candidate(path, false, false) {
                    return Some(found);
                }
            }
        }
        None
    }
}

/// Loaded font face ready to resolve glyph IDs and extract vector outlines.
pub struct LoadedFont {
    pub font: SkrifaFont,
    pub units_per_em: f64,
    pub is_substitute: bool,
    pub outline_source: Option<OutlineSource>,
    /// Pre-scanned encoding tables for fast ISO 32000-2 cmap lookup.
    ms_symbol: Option<Encoding>,
    apple_roman: Option<Encoding>,
    unicode_enc: Option<Encoding>,
    native_ps: Option<Encoding>,
}

impl LoadedFont {
    /// Parse raw font bytes (TrueType, OpenType CFF/CFF2, standalone CFF, or
    /// PostScript Type 1) using `skrifa`.
    pub fn from_bytes(data: Vec<u8>, index: u32, is_substitute: bool) -> Option<LoadedFont> {
        let font = SkrifaFont::new(data, index)?;
        let units_per_em = (font.units_per_em() as f64).max(1.0);
        let scaler = ScalerFont::unhinted(font.clone(), None);
        let outline_source = scaler.outline_source();

        let mut ms_symbol = None;
        let mut apple_roman = None;
        let mut unicode_enc = None;
        let mut native_ps = None;

        for enc in font.charmap().encodings() {
            match enc.kind() {
                EncodingKind::MsSymbol if ms_symbol.is_none() => ms_symbol = Some(enc),
                EncodingKind::AppleRoman if apple_roman.is_none() => apple_roman = Some(enc),
                EncodingKind::Unicode if unicode_enc.is_none() => unicode_enc = Some(enc),
                EncodingKind::AdobeStandard
                | EncodingKind::AdobeExpert
                | EncodingKind::AdobeCustom
                | EncodingKind::AdobeLatin1
                    if native_ps.is_none() =>
                {
                    native_ps = Some(enc);
                }
                _ => {}
            }
        }

        Some(LoadedFont {
            font,
            units_per_em,
            is_substitute,
            outline_source,
            ms_symbol,
            apple_roman,
            unicode_enc,
            native_ps,
        })
    }

    /// Resolve a PDF `Font` to a `LoadedFont`: prefers the embedded font program
    /// (`FontFile`, `FontFile2`, `FontFile3`) and falls back to `resolver` when
    /// unembedded or unreadable.
    pub fn load(pdf_font: &PdfFont, resolver: &dyn FontResolver) -> Option<LoadedFont> {
        if let Some(prog) = &pdf_font.program {
            if let Some(loaded) = Self::from_bytes((*prog.data).clone(), 0, false) {
                return Some(loaded);
            }
            // Some legacy PDF Type 1 streams carry explicit Length1/Length2/Length3
            // without PFB segment headers; retry wrapped in PFB binary framing.
            if prog.key == "FontFile" {
                if let Some(pfb) = wrap_type1_pfb(&prog.data, prog.lengths) {
                    if let Some(loaded) = Self::from_bytes(pfb, 0, false) {
                        return Some(loaded);
                    }
                }
            }
        }
        let (bytes, idx) = resolver.resolve(pdf_font)?;
        Self::from_bytes(bytes, idx, true)
    }

    /// Map a decoded PDF `Glyph` to a `skrifa::GlyphId` according to ISO 32000-2
    /// §§9.6.5 and 9.7.4.
    pub fn resolve_gid(&self, pdf_font: &PdfFont, glyph: &Glyph) -> Option<GlyphId> {
        let num_glyphs = self.font.num_glyphs();
        let valid = |gid: GlyphId| -> Option<GlyphId> {
            let v = gid.to_u32();
            (v > 0 && v < num_glyphs).then_some(gid)
        };

        // 1. Composite (Type 0) fonts (ISO 32000-2 §9.7.4.2).
        if pdf_font.kind == FontKind::Type0 {
            if !self.is_substitute {
                let cid = glyph.cid.unwrap_or(glyph.code.value);
                if pdf_font.cid_subtype.as_deref() == Some("CIDFontType0") || self.font.is_cid_keyed() {
                    if self.font.is_cid_keyed() {
                        if let Some(g) = self.font.glyph_by_cid(cid).and_then(valid) {
                            return Some(g);
                        }
                    }
                    if let Some(map) = &pdf_font.cid_to_gid_map {
                        let gid = map.map(cid);
                        if gid < num_glyphs {
                            return Some(GlyphId::new(gid));
                        }
                    }
                    if cid < num_glyphs {
                        return Some(GlyphId::new(cid));
                    }
                } else {
                    // CIDFontType2 (TrueType): apply /CIDToGIDMap (default /Identity).
                    let gid = match &pdf_font.cid_to_gid_map {
                        Some(CidToGidMap::Table(_)) => pdf_font.cid_to_gid_map.as_ref().unwrap().map(cid),
                        _ => cid,
                    };
                    if gid < num_glyphs {
                        return Some(GlyphId::new(gid));
                    }
                }
            }
            // Substitute font for unembedded Type 0: fall back to Unicode text.
            return self.map_unicode_str(&glyph.text);
        }

        let code = glyph.code.value;
        let is_symbolic = pdf_font.flags & SYMBOLIC != 0;

        // 2. Simple TrueType fonts (ISO 32000-2 §9.6.5.4).
        if pdf_font.kind == FontKind::TrueType && !self.is_substitute {
            if !is_symbolic || pdf_font.has_encoding {
                // Non-symbolic (or explicit /Encoding): try glyph name -> Unicode -> (3,1) cmap,
                // then post glyph name, then (1,0) MacRoman.
                if let Some(name) = glyph.name.as_deref() {
                    if let Some(g) = self.map_glyph_name_unicode(name, false).and_then(valid) {
                        return Some(g);
                    }
                    if let Some(g) = self.lookup_by_name(name).and_then(valid) {
                        return Some(g);
                    }
                }
                if let Some(enc) = self.apple_roman {
                    if let Some(g) = self.font.charmap().map_code(enc, code).and_then(valid) {
                        return Some(g);
                    }
                }
                if let Some(g) = self.map_ms_symbol(code).and_then(valid) {
                    return Some(g);
                }
            } else {
                // Symbolic TrueType with no /Encoding: (3,0) Symbol cmap, then (1,0) MacRoman.
                if let Some(g) = self.map_ms_symbol(code).and_then(valid) {
                    return Some(g);
                }
                if let Some(enc) = self.apple_roman {
                    if let Some(g) = self.font.charmap().map_code(enc, code).and_then(valid) {
                        return Some(g);
                    }
                }
            }
        }

        // 3. Simple Type 1 / CFF / MMType1 or Standard-14 substitute fonts.
        let is_dingbats = pdf_font.standard == Some("ZapfDingbats");
        if !self.is_substitute {
            // Embedded Type 1 / CFF: prefer explicit glyph name, then font's own native encoding.
            if let Some(name) = glyph.name.as_deref() {
                if let Some(g) = self.lookup_by_name(name).and_then(valid) {
                    return Some(g);
                }
            }
            if let Some(enc) = self.native_ps {
                if let Some(g) = self.font.charmap().map_code(enc, code).and_then(valid) {
                    return Some(g);
                }
            }
        } else {
            // Standard 14 / OS substitute: glyph name (post/CFF) or Unicode via AGL.
            if let Some(name) = glyph.name.as_deref() {
                if let Some(g) = self.lookup_by_name(name).and_then(valid) {
                    return Some(g);
                }
                if let Some(g) = self.map_glyph_name_unicode(name, is_dingbats).and_then(valid) {
                    return Some(g);
                }
            }
            if is_symbolic || pdf_font.standard == Some("Symbol") {
                if let Some(g) = self.map_ms_symbol(code).and_then(valid) {
                    return Some(g);
                }
            }
        }

        // Final fallback: decoded Unicode text, then `.notdef` (GID 0).
        if let Some(g) = self.map_unicode_str(&glyph.text).and_then(valid) {
            return Some(g);
        }
        Some(GlyphId::NOTDEF)
    }

    /// Native advance width in 1000-unit PDF glyph space (used to compute
    /// metrics-matched horizontal scaling for substitute fonts).
    pub fn advance_1000(&self, gid: GlyphId) -> Option<f64> {
        let adv = self.font.glyph_metrics().h_advance(gid) as f64;
        (adv > 0.0).then(|| adv * 1000.0 / self.units_per_em)
    }

    /// Extract a glyph's unscaled outline (in font units, Y-up) into a `Path`.
    pub fn outline_unscaled(&self, gid: GlyphId) -> Option<Path> {
        let scaler = ScalerFont::unhinted(self.font.clone(), None);
        let outline = scaler.outline(gid)?;
        let mut sink = GlyphPathSink::new();
        outline.draw(DrawMemory::Scratch, &mut sink).ok()?;
        Some(sink.into_path())
    }

    /// Extract a glyph's outline at `ppem` pixels per em (Y-up), optionally
    /// applying `skrifa`'s hinting engine.
    pub fn outline_scaled(&self, gid: GlyphId, ppem: f32, hint_mode: HintMode) -> Option<Path> {
        let scaler = match hint_mode {
            HintMode::None => ScalerFont::unhinted(self.font.clone(), Some(ppem)),
            HintMode::Auto => ScalerFont::hinted(
                self.font.clone(),
                ppem,
                HintOptions::auto().with_target(RasterTarget::Light),
            ),
            HintMode::Native => ScalerFont::hinted(
                self.font.clone(),
                ppem,
                HintOptions::interpreter().with_target(RasterTarget::Normal),
            ),
        };
        let outline = scaler.outline(gid)?;
        let mut sink = GlyphPathSink::new();
        outline.draw(DrawMemory::Scratch, &mut sink).ok()?;
        Some(sink.into_path())
    }

    fn map_ms_symbol(&self, code: u32) -> Option<GlyphId> {
        let enc = self.ms_symbol?;
        let cm = self.font.charmap();
        cm.map_code(enc, 0xF000 | (code & 0xFF))
            .or_else(|| cm.map_code(enc, code))
    }

    fn lookup_by_name(&self, name: &str) -> Option<GlyphId> {
        if let Some(g) = self.font.glyph_by_name(name) {
            return Some(g);
        }
        // Handle common Adobe ligature / dot-suffix names such as `f_i` -> `fi`, `A.swash` -> `A`.
        match name {
            "f_i" => return self.font.glyph_by_name("fi"),
            "f_l" => return self.font.glyph_by_name("fl"),
            "f_f" => return self.font.glyph_by_name("ff"),
            "f_f_i" => return self.font.glyph_by_name("ffi"),
            "f_f_l" => return self.font.glyph_by_name("ffl"),
            _ => {}
        }
        if let Some((base, _)) = name.split_once('.') {
            if !base.is_empty() {
                if let Some(g) = self.font.glyph_by_name(base) {
                    return Some(g);
                }
            }
        }
        None
    }

    fn map_glyph_name_unicode(&self, name: &str, dingbats: bool) -> Option<GlyphId> {
        // Explicit ligature codepoints before AGL decomposes `f_i` to two chars.
        let lig_ch = match name {
            "f_i" | "fi" => Some('\u{FB01}'),
            "f_l" | "fl" => Some('\u{FB02}'),
            "f_f" | "ff" => Some('\u{FB00}'),
            "f_f_i" | "ffi" => Some('\u{FB03}'),
            "f_f_l" | "ffl" => Some('\u{FB04}'),
            _ => None,
        };
        if let Some(ch) = lig_ch {
            if let Some(g) = self.map_char(ch) {
                return Some(g);
            }
        }
        let text = glyph_to_unicode(name, dingbats);
        self.map_unicode_str(&text)
    }

    fn map_unicode_str(&self, text: &str) -> Option<GlyphId> {
        let mut chars = text.chars();
        let ch = chars.next()?;
        if ch == '\u{FFFD}' {
            return None;
        }
        self.map_char(ch)
    }

    fn map_char(&self, ch: char) -> Option<GlyphId> {
        if let Some(enc) = self.unicode_enc {
            if let Some(g) = self.font.charmap().map_code(enc, ch as u32) {
                return Some(g);
            }
        }
        self.font.charmap().map_unicode(ch)
    }
}

/// Wrap raw PDF `FontFile` bytes (ISO 32000-2 Table 125) into a PFB container
/// using `/Length1`, `/Length2`, `/Length3` when needed.
fn wrap_type1_pfb(data: &[u8], lengths: [Option<usize>; 3]) -> Option<Vec<u8>> {
    if data.starts_with(&[0x80, 0x01]) {
        return None;
    }
    let l1 = lengths[0]?;
    let l2 = lengths[1]?;
    if l1 == 0 || l1 + l2 > data.len() {
        return None;
    }
    let l3 = lengths[2].unwrap_or(data.len().saturating_sub(l1 + l2)).min(data.len() - l1 - l2);
    let mut out = Vec::with_capacity(data.len() + 24);
    // ASCII segment 1
    out.extend_from_slice(&[0x80, 0x01]);
    out.extend_from_slice(&(l1 as u32).to_le_bytes());
    out.extend_from_slice(&data[..l1]);
    // Binary eexec segment 2
    out.extend_from_slice(&[0x80, 0x02]);
    out.extend_from_slice(&(l2 as u32).to_le_bytes());
    out.extend_from_slice(&data[l1..l1 + l2]);
    // Optional trailer ASCII segment 3
    if l3 > 0 {
        out.extend_from_slice(&[0x80, 0x01]);
        out.extend_from_slice(&(l3 as u32).to_le_bytes());
        out.extend_from_slice(&data[l1 + l2..l1 + l2 + l3]);
    }
    // PFB EOF marker
    out.extend_from_slice(&[0x80, 0x03]);
    Some(out)
}

/// Bridges `skrifa::PathSink` into `pdf_core::interp::Path`.
///
/// TrueType `glyf` contours emit quadratic Bézier segments (`quad_to`), which
/// are promoted to exact degree-elevated cubic Bézier curves so the entire
/// Chapter 3–5 flattening, filling, and stroking pipeline stays unified.
#[derive(Debug, Default)]
pub struct GlyphPathSink {
    segments: Vec<Segment>,
    cur: (f64, f64),
    start: (f64, f64),
}

impl GlyphPathSink {
    pub fn new() -> GlyphPathSink {
        GlyphPathSink::default()
    }

    pub fn into_path(self) -> Path {
        let mut p = Path::default();
        p.segments = self.segments;
        p
    }
}

impl PathSink for GlyphPathSink {
    fn move_to(&mut self, x: f32, y: f32) {
        let (x, y) = (x as f64, y as f64);
        self.segments.push(Segment::MoveTo(x, y));
        self.cur = (x, y);
        self.start = (x, y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let (x, y) = (x as f64, y as f64);
        self.segments.push(Segment::LineTo(x, y));
        self.cur = (x, y);
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        // Exact degree elevation of quadratic (p0, q, p2) to cubic (p0, c1, c2, p2):
        //   c1 = p0 + (2/3) * (q - p0)
        //   c2 = p2 + (2/3) * (q - p2)
        let (x0, y0) = self.cur;
        let (qx, qy) = (cx0 as f64, cy0 as f64);
        let (x2, y2) = (x as f64, y as f64);
        let c1x = x0 + (2.0 / 3.0) * (qx - x0);
        let c1y = y0 + (2.0 / 3.0) * (qy - y0);
        let c2x = x2 + (2.0 / 3.0) * (qx - x2);
        let c2y = y2 + (2.0 / 3.0) * (qy - y2);
        self.segments.push(Segment::CurveTo(c1x, c1y, c2x, c2y, x2, y2));
        self.cur = (x2, y2);
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        let (x, y) = (x as f64, y as f64);
        self.segments.push(Segment::CurveTo(
            cx0 as f64, cy0 as f64, cx1 as f64, cy1 as f64, x, y,
        ));
        self.cur = (x, y);
    }

    fn close(&mut self) {
        self.segments.push(Segment::Close);
        self.cur = self.start;
    }
}

/// Build a simple hollow rectangular `.notdef` box in 1000-unit glyph space
/// when no embedded font program and no system substitute font is available.
pub fn fallback_notdef_path(width_1000: f64) -> Path {
    let w = width_1000.clamp(250.0, 900.0);
    let m = (w * 0.12).max(40.0);
    let t = (w * 0.08).max(35.0);
    let top = 700.0;
    let bot = 0.0;
    let mut p = Path::default();
    // Outer rectangle (CCW)
    p.segments.extend([
        Segment::MoveTo(m, bot),
        Segment::LineTo(w - m, bot),
        Segment::LineTo(w - m, top),
        Segment::LineTo(m, top),
        Segment::Close,
        // Inner cutout (CW)
        Segment::MoveTo(m + t, bot + t),
        Segment::LineTo(m + t, top - t),
        Segment::LineTo(w - m - t, top - t),
        Segment::LineTo(w - m - t, bot + t),
        Segment::Close,
    ]);
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quad_to_cubic_elevation_matches_midpoint() {
        // Quadratic (0, 0) -> ctrl (50, 100) -> (100, 0) has exact midpoint (50, 50).
        let mut sink = GlyphPathSink::new();
        sink.move_to(0.0, 0.0);
        sink.quad_to(50.0, 100.0, 100.0, 0.0);
        sink.close();
        let path = sink.into_path();
        assert_eq!(path.segments.len(), 3);
        let Segment::CurveTo(c1x, c1y, c2x, c2y, x3, y3) = path.segments[1] else {
            panic!("expected CurveTo");
        };
        // Evaluate cubic at t = 0.5: (p0 + 3*c1 + 3*c2 + p3) / 8
        let mx = (0.0 + 3.0 * c1x + 3.0 * c2x + x3) / 8.0;
        let my = (0.0 + 3.0 * c1y + 3.0 * c2y + y3) / 8.0;
        assert!((mx - 50.0).abs() < 1e-9);
        assert!((my - 50.0).abs() < 1e-9);
    }

    #[test]
    fn loads_dejavu_sans_fixture_and_extracts_outline() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../pdf-core/tests/fixtures/DejaVuSans.ttf");
        let bytes = std::fs::read(p).expect("DejaVuSans.ttf fixture");
        let face = LoadedFont::from_bytes(bytes, 0, false).expect("parse DejaVuSans");
        assert_eq!(face.outline_source, Some(OutlineSource::Glyf));
        let gid = face.font.charmap().map_unicode('A').expect("'A' gid");
        let path = face.outline_unscaled(gid).expect("outline for 'A'");
        assert!(path.segments.len() >= 6, "A has outer + hole contours");
    }
}
