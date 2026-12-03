//! Chapters 6 and 7: cross-reference tables, cross-reference streams, and
//! the chain of sections that incremental updates leave behind.

use crate::filters::{decode_stream, FilterError};
use crate::indirect::{read_indirect_at, ReadError};
use crate::lexer::{is_whitespace, Lexer, Token};
use crate::object::{Dictionary, Object, ObjRef};
use crate::parser::{ParseError, Parser};
use crate::source::ByteSource;
use std::collections::{BTreeMap, HashSet};
use std::fmt;

/// Where an object lives, according to the cross-reference data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XrefEntry {
    /// `f`: not in use. `next` is the next free object number.
    Free { next: u32, generation: u16 },
    /// `n`: an ordinary indirect object at a byte offset.
    InUse { offset: u64, generation: u16 },
    /// Type 2 in an xref stream: object `index` inside object stream `stream`.
    Compressed { stream: u32, index: u32 },
}

/// How one section was stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionKind {
    Table,
    Stream,
}

/// One cross-reference section and its trailer.
#[derive(Debug, Clone)]
pub struct XrefSection {
    pub offset: u64,
    pub kind: SectionKind,
    pub entries: BTreeMap<u32, XrefEntry>,
    pub trailer: Dictionary,
}

/// All sections merged: the newest entry for each object number wins.
#[derive(Debug, Clone, Default)]
pub struct XrefTable {
    pub entries: BTreeMap<u32, XrefEntry>,
    /// The newest trailer (Size, Root, Info, ID, Encrypt).
    pub trailer: Dictionary,
    /// Sections from newest to oldest, for `pdfx xref` and Part IX.
    pub sections: Vec<XrefSection>,
}

#[derive(Debug)]
pub enum XrefError {
    Read(ReadError),
    Parse { at: u64, err: ParseError },
    Filter { at: u64, err: FilterError },
    Malformed { at: u64, why: String },
    Loop { at: u64 },
}

impl fmt::Display for XrefError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            XrefError::Read(e) => write!(f, "{e}"),
            XrefError::Parse { at, err } => write!(f, "xref at {at}: {err}"),
            XrefError::Filter { at, err } => write!(f, "xref stream at {at}: {err}"),
            XrefError::Malformed { at, why } => write!(f, "xref at {at}: {why}"),
            XrefError::Loop { at } => write!(f, "xref sections loop back to {at}"),
        }
    }
}

impl std::error::Error for XrefError {}

impl From<ReadError> for XrefError {
    fn from(e: ReadError) -> Self {
        XrefError::Read(e)
    }
}

fn bad(at: u64, why: impl Into<String>) -> XrefError {
    XrefError::Malformed { at, why: why.into() }
}

/// Read the section at `offset` (relative to the PDF data), whichever
/// form it takes: the keyword `xref` means a table, anything else should
/// be an indirect object holding an xref stream.
pub fn read_section(src: &dyn ByteSource, base: u64, offset: u64) -> Result<XrefSection, XrefError> {
    let head = src.read_vec(base + offset, 4).map_err(ReadError::Io)?;
    if head == b"xref" {
        read_table(src, base, offset)
    } else {
        read_stream_section(src, base, offset)
    }
}

// ------------------------------------------------------------------ tables

/// Parse `xref`, its subsections, and the trailer dictionary after them.
pub fn read_table(src: &dyn ByteSource, base: u64, offset: u64) -> Result<XrefSection, XrefError> {
    let remaining = src.len().saturating_sub(base + offset) as usize;
    let mut window = (16 * 1024usize).min(remaining.max(1));
    loop {
        let bytes = src.read_vec(base + offset, window.min(remaining)).map_err(ReadError::Io)?;
        match parse_table(&bytes, offset) {
            Err(XrefError::Parse { err: ParseError::UnexpectedEof, .. }) if window < remaining => window *= 2,
            other => return other,
        }
    }
}

