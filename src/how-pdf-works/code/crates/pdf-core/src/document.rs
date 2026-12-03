//! Chapters 6 to 8: open a file and fetch objects by number.
//!
//! `Document` ties the pieces together: header, `startxref`, the chain of
//! cross-reference sections, object streams, and repair when any of that
//! fails. Chapter 11 adds decryption.

use crate::crypt::{CryptError, SecurityHandler};
use crate::objstm::ObjStm;
use crate::indirect::{read_indirect_at, IndirectObject, ReadError};
use crate::layout::{find_header, find_startxref};
use crate::object::{Dictionary, Object, ObjRef};
use crate::repair::{reconstruct, RepairReport};
use crate::source::{ByteSource, FileSource};
use crate::xref::{load_chain, XrefEntry, XrefTable};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::path::Path;

#[derive(Debug)]
pub enum DocError {
    Io(std::io::Error),
    NotPdf,
    Read(ReadError),
    /// The xref says object N is at an offset, but something else is there.
    WrongObject { wanted: ObjRef, found: ObjRef },
    ObjectStream { stream: u32, why: String },
    /// The file is encrypted and could not be opened with this password,
    /// or uses encryption `pdf-core` does not support.
    Encryption(CryptError),
}

impl fmt::Display for DocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DocError::Io(e) => write!(f, "I/O error: {e}"),
            DocError::NotPdf => write!(f, "not a PDF: no %PDF- header"),
            DocError::Read(e) => write!(f, "{e}"),
            DocError::WrongObject { wanted, found } => {
                write!(f, "cross-reference data points {wanted} at object {} {}", found.num, found.generation)
            }
            DocError::ObjectStream { stream, why } => write!(f, "object stream {stream}: {why}"),
            DocError::Encryption(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for DocError {}

impl From<ReadError> for DocError {
    fn from(e: ReadError) -> Self {
        DocError::Read(e)
    }
}


/// Decoded content streams by object, and their total size.
type ContentCache = (HashMap<ObjRef, std::rc::Rc<[u8]>>, usize);

pub struct Document {
    src: Box<dyn ByteSource>,
    /// Header offset (Chapter 2). Every offset in the file is relative to it.
    pub base: u64,
    pub version: String,
    pub xref: XrefTable,
    /// Set when the cross-reference data had to be rebuilt.
    pub repaired: Option<RepairReport>,
    objstm_cache: RefCell<HashMap<u32, std::rc::Rc<ObjStm>>>,
    /// Set for an encrypted file once a password has been accepted.
    pub security: Option<SecurityHandler>,
    /// The encryption dictionary, whose strings are never encrypted.
    encrypt_ref: Option<ObjRef>,
    /// Objects being read right now. A stream's indirect /Length is read
    /// while its stream is being read; this stack stops a cycle of lengths
    /// (6 0 R's length is 7 0 R, whose length is 6 0 R) from recursing
    /// until the stack overflows (Chapter 24).
    reading: RefCell<Vec<ObjRef>>,
    /// Chapter 25: objects already parsed, except streams (whose data can
    /// be large and is usually read once). `None` when caching is off.
    cache: Option<RefCell<HashMap<ObjRef, IndirectObject>>>,
    /// Chapter 25: fonts already loaded, shared by every page's interpreter
    /// (used only while the object cache is on).
    fonts: RefCell<HashMap<ObjRef, std::rc::Rc<crate::fonts::Font>>>,
    /// Chapter 25: decoded content of forms and Type 3 glyph procedures,
    /// which are run again and again, up to CONTENT_CACHE_BYTES in all.
    content: RefCell<ContentCache>,
}

impl Document {
    /// Open a file. An encrypted file opens only if its user password is
    /// empty; use `open_with_password` otherwise.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DocError> {
        Self::open_with_password(path, b"")
    }

    pub fn open_with_password(path: impl AsRef<Path>, password: &[u8]) -> Result<Self, DocError> {
        Self::from_source_with_password(Box::new(FileSource::open(path).map_err(DocError::Io)?), password)
    }

    pub fn from_source(src: Box<dyn ByteSource>) -> Result<Self, DocError> {
        Self::from_source_with_password(src, b"")
    }

    /// Open from any byte source. Try the cross-reference data the file
    /// declares; if that fails, or points at the wrong place, rebuild it.
    /// Then, if the trailer has /Encrypt, check the password.
    pub fn from_source_with_password(src: Box<dyn ByteSource>, password: &[u8]) -> Result<Self, DocError> {
        let header = find_header(src.as_ref()).map_err(|_| DocError::NotPdf)?;
        let mut doc = Document {
            src,
            base: header.offset,
            version: header.version,
            xref: XrefTable::default(),
            repaired: None,
            objstm_cache: RefCell::new(HashMap::new()),
            security: None,
            encrypt_ref: None,
            reading: RefCell::new(Vec::new()),
            cache: Some(RefCell::new(HashMap::new())),
            fonts: RefCell::new(HashMap::new()),
            content: RefCell::new((HashMap::new(), 0)),
        };

        let declared = find_startxref(doc.src.as_ref())
            .map_err(|e| e.to_string())
            .and_then(|sx| load_chain(doc.src.as_ref(), doc.base, sx).map_err(|e| e.to_string()));
        let problem = match declared {
            Ok(table) => {
                doc.xref = table;
                doc.sanity_check().err()
            }
            Err(e) => Some(e),
        };
        if let Some(reason) = problem {
            let (table, report) = reconstruct(doc.src.as_ref(), doc.base, &reason).map_err(DocError::Io)?;
            doc.xref = table;
            doc.objstm_cache.borrow_mut().clear();
            doc.clear_cache();
            doc.repaired = Some(report);
        }
        doc.set_up_encryption(password)?;
        Ok(doc)
    }

    /// Chapter 11: read /Encrypt and accept or reject the password. Object
    /// streams read so far were read encrypted, so the cache is cleared.
    fn set_up_encryption(&mut self, password: &[u8]) -> Result<(), DocError> {
        let enc = match self.trailer().get("Encrypt").cloned() {
            None | Some(Object::Null) => return Ok(()),
            Some(Object::Reference(r)) => {
                self.encrypt_ref = Some(r);
                self.get(r)?
            }
            Some(other) => other,
        };
        let Object::Dictionary(mut enc) = enc else {
            return Err(DocError::Encryption(CryptError::Malformed("/Encrypt is not a dictionary".into())));
        };
        // /CF and the crypt filters in it may be indirect (pdf.js's
        // issue7665.pdf, found by differential testing in Chapter 24). The
        // security handler sees only direct objects, so resolve them here.
        if let Some(cf) = enc.get("CF").cloned() {
            if let Ok(Object::Dictionary(mut cf)) = self.resolve(&cf) {
                for (k, v) in cf.clone().iter() {
                    if let Ok(d @ Object::Dictionary(_)) = self.resolve(v) {
                        cf.insert(k.clone(), d);
                    }
                }
                enc.insert(crate::object::Name::new("CF"), Object::Dictionary(cf));
            }
        }
        let id0 = match self.trailer().get("ID") {
            Some(Object::Array(a)) => match a.first() {
                Some(Object::String(s)) => s.bytes.clone(),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        };
        self.security = Some(SecurityHandler::new(&enc, &id0, password).map_err(DocError::Encryption)?);
        self.objstm_cache.borrow_mut().clear();
        self.clear_cache();
        Ok(())
    }

    /// Decrypt the strings and stream data of an object just read from the
    /// file. Objects inside object streams are not passed through here:
    /// the object stream itself was decrypted as a whole.
    fn decrypt(&self, obj: &mut Object, id: ObjRef) {
        if let Some(h) = &self.security {
            if Some(id) != self.encrypt_ref {
                h.decrypt_object(obj, id);
            }
        }
    }

    /// Cheap checks that catch most broken tables: the trailer names a
    /// catalog, and the catalog is really where the table says it is.
    fn sanity_check(&self) -> Result<(), String> {
        // Every in-use entry should point at `N G obj` for its own number.
        // Reading 32 bytes per object is cheap next to parsing them all.
        for (&num, entry) in &self.xref.entries {
            if let XrefEntry::InUse { offset, generation } = *entry {
                let head = self.src.read_vec(self.base + offset, 32).map_err(|e| e.to_string())?;
                if crate::repair::header_at(&head, 0) != Some((num, generation)) {
                    return Err(format!("entry for object {num} points at byte {offset}, which is not `{num} {generation} obj`"));
                }
            }
        }
        let root = self.root_ref().ok_or("trailer has no /Root reference")?;
        match self.get(root) {
            Ok(Object::Dictionary(d)) if d.type_name().as_deref() == Some("Catalog") => Ok(()),
            Ok(other) => Err(format!("/Root {root} is a {}, not a catalog", other.kind())),
            Err(e) => Err(format!("/Root {root}: {e}")),
        }
    }

    pub fn trailer(&self) -> &Dictionary {
        &self.xref.trailer
    }

    pub fn root_ref(&self) -> Option<ObjRef> {
        match self.trailer().get("Root") {
            Some(Object::Reference(r)) => Some(*r),
            _ => None,
        }
    }

    /// Fetch an object by reference. A reference to an object that does not
    /// exist, or is free, is a reference to null.
    pub fn get(&self, r: ObjRef) -> Result<Object, DocError> {
        Ok(self.get_indirect(r)?.map(|o| o.object).unwrap_or(Object::Null))
    }

    /// Turn the object cache on or off (Chapter 25 measures both).
    pub fn set_object_cache(&mut self, on: bool) {
        self.cache = on.then(|| RefCell::new(HashMap::new()));
    }

    fn clear_cache(&self) {
        if let Some(c) = &self.cache {
            c.borrow_mut().clear();
        }
        self.fonts.borrow_mut().clear();
        *self.content.borrow_mut() = (HashMap::new(), 0);
    }

    /// The decoded data of a stream that is run as content: from the
    /// cache if this object was decoded before, otherwise read, decoded
    /// and remembered (if it fits in what is left of the budget).
    pub(crate) fn decoded_content(&self, id: Option<ObjRef>, stream: Option<&crate::object::Stream>) -> Result<std::rc::Rc<[u8]>, String> {
        let caching = self.cache.is_some();
        if let (true, Some(id)) = (caching, id) {
            if let Some(d) = self.content.borrow().0.get(&id) {
                return Ok(d.clone());
            }
        }
        let owned;
        let s = match (stream, id) {
            (Some(s), _) => s,
            (None, Some(id)) => match self.get(id).map_err(|e| e.to_string())? {
                Object::Stream(s) => {
                    owned = s;
                    &owned
                }
                _ => return Err(format!("{id} is not a stream")),
            },
            (None, None) => return Err("no stream".into()),
        };
        let d: std::rc::Rc<[u8]> = crate::filters::decode_stream(s).map_err(|e| e.to_string())?.into();
        if let (true, Some(id)) = (caching, id) {
            let mut c = self.content.borrow_mut();
            if c.1 + d.len() <= crate::limits::CONTENT_CACHE_BYTES {
                c.1 += d.len();
                c.0.insert(id, d.clone());
            }
        }
        Ok(d)
    }

    /// A font loaded earlier by any page, if fonts are being cached.
    pub(crate) fn cached_font(&self, id: ObjRef) -> Option<std::rc::Rc<crate::fonts::Font>> {
        self.cache.as_ref()?;
        self.fonts.borrow().get(&id).cloned()
    }

    pub(crate) fn remember_font(&self, id: ObjRef, f: std::rc::Rc<crate::fonts::Font>) {
        if self.cache.is_some() {
            self.fonts.borrow_mut().insert(id, f);
        }
    }

    /// Like `get`, but keeps the span, and returns `None` for null.
    pub fn get_indirect(&self, r: ObjRef) -> Result<Option<IndirectObject>, DocError> {
        if let Some(hit) = self.cache.as_ref().and_then(|c| c.borrow().get(&r).cloned()) {
            return Ok(Some(hit));
        }
        let found = self.read_object(r)?;
        if let (Some(c), Some(o)) = (&self.cache, &found) {
            if !matches!(o.object, Object::Stream(_)) {
                c.borrow_mut().insert(r, o.clone());
            }
        }
        Ok(found)
    }

    fn read_object(&self, r: ObjRef) -> Result<Option<IndirectObject>, DocError> {
        match self.xref.get(r) {
            None | Some(XrefEntry::Free { .. }) => Ok(None),
            Some(XrefEntry::InUse { offset, generation }) => {
                if generation != r.generation {
                    return Ok(None);
                }
                let resolve = |len_ref: ObjRef| -> Option<i64> {
                    // A stream's /Length may itself be indirect. Refuse a
                    // length that is already being read (a cycle), and
                    // nesting deeper than MAX_LENGTH_CHAIN; the stream is
                    // then measured by finding `endstream` instead.
                    let busy = self.reading.borrow();
                    if busy.contains(&len_ref) || busy.len() >= crate::limits::MAX_LENGTH_CHAIN {
                        return None;
                    }
                    drop(busy);
                    self.get(len_ref).ok()?.as_i64()
                };
                self.reading.borrow_mut().push(r);
                let read = read_indirect_at(self.src.as_ref(), self.base, offset, Some(&resolve));
                self.reading.borrow_mut().pop();
                let mut o = read?;
                if o.id != r {
                    return Err(DocError::WrongObject { wanted: r, found: o.id });
                }
                self.decrypt(&mut o.object, r);
                Ok(Some(o))
            }
            Some(XrefEntry::Compressed { stream, index }) => {
                // Objects in object streams always have generation 0.
                if r.generation != 0 {
                    return Ok(None);
                }
                let objstm = self.object_stream(stream)?;
                let object = objstm.object(index as usize, r.num).map_err(|why| DocError::ObjectStream { stream, why })?;
                Ok(Some(IndirectObject { id: r, object, span: (0, 0) }))
            }
        }
    }

    /// Load, decode and index an object stream (Table 16): N pairs of
    /// integers (object number, offset from /First), then the objects.
    fn object_stream(&self, num: u32) -> Result<std::rc::Rc<ObjStm>, DocError> {
        if let Some(s) = self.objstm_cache.borrow().get(&num) {
            return Ok(s.clone());
        }
        let err = |why: &str| DocError::ObjectStream { stream: num, why: why.to_string() };
        let Some(XrefEntry::InUse { offset, .. }) = self.xref.get(ObjRef::new(num, 0)) else {
            return Err(err("not an uncompressed object"));
        };
        let mut o = read_indirect_at(self.src.as_ref(), self.base, offset, None)?;
        self.decrypt(&mut o.object, ObjRef::new(num, 0));
        let Object::Stream(s) = o.object else { return Err(err("not a stream")) };
        let parsed = ObjStm::parse(&s).map_err(|why| err(&why))?;
        let rc = std::rc::Rc::new(parsed);
        self.objstm_cache.borrow_mut().insert(num, rc.clone());
        Ok(rc)
    }

    /// Follow a reference if `obj` is one; otherwise return it unchanged.
    pub fn resolve(&self, obj: &Object) -> Result<Object, DocError> {
        match obj {
            Object::Reference(r) => self.get(*r),
            other => Ok(other.clone()),
        }
    }

    pub fn catalog(&self) -> Result<Dictionary, DocError> {
        match self.root_ref().map(|r| self.get(r)).transpose()? {
            Some(Object::Dictionary(d)) => Ok(d),
            _ => Ok(Dictionary::new()),
        }
    }

    /// The version in effect: the catalog's /Version if it is newer than the
    /// header's (PDF 1.4 and later), otherwise the header's.
    pub fn effective_version(&self) -> String {
        let header = self.version.clone();
        let cat = self.catalog().ok().and_then(|c| match c.get("Version") {
            Some(Object::Name(n)) => Some(String::from_utf8_lossy(n.as_bytes()).into_owned()),
            _ => None,
        });
        let parse = |v: &str| -> (u32, u32) {
            let mut it = v.split('.').map(|x| x.parse().unwrap_or(0));
            (it.next().unwrap_or(0), it.next().unwrap_or(0))
        };
        match cat {
            Some(c) if parse(&c) > parse(&header) => c,
            _ => header,
        }
    }

    pub fn source(&self) -> &dyn ByteSource {
        self.src.as_ref()
    }
}
