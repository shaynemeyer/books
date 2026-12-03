//! Chapters 27 and 28: serialising PDF objects, writing a complete file
//! (classic cross-reference tables, cross-reference streams and object
//! streams), and appending incremental saves.

use crate::document::{DocError, Document, Edit};
use crate::object::{Dictionary, Name, ObjRef, Object, PdfString, Stream, StringFormat};
use crate::text::Rect;
use crate::xref::{SectionKind, XrefEntry};
use flate2::write::ZlibEncoder;
use flate2::Compression;
use md5::{Digest, Md5};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fmt;
use std::io::{self, Write};

/// Maximum number of indirect objects packed into one `/Type /ObjStm` stream.
/// ISO 32000-2 §7.5.7 leaves the grouping to the writer; 100 matches common
/// PDF writers (qpdf, Ghostscript) and keeps random-access decode cost low.
pub const OBJSTM_MAX_OBJECTS: usize = 100;

/// Four high-bit bytes placed on the comment line after `%PDF-X.Y` so tools
/// recognise the file as binary (ISO 32000-2 §7.5.2).
const BINARY_MARKER: &[u8] = b"%\xE2\xE3\xCF\xD3\n";

#[derive(Debug)]
pub enum WriteError {
    Io(io::Error),
    Doc(DocError),
    NonFiniteReal(f64),
    /// The document is encrypted; pass `allow_decrypt: true` on full rewrite
    /// to write a decrypted copy, or use a full rewrite instead of incremental save.
    Encrypted,
    /// The document's cross-reference table had to be repaired, so there is no
    /// valid `/Prev` offset for an incremental save. Use a full rewrite instead.
    Repaired,
    /// The document has no base file on disk or in memory (created via
    /// `Document::new`). Use `write_to` instead of `save_incremental`.
    NoBaseFile,
    Malformed(String),
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WriteError::Io(e) => write!(f, "I/O error: {e}"),
            WriteError::Doc(e) => write!(f, "{e}"),
            WriteError::NonFiniteReal(x) => write!(f, "cannot write non-finite real number {x}"),
            WriteError::Encrypted => write!(f, "document is encrypted; cannot save without allow_decrypt on full rewrite"),
            WriteError::Repaired => write!(f, "repaired document cannot be saved incrementally; use a full rewrite"),
            WriteError::NoBaseFile => write!(f, "new document has no base file to append to; use write_to"),
            WriteError::Malformed(s) => write!(f, "{s}"),
        }
    }
}

impl std::error::Error for WriteError {}

impl From<io::Error> for WriteError {
    fn from(e: io::Error) -> Self {
        WriteError::Io(e)
    }
}

impl From<DocError> for WriteError {
    fn from(e: DocError) -> Self {
        WriteError::Doc(e)
    }
}

/// Options for writing a complete PDF file (Chapter 27).
#[derive(Debug, Clone)]
pub struct WriteOptions {
    /// Override the `%PDF-X.Y` header version. `None` keeps the document's
    /// effective version (bumping to `"1.5"` if xref/object streams are enabled
    /// on an older version).
    pub version: Option<String>,
    /// Write a PDF 1.5+ cross-reference stream (`/Type /XRef`) instead of a
    /// classic `xref` table and `trailer`.
    pub use_xref_stream: bool,
    /// Pack eligible non-stream generation-0 objects into `/Type /ObjStm`
    /// object streams. Implies `use_xref_stream = true`.
    pub use_object_streams: bool,
    /// Flate-compress uncompressed streams when compression makes them smaller.
    pub compress_streams: bool,
    /// Drop objects unreachable from `/Root` and `/Info` and compact object
    /// numbers into `1..=N`.
    pub garbage_collect: bool,
    /// Permit writing a decrypted copy of an encrypted document (drops `/Encrypt`).
    pub allow_decrypt: bool,
    /// Fixed 16-byte revision ID for reproducible output in tests and fixtures.
    pub deterministic_id: Option<[u8; 16]>,
}

impl Default for WriteOptions {
    fn default() -> Self {
        Self {
            version: None,
            use_xref_stream: false,
            use_object_streams: false,
            compress_streams: true,
            garbage_collect: false,
            allow_decrypt: false,
            deterministic_id: None,
        }
    }
}

/// Options for appending an incremental update (Chapter 28).
#[derive(Debug, Clone)]
pub struct IncrementalOptions {
    /// Flate-compress newly written or replaced uncompressed streams when smaller.
    pub compress_streams: bool,
    /// Fixed 16-byte revision ID (`ID[1]`) for reproducible output in tests.
    pub deterministic_id: Option<[u8; 16]>,
}

impl Default for IncrementalOptions {
    fn default() -> Self {
        Self { compress_streams: true, deterministic_id: None }
    }
}

/// Summary returned after writing a full file or an incremental update.
#[derive(Debug, Clone)]
pub struct WriteReport {
    pub bytes_written: u64,
    pub objects_written: usize,
    pub object_streams: usize,
    pub compressed_objects: usize,
    pub xref_offset: u64,
    pub section_kind: SectionKind,
}

// ------------------------------------------------------- byte-counting sink

struct CountingWriter<W> {
    inner: W,
    count: u64,
}

impl<W: Write> CountingWriter<W> {
    fn new(inner: W) -> Self {
        Self { inner, count: 0 }
    }

    fn pos(&self) -> u64 {
        self.count
    }
}

impl<W: Write> Write for CountingWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.inner.write(buf)?;
        self.count += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

// --------------------------------------------------- binary-safe serialiser

