//! Chapter 19: CMaps. A CMap does two jobs. As a font's /Encoding it
//! splits a string into character codes (using codespace ranges) and maps
//! each code to a CID. As a /ToUnicode stream it maps codes to text.
//! The syntax is PostScript, but close enough to a content stream that the
//! Chapter 17 parser reads it: `2 begincodespacerange <00> <FF> ...
//! endcodespacerange` arrives as one operator, `endcodespacerange`, whose
//! operands are the ranges.

use crate::content::{parse_content, string_bytes, Item};
use crate::object::Object;
use std::collections::HashMap;

/// A character code: its value and how many bytes it took.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Code {
    pub value: u32,
    pub len: usize,
}

#[derive(Debug, Clone, PartialEq)]
struct Range {
    lo: Vec<u8>,
    hi: Vec<u8>,
}

impl Range {
    /// Codespace ranges are checked byte by byte (ISO 32000-1, 9.7.6.2):
    /// each byte must fall between the matching bytes of lo and hi.
    fn matches(&self, bytes: &[u8]) -> bool {
        bytes.len() >= self.lo.len() && (0..self.lo.len()).all(|i| self.lo[i] <= bytes[i] && bytes[i] <= self.hi[i])
    }
}

#[derive(Debug, Clone, Default)]
pub struct CMap {
    pub name: Option<String>,
    /// 0 horizontal, 1 vertical.
    pub wmode: i64,
    /// A predefined CMap named by `usecmap`, if any (not loaded).
    pub use_cmap: Option<String>,
    codespace: Vec<Range>,
    /// (first, last, first CID), codes of one length.
    cid_ranges: Vec<(Code, Code, u32)>,
    notdef_ranges: Vec<(Code, Code, u32)>,
    unicode: HashMap<Code, String>,
    /// (first, last, first destination as UTF-16 units).
    unicode_ranges: Vec<(Code, Code, Vec<u16>)>,
    pub warnings: Vec<String>,
    identity: bool,
}

fn code_of(bytes: &[u8]) -> Code {
    Code { value: bytes.iter().take(4).fold(0u32, |v, b| (v << 8) | *b as u32), len: bytes.len() }
}

fn utf16(bytes: &[u8]) -> Vec<u16> {
    bytes.chunks(2).map(|c| if c.len() == 2 { u16::from_be_bytes([c[0], c[1]]) } else { c[0] as u16 }).collect()
}

fn text(units: &[u16]) -> String {
    char::decode_utf16(units.iter().copied()).map(|r| r.unwrap_or('\u{FFFD}')).collect()
}

impl CMap {
    /// Identity-H or Identity-V: two-byte codes, CID = code.
    pub fn identity(vertical: bool) -> CMap {
        CMap {
            name: Some(if vertical { "Identity-V" } else { "Identity-H" }.into()),
            wmode: vertical as i64,
            codespace: vec![Range { lo: vec![0, 0], hi: vec![0xFF, 0xFF] }],
            identity: true,
            ..CMap::default()
        }
    }

