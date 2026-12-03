//! Chapter 17: content streams. A content stream is a sequence of operands
//! followed by an operator, in postfix order: `1 0 0 RG`, `72 700 Td`.
//! Operands are ordinary PDF objects, so the Chapter 3 lexer and Chapter 4
//! parser read them; the operator is a keyword. Inline images (BI ... ID
//! ... EI) are the one place where raw bytes sit in the middle.

use crate::lexer::{is_whitespace, Lexer, Token};
use crate::object::{Dictionary, Name, Object, PdfString, StringFormat};
use crate::parser::Parser;
use std::fmt;

/// One operator with its operands.
#[derive(Debug, Clone, PartialEq)]
pub struct Op {
    pub operator: String,
    pub operands: Vec<Object>,
    /// Byte offset of the first operand (or the operator) in the stream.
    pub at: usize,
}

/// An inline image: its dictionary (with abbreviated keys as written) and
/// its data, still encoded.
#[derive(Debug, Clone, PartialEq)]
pub struct InlineImage {
    pub dict: Dictionary,
    pub data: Vec<u8>,
    pub at: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Op(Op),
    InlineImage(InlineImage),
}

/// Problems found while reading, kept rather than fatal: a content
/// stream with one bad token usually still has a useful page around it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParseReport {
    pub warnings: Vec<String>,
}

/// Every operator in ISO 32000 (Annex A lists 73), with the number of
/// operands it takes. `None` means a variable number.
pub const OPERATORS: &[(&str, Option<usize>)] = &[
    // general graphics state
    ("w", Some(1)), ("J", Some(1)), ("j", Some(1)), ("M", Some(1)), ("d", Some(2)), ("ri", Some(1)), ("i", Some(1)), ("gs", Some(1)),
    // special graphics state
    ("q", Some(0)), ("Q", Some(0)), ("cm", Some(6)),
    // path construction
    ("m", Some(2)), ("l", Some(2)), ("c", Some(6)), ("v", Some(4)), ("y", Some(4)), ("h", Some(0)), ("re", Some(4)),
    // path painting
    ("S", Some(0)), ("s", Some(0)), ("f", Some(0)), ("F", Some(0)), ("f*", Some(0)), ("B", Some(0)), ("B*", Some(0)),
    ("b", Some(0)), ("b*", Some(0)), ("n", Some(0)),
    // clipping paths
    ("W", Some(0)), ("W*", Some(0)),
    // text objects
    ("BT", Some(0)), ("ET", Some(0)),
    // text state
    ("Tc", Some(1)), ("Tw", Some(1)), ("Tz", Some(1)), ("TL", Some(1)), ("Tf", Some(2)), ("Tr", Some(1)), ("Ts", Some(1)),
    // text positioning
    ("Td", Some(2)), ("TD", Some(2)), ("Tm", Some(6)), ("T*", Some(0)),
    // text showing
    ("Tj", Some(1)), ("TJ", Some(1)), ("'", Some(1)), ("\"", Some(3)),
    // Type 3 fonts
    ("d0", Some(2)), ("d1", Some(6)),
    // colour
    ("CS", Some(1)), ("cs", Some(1)), ("SC", None), ("SCN", None), ("sc", None), ("scn", None),
    ("G", Some(1)), ("g", Some(1)), ("RG", Some(3)), ("rg", Some(3)), ("K", Some(4)), ("k", Some(4)),
    // shading, XObjects, inline images
    ("sh", Some(1)), ("Do", Some(1)), ("BI", Some(0)), ("ID", Some(0)), ("EI", Some(0)),
    // marked content
    ("MP", Some(1)), ("DP", Some(2)), ("BMC", Some(1)), ("BDC", Some(2)), ("EMC", Some(0)),
    // compatibility
    ("BX", Some(0)), ("EX", Some(0)),
];

pub fn operand_count(op: &str) -> Option<Option<usize>> {
    OPERATORS.iter().find(|(o, _)| *o == op).map(|(_, n)| *n)
}

