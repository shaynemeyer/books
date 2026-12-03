//! Chapters 14 to 16: document metadata, the logical structure tree,
//! optional content (layers) and embedded files (attachments).

use crate::document::{DocError, Document};
use crate::filters::decode_stream;
use crate::object::{Dictionary, ObjRef, Object};
use crate::text::{decode_text, parse_date, text_of, PdfDate};
use crate::trees::{name_tree_entries, number_tree_get};
use crate::xmp::{properties, Property, NS_DC, NS_PDF, NS_XMP};
use std::collections::HashSet;

// --------------------------------------------------------------- Chapter 14

/// The Info dictionary, decoded. Every entry is optional.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub keywords: Option<String>,
    pub creator: Option<String>,
    pub producer: Option<String>,
    pub creation_date: Option<PdfDate>,
    pub mod_date: Option<PdfDate>,
    pub trapped: Option<String>,
}

pub fn info(doc: &Document) -> Result<Info, DocError> {
    let Some(r) = doc.trailer().get("Info").cloned() else { return Ok(Info::default()) };
    let d = doc.resolve(&r)?;
    let Some(d) = d.as_dict() else { return Ok(Info::default()) };
    let text = |k: &str| -> Result<Option<String>, DocError> { Ok(text_of(d.get(k).map(|o| doc.resolve(o)).transpose()?.as_ref())) };
    let date = |k: &str| -> Result<Option<PdfDate>, DocError> {
        Ok(match d.get(k).map(|o| doc.resolve(o)).transpose()? {
            Some(Object::String(s)) => parse_date(&s.bytes),
            _ => None,
        })
    };
    Ok(Info {
        title: text("Title")?,
        author: text("Author")?,
        subject: text("Subject")?,
        keywords: text("Keywords")?,
        creator: text("Creator")?,
        producer: text("Producer")?,
        creation_date: date("CreationDate")?,
        mod_date: date("ModDate")?,
        trapped: d.get("Trapped").and_then(Object::as_name).map(|n| String::from_utf8_lossy(n.as_bytes()).into_owned()),
    })
}

/// The document's XMP packet as text, from the catalog's /Metadata.
pub fn xmp_packet(doc: &Document) -> Result<Option<String>, DocError> {
    let catalog = doc.catalog()?;
    let Some(m) = catalog.get("Metadata").map(|o| doc.resolve(o)).transpose()? else { return Ok(None) };
    let Object::Stream(s) = m else { return Ok(None) };
    match decode_stream(&s) {
        // XMP in PDF is UTF-8 (ISO 32000-2, 14.3.2, as corrected).
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(_) => Ok(None),
    }
}

/// The handful of properties that overlap with the Info dictionary.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Xmp {
    pub all: Vec<Property>,
    pub title: Option<String>,
    pub creators: Vec<String>,
    pub description: Option<String>,
    pub keywords: Option<String>,
    pub creator_tool: Option<String>,
    pub producer: Option<String>,
    pub create_date: Option<String>,
    pub modify_date: Option<String>,
    pub metadata_date: Option<String>,
}

pub fn xmp(doc: &Document) -> Result<Option<Result<Xmp, String>>, DocError> {
    let Some(packet) = xmp_packet(doc)? else { return Ok(None) };
    Ok(Some(properties(&packet).map(|all| {
        let first = |ns: &str, name: &str| all.iter().find(|p| p.ns == ns && p.name == name).and_then(|p| p.values.first().cloned());
        Xmp {
            title: first(NS_DC, "title"),
            creators: all.iter().find(|p| p.ns == NS_DC && p.name == "creator").map(|p| p.values.clone()).unwrap_or_default(),
            description: first(NS_DC, "description"),
            keywords: first(NS_PDF, "Keywords"),
            creator_tool: first(NS_XMP, "CreatorTool"),
            producer: first(NS_PDF, "Producer"),
            create_date: first(NS_XMP, "CreateDate"),
            modify_date: first(NS_XMP, "ModifyDate"),
            metadata_date: first(NS_XMP, "MetadataDate"),
            all,
        }
    })))
}

// --------------------------------------------------------------- Chapter 15

/// What a structure element's /K points to.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    /// Marked content on a page, by marked-content identifier.
    Mcid { page: Option<ObjRef>, mcid: i64 },
    /// A whole object, such as an annotation or an XObject.
    Object { page: Option<ObjRef>, obj: ObjRef },
    Element(StructElem),
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructElem {
    pub id: Option<ObjRef>,
    /// The type as written, e.g. /H1 or a custom name.
    pub kind: String,
    /// The standard type it maps to through /RoleMap, if different.
    pub mapped: Option<String>,
    pub page: Option<ObjRef>,
    pub alt: Option<String>,
    pub actual_text: Option<String>,
    pub lang: Option<String>,
    pub title: Option<String>,
    pub kids: Vec<Content>,
}

