//! Chapter 12: the page tree. Pages are the leaves of a tree of /Pages
//! nodes, and four attributes (/Resources, /MediaBox, /CropBox, /Rotate)
//! may be stored on an ancestor instead of on the page itself.

use crate::document::{DocError, Document};
use crate::object::{Dictionary, ObjRef, Object};
use crate::text::Rect;
use std::collections::HashSet;

/// The attributes a page may inherit (ISO 32000-2, Table 31).
pub const INHERITABLE: [&str; 4] = ["Resources", "MediaBox", "CropBox", "Rotate"];

/// Deeper than any sensible tree; a deeper one is treated as damaged.
const MAX_DEPTH: usize = crate::limits::PAGE_TREE_DEPTH;

/// A US Letter page, for pages whose tree gives no /MediaBox at all.
pub const DEFAULT_MEDIA_BOX: Rect = Rect { x0: 0.0, y0: 0.0, x1: 612.0, y1: 792.0 };

#[derive(Debug, Clone)]
pub struct Page {
    /// The page object.
    pub id: ObjRef,
    /// The page dictionary with inherited attributes filled in.
    pub dict: Dictionary,
    pub media_box: Rect,
    /// The crop box, clipped to the media box.
    pub crop_box: Rect,
    /// Clockwise rotation for display: 0, 90, 180 or 270.
    pub rotate: i64,
}

/// What went wrong while walking the tree, kept so callers can report it.
#[derive(Debug, Clone, Default)]
pub struct PageTreeReport {
    pub warnings: Vec<String>,
}

/// Walk the whole tree, in page order, and resolve inheritance.
pub fn pages(doc: &Document) -> Result<(Vec<Page>, PageTreeReport), DocError> {
    let mut out = Vec::new();
    let mut report = PageTreeReport::default();
    let catalog = doc.catalog()?;
    let Some(root) = catalog.get("Pages").cloned() else {
        report.warnings.push("the catalog has no /Pages".into());
        return Ok((out, report));
    };
    let mut seen = HashSet::new();
    walk(doc, &root, &Dictionary::new(), 0, &mut seen, &mut out, &mut report)?;
    Ok((out, report))
}

fn walk(
    doc: &Document,
    node: &Object,
    inherited: &Dictionary,
    depth: usize,
    seen: &mut HashSet<ObjRef>,
    out: &mut Vec<Page>,
    report: &mut PageTreeReport,
) -> Result<(), DocError> {
    let Object::Reference(id) = node else {
        report.warnings.push("a /Kids entry is not an indirect reference".into());
        return Ok(());
    };
    if depth > MAX_DEPTH {
        report.warnings.push(format!("page tree deeper than {MAX_DEPTH} levels at {id}"));
        return Ok(());
    }
    if !seen.insert(*id) {
        report.warnings.push(format!("{id} appears twice in the page tree; skipped the second time"));
        return Ok(());
    }
    let d = match doc.get(*id) {
        Ok(Object::Dictionary(d)) => d,
        Ok(_) => {
            report.warnings.push(format!("{id} in the page tree is not a dictionary"));
            return Ok(());
        }
        // One unreadable object must not cost the whole document its pages
        // (found by differential testing, Chapter 24). Keep a blank page in
        // its place, so later pages keep their numbers.
        Err(e) => {
            report.warnings.push(format!("{id} in the page tree could not be read ({e}); kept as a blank page"));
            out.push(make_page(doc, *id, Dictionary::new(), inherited, report)?);
            return Ok(());
        }
    };

    // What this node passes down: its own values override the inherited ones.
    let mut here = inherited.clone();
    for key in INHERITABLE {
        if let Some(v) = d.get(key) {
            here.insert(crate::object::Name::new(key), v.clone());
        }
    }

    let kind = d.type_name();
    let kids = match d.get("Kids").map(|k| doc.resolve(k)).transpose() {
        Ok(k) => k,
        Err(e) => {
            report.warnings.push(format!("{id}: /Kids could not be read ({e})"));
            None
        }
    };
    match (kind.as_deref(), kids) {
        // A /Pages node, or a node that has /Kids whatever its /Type says.
        (Some("Pages"), Some(Object::Array(kids))) | (None, Some(Object::Array(kids))) => {
            let before = out.len();
            for kid in &kids {
                walk(doc, kid, &here, depth + 1, seen, out, report)?;
            }
            if let Some(count) = d.get("Count").and_then(Object::as_i64) {
                let found = (out.len() - before) as i64;
                if count != found {
                    report.warnings.push(format!("{id} says /Count {count} but has {found} pages"));
                }
            }
        }
        (Some("Pages"), _) => report.warnings.push(format!("{id} is a /Pages node without /Kids")),
        _ => {
            if kind.as_deref() != Some("Page") {
                report.warnings.push(format!("{id} is a leaf but its /Type is {kind:?}, not /Page"));
            }
            out.push(make_page(doc, *id, d, &here, report)?);
        }
    }
    Ok(())
}