/// Read a whole content stream into items. Never fails: problems become
/// warnings, and reading continues after them.
pub fn parse_content(data: &[u8]) -> (Vec<Item>, ParseReport) {
    let mut items = Vec::new();
    let mut report = ParseReport::default();
    let mut operands: Vec<Object> = Vec::new();
    let mut start: Option<usize> = None;
    let mut p = Parser::new(data);
    loop {
        p.lexer().skip_whitespace();
        let at = p.pos();
        if at >= data.len() {
            break;
        }
        // Peek: a keyword is an operator; anything else is an operand.
        let mut probe = Lexer::new(data);
        probe.set_pos(at);
        match probe.next_token() {
            Ok(Some(Token::Keyword(k))) if !matches!(k.as_slice(), b"true" | b"false" | b"null") => {
                p.lexer().set_pos(probe.pos());
                let op = String::from_utf8_lossy(&k).into_owned();
                if op == "BI" {
                    match inline_image(data, probe.pos()) {
                        Ok((img, end)) => {
                            items.push(Item::InlineImage(InlineImage { at: start.unwrap_or(at), ..img }));
                            p.lexer().set_pos(end);
                        }
                        Err(e) => {
                            report.warnings.push(format!("inline image at {at}: {e}"));
                            break; // its data cannot be skipped safely
                        }
                    }
                } else {
                    items.push(Item::Op(Op { operator: op, operands: std::mem::take(&mut operands), at: start.unwrap_or(at) }));
                }
                operands.clear();
                start = None;
            }
            Ok(None) => break,
            _ => match p.parse_object() {
                Ok(o) => {
                    start.get_or_insert(at);
                    operands.push(o);
                }
                Err(e) => {
                    report.warnings.push(format!("byte {at}: {e}"));
                    // Skip one byte and try again from the next token.
                    p.lexer().set_pos(at + 1);
                    operands.clear();
                    start = None;
                }
            },
        }
    }
    if !operands.is_empty() {
        report.warnings.push(format!("{} operand(s) at the end with no operator", operands.len()));
    }
    (items, report)
}

/// Read `key value ... ID <data> EI`, starting just after BI. Returns the
/// image and the position after EI.
fn inline_image(data: &[u8], from: usize) -> Result<(InlineImage, usize), String> {
    let mut p = Parser::new(data);
    p.lexer().set_pos(from);
    let mut dict = Dictionary::new();
    loop {
        p.lexer().skip_whitespace();
        let at = p.pos();
        let mut probe = Lexer::new(data);
        probe.set_pos(at);
        match probe.next_token().map_err(|e| e.to_string())? {
            Some(Token::Keyword(k)) if k == b"ID" => {
                p.lexer().set_pos(probe.pos());
                break;
            }
            Some(Token::Name(key)) => {
                p.lexer().set_pos(probe.pos());
                let value = p.parse_object().map_err(|e| e.to_string())?;
                dict.insert(Name(key), value);
            }
            None => return Err("ended before ID".into()),
            Some(other) => return Err(format!("unexpected {other:?} in the image dictionary")),
        }
    }
    // ID is followed by a single white-space byte; the next byte is data.
    // (With an ASCII filter, extra white space does no harm either.)
    let mut start = p.pos();
    if data.get(start).is_some_and(|&b| is_whitespace(b)) {
        start += 1;
    }
    // PDF 2.0 asks for /L (or /Length) with the data's length: trust it if
    // it lands just before EI.
    let declared = dict.get("L").or(dict.get("Length")).and_then(Object::as_i64).filter(|&n| n >= 0).map(|n| n as usize);
    if let Some(n) = declared {
        let end = start + n;
        if let Some(after) = find_ei(data, end, end + 16) {
            return Ok((InlineImage { dict, data: data[start..end].to_vec(), at: from }, after));
        }
    }
    // Otherwise search for EI between white space. Binary data can contain
    // those bytes by chance, which is why PDF 2.0 added /L.
    let mut i = start;
    while i + 2 <= data.len() {
        if &data[i..i + 2] == b"EI" && i > start && is_whitespace(data[i - 1]) && data.get(i + 2).is_none_or(|&b| is_whitespace(b) || b == b'%') {
            let mut end = i - 1;
            if end > start && data[end - 1] == b'\r' && data[end] == b'\n' {
                end -= 1;
            }
            return Ok((InlineImage { dict, data: data[start..end].to_vec(), at: from }, i + 2));
        }
        i += 1;
    }
    Err("no EI after the image data".into())
}