/// The structure tree under /StructTreeRoot, or `None` if the file has none.
pub fn structure(doc: &Document) -> Result<Option<Vec<Content>>, DocError> {
    let catalog = doc.catalog()?;
    let Some(root) = catalog.get("StructTreeRoot").map(|o| doc.resolve(o)).transpose()? else { return Ok(None) };
    let Some(root) = root.as_dict() else { return Ok(None) };
    let role_map = root.get("RoleMap").map(|o| doc.resolve(o)).transpose()?.and_then(|o| o.as_dict().cloned()).unwrap_or_default();
    let mut seen = HashSet::new();
    let kids = match root.get("K") {
        Some(k) => kids_of(doc, k, None, &role_map, 0, &mut seen)?,
        None => Vec::new(),
    };
    Ok(Some(kids))
}

fn kids_of(
    doc: &Document,
    k: &Object,
    page: Option<ObjRef>,
    role_map: &Dictionary,
    depth: usize,
    seen: &mut HashSet<ObjRef>,
) -> Result<Vec<Content>, DocError> {
    if depth > crate::limits::STRUCTURE_DEPTH {
        return Ok(Vec::new());
    }
    // /K is one item or an array of items.
    let items: Vec<Object> = match k {
        Object::Array(a) => a.clone(),
        Object::Reference(_) => match doc.resolve(k)? {
            Object::Array(a) => a,
            _ => vec![k.clone()],
        },
        other => vec![other.clone()],
    };
    let mut out = Vec::new();
    for item in items {
        let id = item.as_reference();
        if let Object::Integer(mcid) = item {
            out.push(Content::Mcid { page, mcid });
            continue;
        }
        if let Some(r) = id {
            if !seen.insert(r) {
                continue; // a loop, or an element listed twice
            }
        }
        let Object::Dictionary(d) = doc.resolve(&item)? else { continue };
        let pg = d.get("Pg").and_then(Object::as_reference).or(page);
        match d.type_name().as_deref() {
            Some("MCR") => {
                if let Some(mcid) = d.get("MCID").and_then(Object::as_i64) {
                    out.push(Content::Mcid { page: pg, mcid });
                }
            }
            Some("OBJR") => {
                if let Some(obj) = d.get("Obj").and_then(Object::as_reference) {
                    out.push(Content::Object { page: pg, obj });
                }
            }
            _ => {
                let Some(kind) = d.get("S").and_then(Object::as_name).map(|n| String::from_utf8_lossy(n.as_bytes()).into_owned()) else {
                    continue;
                };
                let mapped = map_role(role_map, &kind);
                let text = |key: &str| text_of(d.get(key));
                let kids = match d.get("K") {
                    Some(k) => kids_of(doc, k, pg, role_map, depth + 1, seen)?,
                    None => Vec::new(),
                };
                out.push(Content::Element(StructElem {
                    id,
                    kind,
                    mapped,
                    page: pg,
                    alt: text("Alt"),
                    actual_text: text("ActualText"),
                    lang: text("Lang"),
                    title: text("T"),
                    kids,
                }));
            }
        }
    }
    Ok(out)
}

/// Follow /RoleMap until a name that is not mapped further, with a guard
/// against maps that loop.
fn map_role(role_map: &Dictionary, kind: &str) -> Option<String> {
    let mut current = kind.to_string();
    for _ in 0..16 {
        match role_map.get(&current).and_then(Object::as_name) {
            Some(next) => current = String::from_utf8_lossy(next.as_bytes()).into_owned(),
            None => break,
        }
    }
    (current != kind).then_some(current)
}

/// The structure element that owns marked content `mcid` on a page: look
/// the page's /StructParents up in the /ParentTree, then index by MCID.
pub fn element_for_mcid(doc: &Document, page: &Dictionary, mcid: usize) -> Result<Option<ObjRef>, DocError> {
    let Some(key) = page.get("StructParents").and_then(Object::as_i64) else { return Ok(None) };
    let catalog = doc.catalog()?;
    let root = catalog.get("StructTreeRoot").map(|o| doc.resolve(o)).transpose()?;
    let Some(tree) = root.as_ref().and_then(Object::as_dict).and_then(|r| r.get("ParentTree")).cloned() else { return Ok(None) };
    let Some(v) = number_tree_get(doc, &tree, key)? else { return Ok(None) };
    Ok(doc.resolve(&v)?.as_array().and_then(|a| a.get(mcid)).and_then(Object::as_reference))
}