/// Serialise any PDF object to `out` in valid PDF syntax.
///
/// Unlike `Object::fmt`, this writes exact binary stream bytes and guarantees
/// that every stream dictionary has a direct integer `/Length` matching its
/// payload.
pub fn write_object(obj: &Object, out: &mut impl Write) -> Result<(), WriteError> {
    match obj {
        Object::Null => out.write_all(b"null")?,
        Object::Boolean(true) => out.write_all(b"true")?,
        Object::Boolean(false) => out.write_all(b"false")?,
        Object::Integer(i) => write!(out, "{i}")?,
        Object::Real(x) => write_real(out, *x)?,
        Object::String(s) => write_string(out, s)?,
        Object::Name(n) => write_name(out, n)?,
        Object::Reference(r) => write!(out, "{} {} R", r.num, r.generation)?,
        Object::Array(items) => {
            out.write_all(b"[")?;
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.write_all(b" ")?;
                }
                write_object(item, out)?;
            }
            out.write_all(b"]")?;
        }
        Object::Dictionary(d) => write_dict(d, out)?,
        Object::Stream(s) => write_stream(s, out)?,
    }
    Ok(())
}

pub fn write_dict(d: &Dictionary, out: &mut impl Write) -> Result<(), WriteError> {
    out.write_all(b"<<")?;
    for (k, v) in d.iter() {
        out.write_all(b" ")?;
        write_name(out, k)?;
        out.write_all(b" ")?;
        write_object(v, out)?;
    }
    out.write_all(b" >>")?;
    Ok(())
}

fn write_stream(s: &Stream, out: &mut impl Write) -> Result<(), WriteError> {
    let mut dict = s.dict.clone();
    dict.insert(Name::new("Length"), Object::Integer(s.data.len() as i64));
    write_dict(&dict, out)?;
    out.write_all(b"\nstream\n")?;
    out.write_all(&s.data)?;
    out.write_all(b"\nendstream")?;
    Ok(())
}

fn write_name(out: &mut impl Write, n: &Name) -> io::Result<()> {
    out.write_all(b"/")?;
    for &b in &n.0 {
        if (b'!'..=b'~').contains(&b) && b != b'#' && !crate::lexer::is_delimiter(b) {
            out.write_all(&[b])?;
        } else {
            write!(out, "#{b:02X}")?;
        }
    }
    Ok(())
}

fn write_string(out: &mut impl Write, s: &PdfString) -> io::Result<()> {
    match s.format {
        StringFormat::Hex => {
            out.write_all(b"<")?;
            for &b in &s.bytes {
                write!(out, "{b:02x}")?;
            }
            out.write_all(b">")
        }
        StringFormat::Literal => {
            out.write_all(b"(")?;
            for &b in &s.bytes {
                match b {
                    b'(' | b')' | b'\\' => {
                        out.write_all(b"\\")?;
                        out.write_all(&[b])?;
                    }
                    b'\r' => out.write_all(b"\\r")?,
                    b'\n' => out.write_all(b"\\n")?,
                    0x20..=0x7E => out.write_all(&[b])?,
                    _ => write!(out, "\\{b:03o}")?,
                }
            }
            out.write_all(b")")
        }
    }
}

fn write_real(out: &mut impl Write, x: f64) -> Result<(), WriteError> {
    if !x.is_finite() {
        return Err(WriteError::NonFiniteReal(x));
    }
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
    if !s.contains('.') && s.parse::<i64>().is_err() {
        s.push_str(".0");
    }
    out.write_all(s.as_bytes())?;
    Ok(())
}

fn write_indirect(id: ObjRef, obj: &Object, out: &mut impl Write) -> Result<(), WriteError> {
    writeln!(out, "{} {} obj", id.num, id.generation)?;
    write_object(obj, out)?;
    out.write_all(b"\nendobj\n")?;
    Ok(())
}

// ------------------------------------------------------ stream compression

/// Compress `data` with zlib/Flate (`/Filter /FlateDecode`, ISO 32000-2 §7.4.4).
pub fn flate_encode(data: &[u8]) -> io::Result<Vec<u8>> {
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
    enc.write_all(data)?;
    enc.finish()
}

/// Compress an unfiltered stream in place if Flate reduces its byte length.
/// Returns `true` when the stream was compressed.
pub fn compress_stream(stream: &mut Stream) -> bool {
    if stream.dict.get("Filter").is_some() || stream.data.len() < 32 {
        return false;
    }
    let Ok(encoded) = flate_encode(&stream.data) else {
        return false;
    };
    if encoded.len() < stream.data.len() {
        stream.data = encoded;
        stream.dict.insert(Name::new("Filter"), Object::Name(Name::new("FlateDecode")));
        stream.dict.insert(Name::new("Length"), Object::Integer(stream.data.len() as i64));
        true
    } else {
        false
    }
}

// -------------------------------------------------- reachability & compact

fn collect_refs(obj: &Object, out: &mut Vec<ObjRef>) {
    match obj {
        Object::Reference(r) => out.push(*r),
        Object::Array(items) => {
            for it in items {
                collect_refs(it, out);
            }
        }
        Object::Dictionary(d) => {
            for (_, v) in d.iter() {
                collect_refs(v, out);
            }
        }
        Object::Stream(s) => {
            for (_, v) in s.dict.iter() {
                collect_refs(v, out);
            }
        }
        _ => {}
    }
}