/// If `EI` follows `from` after nothing but white space (within `limit`),
/// return the position after it.
fn find_ei(data: &[u8], from: usize, limit: usize) -> Option<usize> {
    let mut i = from;
    while i < data.len().min(limit) && is_whitespace(data[i]) {
        i += 1;
    }
    (data.get(i..i + 2)? == b"EI" && data.get(i + 2).is_none_or(|&b| is_whitespace(b))).then_some(i + 2)
}

/// Expand the abbreviated keys and names of an inline image dictionary
/// (ISO 32000, Tables 91 and 92) into the full ones image XObjects use.
pub fn expand_inline_dict(d: &Dictionary) -> Dictionary {
    fn key(k: &[u8]) -> &[u8] {
        match k {
            b"BPC" => b"BitsPerComponent",
            b"CS" => b"ColorSpace",
            b"D" => b"Decode",
            b"DP" => b"DecodeParms",
            b"F" => b"Filter",
            b"H" => b"Height",
            b"IM" => b"ImageMask",
            b"I" => b"Interpolate",
            b"W" => b"Width",
            b"L" => b"Length",
            other => other,
        }
    }
    let value = |v: &Object| -> Object {
        let expand = |n: &Name| -> Object {
            let full: &[u8] = match n.as_bytes() {
                b"G" => b"DeviceGray",
                b"RGB" => b"DeviceRGB",
                b"CMYK" => b"DeviceCMYK",
                b"I" => b"Indexed",
                b"AHx" => b"ASCIIHexDecode",
                b"A85" => b"ASCII85Decode",
                b"LZW" => b"LZWDecode",
                b"Fl" => b"FlateDecode",
                b"RL" => b"RunLengthDecode",
                b"CCF" => b"CCITTFaxDecode",
                b"DCT" => b"DCTDecode",
                other => other,
            };
            Object::Name(Name(full.to_vec()))
        };
        match v {
            Object::Name(n) => expand(n),
            Object::Array(a) => Object::Array(a.iter().map(|o| if let Object::Name(n) = o { expand(n) } else { o.clone() }).collect()),
            other => other.clone(),
        }
    };
    let mut out = Dictionary::new();
    out.insert(Name::new("Subtype"), Object::Name(Name::new("Image")));
    // Full names first, so that an abbreviation present alongside its full
    // name takes precedence, as the PDF 2.0 errata require.
    let abbreviated = |k: &Name| key(k.as_bytes()) != k.as_bytes();
    for (k, v) in d.iter().filter(|(k, _)| !abbreviated(k)) {
        out.insert(k.clone(), value(v));
    }
    for (k, v) in d.iter().filter(|(k, _)| abbreviated(k)) {
        out.insert(Name(key(k.as_bytes()).to_vec()), value(v));
    }
    out
}

// ------------------------------------------------------------------ matrix

/// A 2-D affine transformation `[a b c d e f]`, applied to row vectors:
/// x' = a x + c y + e, y' = b x + d y + f.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix(pub [f64; 6]);