// --------------------------------------------------------------- Chapter 16

#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    pub id: ObjRef,
    pub name: String,
    /// The state in the default configuration (/D).
    pub on: bool,
    pub locked: bool,
}

/// Optional content groups and their initial state: /BaseState first,
/// then the /ON and /OFF arrays of the default configuration.
pub fn layers(doc: &Document) -> Result<Vec<Layer>, DocError> {
    let catalog = doc.catalog()?;
    let Some(props) = catalog.get("OCProperties").map(|o| doc.resolve(o)).transpose()? else { return Ok(Vec::new()) };
    let Some(props) = props.as_dict() else { return Ok(Vec::new()) };
    let config = props.get("D").map(|o| doc.resolve(o)).transpose()?.and_then(|o| o.as_dict().cloned()).unwrap_or_default();
    let refs = |key: &str| -> Result<Vec<ObjRef>, DocError> {
        Ok(config.get(key).map(|o| doc.resolve(o)).transpose()?.as_ref().and_then(Object::as_array).unwrap_or(&[]).iter().filter_map(Object::as_reference).collect())
    };
    let base_on = config.get("BaseState").and_then(Object::as_name).map(|n| n.as_bytes()) != Some(b"OFF");
    let (on, off, locked) = (refs("ON")?, refs("OFF")?, refs("Locked")?);
    let groups = props.get("OCGs").map(|o| doc.resolve(o)).transpose()?;
    let mut out = Vec::new();
    for g in groups.as_ref().and_then(Object::as_array).unwrap_or(&[]) {
        let Some(id) = g.as_reference() else { continue };
        let d = doc.get(id)?;
        let name = text_of(d.as_dict().and_then(|d| d.get("Name"))).unwrap_or_default();
        let state = if off.contains(&id) { false } else if on.contains(&id) { true } else { base_on };
        out.push(Layer { id, name, on: state, locked: locked.contains(&id) });
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Attachment {
    /// The key in the /EmbeddedFiles name tree.
    pub key: String,
    /// /UF if present, else /F.
    pub filename: String,
    pub description: Option<String>,
    pub mime: Option<String>,
    pub size: Option<i64>,
    pub mod_date: Option<PdfDate>,
    /// The decoded file, or an error message.
    pub data: Result<Vec<u8>, String>,
}

/// The files in the /EmbeddedFiles name tree.
pub fn attachments(doc: &Document) -> Result<Vec<Attachment>, DocError> {
    let catalog = doc.catalog()?;
    let names = catalog.get("Names").map(|o| doc.resolve(o)).transpose()?;
    let Some(tree) = names.as_ref().and_then(Object::as_dict).and_then(|n| n.get("EmbeddedFiles")).cloned() else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for (key, spec) in name_tree_entries(doc, &tree)? {
        let spec = doc.resolve(&spec)?;
        let Some(fs) = spec.as_dict() else { continue };
        let filename = text_of(fs.get("UF")).or_else(|| text_of(fs.get("F"))).unwrap_or_default();
        let ef = fs.get("EF").map(|o| doc.resolve(o)).transpose()?.and_then(|o| o.as_dict().cloned()).unwrap_or_default();
        let stream = match ef.get("UF").or(ef.get("F")).map(|o| doc.resolve(o)).transpose()? {
            Some(Object::Stream(s)) => Some(s),
            _ => None,
        };
        let (mime, size, mod_date, data) = match &stream {
            None => (None, None, None, Err("no embedded file stream".to_string())),
            Some(s) => {
                let params = s.dict.get("Params").map(|o| doc.resolve(o)).transpose()?.and_then(|o| o.as_dict().cloned()).unwrap_or_default();
                let mime = s.dict.get("Subtype").and_then(Object::as_name).map(|n| String::from_utf8_lossy(n.as_bytes()).into_owned());
                let mod_date = match params.get("ModDate") {
                    Some(Object::String(d)) => parse_date(&d.bytes),
                    _ => None,
                };
                (mime, params.get("Size").and_then(Object::as_i64), mod_date, decode_stream(s).map_err(|e| e.to_string()))
            }
        };
        out.push(Attachment {
            key: decode_text(&key),
            filename,
            description: text_of(fs.get("Desc")),
            mime,
            size,
            mod_date,
            data,
        });
    }
    Ok(out)
}