fn remap_refs(obj: &mut Object, map: &HashMap<ObjRef, ObjRef>) {
    match obj {
        Object::Reference(r) => {
            if let Some(&new_ref) = map.get(r) {
                *r = new_ref;
            }
        }
        Object::Array(items) => {
            for it in items {
                remap_refs(it, map);
            }
        }
        Object::Dictionary(d) => {
            for (_, v) in d.iter_mut() {
                remap_refs(v, map);
            }
        }
        Object::Stream(s) => {
            for (_, v) in s.dict.iter_mut() {
                remap_refs(v, map);
            }
        }
        _ => {}
    }
}

/// Keep only objects reachable from `/Root` and `/Info` and renumber them
/// densely as `1 0 R ..= N 0 R`.
fn garbage_collect(
    objects: BTreeMap<ObjRef, Object>,
    trailer: &mut Dictionary,
) -> BTreeMap<ObjRef, Object> {
    let mut queue = VecDeque::new();
    for key in ["Root", "Info"] {
        if let Some(Object::Reference(r)) = trailer.get(key) {
            queue.push_back(*r);
        }
    }
    let mut reachable: BTreeMap<ObjRef, ()> = BTreeMap::new();
    while let Some(r) = queue.pop_front() {
        if reachable.contains_key(&r) {
            continue;
        }
        let Some(obj) = objects.get(&r) else {
            continue;
        };
        reachable.insert(r, ());
        let mut refs = Vec::new();
        collect_refs(obj, &mut refs);
        for next in refs {
            if !reachable.contains_key(&next) {
                queue.push_back(next);
            }
        }
    }

    // Assign compact object numbers in ascending order of the originals.
    let mut remap: HashMap<ObjRef, ObjRef> = HashMap::with_capacity(reachable.len());
    for (idx, old) in reachable.keys().enumerate() {
        remap.insert(*old, ObjRef::new((idx + 1) as u32, 0));
    }

    let mut out = BTreeMap::new();
    for (old, new_id) in &remap {
        if let Some(mut obj) = objects.get(old).cloned() {
            remap_refs(&mut obj, &remap);
            out.insert(*new_id, obj);
        }
    }
    for key in ["Root", "Info"] {
        if let Some(Object::Reference(r)) = trailer.get_mut(key) {
            if let Some(&new_ref) = remap.get(r) {
                *r = new_ref;
            }
        }
    }
    out
}

// -------------------------------------------------- trailer & file /ID

fn existing_id0(trailer: &Dictionary) -> Option<Vec<u8>> {
    match trailer.get("ID") {
        Some(Object::Array(a)) => match a.first() {
            Some(Object::String(s)) if !s.bytes.is_empty() => Some(s.bytes.clone()),
            _ => None,
        },
        _ => None,
    }
}

fn compute_id_pair(
    trailer: &Dictionary,
    deterministic: Option<[u8; 16]>,
    salt_objects: usize,
    salt_bytes: u64,
) -> Object {
    let new_id: Vec<u8> = match deterministic {
        Some(fixed) => fixed.to_vec(),
        None => {
            let mut h = Md5::new();
            h.update(b"pdf-core-id-v1");
            h.update((salt_objects as u64).to_be_bytes());
            h.update(salt_bytes.to_be_bytes());
            if let Some(r) = trailer.get("Root") {
                h.update(r.to_string().as_bytes());
            }
            if let Some(i) = trailer.get("Info") {
                h.update(i.to_string().as_bytes());
            }
            if let Some(Object::Array(a)) = trailer.get("ID") {
                for item in a {
                    if let Object::String(s) = item {
                        h.update(&s.bytes);
                    }
                }
            }
            h.finalize().to_vec()
        }
    };
    let id0 = existing_id0(trailer).unwrap_or_else(|| new_id.clone());
    Object::Array(vec![
        Object::String(PdfString::hex(id0)),
        Object::String(PdfString::hex(new_id)),
    ])
}

/// Build a clean trailer dictionary keeping only the standard document-level
/// entries (never stale `/Size`, `/Prev`, `/XRefStm`, `/W`, `/Index`, `/Type`,
/// `/Filter`, `/DecodeParms`, `/Length`).
fn clean_trailer(src: &Dictionary, drop_encrypt: bool) -> Dictionary {
    let mut out = Dictionary::new();
    for key in ["Root", "Info", "ID"] {
        if let Some(v) = src.get(key) {
            out.insert(Name::new(key), v.clone());
        }
    }
    if !drop_encrypt {
        if let Some(v) = src.get("Encrypt") {
            out.insert(Name::new("Encrypt"), v.clone());
        }
    }
    out
}

// ---------------------------------------- xref table & xref stream writers

/// Split a sorted entry map into contiguous `(first_num, entries)` subsections.
fn contiguous_subsections(entries: &BTreeMap<u32, XrefEntry>) -> Vec<(u32, Vec<XrefEntry>)> {
    let mut subs: Vec<(u32, Vec<XrefEntry>)> = Vec::new();
    for (&num, &entry) in entries {
        if let Some((start, list)) = subs.last_mut() {
            if *start + list.len() as u32 == num {
                list.push(entry);
                continue;
            }
        }
        subs.push((num, vec![entry]));
    }
    subs
}

/// Link every free entry in `entries` into a valid circular free list starting
/// at object 0 (ISO 32000-2 §7.5.4).
fn link_free_list(entries: &mut BTreeMap<u32, XrefEntry>, include_head: bool) {
    let free_nums: Vec<u32> = entries
        .iter()
        .filter_map(|(&n, e)| if n > 0 && matches!(e, XrefEntry::Free { .. }) { Some(n) } else { None })
        .collect();
    if free_nums.is_empty() && !include_head {
        return;
    }
    let first = free_nums.first().copied().unwrap_or(0);
    entries.insert(0, XrefEntry::Free { next: first, generation: 65535 });
    for (i, &num) in free_nums.iter().enumerate() {
        let next = free_nums.get(i + 1).copied().unwrap_or(0);
        if let Some(XrefEntry::Free { generation, .. }) = entries.get(&num).copied() {
            entries.insert(num, XrefEntry::Free { next, generation });
        }
    }
}