fn parse_table(bytes: &[u8], offset: u64) -> Result<XrefSection, XrefError> {
    let eof = || XrefError::Parse { at: offset, err: ParseError::UnexpectedEof };
    let mut lx = Lexer::new(bytes);
    match lx.next_token() {
        Ok(Some(Token::Keyword(k))) if k == b"xref" => {}
        _ => return Err(bad(offset, "expected `xref`")),
    }
    let mut entries = BTreeMap::new();
    loop {
        lx.skip_whitespace();
        let save = lx.pos();
        match lx.next_token().map_err(|e| XrefError::Parse { at: offset, err: e.into() })? {
            Some(Token::Keyword(k)) if k == b"trailer" => break,
            Some(Token::Integer(first)) => {
                let count = match lx.next_token().map_err(|e| XrefError::Parse { at: offset, err: e.into() })? {
                    Some(Token::Integer(c)) if c >= 0 => c,
                    None => return Err(eof()),
                    _ => return Err(bad(offset + save as u64, "subsection header needs two integers")),
                };
                if first < 0 || first > u32::MAX as i64 {
                    return Err(bad(offset + save as u64, "bad first object number"));
                }
                // Entries start on the next line. Read them as fixed-size
                // records, but tolerate the common one-byte-short variant
                // (a single EOL byte) by parsing fields, not columns.
                for i in 0..count {
                    lx.skip_whitespace();
                    let at = lx.pos();
                    let entry = parse_entry(bytes, at).ok_or_else(|| {
                        if bytes.len() < at + 18 { eof() } else { bad(offset + at as u64, "bad xref entry") }
                    })?;
                    lx.set_pos(at + 18);
                    entries.insert((first + i) as u32, entry);
                }
            }
            None => return Err(eof()),
            Some(_) => return Err(bad(offset + save as u64, "expected a subsection or `trailer`")),
        }
    }
    let mut p = Parser::new(&bytes[lx.pos()..]);
    let trailer = match p.parse_object() {
        Ok(Object::Dictionary(d)) => d,
        Ok(_) => return Err(bad(offset, "trailer is not a dictionary")),
        Err(err) => return Err(XrefError::Parse { at: offset, err }),
    };
    Ok(XrefSection { offset, kind: SectionKind::Table, entries, trailer })
}

/// `nnnnnnnnnn ggggg n` — ten digits, space, five digits, space, type.
fn parse_entry(bytes: &[u8], at: usize) -> Option<XrefEntry> {
    let rec = bytes.get(at..at + 18)?;
    let digits = |r: &[u8]| -> Option<u64> {
        if r.iter().all(u8::is_ascii_digit) {
            std::str::from_utf8(r).ok()?.parse().ok()
        } else {
            None
        }
    };
    let num = digits(&rec[0..10])?;
    let generation = digits(&rec[11..16])?;
    if !is_whitespace(rec[10]) || !is_whitespace(rec[16]) || generation > u16::MAX as u64 {
        return None;
    }
    match rec[17] {
        b'n' => Some(XrefEntry::InUse { offset: num, generation: generation as u16 }),
        b'f' => Some(XrefEntry::Free { next: num.min(u32::MAX as u64) as u32, generation: generation as u16 }),
        _ => None,
    }
}

// ----------------------------------------------------------------- streams

fn read_stream_section(src: &dyn ByteSource, base: u64, offset: u64) -> Result<XrefSection, XrefError> {
    // Table 17 entries are direct, so no Length resolver is needed.
    let obj = read_indirect_at(src, base, offset, None)?;
    let Object::Stream(stream) = obj.object else {
        return Err(bad(offset, "startxref points at an object that is not a stream"));
    };
    if stream.dict.type_name().as_deref() != Some("XRef") {
        return Err(bad(offset, "stream is not /Type /XRef"));
    }
    let data = decode_stream(&stream).map_err(|err| XrefError::Filter { at: offset, err })?;
    let entries = parse_stream_entries(&stream.dict, &data, offset)?;
    Ok(XrefSection { offset, kind: SectionKind::Stream, entries, trailer: stream.dict })
}

