//! Chapter 19: fonts, as far as text extraction and layout need them:
//! how a string splits into character codes, how wide each glyph is, and
//! what text it stands for. Drawing glyph outlines needs the embedded font
//! programs and is left to Volume 2.

use crate::cmap::{CMap, Code};
use crate::content::Matrix;
use crate::document::Document;
use crate::encodings::{self, glyph_to_unicode, standard_font, standard_width};
use crate::filters::decode_stream;
use crate::object::{Dictionary, Object, ObjRef};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_FONT_CACHE_ID: AtomicU64 = AtomicU64::new(1);

/// Decoded embedded font program stream from `/FontDescriptor` (`/FontFile`,
/// `/FontFile2`, or `/FontFile3`, ISO 32000-2 §9.9, Table 125).
#[derive(Debug, Clone)]
pub struct FontProgram {
    /// Stream dictionary key: `"FontFile"`, `"FontFile2"`, or `"FontFile3"`.
    pub key: String,
    /// Optional `/Subtype` for `/FontFile3` (`"Type1C"`, `"CIDFontType0C"`, `"OpenType"`).
    pub subtype: Option<String>,
    /// Decoded raw font program bytes.
    pub data: Rc<Vec<u8>>,
    /// Optional Type 1 segment lengths `[/Length1, /Length2, /Length3]`.
    pub lengths: [Option<usize>; 3],
}

/// CID-to-GID mapping for `CIDFontType2` descendants (ISO 32000-2 §9.7.4.2, Table 115).
#[derive(Debug, Clone)]
pub enum CidToGidMap {
    /// `/CIDToGIDMap /Identity` (or omitted): CID maps directly to GID.
    Identity,
    /// Decoded big-endian 2-byte-per-CID stream table.
    Table(Rc<Vec<u16>>),
}