fn write_xref_table<W: Write>(
    entries: &BTreeMap<u32, XrefEntry>,
    trailer: &Dictionary,
    out: &mut CountingWriter<W>,
) -> Result<u64, WriteError> {
    let xref_offset = out.pos();
    out.write_all(b"xref\n")?;
    for (start, list) in contiguous_subsections(entries) {
        writeln!(out, "{start} {}", list.len())?;
        for entry in list {
            match entry {
                XrefEntry::Free { next, generation } => {
                    write!(out, "{next:010} {generation:05} f\r\n")?;
                }
                XrefEntry::InUse { offset, generation } => {
                    write!(out, "{offset:010} {generation:05} n\r\n")?;
                }
                XrefEntry::Compressed { .. } => {
                    return Err(WriteError::Malformed(
                        "compressed entry cannot be written in a classic xref table".into(),
                    ));
                }
            }
        }
    }
    out.write_all(b"trailer\n")?;
    write_dict(trailer, out)?;
    out.write_all(b"\n")?;
    Ok(xref_offset)
}

fn min_bytes(max_val: u64) -> usize {
    if max_val <= 0xFF {
        1
    } else if max_val <= 0xFFFF {
        2
    } else if max_val <= 0xFF_FFFF {
        3
    } else if max_val <= 0xFFFF_FFFF {
        4
    } else {
        8
    }
}

fn push_be(buf: &mut Vec<u8>, value: u64, width: usize) {
    let bytes = value.to_be_bytes();
    buf.extend_from_slice(&bytes[8 - width..]);
}

/// Write a PDF 1.5+ cross-reference stream (`/Type /XRef`, ISO 32000-2 §7.5.8).
/// The xref stream itself is assigned object number `xref_num` and recorded in
/// its own entries.
fn write_xref_stream<W: Write>(
    xref_num: u32,
    mut entries: BTreeMap<u32, XrefEntry>,
    mut trailer: Dictionary,
    compress: bool,
    out: &mut CountingWriter<W>,
    base_offset: u64,
) -> Result<u64, WriteError> {
    let xref_offset = out.pos() - base_offset;
    entries.insert(xref_num, XrefEntry::InUse { offset: xref_offset, generation: 0 });

    let mut max_f2: u64 = 0;
    let mut max_f3: u64 = 0;
    for entry in entries.values() {
        match *entry {
            XrefEntry::Free { next, generation } => {
                max_f2 = max_f2.max(next as u64);
                max_f3 = max_f3.max(generation as u64);
            }
            XrefEntry::InUse { offset, generation } => {
                max_f2 = max_f2.max(offset);
                max_f3 = max_f3.max(generation as u64);
            }
            XrefEntry::Compressed { stream, index } => {
                max_f2 = max_f2.max(stream as u64);
                max_f3 = max_f3.max(index as u64);
            }
        }
    }
    let w1 = 1usize;
    let w2 = min_bytes(max_f2);
    let w3 = min_bytes(max_f3);

    let subs = contiguous_subsections(&entries);
    let mut index_arr = Vec::with_capacity(subs.len() * 2);
    let mut raw = Vec::with_capacity(entries.len() * (w1 + w2 + w3));
    for (start, list) in subs {
        index_arr.push(Object::Integer(start as i64));
        index_arr.push(Object::Integer(list.len() as i64));
        for entry in list {
            match entry {
                XrefEntry::Free { next, generation } => {
                    push_be(&mut raw, 0, w1);
                    push_be(&mut raw, next as u64, w2);
                    push_be(&mut raw, generation as u64, w3);
                }
                XrefEntry::InUse { offset, generation } => {
                    push_be(&mut raw, 1, w1);
                    push_be(&mut raw, offset, w2);
                    push_be(&mut raw, generation as u64, w3);
                }
                XrefEntry::Compressed { stream, index } => {
                    push_be(&mut raw, 2, w1);
                    push_be(&mut raw, stream as u64, w2);
                    push_be(&mut raw, index as u64, w3);
                }
            }
        }
    }

    trailer.insert(Name::new("Type"), Object::Name(Name::new("XRef")));
    trailer.insert(
        Name::new("W"),
        Object::Array(vec![
            Object::Integer(w1 as i64),
            Object::Integer(w2 as i64),
            Object::Integer(w3 as i64),
        ]),
    );
    trailer.insert(Name::new("Index"), Object::Array(index_arr));

    let mut stm = Stream::new(trailer, raw);
    if compress {
        compress_stream(&mut stm);
    }
    write_indirect(ObjRef::new(xref_num, 0), &Object::Stream(stm), out)?;
    Ok(xref_offset)
}

fn write_eof<W: Write>(xref_offset: u64, out: &mut CountingWriter<W>) -> io::Result<()> {
    write!(out, "startxref\n{xref_offset}\n%%EOF\n")
}

// --------------------------------------------------- object stream packing

