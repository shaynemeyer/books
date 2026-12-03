//! Chapter 4: PDF objects as a Rust enum.
//!
//! Everything is owned: no borrowed slices, no lifetimes. That costs some
//! copying, but it means an object can outlive the bytes it was read from,
//! can be changed, and can be written back out. Quire needs all three.

use std::fmt;

/// An object number and generation: the identity of an indirect object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjRef {
    pub num: u32,
    pub generation: u16,
}

impl ObjRef {
    pub fn new(num: u32, generation: u16) -> Self {
        Self { num, generation }
    }
}

impl fmt::Display for ObjRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} R", self.num, self.generation)
    }
}

/// A name, stored as decoded bytes without the slash.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Name(pub Vec<u8>);

impl Name {
    pub fn new(s: &str) -> Self {
        Name(s.as_bytes().to_vec())
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl PartialEq<&str> for Name {
    fn eq(&self, other: &&str) -> bool {
        self.0 == other.as_bytes()
    }
}

/// How a string was written in the file. Kept so a writer can reproduce it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StringFormat {
    Literal,
    Hex,
}

/// A string: just bytes. What they mean (text, a date, binary data)
/// depends on where the string is used.
#[derive(Debug, Clone, PartialEq)]
pub struct PdfString {
    pub bytes: Vec<u8>,
    pub format: StringFormat,
}

impl PdfString {
    pub fn literal(bytes: impl Into<Vec<u8>>) -> Self {
        Self { bytes: bytes.into(), format: StringFormat::Literal }
    }

    pub fn hex(bytes: impl Into<Vec<u8>>) -> Self {
        Self { bytes: bytes.into(), format: StringFormat::Hex }
    }
}

/// A dictionary. Entries keep their file order, which makes output stable
/// and diffs readable. Lookups are linear: real dictionaries are small.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Dictionary {
    entries: Vec<(Name, Object)>,
}

impl Dictionary {
    pub fn new() -> Self {
        Self::default()
    }

    /// Look up a key. A key whose value is `null` counts as absent.
    pub fn get(&self, key: &str) -> Option<&Object> {
        self.entries
            .iter()
            .find(|(k, _)| k.0 == key.as_bytes())
            .map(|(_, v)| v)
            .filter(|v| !matches!(v, Object::Null))
    }

    /// Look up a key mutably. A key whose value is `null` counts as absent.
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Object> {
        self.entries
            .iter_mut()
            .find(|(k, _)| k.0 == key.as_bytes())
            .map(|(_, v)| v)
            .filter(|v| !matches!(v, Object::Null))
    }

    /// Insert or replace. If the key exists, its position is kept.
    pub fn insert(&mut self, key: Name, value: Object) {
        match self.entries.iter_mut().find(|(k, _)| *k == key) {
            Some(slot) => slot.1 = value,
            None => self.entries.push((key, value)),
        }
    }

    /// Remove a key, keeping the order of the remaining entries.
    pub fn remove(&mut self, key: &str) -> Option<Object> {
        let pos = self.entries.iter().position(|(k, _)| k.0 == key.as_bytes())?;
        Some(self.entries.remove(pos).1)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&Name, &Object)> {
        self.entries.iter().map(|(k, v)| (k, v))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&Name, &mut Object)> {
        self.entries.iter_mut().map(|(k, v)| (&*k, v))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The `/Type` entry as text, if it is a name.
    pub fn type_name(&self) -> Option<String> {
        match self.get("Type") {
            Some(Object::Name(n)) => Some(String::from_utf8_lossy(&n.0).into_owned()),
            _ => None,
        }
    }
}

/// Where a stream's length came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthSource {
    /// `/Length` was a direct integer and the bytes after it were `endstream`.
    Direct,
    /// `/Length` was an indirect reference whose value the caller supplied.
    Resolved,
    /// `/Length` was missing, unresolvable or wrong, so we searched for
    /// `endstream` instead. Chapter 8 treats this as a repair.
    Searched,
}

/// A stream: a dictionary plus raw (still encoded) bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct Stream {
    pub dict: Dictionary,
    pub data: Vec<u8>,
    /// Offset of the first data byte, relative to the start of the PDF data.
    pub data_offset: u64,
    pub length_source: LengthSource,
}

impl Stream {
    pub fn new(mut dict: Dictionary, data: Vec<u8>) -> Self {
        dict.insert(Name::new("Length"), Object::Integer(data.len() as i64));
        Self { dict, data, data_offset: 0, length_source: LengthSource::Direct }
    }
}

/// Any PDF object.
#[derive(Debug, Clone, PartialEq)]
pub enum Object {
    Null,
    Boolean(bool),
    Integer(i64),
    Real(f64),
    String(PdfString),
    Name(Name),
    Array(Vec<Object>),
    Dictionary(Dictionary),
    Stream(Stream),
    Reference(ObjRef),
}