impl Matrix {
    pub const IDENTITY: Matrix = Matrix([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    pub fn from_operands(o: &[Object]) -> Option<Matrix> {
        if o.len() != 6 {
            return None;
        }
        let v: Vec<f64> = o.iter().map(Object::as_f64).collect::<Option<_>>()?;
        Some(Matrix([v[0], v[1], v[2], v[3], v[4], v[5]]))
    }

    pub fn translate(tx: f64, ty: f64) -> Matrix {
        Matrix([1.0, 0.0, 0.0, 1.0, tx, ty])
    }

    /// `self` then `other`: the matrix that applies `self` first.
    pub fn then(&self, other: &Matrix) -> Matrix {
        let [a, b, c, d, e, f] = self.0;
        let [a2, b2, c2, d2, e2, f2] = other.0;
        Matrix([
            a * a2 + b * c2,
            a * b2 + b * d2,
            c * a2 + d * c2,
            c * b2 + d * d2,
            e * a2 + f * c2 + e2,
            e * b2 + f * d2 + f2,
        ])
    }

    pub fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        let [a, b, c, d, e, f] = self.0;
        (a * x + c * y + e, b * x + d * y + f)
    }
}

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let n: Vec<String> = self.0.iter().map(|v| format!("{}", (v * 1000.0).round() / 1000.0)).collect();
        write!(f, "[{}]", n.join(" "))
    }
}

/// A string operand as bytes, for text-showing operators.
pub fn string_bytes(o: &Object) -> Option<&[u8]> {
    match o {
        Object::String(PdfString { bytes, .. }) => Some(bytes),
        _ => None,
    }
}

/// Build a string object (used by tests and the writer).
pub fn literal(bytes: &[u8]) -> Object {
    Object::String(PdfString { bytes: bytes.to_vec(), format: StringFormat::Literal })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ops(src: &[u8]) -> Vec<(String, usize)> {
        parse_content(src)
            .0
            .into_iter()
            .map(|i| match i {
                Item::Op(o) => (o.operator, o.operands.len()),
                Item::InlineImage(img) => ("BI".to_string(), img.data.len()),
            })
            .collect()
    }

    #[test]
    fn operators_and_operands() {
        let got = ops(b"q 1 0 0 1 72 700 cm BT /F1 12 Tf [(Hel) -20 (lo)] TJ ET Q");
        let want = [("q", 0), ("cm", 6), ("BT", 0), ("Tf", 2), ("TJ", 1), ("ET", 0), ("Q", 0)];
        assert_eq!(got, want.map(|(o, n)| (o.to_string(), n)));
        // ' and " are operators too.
        assert_eq!(ops(b"(a) ' 1 2 (b) \""), [("'".to_string(), 1), ("\"".to_string(), 3)]);
    }

    #[test]
    fn inline_image_with_and_without_length() {
        // The data contains "EI" not surrounded by white space, which must not end it.
        let src = b"BI /W 2 /H 1 /BPC 8 /CS /G ID \x00EIx\xff EI Q";
        let (items, rep) = parse_content(src);
        assert!(rep.warnings.is_empty());
        let Item::InlineImage(img) = &items[0] else { panic!() };
        assert_eq!(img.data, b"\x00EIx\xff");
        assert_eq!(items.len(), 2);
        // With /L, even "\n EI \n" inside the data is safe.
        let src = b"BI /W 6 /H 1 /CS /G /BPC 8 /L 6 ID \n EI \nEI Q";
        let Item::InlineImage(img) = &parse_content(src).0[0] else { panic!() };
        assert_eq!(img.data, b"\n EI \n");
        let full = expand_inline_dict(&img.dict);
        assert_eq!(full.get("ColorSpace").and_then(Object::as_name).map(|n| n.as_bytes()), Some(&b"DeviceGray"[..]));
    }

    #[test]
    fn bad_tokens_are_skipped() {
        let (items, rep) = parse_content(b"1 0 0 rg ) 0 0 10 10 re f");
        assert_eq!(items.len(), 3);
        assert_eq!(rep.warnings.len(), 1);
    }

    #[test]
    fn matrices() {
        let m = Matrix::translate(10.0, 20.0).then(&Matrix([2.0, 0.0, 0.0, 2.0, 0.0, 0.0]));
        assert_eq!(m.apply(1.0, 1.0), (22.0, 42.0));
        assert_eq!(OPERATORS.len(), 73);
    }
}