/// Build one `/Type /ObjStm` stream holding `(obj_num, Object)` pairs
/// (ISO 32000-2 §7.5.7).
fn build_object_stream(batch: &[(u32, &Object)], compress: bool) -> Result<Stream, WriteError> {
    let mut header = Vec::new();
    let mut body = Vec::new();
    for &(num, obj) in batch {
        let off = body.len();
        write!(header, "{num} {off} ")?;
        write_object(obj, &mut body)?;
        body.push(b'\n');
    }
    let first = header.len();
    let mut payload = header;
    payload.extend_from_slice(&body);

    let mut dict = Dictionary::new();
    dict.insert(Name::new("Type"), Object::Name(Name::new("ObjStm")));
    dict.insert(Name::new("N"), Object::Integer(batch.len() as i64));
    dict.insert(Name::new("First"), Object::Integer(first as i64));

    let mut stm = Stream::new(dict, payload);
    if compress {
        compress_stream(&mut stm);
    }
    Ok(stm)
}

fn parse_version(v: &str) -> (u32, u32) {
    let mut it = v.split('.').map(|x| x.parse().unwrap_or(0));
    (it.next().unwrap_or(1), it.next().unwrap_or(7))
}

// --------------------------------------------------------- Document writer

impl Document {
    /// Chapter 27: write the entire document (original objects plus any
    /// in-memory edits) as a fresh PDF file to `out`.
    pub fn write_to<W: Write>(
        &self,
        out: &mut W,
        opts: &WriteOptions,
    ) -> Result<WriteReport, WriteError> {
        if self.security.is_some() && !opts.allow_decrypt {
            return Err(WriteError::Encrypted);
        }
        if self.root_ref().is_none() {
            return Err(WriteError::Malformed("trailer has no /Root reference".into()));
        }

        let use_xref_stream = opts.use_xref_stream || opts.use_object_streams;

        // Materialise every live object (skipping old /XRef and /ObjStm wrapper
        // streams because we generate fresh cross-reference and object streams).
        let mut objects: BTreeMap<ObjRef, Object> = BTreeMap::new();
        for id in self.live_object_ids() {
            let obj = self.get(id)?;
            if matches!(obj, Object::Null) && !self.edits.contains_key(&id.num) {
                continue;
            }
            if let Object::Stream(s) = &obj {
                let kind = s.dict.type_name();
                if matches!(kind.as_deref(), Some("XRef") | Some("ObjStm")) {
                    continue;
                }
            }
            objects.insert(id, obj);
        }

        let mut trailer = clean_trailer(self.trailer(), self.security.is_some());
        if opts.garbage_collect {
            objects = garbage_collect(objects, &mut trailer);
        }

        // Compress unfiltered streams if requested.
        if opts.compress_streams {
            for obj in objects.values_mut() {
                if let Object::Stream(s) = obj {
                    compress_stream(s);
                }
            }
        }

        // Header version: at least 1.5 when writing xref or object streams.
        let mut version = opts.version.clone().unwrap_or_else(|| self.effective_version());
        if use_xref_stream && parse_version(&version) < (1, 5) {
            version = "1.5".into();
        }

        let mut sink = CountingWriter::new(out);
        writeln!(sink, "%PDF-{version}")?;
        sink.write_all(BINARY_MARKER)?;

        let mut xref_entries: BTreeMap<u32, XrefEntry> = BTreeMap::new();
        let mut object_streams = 0usize;
        let mut compressed_objects = 0usize;
        let objects_written = objects.len();

        let mut next_num = objects.keys().map(|r| r.num).max().unwrap_or(0) + 1;

        if opts.use_object_streams {
            // Partition: streams and non-gen-0 objects must stay top-level;
            // non-stream gen-0 objects can be packed into /ObjStm streams.
            let mut packable: Vec<(u32, &Object)> = Vec::new();
            for (&id, obj) in &objects {
                if id.generation == 0 && !matches!(obj, Object::Stream(_)) {
                    packable.push((id.num, obj));
                } else {
                    let off = sink.pos();
                    write_indirect(id, obj, &mut sink)?;
                    xref_entries.insert(id.num, XrefEntry::InUse { offset: off, generation: id.generation });
                }
            }
            for chunk in packable.chunks(OBJSTM_MAX_OBJECTS) {
                let stm_num = next_num;
                next_num += 1;
                let stm = build_object_stream(chunk, opts.compress_streams)?;
                let off = sink.pos();
                write_indirect(ObjRef::new(stm_num, 0), &Object::Stream(stm), &mut sink)?;
                xref_entries.insert(stm_num, XrefEntry::InUse { offset: off, generation: 0 });
                for (index, &(obj_num, _)) in chunk.iter().enumerate() {
                    xref_entries.insert(obj_num, XrefEntry::Compressed { stream: stm_num, index: index as u32 });
                }
                object_streams += 1;
                compressed_objects += chunk.len();
            }
        } else {
            for (&id, obj) in &objects {
                let off = sink.pos();
                write_indirect(id, obj, &mut sink)?;
                xref_entries.insert(id.num, XrefEntry::InUse { offset: off, generation: id.generation });
            }
        }

        let id_pair = compute_id_pair(&trailer, opts.deterministic_id, objects_written, sink.pos());
        trailer.insert(Name::new("ID"), id_pair);

        let (xref_offset, section_kind) = if use_xref_stream {
            let xref_num = next_num;
            let size = xref_num + 1;
            trailer.insert(Name::new("Size"), Object::Integer(size as i64));
            let off = write_xref_stream(xref_num, xref_entries, trailer, opts.compress_streams, &mut sink, 0)?;
            (off, SectionKind::Stream)
        } else {
            let size = next_num;
            trailer.insert(Name::new("Size"), Object::Integer(size as i64));
            // Fill gaps with free entries if keeping sparse numbers, and link object 0.
            for n in 1..size {
                xref_entries.entry(n).or_insert(XrefEntry::Free { next: 0, generation: 65535 });
            }
            link_free_list(&mut xref_entries, true);
            let off = write_xref_table(&xref_entries, &trailer, &mut sink)?;
            (off, SectionKind::Table)
        };

        write_eof(xref_offset, &mut sink)?;
        sink.flush()?;

        Ok(WriteReport {
            bytes_written: sink.pos(),
            objects_written,
            object_streams,
            compressed_objects,
            xref_offset,
            section_kind,
        })
    }