impl Object {
    /// Short type label, for messages and `pdfx`.
    pub fn kind(&self) -> &'static str {
        match self {
            Object::Null => "null",
            Object::Boolean(_) => "boolean",
            Object::Integer(_) => "integer",
            Object::Real(_) => "real",
            Object::String(_) => "string",
            Object::Name(_) => "name",
            Object::Array(_) => "array",
            Object::Dictionary(_) => "dictionary",
            Object::Stream(_) => "stream",
            Object::Reference(_) => "reference",
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Object::Integer(i) => Some(*i),
            _ => None,
        }
    }

    /// An integer or a real, as f64.
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Object::Integer(i) => Some(*i as f64),
            Object::Real(r) => Some(*r),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Object]> {
        match self {
            Object::Array(a) => Some(a),
            _ => None,
        }
    }

    pub fn as_reference(&self) -> Option<ObjRef> {
        match self {
            Object::Reference(r) => Some(*r),
            _ => None,
        }
    }

    pub fn as_name(&self) -> Option<&Name> {
        match self {
            Object::Name(n) => Some(n),
            _ => None,
        }
    }

    pub fn as_dict(&self) -> Option<&Dictionary> {
        match self {
            Object::Dictionary(d) => Some(d),
            Object::Stream(s) => Some(&s.dict),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------- writing
//
// Display writes PDF syntax. It is enough for `pdfx` and for round-trip
// tests; Part IX builds the full writer on top of it.

fn write_name(f: &mut fmt::Formatter<'_>, n: &Name) -> fmt::Result {
    f.write_str("/")?;
    for &b in &n.0 {
        // Regular printable characters other than '#' go out as is;
        // everything else is written as #xx.
        if (b'!'..=b'~').contains(&b) && b != b'#' && !crate::lexer::is_delimiter(b) {
            write!(f, "{}", b as char)?;
        } else {
            write!(f, "#{b:02X}")?;
        }
    }
    Ok(())
}

fn write_string(f: &mut fmt::Formatter<'_>, s: &PdfString) -> fmt::Result {
    match s.format {
        StringFormat::Hex => {
            f.write_str("<")?;
            for b in &s.bytes {
                write!(f, "{b:02x}")?;
            }
            f.write_str(">")
        }
        StringFormat::Literal => {
            f.write_str("(")?;
            for &b in &s.bytes {
                match b {
                    b'(' | b')' | b'\\' => write!(f, "\\{}", b as char)?,
                    b'\r' => f.write_str("\\r")?,
                    b'\n' => f.write_str("\\n")?,
                    0x20..=0x7E => write!(f, "{}", b as char)?,
                    _ => write!(f, "\\{b:03o}")?,
                }
            }
            f.write_str(")")
        }
    }
}

fn write_real(f: &mut fmt::Formatter<'_>, x: f64) -> fmt::Result {
    // At most six decimals, trailing zeros trimmed. PDF has no exponent
    // notation, and fixed-point output never produces one.
    let mut s = format!("{x:.6}");
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    if s == "-0" {
        s = "0".into();
    }
    // A whole number too big for an integer must keep its point, or it
    // reads back as an integer that does not fit (found by fuzzing).
    if !s.contains('.') && s.parse::<i64>().is_err() {
        s.push_str(".0");
    }
    f.write_str(&s)
}

impl fmt::Display for Object {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Object::Null => f.write_str("null"),
            Object::Boolean(b) => write!(f, "{b}"),
            Object::Integer(i) => write!(f, "{i}"),
            Object::Real(x) => write_real(f, *x),
            Object::String(s) => write_string(f, s),
            Object::Name(n) => write_name(f, n),
            Object::Reference(r) => write!(f, "{r}"),
            Object::Array(items) => {
                f.write_str("[")?;
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        f.write_str(" ")?;
                    }
                    write!(f, "{item}")?;
                }
                f.write_str("]")
            }
            Object::Dictionary(d) => write!(f, "{d}"),
            Object::Stream(s) => {
                write!(f, "{}\nstream\n", s.dict)?;
                write!(f, "… {} bytes …\nendstream", s.data.len())
            }
        }
    }
}

impl fmt::Display for Dictionary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<<")?;
        for (k, v) in &self.entries {
            f.write_str(" ")?;
            write_name(f, k)?;
            write!(f, " {v}")?;
        }
        f.write_str(" >>")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_entries_count_as_missing() {
        let mut d = Dictionary::new();
        d.insert(Name::new("A"), Object::Null);
        d.insert(Name::new("B"), Object::Integer(1));
        assert!(d.get("A").is_none());
        assert_eq!(d.get("B"), Some(&Object::Integer(1)));
    }

    #[test]
    fn writes_pdf_syntax() {
        let mut d = Dictionary::new();
        d.insert(Name::new("Type"), Object::Name(Name::new("Page")));
        d.insert(Name::new("Odd Name"), Object::Real(0.5));
        d.insert(
            Name::new("Kids"),
            Object::Array(vec![Object::Reference(ObjRef::new(4, 0)), Object::Real(-0.0)]),
        );
        d.insert(
            Name::new("T"),
            Object::String(PdfString { bytes: b"a(b)\n\xff".to_vec(), format: StringFormat::Literal }),
        );
        assert_eq!(
            Object::Dictionary(d).to_string(),
            "<< /Type /Page /Odd#20Name 0.5 /Kids [4 0 R 0] /T (a\\(b\\)\\n\\377) >>"
        );
    }
}