fn make_page(doc: &Document, id: ObjRef, own: Dictionary, inherited: &Dictionary, report: &mut PageTreeReport) -> Result<Page, DocError> {
    let mut dict = own;
    for key in INHERITABLE {
        if dict.get(key).is_none() {
            if let Some(v) = inherited.get(key) {
                dict.insert(crate::object::Name::new(key), v.clone());
            }
        }
    }
    let rect = |key: &str| -> Result<Option<Rect>, DocError> {
        Ok(dict.get(key).and_then(|o| doc.resolve(o).ok()).as_ref().and_then(Rect::from_object))
    };
    let media_box = rect("MediaBox")?.unwrap_or_else(|| {
        report.warnings.push(format!("page {id} has no /MediaBox; using US Letter"));
        DEFAULT_MEDIA_BOX
    });
    let crop_box = rect("CropBox")?.and_then(|c| c.intersect(&media_box)).unwrap_or(media_box);
    let rotate = dict.get("Rotate").and_then(|o| doc.resolve(o).ok()).and_then(|o| o.as_i64()).unwrap_or(0);
    if rotate % 90 != 0 {
        report.warnings.push(format!("page {id} has /Rotate {rotate}, not a multiple of 90"));
    }
    Ok(Page { id, dict, media_box, crop_box, rotate: rotate.rem_euclid(360) / 90 * 90 })
}

/// Find one page by its index without walking the whole tree: /Count
/// says how many pages each subtree holds, so whole subtrees can be
/// skipped. Falls back to a full walk if the counts are wrong.
pub fn page(doc: &Document, index: usize) -> Result<Option<Page>, DocError> {
    let catalog = doc.catalog()?;
    let Some(mut node) = catalog.get("Pages").cloned() else { return Ok(None) };
    let mut inherited = Dictionary::new();
    let mut remaining = index as i64;
    let mut report = PageTreeReport::default();
    for _ in 0..MAX_DEPTH {
        let Object::Reference(id) = node else { break };
        let Object::Dictionary(d) = doc.get(id)? else { break };
        for key in INHERITABLE {
            if let Some(v) = d.get(key) {
                inherited.insert(crate::object::Name::new(key), v.clone());
            }
        }
        let Some(Object::Array(kids)) = d.get("Kids").map(|k| doc.resolve(k)).transpose()? else {
            return if remaining == 0 { make_page(doc, id, d, &inherited, &mut report).map(Some) } else { Ok(None) };
        };
        let mut next = None;
        for kid in kids {
            let Some(r) = kid.as_reference() else { continue };
            let count = match doc.get(r)? {
                Object::Dictionary(kd) if kd.get("Kids").is_some() => kd.get("Count").and_then(Object::as_i64),
                Object::Dictionary(_) => Some(1),
                _ => Some(0),
            };
            let Some(count) = count else { break };
            if remaining < count {
                next = Some(kid);
                break;
            }
            remaining -= count;
        }
        match next {
            Some(n) => node = n,
            None => break,
        }
    }
    // The counts did not lead anywhere: trust the full walk instead.
    let (all, _) = pages(doc)?;
    Ok(all.into_iter().nth(index))
}