fn int_array(d: &Dictionary, key: &str) -> Option<Vec<i64>> {
    match d.get(key)? {
        Object::Array(a) => a.iter().map(Object::as_i64).collect(),
        _ => None,
    }
}

/// Decode the binary rows of an xref stream (Table 18).
pub fn parse_stream_entries(dict: &Dictionary, data: &[u8], at: u64) -> Result<BTreeMap<u32, XrefEntry>, XrefError> {
    let w = int_array(dict, "W").ok_or_else(|| bad(at, "missing /W"))?;
    if w.len() != 3 || w.iter().any(|&x| !(0..=8).contains(&x)) {
        return Err(bad(at, "/W must be three widths from 0 to 8"));
    }
    let (w0, w1, w2) = (w[0] as usize, w[1] as usize, w[2] as usize);
    let row = w0 + w1 + w2;
    if row == 0 {
        return Err(bad(at, "/W widths add up to 0"));
    }
    let size = dict.get("Size").and_then(Object::as_i64).ok_or_else(|| bad(at, "missing /Size"))?;
    let index = int_array(dict, "Index").unwrap_or_else(|| vec![0, size]);
    if index.len() % 2 != 0 {
        return Err(bad(at, "/Index has an odd length"));
    }

    let field = |bytes: &[u8]| bytes.iter().fold(0u64, |acc, &b| (acc << 8) | b as u64);
    let mut entries = BTreeMap::new();
    let mut rows = data.chunks_exact(row);
    for pair in index.chunks(2) {
        let (first, count) = (pair[0], pair[1]);
        if first < 0 || count < 0 {
            return Err(bad(at, "negative /Index value"));
        }
        for i in 0..count {
            let Some(r) = rows.next() else {
                return Err(bad(at, "xref stream has fewer rows than /Index says"));
            };
            // A zero-width type field means type 1 (in use).
            let kind = if w0 == 0 { 1 } else { field(&r[..w0]) };
            let f2 = field(&r[w0..w0 + w1]);
            let f3 = field(&r[w0 + w1..]);
            let entry = match kind {
                0 => XrefEntry::Free { next: f2 as u32, generation: f3.min(u16::MAX as u64) as u16 },
                1 => XrefEntry::InUse { offset: f2, generation: f3.min(u16::MAX as u64) as u16 },
                2 => XrefEntry::Compressed { stream: f2 as u32, index: f3 as u32 },
                // Unknown types count as references to null, so we skip them.
                _ => continue,
            };
            entries.insert((first + i) as u32, entry);
        }
    }
    Ok(entries)
}

// ------------------------------------------------------------------- chain

/// Follow `startxref` and every `/Prev` (and `/XRefStm`) back to the
/// original section, then merge so that newer entries win.
pub fn load_chain(src: &dyn ByteSource, base: u64, startxref: u64) -> Result<XrefTable, XrefError> {
    let mut sections = Vec::new();
    let mut seen = HashSet::new();
    let mut next = Some(startxref);
    while let Some(offset) = next {
        if !seen.insert(offset) {
            return Err(XrefError::Loop { at: offset });
        }
        let mut section = read_section(src, base, offset)?;
        // A hybrid file's table may point at an xref stream holding the
        // compressed objects. The search order is this section's table, then
        // that stream, then /Prev, so the stream only fills gaps here and
        // still wins over the older section's free entries.
        if let Some(stm) = section.trailer.get("XRefStm").and_then(Object::as_i64) {
            if stm >= 0 && seen.insert(stm as u64) {
                let extra = read_section(src, base, stm as u64)?;
                for (k, v) in extra.entries {
                    section.entries.entry(k).or_insert(v);
                }
            }
        }
        next = section.trailer.get("Prev").and_then(Object::as_i64).filter(|&p| p >= 0).map(|p| p as u64);
        sections.push(section);
    }

    let mut table = XrefTable { trailer: sections[0].trailer.clone(), ..Default::default() };
    // Oldest first, so each newer section overwrites the older entries.
    for s in sections.iter().rev() {
        for (&num, &entry) in &s.entries {
            table.entries.insert(num, entry);
        }
    }
    // Object 0 is the head of the free list, never a real object.
    table.entries.remove(&0);
    // Entries numbered at or above /Size are ignored.
    if let Some(size) = table.trailer.get("Size").and_then(Object::as_i64) {
        table.entries.retain(|&n, _| (n as i64) < size);
    }
    table.sections = sections;
    Ok(table)
}