    /// Read a CMap from its decoded stream bytes.
    pub fn parse(data: &[u8]) -> CMap {
        let mut m = CMap::default();
        let (items, report) = parse_content(data);
        m.warnings.extend(report.warnings);
        for item in items {
            let Item::Op(op) = item else { continue };
            let o = &op.operands;
            match op.operator.as_str() {
                "endcodespacerange" => {
                    for pair in o.chunks(2) {
                        if let [Object::String(a), Object::String(b)] = pair {
                            if a.bytes.len() == b.bytes.len() && (1..=4).contains(&a.bytes.len()) {
                                m.codespace.push(Range { lo: a.bytes.clone(), hi: b.bytes.clone() });
                            }
                        }
                    }
                }
                "endcidrange" | "endnotdefrange" => {
                    for t in o.chunks(3) {
                        if let [Object::String(a), Object::String(b), cid] = t {
                            if let Some(cid) = cid.as_i64() {
                                let r = (code_of(&a.bytes), code_of(&b.bytes), cid as u32);
                                if op.operator == "endcidrange" { m.cid_ranges.push(r) } else { m.notdef_ranges.push(r) }
                            }
                        }
                    }
                }
                "endcidchar" | "endnotdefchar" => {
                    for t in o.chunks(2) {
                        if let [Object::String(a), cid] = t {
                            if let Some(cid) = cid.as_i64() {
                                let c = code_of(&a.bytes);
                                let r = (c, c, cid as u32);
                                if op.operator == "endcidchar" { m.cid_ranges.push(r) } else { m.notdef_ranges.push(r) }
                            }
                        }
                    }
                }
                "endbfchar" => {
                    for t in o.chunks(2) {
                        if let [Object::String(a), dst] = t {
                            match dst {
                                Object::String(d) => {
                                    m.unicode.insert(code_of(&a.bytes), text(&utf16(&d.bytes)));
                                }
                                // A name destination is allowed by the CMap
                                // syntax; read it as a glyph name.
                                Object::Name(n) => {
                                    let s = crate::encodings::glyph_to_unicode(&String::from_utf8_lossy(&n.0), false);
                                    m.unicode.insert(code_of(&a.bytes), s);
                                }
                                _ => {}
                            }
                        }
                    }
                }
                "endbfrange" => {
                    for t in o.chunks(3) {
                        if let [Object::String(a), Object::String(b), dst] = t {
                            let (lo, hi) = (code_of(&a.bytes), code_of(&b.bytes));
                            if hi.value < lo.value || hi.value - lo.value > 0xFFFF {
                                m.warnings.push(format!("bfrange {:X}..{:X} skipped", lo.value, hi.value));
                                continue;
                            }
                            match dst {
                                Object::String(d) => m.unicode_ranges.push((lo, hi, utf16(&d.bytes))),
                                Object::Array(list) => {
                                    for (i, d) in list.iter().enumerate() {
                                        let v = lo.value + i as u32;
                                        if v > hi.value {
                                            break;
                                        }
                                        if let Some(d) = string_bytes(d) {
                                            m.unicode.insert(Code { value: v, len: lo.len }, text(&utf16(d)));
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
                "usecmap" => m.use_cmap = o.first().and_then(Object::as_name).map(|n| String::from_utf8_lossy(&n.0).into_owned()),
                "def" if o.len() == 2 => match (o[0].as_name().map(|n| n.0.as_slice()), &o[1]) {
                    (Some(b"CMapName"), Object::Name(n)) => m.name = Some(String::from_utf8_lossy(&n.0).into_owned()),
                    (Some(b"WMode"), v) => m.wmode = v.as_i64().unwrap_or(0),
                    _ => {}
                },
                _ => {}
            }
        }
        m
    }

    pub fn has_codespace(&self) -> bool {
        !self.codespace.is_empty()
    }

    /// Split a string into codes. Each code is the shortest codespace
    /// match (1 byte, then 2, up to 4). A run of bytes no range matches is
    /// read as one byte at a time, a choice of this library; ISO 32000-1
    /// 9.7.6.3 asks for the best partial match.
    pub fn codes(&self, s: &[u8]) -> Vec<Code> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < s.len() {
            let rest = &s[i..];
            let n = (1..=4)
                .find(|&n| self.codespace.iter().any(|r| r.lo.len() == n && r.matches(rest)))
                .unwrap_or_else(|| {
                    // Partial match: the length of the first range whose
                    // first byte matches, else one byte.
                    self.codespace.iter().find(|r| r.lo[0] <= rest[0] && rest[0] <= r.hi[0]).map(|r| r.lo.len()).unwrap_or(1)
                })
                .min(rest.len());
            out.push(code_of(&rest[..n]));
            i += n;
        }
        out
    }

    /// The CID for a code: cidchar/cidrange, then notdef mappings, then 0.
    pub fn cid(&self, c: Code) -> u32 {
        if self.identity {
            return c.value;
        }
        let hit = |list: &[(Code, Code, u32)]| {
            list.iter().rev().find(|(lo, hi, _)| lo.len == c.len && lo.value <= c.value && c.value <= hi.value).map(|(lo, _, cid)| cid + (c.value - lo.value))
        };
        hit(&self.cid_ranges).or_else(|| hit(&self.notdef_ranges)).unwrap_or(0)
    }

    /// The text for a code, from bfchar/bfrange entries. A bfrange with a
    /// single destination string increments its last UTF-16 unit for each
    /// code (ISO 32000-1, 9.10.3, which says the last byte).
    pub fn unicode(&self, c: Code) -> Option<String> {
        if let Some(s) = self.unicode.get(&c) {
            return Some(s.clone());
        }
        // Many files write ToUnicode keys with a different byte length than
        // the font's codes, so compare by value as a fallback.
        if let Some((_, s)) = self.unicode.iter().find(|(k, _)| k.value == c.value) {
            return Some(s.clone());
        }
        for (lo, hi, dst) in self.unicode_ranges.iter().rev() {
            if lo.value <= c.value && c.value <= hi.value && !dst.is_empty() {
                let mut units = dst.clone();
                let last = units.len() - 1;
                units[last] = units[last].wrapping_add((c.value - lo.value) as u16);
                return Some(text(&units));
            }
        }
        None
    }

    pub fn is_empty_unicode(&self) -> bool {
        self.unicode.is_empty() && self.unicode_ranges.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &[u8] = b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap
/CMapName /Test-UCS def /CMapType 2 def
2 begincodespacerange <00> <80> <8140> <9FFC> endcodespacerange
2 begincidrange <00> <7F> 1 <8140> <817E> 633 endcidrange
1 begincidchar <80> 999 endcidchar
2 beginbfchar <41> <0041> <42> <00660069> endbfchar
2 beginbfrange <61> <63> <0061> <8140> <8142> [<4E00> <4E8C> <4E09>] endbfrange
endcmap CMapName currentdict /CMap defineresource pop end end";

    #[test]
    fn codespace_and_cids() {
        let m = CMap::parse(SAMPLE);
        assert_eq!(m.name.as_deref(), Some("Test-UCS"));
        let codes = m.codes(b"A\x81\x41\x80");
        assert_eq!(codes, vec![Code { value: 0x41, len: 1 }, Code { value: 0x8141, len: 2 }, Code { value: 0x80, len: 1 }]);
        assert_eq!(m.cid(codes[0]), 1 + 0x41);
        assert_eq!(m.cid(codes[1]), 634);
        assert_eq!(m.cid(codes[2]), 999);
    }

    #[test]
    fn to_unicode() {
        let m = CMap::parse(SAMPLE);
        assert_eq!(m.unicode(Code { value: 0x42, len: 1 }).as_deref(), Some("fi"));
        assert_eq!(m.unicode(Code { value: 0x62, len: 1 }).as_deref(), Some("b"));
        assert_eq!(m.unicode(Code { value: 0x8142, len: 2 }).as_deref(), Some("\u{4E09}"));
        assert_eq!(m.unicode(Code { value: 0x64, len: 1 }), None);
    }

    #[test]
    fn identity() {
        let m = CMap::identity(false);
        let c = m.codes(&[0x01, 0x02, 0xAB, 0xCD]);
        assert_eq!(c.len(), 2);
        assert_eq!(m.cid(c[1]), 0xABCD);
    }
}