    /// Convenience wrapper around `write_to` that returns the PDF bytes in memory.
    pub fn to_bytes(&self, opts: &WriteOptions) -> Result<Vec<u8>, WriteError> {
        let mut buf = Vec::new();
        self.write_to(&mut buf, opts)?;
        Ok(buf)
    }

    /// Chapter 28: append only the in-memory edits as an incremental update
    /// after a verbatim copy of the original bytes (ISO 32000-2 §7.5.6).
    ///
    /// Preserves every earlier byte untouched (including signed byte ranges)
    /// and matches the document's existing cross-reference format (table after
    /// table, stream after stream).
    pub fn save_incremental<W: Write>(
        &self,
        out: &mut W,
        opts: &IncrementalOptions,
    ) -> Result<WriteReport, WriteError> {
        if self.security.is_some() {
            return Err(WriteError::Encrypted);
        }
        if self.repaired.is_some() {
            return Err(WriteError::Repaired);
        }
        let Some(prev_section) = self.xref.sections.first() else {
            return Err(WriteError::NoBaseFile);
        };
        if self.root_ref().is_none() {
            return Err(WriteError::Malformed("trailer has no /Root reference".into()));
        }

        let mut sink = CountingWriter::new(out);

        // 1. Copy every original byte verbatim.
        let orig_len = self.source().len();
        let mut pos = 0u64;
        let mut buf = [0u8; 64 * 1024];
        let mut last_byte = b'\n';
        while pos < orig_len {
            let want = ((orig_len - pos) as usize).min(buf.len());
            let n = self.source().read_at(pos, &mut buf[..want])?;
            if n == 0 {
                break;
            }
            sink.write_all(&buf[..n])?;
            last_byte = buf[n - 1];
            pos += n as u64;
        }
        if last_byte != b'\n' && last_byte != b'\r' {
            sink.write_all(b"\n")?;
        }

        // 2. Append every added or modified object; collect freed entries.
        let mut xref_entries: BTreeMap<u32, XrefEntry> = BTreeMap::new();
        let mut objects_written = 0usize;
        let mut max_num = self
            .trailer()
            .get("Size")
            .and_then(Object::as_i64)
            .and_then(|s| u32::try_from(s).ok())
            .unwrap_or(1)
            .saturating_sub(1);
        max_num = max_num.max(self.xref.entries.keys().copied().max().unwrap_or(0));

        for (&num, edit) in &self.edits {
            if num == 0 {
                continue;
            }
            max_num = max_num.max(num);
            match edit {
                Edit::Put { generation, object } => {
                    let mut owned;
                    let to_write = if opts.compress_streams {
                        if let Object::Stream(s) = object {
                            owned = s.clone();
                            compress_stream(&mut owned);
                            Object::Stream(owned)
                        } else {
                            object.clone()
                        }
                    } else {
                        object.clone()
                    };
                    let off = sink.pos() - self.base;
                    write_indirect(ObjRef::new(num, *generation), &to_write, &mut sink)?;
                    xref_entries.insert(num, XrefEntry::InUse { offset: off, generation: *generation });
                    objects_written += 1;
                }
                Edit::Free { generation } => {
                    xref_entries.insert(num, XrefEntry::Free { next: 0, generation: *generation });
                }
            }
        }

        // 3. Build the incremental trailer chaining /Prev to the previous section.
        let mut trailer = clean_trailer(self.trailer(), false);
        trailer.insert(Name::new("Prev"), Object::Integer(prev_section.offset as i64));
        let id_pair = compute_id_pair(&trailer, opts.deterministic_id, objects_written, sink.pos());
        trailer.insert(Name::new("ID"), id_pair);

        // 4. Match the previous section's kind (ISO 32000-2 §7.5.8.1).
        let (xref_offset, section_kind) = match prev_section.kind {
            SectionKind::Table => {
                let size = max_num + 1;
                trailer.insert(Name::new("Size"), Object::Integer(size as i64));
                link_free_list(&mut xref_entries, false);
                let off = write_xref_table(&xref_entries, &trailer, &mut sink)? - self.base;
                (off, SectionKind::Table)
            }
            SectionKind::Stream => {
                let xref_num = max_num + 1;
                let size = xref_num + 1;
                trailer.insert(Name::new("Size"), Object::Integer(size as i64));
                let off = write_xref_stream(
                    xref_num,
                    xref_entries,
                    trailer,
                    opts.compress_streams,
                    &mut sink,
                    self.base,
                )?;
                (off, SectionKind::Stream)
            }
        };

        write_eof(xref_offset, &mut sink)?;
        sink.flush()?;

        Ok(WriteReport {
            bytes_written: sink.pos(),
            objects_written,
            object_streams: 0,
            compressed_objects: 0,
            xref_offset,
            section_kind,
        })
    }

    /// Convenience wrapper around `save_incremental` that returns bytes in memory.
    pub fn save_incremental_bytes(&self, opts: &IncrementalOptions) -> Result<Vec<u8>, WriteError> {
        let mut buf = Vec::new();
        self.save_incremental(&mut buf, opts)?;
        Ok(buf)
    }
}

// ------------------------------------------- building a document from scratch