impl XrefTable {
    pub fn get(&self, r: ObjRef) -> Option<XrefEntry> {
        self.entries.get(&r.num).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_with_two_subsections() {
        let src = b"xref\n0 2\n0000000000 65535 f\r\n0000000017 00000 n\r\n5 1\n0000000123 00002 n\r\ntrailer\n<< /Size 6 /Root 1 0 R >>\n";
        let s = parse_table(src, 0).unwrap();
        assert_eq!(s.entries[&1], XrefEntry::InUse { offset: 17, generation: 0 });
        assert_eq!(s.entries[&5], XrefEntry::InUse { offset: 123, generation: 2 });
        assert_eq!(s.entries[&0], XrefEntry::Free { next: 0, generation: 65535 });
        assert_eq!(s.trailer.get("Size"), Some(&Object::Integer(6)));
    }

    #[test]
    fn stream_rows_with_default_type() {
        let mut d = Dictionary::new();
        use crate::object::Name;
        d.insert(Name::new("W"), Object::Array(vec![Object::Integer(0), Object::Integer(2), Object::Integer(1)]));
        d.insert(Name::new("Size"), Object::Integer(3));
        d.insert(Name::new("Index"), Object::Array(vec![Object::Integer(1), Object::Integer(2)]));
        let data = [0x01, 0x00, 0, 0x02, 0x00, 7];
        let e = parse_stream_entries(&d, &data, 0).unwrap();
        assert_eq!(e[&1], XrefEntry::InUse { offset: 256, generation: 0 });
        assert_eq!(e[&2], XrefEntry::InUse { offset: 512, generation: 7 });
    }

    #[test]
    fn bad_entry_is_rejected() {
        let src = b"xref\n0 1\n00000000x0 65535 f\r\ntrailer\n<< >>";
        assert!(matches!(parse_table(src, 0), Err(XrefError::Malformed { .. })));
    }

    #[test]
    fn hybrid_table_then_stream_then_prev() {
        // Section A (oldest, at 0): object 1 at 111, object 2 free (hidden).
        // Section B (newest): a table with object 1 at 222, and an
        // /XRefStm stream that lists object 1 at 999 and object 2 compressed.
        let mut f = Vec::new();
        f.extend_from_slice(b"xref\n0 3\n0000000000 65535 f\r\n0000000111 00000 n\r\n0000000000 65535 f\r\ntrailer\n<< /Size 3 >>\n");
        let stm = f.len();
        f.extend_from_slice(b"9 0 obj\n<< /Type /XRef /Size 3 /W [1 2 1] /Index [1 2] /Length 8 >>\nstream\n");
        f.extend_from_slice(&[1, 0x03, 0xe7, 0, 2, 0, 5, 0]);
        f.extend_from_slice(b"\nendstream\nendobj\n");
        let b = f.len();
        f.extend_from_slice(b"xref\n1 1\n0000000222 00000 n\r\ntrailer\n");
        f.extend_from_slice(format!("<< /Size 3 /Prev 0 /XRefStm {stm} >>\n").as_bytes());
        let src = crate::MemSource::new(f);
        let t = load_chain(&src, 0, b as u64).unwrap();
        assert_eq!(t.entries[&1], XrefEntry::InUse { offset: 222, generation: 0 });
        assert_eq!(t.entries[&2], XrefEntry::Compressed { stream: 5, index: 0 });
    }
}