impl CidToGidMap {
    /// Map a CID to a TrueType glyph ID (`0` if out of range).
    pub fn map(&self, cid: u32) -> u32 {
        match self {
            CidToGidMap::Identity => cid,
            CidToGidMap::Table(t) => t.get(cid as usize).copied().map(u32::from).unwrap_or(0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontKind {
    Type1,
    MMType1,
    TrueType,
    Type3,
    Type0,
}

/// Where the text for a glyph came from, for reports and tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextSource {
    ToUnicode,
    GlyphName,
    /// Nothing mapped; the text is U+FFFD.
    None,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Glyph {
    pub code: Code,
    pub cid: Option<u32>,
    pub name: Option<String>,
    pub text: String,
    pub source: TextSource,
    /// Horizontal displacement w0 in text space units (before Tfs).
    pub width: f64,
    /// Vertical displacement w1 in text space units, for vertical writing.
    pub height: f64,
    /// A single-byte code 32, which gets word spacing (9.3.3).
    pub word_space: bool,
}

#[derive(Debug, Clone)]
pub struct Font {
    /// Unique per-load identifier for glyph and font-program caches.
    pub cache_id: u64,
    pub kind: FontKind,
    pub base_font: String,
    /// The standard 14 font this one names, if any.
    pub standard: Option<&'static str>,
    pub flags: i64,
    /// Which embedded font program the descriptor holds: FontFile,
    /// FontFile2 or FontFile3 (with its /Subtype).
    pub embedded: Option<String>,
    /// Decoded embedded font program bytes, when present and decodable.
    pub program: Option<FontProgram>,
    /// Optional `/FontBBox` from `/FontDescriptor` (or Type 3 font dictionary).
    pub font_bbox: Option<[f64; 4]>,
    /// `/ItalicAngle` from `/FontDescriptor` (degrees CCW from vertical).
    pub italic_angle: f64,
    /// Simple fonts: glyph name for each code after /Differences.
    pub names: Vec<Option<String>>,
    /// Simple fonts: whether an explicit `/Encoding` entry was present.
    pub has_encoding: bool,
    /// Simple fonts: the named `/Encoding` or `/BaseEncoding`, if any.
    pub base_encoding: Option<String>,
    /// Simple fonts: explicit `(code, glyph_name)` overrides from `/Differences`.
    pub differences: Vec<(u8, String)>,
    /// Where the encoding came from, for reports.
    pub encoding_source: String,
    first_char: i64,
    widths: Vec<f64>,
    missing_width: f64,
    /// Composite fonts.
    pub cmap: Option<CMap>,
    /// Composite fonts: descendant CIDFont `/Subtype` (`"CIDFontType0"` or `"CIDFontType2"`).
    pub cid_subtype: Option<String>,
    /// Composite fonts: `/CIDToGIDMap` for `CIDFontType2` descendants.
    pub cid_to_gid_map: Option<CidToGidMap>,
    cid_widths: Vec<(u32, u32, f64)>,
    default_width: f64,
    vertical_default: f64,
    pub cid_system_info: Option<(String, String)>,
    pub to_unicode: Option<CMap>,
    /// Glyph space to text space: 1/1000 for all but Type 3 fonts.
    pub font_matrix: Matrix,
    /// Type 3 only.
    pub char_procs: Option<Dictionary>,
    pub resources: Option<Dictionary>,
    pub warnings: Vec<String>,
    /// Chapter 25: for simple fonts, the glyph each of the 256 codes
    /// decodes to, worked out the first time the font shows text. Looking
    /// names up in the encoding, Unicode and width tables for every glyph
    /// shown was most of the cost of extracting text.
    simple_table: std::cell::OnceCell<Vec<Glyph>>,
}

pub const NONSYMBOLIC: i64 = 1 << 5;
pub const SYMBOLIC: i64 = 1 << 2;

fn name_str(o: &Object) -> Option<String> {
    o.as_name().map(|n| String::from_utf8_lossy(&n.0).into_owned())
}

fn f64s(o: &Object) -> Vec<f64> {
    o.as_array().map(|a| a.iter().filter_map(Object::as_f64).collect()).unwrap_or_default()
}

impl Font {
    /// Load a font dictionary.
    pub fn load(doc: &Document, dict: &Dictionary) -> Font {
        let r = |o: Option<&Object>| o.and_then(|o| doc.resolve(o).ok());
        let subtype = dict.get("Subtype").and_then(name_str).unwrap_or_default();
        let kind = match subtype.as_str() {
            "Type1" => FontKind::Type1,
            "MMType1" => FontKind::MMType1,
            "TrueType" => FontKind::TrueType,
            "Type3" => FontKind::Type3,
            "Type0" => FontKind::Type0,
            _ => FontKind::Type1,
        };
        let base_font = dict.get("BaseFont").and_then(name_str).unwrap_or_default();
        let mut font = Font {
            cache_id: NEXT_FONT_CACHE_ID.fetch_add(1, Ordering::Relaxed),
            kind,
            standard: if kind == FontKind::Type0 { None } else { standard_font(&base_font) },
            base_font,
            flags: 0,
            embedded: None,
            program: None,
            font_bbox: None,
            italic_angle: 0.0,
            names: vec![None; 256],
            has_encoding: false,
            base_encoding: None,
            differences: Vec::new(),
            encoding_source: String::new(),
            first_char: 0,
            widths: Vec::new(),
            missing_width: 0.0,
            cmap: None,
            cid_subtype: None,
            cid_to_gid_map: None,
            cid_widths: Vec::new(),
            default_width: 1000.0,
            vertical_default: -1000.0,
            cid_system_info: None,
            to_unicode: None,
            font_matrix: Matrix([0.001, 0.0, 0.0, 0.001, 0.0, 0.0]),
            char_procs: None,
            simple_table: std::cell::OnceCell::new(),
            resources: None,
            warnings: Vec::new(),
        };
        if subtype != "Type1" && subtype != "MMType1" && subtype != "TrueType" && subtype != "Type3" && subtype != "Type0" {
            font.warnings.push(format!("unknown font /Subtype /{subtype}, read as Type1"));
        }

        // The descriptor: for composite fonts it is on the descendant.
        let descendant = if kind == FontKind::Type0 {
            r(dict.get("DescendantFonts")).and_then(|a| a.as_array().and_then(|a| a.first().cloned())).and_then(|d| doc.resolve(&d).ok()).and_then(|d| d.as_dict().cloned())
        } else {
            None
        };
        let desc_owner = descendant.as_ref().unwrap_or(dict);
        if let Some(Object::Dictionary(fd)) = r(desc_owner.get("FontDescriptor")) {
            font.flags = fd.get("Flags").and_then(Object::as_i64).unwrap_or(0);
            font.missing_width = fd.get("MissingWidth").and_then(Object::as_f64).unwrap_or(0.0);
            font.italic_angle = fd.get("ItalicAngle").and_then(Object::as_f64).unwrap_or(0.0);
            if let Some(bbox) = r(fd.get("FontBBox")).map(|o| f64s(&o)).filter(|v| v.len() == 4) {
                font.font_bbox = Some([bbox[0], bbox[1], bbox[2], bbox[3]]);
            }
            for key in ["FontFile", "FontFile2", "FontFile3"] {
                if let Some(Object::Stream(s)) = r(fd.get(key)) {
                    let st = s.dict.get("Subtype").and_then(name_str);
                    font.embedded = Some(match &st {
                        Some(st) => format!("{key}/{st}"),
                        None => key.to_string(),
                    });
                    if font.program.is_none() {
                        match decode_stream(&s) {
                            Ok(data) => {
                                let len = |k: &str| s.dict.get(k).and_then(Object::as_i64).and_then(|v| usize::try_from(v).ok());
                                font.program = Some(FontProgram {
                                    key: key.to_string(),
                                    subtype: st,
                                    data: Rc::new(data),
                                    lengths: [len("Length1"), len("Length2"), len("Length3")],
                                });
                            }
                            Err(e) => font.warnings.push(format!("{key}: {e}")),
                        }
                    }
                }
            }
        }

        if let Some(Object::Stream(s)) = r(dict.get("ToUnicode")) {
            match decode_stream(&s) {
                Ok(data) => font.to_unicode = Some(CMap::parse(&data)),
                Err(e) => font.warnings.push(format!("ToUnicode: {e}")),
            }
        }

        if kind == FontKind::Type0 {
            font.load_composite(doc, dict, descendant);
        } else {
            font.load_simple(doc, dict);
        }
        font
    }

    fn load_simple(&mut self, doc: &Document, dict: &Dictionary) {
        let r = |o: Option<&Object>| o.and_then(|o| doc.resolve(o).ok());
        if self.kind == FontKind::Type3 {
            if let Some(m) = r(dict.get("FontMatrix")).and_then(|m| m.as_array().and_then(Matrix::from_operands)) {
                self.font_matrix = m;
            } else {
                self.warnings.push("Type 3 font has no /FontMatrix".into());
            }
            if let Some(bbox) = r(dict.get("FontBBox")).map(|o| f64s(&o)).filter(|v| v.len() == 4) {
                self.font_bbox = Some([bbox[0], bbox[1], bbox[2], bbox[3]]);
            }
            self.char_procs = r(dict.get("CharProcs")).and_then(|d| d.as_dict().cloned());
            self.resources = r(dict.get("Resources")).and_then(|d| d.as_dict().cloned());
        }

        // Base encoding (9.6.5): the named or /BaseEncoding one; otherwise
        // the font's own. pdf-core does not read font programs, so the
        // font's own encoding is known only for Symbol and ZapfDingbats;
        // other fonts fall back to StandardEncoding.
        let enc = r(dict.get("Encoding"));
        self.has_encoding = enc.is_some();
        let base_name = match &enc {
            Some(Object::Name(n)) => Some(n.0.clone()),
            Some(Object::Dictionary(d)) => d.get("BaseEncoding").and_then(Object::as_name).map(|n| n.0.clone()),
            _ => None,
        };
        self.base_encoding = base_name.as_deref().map(|b| String::from_utf8_lossy(b).into_owned());
        let base: Option<&[&str; 256]> = match base_name.as_deref().and_then(encodings::by_name) {
            Some(t) => {
                self.encoding_source = String::from_utf8_lossy(base_name.as_deref().unwrap()).into_owned();
                Some(t)
            }
            None if self.kind == FontKind::Type3 => {
                self.encoding_source = "no base encoding".into();
                None
            }
            None => match self.standard {
                Some("Symbol") => {
                    self.encoding_source = "Symbol built-in".into();
                    Some(&encodings::SYMBOL)
                }
                Some("ZapfDingbats") => {
                    self.encoding_source = "ZapfDingbats built-in".into();
                    Some(&encodings::ZAPF_DINGBATS)
                }
                _ => {
                    if self.flags & SYMBOLIC != 0 && self.embedded.is_some() {
                        self.warnings.push("symbolic font: its built-in encoding is in the font program, not read".into());
                        self.encoding_source = "font program (not read)".into();
                        None
                    } else {
                        self.encoding_source = "StandardEncoding (default)".into();
                        Some(&encodings::STANDARD)
                    }
                }
            },
        };
        if let Some(t) = base {
            for (i, n) in t.iter().enumerate() {
                if !n.is_empty() {
                    self.names[i] = Some(n.to_string());
                }
            }
        }
        if let Some(Object::Dictionary(d)) = &enc {
            if let Some(diffs) = d.get("Differences").and_then(|o| doc.resolve(o).ok()) {
                let mut code: Option<usize> = None;
                for item in diffs.as_array().unwrap_or(&[]) {
                    match item {
                        Object::Integer(n) => code = usize::try_from(*n).ok(),
                        Object::Name(n) => {
                            if let Some(c) = code.filter(|c| *c < 256) {
                                let gname = String::from_utf8_lossy(&n.0).into_owned();
                                self.names[c] = Some(gname.clone());
                                self.differences.push((c as u8, gname));
                            }
                            code = code.map(|c| c + 1);
                        }
                        _ => {}
                    }
                }
                self.encoding_source.push_str(" + Differences");
            }
        }

        self.first_char = dict.get("FirstChar").and_then(Object::as_i64).unwrap_or(0);
        self.widths = r(dict.get("Widths")).map(|w| f64s(&w)).unwrap_or_default();
        if self.widths.is_empty() && self.standard.is_none() && self.kind != FontKind::Type3 {
            self.warnings.push("no /Widths and not a standard 14 font: widths are MissingWidth".into());
        }
    }

    fn load_composite(&mut self, doc: &Document, dict: &Dictionary, descendant: Option<Dictionary>) {
        let r = |o: Option<&Object>| o.and_then(|o| doc.resolve(o).ok());
        match r(dict.get("Encoding")) {
            Some(Object::Name(n)) => match n.0.as_slice() {
                b"Identity-H" => self.cmap = Some(CMap::identity(false)),
                b"Identity-V" => self.cmap = Some(CMap::identity(true)),
                other => {
                    // The other predefined CMaps (Table 118) are Adobe data
                    // files that pdf-core does not bundle.
                    self.warnings.push(format!("predefined CMap /{} not bundled; codes read as 2 bytes", String::from_utf8_lossy(other)));
                    self.cmap = Some(CMap::identity(other.ends_with(b"-V")));
                }
            },
            Some(Object::Stream(s)) => match decode_stream(&s) {
                Ok(data) => {
                    let m = CMap::parse(&data);
                    if let Some(u) = &m.use_cmap {
                        self.warnings.push(format!("embedded CMap uses /{u}, which is not bundled"));
                    }
                    self.cmap = Some(m);
                }
                Err(e) => self.warnings.push(format!("Encoding CMap: {e}")),
            },
            _ => {
                self.warnings.push("Type 0 font has no /Encoding; using Identity-H".into());
                self.cmap = Some(CMap::identity(false));
            }
        }
        let Some(cid) = descendant else {
            self.warnings.push("Type 0 font has no descendant CIDFont".into());
            return;
        };
        self.cid_subtype = cid.get("Subtype").and_then(name_str);
        self.cid_to_gid_map = match r(cid.get("CIDToGIDMap")) {
            Some(Object::Name(n)) if n.0 == b"Identity" => Some(CidToGidMap::Identity),
            Some(Object::Stream(s)) => match decode_stream(&s) {
                Ok(raw) => {
                    let table: Vec<u16> = raw.chunks_exact(2).map(|b| u16::from_be_bytes([b[0], b[1]])).collect();
                    Some(CidToGidMap::Table(Rc::new(table)))
                }
                Err(e) => {
                    self.warnings.push(format!("CIDToGIDMap: {e}"));
                    Some(CidToGidMap::Identity)
                }
            },
            _ => None,
        };
        if let Some(Object::Dictionary(si)) = r(cid.get("CIDSystemInfo")) {
            let s = |k: &str| match si.get(k).and_then(|o| doc.resolve(o).ok()) {
                Some(Object::String(s)) => String::from_utf8_lossy(&s.bytes).into_owned(),
                _ => String::new(),
            };
            self.cid_system_info = Some((s("Registry"), s("Ordering")));
        }
        self.default_width = cid.get("DW").and_then(Object::as_f64).unwrap_or(1000.0);
        if let Some(dw2) = r(cid.get("DW2")) {
            let v = f64s(&dw2);
            if v.len() == 2 {
                self.vertical_default = v[1];
            }
        }
        // W: c [w1 w2 ...] or cfirst clast w (9.7.4.3).
        if let Some(Object::Array(w)) = r(cid.get("W")) {
            let mut i = 0;
            while i < w.len() {
                let Some(first) = w[i].as_i64() else { break };
                match w.get(i + 1).map(|o| doc.resolve(o).unwrap_or(Object::Null)) {
                    Some(Object::Array(list)) => {
                        for (k, v) in list.iter().enumerate() {
                            if let Some(v) = v.as_f64() {
                                let c = first as u32 + k as u32;
                                self.cid_widths.push((c, c, v));
                            }
                        }
                        i += 2;
                    }
                    Some(last) if last.as_i64().is_some() => {
                        if let Some(v) = w.get(i + 2).and_then(Object::as_f64) {
                            self.cid_widths.push((first as u32, last.as_i64().unwrap() as u32, v));
                        }
                        i += 3;
                    }
                    _ => break,
                }
            }
        }
    }

    pub fn is_vertical(&self) -> bool {
        self.cmap.as_ref().is_some_and(|m| m.wmode == 1)
    }

    /// Split a string into glyphs, with widths and text.
    pub fn glyphs(&self, s: &[u8]) -> Vec<Glyph> {
        match &self.cmap {
            Some(cmap) => cmap
                .codes(s)
                .into_iter()
                .map(|code| {
                    let cid = cmap.cid(code);
                    let width = self.cid_widths.iter().rev().find(|(a, b, _)| *a <= cid && cid <= *b).map_or(self.default_width, |w| w.2) / 1000.0;
                    let (text, source) = match self.to_unicode.as_ref().and_then(|m| m.unicode(code)) {
                        Some(t) => (t, TextSource::ToUnicode),
                        None => ("\u{FFFD}".to_string(), TextSource::None),
                    };
                    Glyph { code, cid: Some(cid), name: None, text, source, width, height: self.vertical_default / 1000.0, word_space: false }
                })
                .collect(),
            None => {
                let table = self.simple_table.get_or_init(|| (0..=255u8).map(|b| self.simple_glyph(b)).collect());
                s.iter().map(|&b| table[b as usize].clone()).collect()
            }
        }
    }

    fn simple_glyph(&self, b: u8) -> Glyph {
        let code = Code { value: b as u32, len: 1 };
        let name = self.names[b as usize].clone();
        let (text, source) = match self.to_unicode.as_ref().and_then(|m| m.unicode(code)) {
            Some(t) => (t, TextSource::ToUnicode),
            None => match name.as_deref().map(|n| glyph_to_unicode(n, self.standard == Some("ZapfDingbats"))) {
                Some(t) if !t.is_empty() => (t, TextSource::GlyphName),
                _ => ("\u{FFFD}".to_string(), TextSource::None),
            },
        };
        Glyph { code, cid: None, width: self.simple_width(b, name.as_deref()), name, text, source, height: 0.0, word_space: b == 32 }
    }

    fn simple_width(&self, code: u8, name: Option<&str>) -> f64 {
        let i = code as i64 - self.first_char;
        let w = if !self.widths.is_empty() {
            if i >= 0 && (i as usize) < self.widths.len() { self.widths[i as usize] } else { self.missing_width }
        } else if let (Some(std), Some(n)) = (self.standard, name) {
            standard_width(std, n).unwrap_or(self.missing_width)
        } else {
            self.missing_width
        };
        // Glyph space to text space: x scale of the font matrix.
        w * self.font_matrix.0[0]
    }
}

/// A font's identity for caching: its object, if it has one.
pub type FontKey = Option<ObjRef>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_width_lookup() {
        assert_eq!(standard_width("Helvetica", "A"), Some(667.0));
        assert_eq!(standard_width("Courier-Bold", "anything"), Some(600.0));
        assert_eq!(standard_font("ABCDEF+Arial,Bold"), Some("Helvetica-Bold"));
        assert_eq!(standard_font("Helvetica Neue"), None);
    }
}