/// A tiny content-stream builder used in Chapter 27 to construct a PDF 2.0
/// page from scratch without any external PDF library.
#[derive(Debug, Default, Clone)]
pub struct ContentBuilder {
    buf: Vec<u8>,
}

impl ContentBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_fill_rgb(&mut self, r: f64, g: f64, b: f64) -> &mut Self {
        let _ = writeln!(self.buf, "{r:.4} {g:.4} {b:.4} rg");
        self
    }

    pub fn set_stroke_rgb(&mut self, r: f64, g: f64, b: f64) -> &mut Self {
        let _ = writeln!(self.buf, "{r:.4} {g:.4} {b:.4} RG");
        self
    }

    pub fn set_line_width(&mut self, w: f64) -> &mut Self {
        let _ = writeln!(self.buf, "{w:.4} w");
        self
    }

    pub fn rect_fill(&mut self, x: f64, y: f64, w: f64, h: f64) -> &mut Self {
        let _ = writeln!(self.buf, "{x:.2} {y:.2} {w:.2} {h:.2} re f");
        self
    }

    pub fn rect_stroke(&mut self, x: f64, y: f64, w: f64, h: f64) -> &mut Self {
        let _ = writeln!(self.buf, "{x:.2} {y:.2} {w:.2} {h:.2} re S");
        self
    }

    pub fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) -> &mut Self {
        let _ = writeln!(self.buf, "{x0:.2} {y0:.2} m {x1:.2} {y1:.2} l S");
        self
    }

    /// Draw ASCII/WinAnsi text with font resource `font` (e.g. `"F1"`) at `(x, y)`.
    pub fn text(&mut self, font: &str, size: f64, x: f64, y: f64, s: &str) -> &mut Self {
        let _ = write!(self.buf, "BT /{font} {size:.2} Tf {x:.2} {y:.2} Td ");
        let _ = write_string(&mut self.buf, &PdfString::literal(s.as_bytes()));
        let _ = writeln!(self.buf, " Tj ET");
        self
    }

    pub fn finish(self) -> Vec<u8> {
        self.buf
    }
}

/// Add a Standard-14 Type 1 font (e.g. `"Helvetica"`, `"Courier"`,
/// `"Times-Roman"`) to `doc` and return its indirect reference.
pub fn add_standard_font(doc: &mut Document, base_font: &str) -> ObjRef {
    let mut d = Dictionary::new();
    d.insert(Name::new("Type"), Object::Name(Name::new("Font")));
    d.insert(Name::new("Subtype"), Object::Name(Name::new("Type1")));
    d.insert(Name::new("BaseFont"), Object::Name(Name::new(base_font)));
    d.insert(Name::new("Encoding"), Object::Name(Name::new("WinAnsiEncoding")));
    doc.add(Object::Dictionary(d))
}

