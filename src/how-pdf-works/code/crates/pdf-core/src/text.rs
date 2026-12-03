//! Chapter 12: the small data types the document level is written in.
//! Text strings (PDFDocEncoding, UTF-16BE or, in PDF 2.0, UTF-8), dates and
//! rectangles.

use crate::object::Object;
use std::fmt;

/// PDFDocEncoding differs from ISO Latin-1 only in these ranges
/// (ISO 32000, Annex D). `None` marks an undefined code.
const PDFDOC_18_1F: [char; 8] = ['\u{02D8}', '\u{02C7}', '\u{02C6}', '\u{02D9}', '\u{02DD}', '\u{02DB}', '\u{02DA}', '\u{02DC}'];
const PDFDOC_80_9F: [Option<char>; 32] = [
    Some('\u{2022}'), Some('\u{2020}'), Some('\u{2021}'), Some('\u{2026}'), // 80-83
    Some('\u{2014}'), Some('\u{2013}'), Some('\u{0192}'), Some('\u{2044}'), // 84-87
    Some('\u{2039}'), Some('\u{203A}'), Some('\u{2212}'), Some('\u{2030}'), // 88-8B
    Some('\u{201E}'), Some('\u{201C}'), Some('\u{201D}'), Some('\u{2018}'), // 8C-8F
    Some('\u{2019}'), Some('\u{201A}'), Some('\u{2122}'), Some('\u{FB01}'), // 90-93
    Some('\u{FB02}'), Some('\u{0141}'), Some('\u{0152}'), Some('\u{0160}'), // 94-97
    Some('\u{0178}'), Some('\u{017D}'), Some('\u{0131}'), Some('\u{0142}'), // 98-9B
    Some('\u{0153}'), Some('\u{0161}'), Some('\u{017E}'), None,             // 9C-9F
];

/// One PDFDocEncoding byte as a character; undefined codes become U+FFFD.
pub fn pdfdoc_char(b: u8) -> char {
    match b {
        0x18..=0x1F => PDFDOC_18_1F[(b - 0x18) as usize],
        0x7F | 0xAD => '\u{FFFD}',
        0x80..=0x9F => PDFDOC_80_9F[(b - 0x80) as usize].unwrap_or('\u{FFFD}'),
        0xA0 => '\u{20AC}',
        _ => b as char, // the rest is ISO Latin-1
    }
}

/// Decode a text string: UTF-16BE after FE FF, UTF-8 after EF BB BF (PDF
/// 2.0), PDFDocEncoding otherwise. Language escapes (ESC xx[yy] ESC) in the
/// Unicode forms are removed.
pub fn decode_text(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let units: Vec<u16> = rest.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        strip_language_escapes(&String::from_utf16_lossy(&units))
    } else if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        strip_language_escapes(&String::from_utf8_lossy(rest))
    } else {
        bytes.iter().map(|&b| pdfdoc_char(b)).collect()
    }
}

/// The text of a string object, or `None` for any other object.
pub fn text_of(obj: Option<&Object>) -> Option<String> {
    match obj? {
        Object::String(s) => Some(decode_text(&s.bytes)),
        _ => None,
    }
}

fn strip_language_escapes(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_escape = false;
    for c in s.chars() {
        if c == '\u{1B}' {
            in_escape = !in_escape;
        } else if !in_escape {
            out.push(c);
        }
    }
    out
}

// ------------------------------------------------------------------ dates

/// A PDF date, `D:YYYYMMDDHHmmSSOHH'mm`. Only the year is required.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PdfDate {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    /// Minutes east of UT; `None` when the date gives no offset.
    pub offset_minutes: Option<i16>,
}

/// Parse a date string. Missing fields take their defaults (month and day
/// 1, the rest 0). Out-of-range values make the whole date invalid.
pub fn parse_date(bytes: &[u8]) -> Option<PdfDate> {
    let s = decode_text(bytes);
    let s = s.trim();
    let s = s.strip_prefix("D:").unwrap_or(s);
    let b = s.as_bytes();
    let num = |from: usize, len: usize| -> Option<u32> {
        let part = b.get(from..from + len)?;
        part.iter().all(u8::is_ascii_digit).then(|| std::str::from_utf8(part).ok()?.parse().ok())?
    };
    let year = num(0, 4)? as u16;
    let mut d = PdfDate { year, month: 1, day: 1, hour: 0, minute: 0, second: 0, offset_minutes: None };
    // Each field is present only if all the ones before it are.
    let mut at = 4;
    for (len, field) in [(2, 0), (2, 1), (2, 2), (2, 3), (2, 4)] {
        match num(at, len) {
            Some(v) => {
                let v = v as u8;
                match field {
                    0 => d.month = v,
                    1 => d.day = v,
                    2 => d.hour = v,
                    3 => d.minute = v,
                    _ => d.second = v,
                }
                at += len;
            }
            None => break,
        }
    }
    match b.get(at) {
        Some(b'Z') => d.offset_minutes = Some(0),
        Some(&sign @ (b'+' | b'-')) => {
            let hh = num(at + 1, 2)? as i16;
            // The minutes follow an apostrophe: +01'00, or +01'00' in older files.
            let mm = num(at + 4, 2).or_else(|| num(at + 3, 2)).unwrap_or(0) as i16;
            let m = hh * 60 + mm;
            d.offset_minutes = Some(if sign == b'-' { -m } else { m });
        }
        _ => {}
    }
    let valid = (1..=12).contains(&d.month) && (1..=31).contains(&d.day) && d.hour < 24 && d.minute < 60 && d.second < 60;
    valid.then_some(d)
}

