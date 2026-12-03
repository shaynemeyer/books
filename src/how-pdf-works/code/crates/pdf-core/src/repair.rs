//! Chapter 8: rebuild a cross-reference table by scanning the file, for
//! when the real one is missing, unreadable or wrong.
//!
//! The scan looks for `N G obj` at the start of a line. When the same
//! object number appears more than once, the last one in the file wins,
//! because incremental updates append newer versions after older ones.

use crate::lexer::{is_regular, is_whitespace};
use crate::objstm::ObjStm;
use crate::object::{Dictionary, Name, Object, ObjRef};
use crate::parser::Parser;
use crate::source::ByteSource;
use crate::xref::{SectionKind, XrefEntry, XrefSection, XrefTable};
use std::collections::BTreeMap;
use std::io;

/// Parse an unsigned decimal at `i`; return the value and the next index.
fn digits(b: &[u8], mut i: usize) -> Option<(u64, usize)> {
    let start = i;
    while i < b.len() && b[i].is_ascii_digit() && i - start < 10 {
        i += 1;
    }
    if i == start {
        return None;
    }
    let v = std::str::from_utf8(&b[start..i]).ok()?.parse().ok()?;
    Some((v, i))
}

fn skip_ws(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && is_whitespace(b[i]) {
        i += 1;
    }
    i
}

/// If an object header `N G obj` starts at `i`, return (N, G).
pub(crate) fn header_at(b: &[u8], i: usize) -> Option<(u32, u16)> {
    let (n, j) = digits(b, i)?;
    let k = skip_ws(b, j);
    if k == j {
        return None;
    }
    let (g, l) = digits(b, k)?;
    let m = skip_ws(b, l);
    if m == l || b.get(m..m + 3)? != b"obj" {
        return None;
    }
    // `obj` must end there: `objx` is not the keyword.
    if b.get(m + 3).is_some_and(|&c| is_regular(c)) {
        return None;
    }
    if n == 0 || n > u32::MAX as u64 || g > u16::MAX as u64 {
        return None;
    }
    Some((n as u32, g as u16))
}

/// What the scan found and why it ran.
#[derive(Debug, Clone, Default)]
pub struct RepairReport {
    pub reason: String,
    pub objects_found: usize,
    pub trailers_found: usize,
    /// True when no trailer gave /Root and the catalog was found by /Type.
    pub root_guessed: bool,
}