/// Append a new page with `media_box`, `resources`, and `content` bytes to `doc`,
/// returning the new page's indirect reference.
pub fn add_page(
    doc: &mut Document,
    media_box: Rect,
    resources: Dictionary,
    content: Vec<u8>,
) -> Result<ObjRef, DocError> {
    let catalog = doc.catalog()?;
    let pages_ref = catalog
        .get("Pages")
        .and_then(Object::as_reference)
        .ok_or(DocError::NotPdf)?;
    let mut pages_dict = match doc.get(pages_ref)? {
        Object::Dictionary(d) => d,
        _ => return Err(DocError::NotPdf),
    };

    let content_ref = doc.add(Object::Stream(Stream::new(Dictionary::new(), content)));

    let mut page = Dictionary::new();
    page.insert(Name::new("Type"), Object::Name(Name::new("Page")));
    page.insert(Name::new("Parent"), Object::Reference(pages_ref));
    page.insert(
        Name::new("MediaBox"),
        Object::Array(vec![
            Object::Real(media_box.x0),
            Object::Real(media_box.y0),
            Object::Real(media_box.x1),
            Object::Real(media_box.y1),
        ]),
    );
    page.insert(Name::new("Resources"), Object::Dictionary(resources));
    page.insert(Name::new("Contents"), Object::Reference(content_ref));
    let page_ref = doc.add(Object::Dictionary(page));

    let mut kids = match pages_dict.get("Kids").cloned() {
        Some(Object::Array(a)) => a,
        Some(r @ Object::Reference(_)) => match doc.resolve(&r)? {
            Object::Array(a) => a,
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    kids.push(Object::Reference(page_ref));
    let old_count = pages_dict.get("Count").and_then(Object::as_i64).unwrap_or(0);
    pages_dict.insert(Name::new("Kids"), Object::Array(kids));
    pages_dict.insert(Name::new("Count"), Object::Integer(old_count + 1));
    doc.set(pages_ref, Object::Dictionary(pages_dict));

    Ok(page_ref)
}

/// Build the Chapter 27 demonstration PDF 2.0 document from scratch: one US
/// Letter page with a framed header, a colour swatch, and Helvetica text.
pub fn build_sample_document() -> Result<Document, DocError> {
    let mut doc = Document::new("2.0");
    let f1 = add_standard_font(&mut doc, "Helvetica-Bold");
    let f2 = add_standard_font(&mut doc, "Helvetica");
    let f3 = add_standard_font(&mut doc, "Courier");

    let mut fonts = Dictionary::new();
    fonts.insert(Name::new("F1"), Object::Reference(f1));
    fonts.insert(Name::new("F2"), Object::Reference(f2));
    fonts.insert(Name::new("F3"), Object::Reference(f3));

    let mut resources = Dictionary::new();
    resources.insert(Name::new("Font"), Object::Dictionary(fonts));

    let mut cb = ContentBuilder::new();
    cb.set_fill_rgb(0.953, 0.929, 0.886)
        .rect_fill(54.0, 660.0, 504.0, 78.0)
        .set_stroke_rgb(0.702, 0.149, 0.118)
        .set_line_width(2.0)
        .rect_stroke(54.0, 660.0, 504.0, 78.0)
        .set_fill_rgb(0.118, 0.106, 0.094)
        .text("F1", 22.0, 72.0, 706.0, "Built from Scratch with pdf-core")
        .set_fill_rgb(0.35, 0.31, 0.28)
        .text("F2", 12.0, 72.0, 680.0, "Chapter 27: serialising objects, cross-reference streams and object streams.")
        .set_fill_rgb(0.118, 0.106, 0.094)
        .text("F2", 11.0, 72.0, 624.0, "Every byte in this PDF 2.0 file was emitted by pdf_core::writer:")
        .text("F3", 10.5, 88.0, 600.0, "1. %PDF-2.0 header and 4-byte binary marker")
        .text("F3", 10.5, 88.0, 582.0, "2. Indirect objects (catalog, page tree, fonts, Flate content stream)")
        .text("F3", 10.5, 88.0, 564.0, "3. Classic xref table or /Type /XRef + /Type /ObjStm streams")
        .set_stroke_rgb(0.75, 0.72, 0.68)
        .set_line_width(0.75)
        .line(72.0, 540.0, 540.0, 540.0);

    add_page(&mut doc, crate::pages::DEFAULT_MEDIA_BOX, resources, cb.finish())?;

    let mut info = Dictionary::new();
    info.insert(Name::new("Title"), Object::String(PdfString::literal(b"Built from Scratch")));
    info.insert(Name::new("Producer"), Object::String(PdfString::literal(b"pdf-core (How PDF Works)")));
    let info_ref = doc.add(Object::Dictionary(info));
    doc.trailer_mut().insert(Name::new("Info"), Object::Reference(info_ref));

    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MemSource;

    #[test]
    fn write_object_handles_all_types_and_rejects_nan() {
        let mut out = Vec::new();
        let mut s = Stream::new(Dictionary::new(), b"\x00\x01hello\xff".to_vec());
        // Deliberately poison /Length to confirm serializer always fixes it.
        s.dict.insert(Name::new("Length"), Object::Integer(999));
        write_object(&Object::Stream(s), &mut out).unwrap();
        let expected = b"<< /Length 8 >>\nstream\n\x00\x01hello\xff\nendstream";
        assert_eq!(out, expected);

        let mut bad = Vec::new();
        assert!(matches!(write_object(&Object::Real(f64::NAN), &mut bad), Err(WriteError::NonFiniteReal(_))));
        assert!(matches!(write_object(&Object::Real(f64::INFINITY), &mut bad), Err(WriteError::NonFiniteReal(_))));
    }

    #[test]
    fn build_sample_round_trips_table_and_objstm() {
        let doc = build_sample_document().unwrap();
        for (use_xref_stream, use_object_streams) in [(false, false), (true, false), (true, true)] {
            let bytes = doc
                .to_bytes(&WriteOptions {
                    use_xref_stream,
                    use_object_streams,
                    deterministic_id: Some([0xAB; 16]),
                    ..Default::default()
                })
                .unwrap();
            let parsed = Document::from_source(Box::new(MemSource::new(bytes))).unwrap();
            assert!(parsed.repaired.is_none());
            let (pages, rep) = crate::pages::pages(&parsed).unwrap();
            assert!(rep.warnings.is_empty(), "{:?}", rep.warnings);
            assert_eq!(pages.len(), 1);
            let mut it = crate::interp::Interpreter::new(&parsed, crate::extract::TextDevice::default());
            it.run_page(&pages[0]).unwrap();
            let txt = crate::extract::lines(&it.device.chars).join("\n");
            assert!(txt.contains("Built from Scratch with pdf-core"), "got: {txt}");
        }
    }

    #[test]
    fn incremental_save_preserves_prefix_and_matches_section_kind() {
        let base_doc = build_sample_document().unwrap();
        for use_xref_stream in [false, true] {
            let orig = base_doc
                .to_bytes(&WriteOptions {
                    use_xref_stream,
                    use_object_streams: use_xref_stream,
                    deterministic_id: Some([0x11; 16]),
                    ..Default::default()
                })
                .unwrap();

            let mut loaded = Document::from_source(Box::new(MemSource::new(orig.clone()))).unwrap();
            let info_ref = loaded.trailer().get("Info").unwrap().as_reference().unwrap();
            let Object::Dictionary(mut info) = loaded.get(info_ref).unwrap() else { panic!() };
            info.insert(Name::new("Author"), Object::String(PdfString::literal(b"Shayne Meyer")));
            loaded.set(info_ref, Object::Dictionary(info));

            let inc = loaded
                .save_incremental_bytes(&IncrementalOptions {
                    deterministic_id: Some([0x22; 16]),
                    ..Default::default()
                })
                .unwrap();

            assert!(inc.starts_with(&orig), "original bytes must be untouched");
            let reopened = Document::from_source(Box::new(MemSource::new(inc))).unwrap();
            assert!(reopened.repaired.is_none());
            assert_eq!(reopened.xref.sections.len(), 2);
            assert_eq!(
                reopened.xref.sections[0].kind,
                if use_xref_stream { SectionKind::Stream } else { SectionKind::Table }
            );
            let meta = crate::docinfo::info(&reopened).unwrap();
            assert_eq!(meta.author.as_deref(), Some("Shayne Meyer"));
        }
    }
}