impl fmt::Display for PdfDate {
    /// ISO 8601, as XMP writes dates.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", self.year, self.month, self.day, self.hour, self.minute, self.second)?;
        match self.offset_minutes {
            None => Ok(()),
            Some(0) => write!(f, "Z"),
            Some(m) => write!(f, "{}{:02}:{:02}", if m < 0 { '-' } else { '+' }, m.abs() / 60, m.abs() % 60),
        }
    }
}

// ------------------------------------------------------------- rectangles

/// A rectangle in default user space, normalised so that x0 <= x1 and
/// y0 <= y1: the file may give any two opposite corners.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Rect {
    pub fn from_object(obj: &Object) -> Option<Rect> {
        let Object::Array(a) = obj else { return None };
        if a.len() != 4 {
            return None;
        }
        let n: Vec<f64> = a.iter().map(Object::as_f64).collect::<Option<_>>()?;
        Some(Rect { x0: n[0].min(n[2]), y0: n[1].min(n[3]), x1: n[0].max(n[2]), y1: n[1].max(n[3]) })
    }

    pub fn width(&self) -> f64 {
        self.x1 - self.x0
    }

    pub fn height(&self) -> f64 {
        self.y1 - self.y0
    }

    /// The overlap of two rectangles, if any.
    pub fn intersect(&self, o: &Rect) -> Option<Rect> {
        let r = Rect { x0: self.x0.max(o.x0), y0: self.y0.max(o.y0), x1: self.x1.min(o.x1), y1: self.y1.min(o.y1) };
        (r.x0 <= r.x1 && r.y0 <= r.y1).then_some(r)
    }
}

impl fmt::Display for Rect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{} {} {} {}]", self.x0, self.y0, self.x1, self.y1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_encodings() {
        // PDFDocEncoding 0x8B is the per mille sign (ISO 32000-2 errata, 7.9.2.2).
        assert_eq!(decode_text(b"text\x8b"), "text\u{2030}");
        assert_eq!(decode_text(&[0xFE, 0xFF, 0x04, 0x42, 0x04, 0x35, 0x04, 0x41, 0x04, 0x42]), "тест");
        assert_eq!(decode_text("\u{FEFF}héllo".as_bytes()), "héllo");
        // A surrogate pair in UTF-16BE: U+1F308 RAINBOW.
        assert_eq!(decode_text(&[0xFE, 0xFF, 0xD8, 0x3C, 0xDF, 0x08]), "\u{1F308}");
        // Language escape: ESC "en" ESC is removed.
        assert_eq!(decode_text(&[0xFE, 0xFF, 0, 0x1B, 0, b'e', 0, b'n', 0, 0x1B, 0, b'A']), "A");
        assert_eq!(decode_text(&[0xAD]), "\u{FFFD}");
    }

    #[test]
    fn dates() {
        let d = parse_date(b"D:20211230134641+11'00").unwrap();
        assert_eq!(d.to_string(), "2021-12-30T13:46:41+11:00");
        assert_eq!(parse_date(b"D:199812231952-08'00'").unwrap().to_string(), "1998-12-23T19:52:00-08:00");
        assert_eq!(parse_date(b"D:2001").unwrap().to_string(), "2001-01-01T00:00:00");
        assert_eq!(parse_date(b"D:20010203Z").unwrap().offset_minutes, Some(0));
        assert!(parse_date(b"D:20011301").is_none(), "month 13");
        assert!(parse_date(b"yesterday").is_none());
    }

    #[test]
    fn rectangles_are_normalised() {
        let r = Rect::from_object(&Object::Array(vec![Object::Integer(612), Object::Integer(792), Object::Integer(0), Object::Real(0.0)])).unwrap();
        assert_eq!((r.x0, r.y0, r.x1, r.y1), (0.0, 0.0, 612.0, 792.0));
    }
}