/// Scan the whole PDF data (from `base` to the end) and build a table.
///
/// Pass 1 finds `N G obj` headers and `trailer` dictionaries at line starts.
/// Pass 2 opens what pass 1 found: a `/Type /XRef` stream's dictionary is a
/// trailer too, and the objects listed inside each `/Type /ObjStm` stream get
/// compressed entries, unless a direct copy of the same number was found.
pub fn reconstruct(src: &dyn ByteSource, base: u64, reason: &str) -> io::Result<(XrefTable, RepairReport)> {
    let bytes = src.read_vec(base, (src.len() - base) as usize)?;
    let mut entries: BTreeMap<u32, XrefEntry> = BTreeMap::new();
    // (position in the file, dictionary): merged in file order at the end.
    let mut trailers: Vec<(usize, Dictionary)> = Vec::new();
    let mut report = RepairReport { reason: reason.to_string(), ..Default::default() };

    // Pass 1.
    let mut i = 0;
    while i < bytes.len() {
        // A line starts after LF, or after a CR that is not part of CR LF.
        let line_start = i == 0 || bytes[i - 1] == b'\n' || (bytes[i - 1] == b'\r' && bytes[i] != b'\n');
        if line_start {
            let j = skip_ws(&bytes, i);
            if let Some((n, g)) = header_at(&bytes, j) {
                entries.insert(n, XrefEntry::InUse { offset: j as u64, generation: g });
            } else if bytes[j..].starts_with(b"trailer") {
                if let Ok(Object::Dictionary(d)) = Parser::new(&bytes[j + 7..]).parse_object() {
                    trailers.push((j, d));
                }
            }
        }
        i += 1;
    }

    // Pass 2.
    let mut compressed: Vec<(u32, XrefEntry)> = Vec::new();
    let mut catalogs: Vec<ObjRef> = Vec::new();
    for (&n, e) in &entries {
        let XrefEntry::InUse { offset, generation } = *e else { continue };
        let Ok(o) = crate::indirect::read_indirect_at(src, base, offset, None) else { continue };
        match &o.object {
            Object::Stream(s) if s.dict.type_name().as_deref() == Some("XRef") => {
                trailers.push((offset as usize, s.dict.clone()));
            }
            Object::Stream(s) if s.dict.type_name().as_deref() == Some("ObjStm") => {
                let Ok(objstm) = ObjStm::parse(s) else { continue };
                for (index, &(num, _)) in objstm.offsets.iter().enumerate() {
                    compressed.push((num, XrefEntry::Compressed { stream: n, index: index as u32 }));
                    if objstm.object(index, num).ok().and_then(|x| x.as_dict()?.type_name()).as_deref() == Some("Catalog") {
                        catalogs.push(ObjRef::new(num, 0));
                    }
                }
            }
            Object::Dictionary(d) if d.type_name().as_deref() == Some("Catalog") => {
                catalogs.push(ObjRef::new(n, generation));
            }
            _ => {}
        }
    }
    for (num, entry) in compressed {
        entries.entry(num).or_insert(entry);
    }
    report.objects_found = entries.len();

    // Merge every trailer in file order; later ones win, key by key.
    trailers.sort_by_key(|(at, _)| *at);
    report.trailers_found = trailers.len();
    let mut trailer = Dictionary::new();
    for (_, d) in trailers {
        for (k, v) in d.iter() {
            if !matches!(k.as_bytes(), b"Prev" | b"XRefStm" | b"Type" | b"W" | b"Index" | b"Length" | b"Filter" | b"DecodeParms" | b"DL") {
                trailer.insert(k.clone(), v.clone());
            }
        }
    }

    // The trailer's job in a repaired file is mostly to name the catalog.
    // Without one, use the highest-numbered object that says /Type /Catalog.
    if trailer.get("Root").is_none() {
        if let Some(&r) = catalogs.iter().max_by_key(|r| r.num) {
            trailer.insert(Name::new("Root"), Object::Reference(r));
            report.root_guessed = true;
        }
    }
    let size = entries.keys().next_back().map_or(1, |&n| n as i64 + 1);
    trailer.insert(Name::new("Size"), Object::Integer(size));

    let section = XrefSection { offset: 0, kind: SectionKind::Table, entries: entries.clone(), trailer: trailer.clone() };
    Ok((XrefTable { entries, trailer, sections: vec![section] }, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::MemSource;

    #[test]
    fn finds_headers_only_at_line_starts() {
        let pdf = b"%PDF-1.4\n1 0 obj\n<< /Type /Catalog >>\nendobj\n(2 0 obj inside a string)\n3 0 obj 5 endobj\n";
        let (t, r) = reconstruct(&MemSource::new(pdf.to_vec()), 0, "test").unwrap();
        assert_eq!(t.entries.keys().copied().collect::<Vec<_>>(), vec![1, 3]);
        assert!(r.root_guessed);
        assert_eq!(t.trailer.get("Root"), Some(&Object::Reference(ObjRef::new(1, 0))));
    }

    #[test]
    fn later_copy_wins() {
        let pdf = b"1 0 obj (old) endobj\n1 0 obj (new) endobj\ntrailer << /Root 1 0 R >>\n";
        let (t, r) = reconstruct(&MemSource::new(pdf.to_vec()), 0, "test").unwrap();
        assert_eq!(t.entries[&1], XrefEntry::InUse { offset: 21, generation: 0 });
        assert_eq!(r.trailers_found, 1);
        assert!(!r.root_guessed);
    }
}
