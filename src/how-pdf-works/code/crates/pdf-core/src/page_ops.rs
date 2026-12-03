//! Chapter 29: page operations — rotate, crop, delete, reorder, extract and
//! merge pages, preserving inherited attributes and remapping object graphs.

use crate::document::{DocError, Document};
use crate::object::{Dictionary, Name, ObjRef, Object};
use crate::pages::{self, Page, INHERITABLE};
use crate::text::Rect;
use std::collections::{HashMap, HashSet};
use std::fmt;

/// Maximum number of `/Kids` per `/Pages` node when building a balanced tree
/// (ISO 32000-2 §7.7.3.2 recommends shallow balanced trees).
pub const PAGE_TREE_FANOUT: usize = 16;

#[derive(Debug)]
pub enum PageOpError {
    Doc(DocError),
    PageOutOfRange { index: usize, count: usize },
    InvalidRotation(i64),
    InvalidBox(String),
    InvalidOrder(String),
    EmptyResult,
    MissingPagesRoot,
}

impl fmt::Display for PageOpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PageOpError::Doc(e) => write!(f, "{e}"),
            PageOpError::PageOutOfRange { index, count } => {
                write!(f, "page index {index} out of range (document has {count} pages)")
            }
            PageOpError::InvalidRotation(deg) => {
                write!(f, "rotation {deg} is not a multiple of 90 degrees")
            }
            PageOpError::InvalidBox(why) => write!(f, "invalid page box: {why}"),
            PageOpError::InvalidOrder(why) => write!(f, "invalid page order: {why}"),
            PageOpError::EmptyResult => write!(f, "operation would leave the document with zero pages"),
            PageOpError::MissingPagesRoot => write!(f, "catalog has no /Pages reference"),
        }
    }
}

impl std::error::Error for PageOpError {}

impl From<DocError> for PageOpError {
    fn from(e: DocError) -> Self {
        PageOpError::Doc(e)
    }
}

fn rect_to_object(r: Rect) -> Result<Object, PageOpError> {
    if !r.x0.is_finite() || !r.y0.is_finite() || !r.x1.is_finite() || !r.y1.is_finite() {
        return Err(PageOpError::InvalidBox("coordinates must be finite".into()));
    }
    let (x0, x1) = if r.x0 <= r.x1 { (r.x0, r.x1) } else { (r.x1, r.x0) };
    let (y0, y1) = if r.y0 <= r.y1 { (r.y0, r.y1) } else { (r.y1, r.y0) };
    if (x1 - x0) <= 0.0 || (y1 - y0) <= 0.0 {
        return Err(PageOpError::InvalidBox("box width and height must be positive".into()));
    }
    Ok(Object::Array(vec![
        Object::Real(x0),
        Object::Real(y0),
        Object::Real(x1),
        Object::Real(y1),
    ]))
}

fn pages_root_ref(doc: &Document) -> Result<ObjRef, PageOpError> {
    doc.catalog()?
        .get("Pages")
        .and_then(Object::as_reference)
        .ok_or(PageOpError::MissingPagesRoot)
}

/// Ensure a page dictionary explicitly carries every inheritable attribute
/// (`/Resources`, `/MediaBox`, `/CropBox`, `/Rotate`) that it currently
/// inherits from ancestor `/Pages` nodes, so moving it to a different parent
/// cannot lose those attributes.
fn materialise_inherited(doc: &mut Document, page: &Page) -> Result<(), PageOpError> {
    let mut raw = match doc.get(page.id)? {
        Object::Dictionary(d) => d,
        _ => page.dict.clone(),
    };
    let mut changed = false;
    for key in INHERITABLE {
        if raw.get(key).is_none() {
            if let Some(val) = page.dict.get(key) {
                raw.insert(Name::new(key), val.clone());
                changed = true;
            }
        }
    }
    if changed {
        doc.set(page.id, Object::Dictionary(raw));
    }
    Ok(())
}

/// Update `/Parent` on a page or intermediate `/Pages` node.
fn set_parent(doc: &mut Document, id: ObjRef, parent: ObjRef) -> Result<(), PageOpError> {
    if let Object::Dictionary(mut d) = doc.get(id)? {
        if d.get("Parent").and_then(Object::as_reference) != Some(parent) {
            d.insert(Name::new("Parent"), Object::Reference(parent));
            doc.set(id, Object::Dictionary(d));
        }
    }
    Ok(())
}

/// Rebuild a balanced `/Pages` tree rooted at `root_ref` holding `leaves` in
/// order, updating `/Kids`, `/Count`, and every node's `/Parent`.
///
/// Clears inheritable attributes from `root_ref` because callers materialise
/// them onto the leaf pages first.
fn rebuild_balanced_tree(
    doc: &mut Document,
    root_ref: ObjRef,
    leaves: &[ObjRef],
) -> Result<(), PageOpError> {
    // Each entry in `level` is `(node_ref, leaf_page_count)`.
    let mut level: Vec<(ObjRef, usize)> = leaves.iter().map(|&r| (r, 1)).collect();

    while level.len() > PAGE_TREE_FANOUT {
        let mut next_level = Vec::with_capacity(level.len().div_ceil(PAGE_TREE_FANOUT));
        for chunk in level.chunks(PAGE_TREE_FANOUT) {
            let count: usize = chunk.iter().map(|&(_, c)| c).sum();
            let kids: Vec<Object> = chunk.iter().map(|&(r, _)| Object::Reference(r)).collect();
            let mut node = Dictionary::new();
            node.insert(Name::new("Type"), Object::Name(Name::new("Pages")));
            node.insert(Name::new("Kids"), Object::Array(kids));
            node.insert(Name::new("Count"), Object::Integer(count as i64));
            let node_ref = doc.add(Object::Dictionary(node));
            for &(kid, _) in chunk {
                set_parent(doc, kid, node_ref)?;
            }
            next_level.push((node_ref, count));
        }
        level = next_level;
    }

    let total: usize = level.iter().map(|&(_, c)| c).sum();
    let kids: Vec<Object> = level.iter().map(|&(r, _)| Object::Reference(r)).collect();
    let mut root = Dictionary::new();
    root.insert(Name::new("Type"), Object::Name(Name::new("Pages")));
    root.insert(Name::new("Kids"), Object::Array(kids));
    root.insert(Name::new("Count"), Object::Integer(total as i64));
    doc.set(root_ref, Object::Dictionary(root));

    for &(kid, _) in &level {
        set_parent(doc, kid, root_ref)?;
    }
    Ok(())
}

// ------------------------------------------------- single-document page ops

/// Rotate page `page_index` (0-based) clockwise by `delta_degrees` (must be a
/// multiple of 90), accounting for any inherited `/Rotate`. Returns the new
/// rotation in `{0, 90, 180, 270}`.
pub fn rotate_page(doc: &mut Document, page_index: usize, delta_degrees: i64) -> Result<i64, PageOpError> {
    if delta_degrees % 90 != 0 {
        return Err(PageOpError::InvalidRotation(delta_degrees));
    }
    let (all, _) = pages::pages(doc)?;
    let Some(page) = all.get(page_index) else {
        return Err(PageOpError::PageOutOfRange { index: page_index, count: all.len() });
    };
    let new_rot = (page.rotate + delta_degrees).rem_euclid(360);
    set_page_rotation_by_ref(doc, page.id, new_rot)?;
    Ok(new_rot)
}

/// Set page `page_index` (0-based) to an explicit clockwise rotation in
/// `{0, 90, 180, 270}` (any multiple of 90 is normalized).
pub fn set_page_rotation(doc: &mut Document, page_index: usize, degrees: i64) -> Result<i64, PageOpError> {
    if degrees % 90 != 0 {
        return Err(PageOpError::InvalidRotation(degrees));
    }
    let (all, _) = pages::pages(doc)?;
    let Some(page) = all.get(page_index) else {
        return Err(PageOpError::PageOutOfRange { index: page_index, count: all.len() });
    };
    let norm = degrees.rem_euclid(360);
    set_page_rotation_by_ref(doc, page.id, norm)?;
    Ok(norm)
}

fn set_page_rotation_by_ref(doc: &mut Document, id: ObjRef, degrees: i64) -> Result<(), PageOpError> {
    let mut dict = match doc.get(id)? {
        Object::Dictionary(d) => d,
        _ => return Err(PageOpError::MissingPagesRoot),
    };
    dict.insert(Name::new("Rotate"), Object::Integer(degrees));
    doc.set(id, Object::Dictionary(dict));
    Ok(())
}

/// Set `/CropBox` on page `page_index` (0-based). Only touches that page's
/// dictionary, so it works cleanly with incremental saves.
pub fn set_crop_box(doc: &mut Document, page_index: usize, crop: Rect) -> Result<(), PageOpError> {
    let arr = rect_to_object(crop)?;
    let (all, _) = pages::pages(doc)?;
    let Some(page) = all.get(page_index) else {
        return Err(PageOpError::PageOutOfRange { index: page_index, count: all.len() });
    };
    let mut dict = match doc.get(page.id)? {
        Object::Dictionary(d) => d,
        _ => return Err(PageOpError::MissingPagesRoot),
    };
    dict.insert(Name::new("CropBox"), arr);
    doc.set(page.id, Object::Dictionary(dict));
    Ok(())
}

/// Set `/MediaBox` on page `page_index` (0-based).
pub fn set_media_box(doc: &mut Document, page_index: usize, media: Rect) -> Result<(), PageOpError> {
    let arr = rect_to_object(media)?;
    let (all, _) = pages::pages(doc)?;
    let Some(page) = all.get(page_index) else {
        return Err(PageOpError::PageOutOfRange { index: page_index, count: all.len() });
    };
    let mut dict = match doc.get(page.id)? {
        Object::Dictionary(d) => d,
        _ => return Err(PageOpError::MissingPagesRoot),
    };
    dict.insert(Name::new("MediaBox"), arr);
    doc.set(page.id, Object::Dictionary(dict));
    Ok(())
}

/// Delete the 0-based page `indices` from `doc`, rebuilding a balanced page
/// tree with the surviving pages. Refuses to leave the document with zero pages.
pub fn delete_pages(doc: &mut Document, indices: &[usize]) -> Result<usize, PageOpError> {
    let (all, _) = pages::pages(doc)?;
    let mut drop_set = HashSet::new();
    for &idx in indices {
        if idx >= all.len() {
            return Err(PageOpError::PageOutOfRange { index: idx, count: all.len() });
        }
        drop_set.insert(idx);
    }
    let keep: Vec<&Page> = all
        .iter()
        .enumerate()
        .filter_map(|(i, p)| if !drop_set.contains(&i) { Some(p) } else { None })
        .collect();
    if keep.is_empty() {
        return Err(PageOpError::EmptyResult);
    }
    let root_ref = pages_root_ref(doc)?;
    for p in &keep {
        materialise_inherited(doc, p)?;
    }
    let leaf_refs: Vec<ObjRef> = keep.iter().map(|p| p.id).collect();
    rebuild_balanced_tree(doc, root_ref, &leaf_refs)?;
    Ok(drop_set.len())
}

/// Reorder `doc`'s pages according to `new_order`, which must be a permutation
/// of `0..page_count`.
pub fn reorder_pages(doc: &mut Document, new_order: &[usize]) -> Result<(), PageOpError> {
    let (all, _) = pages::pages(doc)?;
    if new_order.len() != all.len() {
        return Err(PageOpError::InvalidOrder(format!(
            "expected {} page indices, got {}",
            all.len(),
            new_order.len()
        )));
    }
    let mut seen = HashSet::with_capacity(all.len());
    for &idx in new_order {
        if idx >= all.len() {
            return Err(PageOpError::PageOutOfRange { index: idx, count: all.len() });
        }
        if !seen.insert(idx) {
            return Err(PageOpError::InvalidOrder(format!("duplicate page index {idx}")));
        }
    }
    let root_ref = pages_root_ref(doc)?;
    for p in &all {
        materialise_inherited(doc, p)?;
    }
    let leaf_refs: Vec<ObjRef> = new_order.iter().map(|&i| all[i].id).collect();
    rebuild_balanced_tree(doc, root_ref, &leaf_refs)?;
    Ok(())
}

// ----------------------------------------- cross-document object copier

/// Deep-copies indirect objects from `src` into `dst`, remapping every
/// `ObjRef` and breaking cycles safely without pulling in unselected pages.
struct ObjectCopier<'a> {
    src: &'a Document,
    dst: &'a mut Document,
    /// Map from source `ObjRef` to allocated destination `ObjRef`.
    map: HashMap<ObjRef, ObjRef>,
    /// All source page `ObjRef`s in `src` (so we can recognize cross-page
    /// references to pages that were NOT selected).
    all_src_pages: HashSet<ObjRef>,
    /// Subset of `all_src_pages` being imported in this call.
    selected_pages: HashSet<ObjRef>,
}

impl<'a> ObjectCopier<'a> {
    fn new(src: &'a Document, dst: &'a mut Document, all_pages: &[Page], selected: &[usize]) -> Self {
        let all_src_pages: HashSet<ObjRef> = all_pages.iter().map(|p| p.id).collect();
        let selected_pages: HashSet<ObjRef> = selected.iter().map(|&i| all_pages[i].id).collect();
        Self { src, dst, map: HashMap::new(), all_src_pages, selected_pages }
    }

    /// Copy one `Object` value, rewriting any indirect references it contains.
    fn copy_value(&mut self, obj: &Object) -> Result<Object, DocError> {
        match obj {
            Object::Reference(r) => {
                // Never pull in an unselected page through an annotation or link.
                if self.all_src_pages.contains(r) && !self.selected_pages.contains(r) {
                    return Ok(Object::Null);
                }
                let new_r = self.copy_indirect(*r)?;
                Ok(Object::Reference(new_r))
            }
            Object::Array(items) => {
                let mut out = Vec::with_capacity(items.len());
                for it in items {
                    out.push(self.copy_value(it)?);
                }
                Ok(Object::Array(out))
            }
            Object::Dictionary(d) => {
                let mut out = Dictionary::new();
                for (k, v) in d.iter() {
                    // Never follow /Parent into the source page tree.
                    if k == &"Parent" && v.as_reference().is_some() {
                        if let Some(r) = v.as_reference() {
                            if let Ok(Object::Dictionary(pd)) = self.src.get(r) {
                                if pd.type_name().as_deref() == Some("Pages") {
                                    continue;
                                }
                            }
                        }
                    }
                    let copied = self.copy_value(v)?;
                    out.insert(k.clone(), copied);
                }
                Ok(Object::Dictionary(out))
            }
            Object::Stream(s) => {
                let mut new_dict = Dictionary::new();
                for (k, v) in s.dict.iter() {
                    if k == &"Length" {
                        continue;
                    }
                    let copied = self.copy_value(v)?;
                    new_dict.insert(k.clone(), copied);
                }
                Ok(Object::Stream(crate::object::Stream::new(new_dict, s.data.clone())))
            }
            primitive => Ok(primitive.clone()),
        }
    }

    fn copy_indirect(&mut self, src_ref: ObjRef) -> Result<ObjRef, DocError> {
        if let Some(&dst_ref) = self.map.get(&src_ref) {
            return Ok(dst_ref);
        }
        // Pre-allocate before recursing so cyclic object graphs terminate.
        let dst_ref = self.dst.alloc();
        self.map.insert(src_ref, dst_ref);
        let obj = self.src.get(src_ref)?;
        let copied = self.copy_value(&obj)?;
        self.dst.set(dst_ref, copied);
        Ok(dst_ref)
    }

    /// Copy a single page dictionary (already carrying materialised inherited
    /// attributes) into its pre-allocated destination `ObjRef`.
    fn copy_page_dict(&mut self, page: &Page, dst_page_ref: ObjRef) -> Result<(), DocError> {
        let mut out = Dictionary::new();
        for (k, v) in page.dict.iter() {
            // /Parent is rewritten by the destination page tree; /StructParents
            // and /B belong to source document-level trees.
            if matches!(k.as_bytes(), b"Parent" | b"StructParents" | b"B") {
                continue;
            }
            let copied = self.copy_value(v)?;
            out.insert(k.clone(), copied);
        }
        out.insert(Name::new("Type"), Object::Name(Name::new("Page")));
        self.dst.set(dst_page_ref, Object::Dictionary(out));
        Ok(())
    }
}

/// Append the 0-based `indices` from `src` onto the end of `dst`, rebuilding
/// `dst`'s balanced page tree and returning the new destination page `ObjRef`s.
pub fn append_pages(
    dst: &mut Document,
    src: &Document,
    indices: &[usize],
) -> Result<Vec<ObjRef>, PageOpError> {
    if indices.is_empty() {
        return Ok(Vec::new());
    }
    let (src_pages, _) = pages::pages(src)?;
    for &idx in indices {
        if idx >= src_pages.len() {
            return Err(PageOpError::PageOutOfRange { index: idx, count: src_pages.len() });
        }
    }

    let (dst_existing, _) = pages::pages(dst)?;
    let root_ref = pages_root_ref(dst)?;
    for p in &dst_existing {
        materialise_inherited(dst, p)?;
    }

    let mut copier = ObjectCopier::new(src, dst, &src_pages, indices);

    // Pre-allocate destination page refs so links between selected pages remap
    // cleanly, and handle duplicate indices (e.g. extracting page 0 twice) by
    // allocating a distinct destination page object for each occurrence.
    let mut new_page_refs = Vec::with_capacity(indices.len());
    for &idx in indices {
        let src_id = src_pages[idx].id;
        let dst_id = copier.dst.alloc();
        copier.map.entry(src_id).or_insert(dst_id);
        new_page_refs.push((idx, dst_id));
    }

    for &(idx, dst_id) in &new_page_refs {
        copier.copy_page_dict(&src_pages[idx], dst_id)?;
    }

    let mut all_leaves: Vec<ObjRef> = dst_existing.iter().map(|p| p.id).collect();
    let added: Vec<ObjRef> = new_page_refs.into_iter().map(|(_, r)| r).collect();
    all_leaves.extend_from_slice(&added);
    rebuild_balanced_tree(dst, root_ref, &all_leaves)?;

    Ok(added)
}

/// Create a new `Document` containing only the 0-based `indices` from `src`.
pub fn extract_pages(src: &Document, indices: &[usize]) -> Result<Document, PageOpError> {
    if indices.is_empty() {
        return Err(PageOpError::EmptyResult);
    }
    let mut dst = Document::new(&src.effective_version());
    append_pages(&mut dst, src, indices)?;

    // Carry over /Info if present (direct primitive strings/dates).
    if let Some(Object::Reference(info_ref)) = src.trailer().get("Info") {
        if let Ok(Object::Dictionary(info)) = src.get(*info_ref) {
            let new_info = dst.add(Object::Dictionary(info));
            dst.trailer_mut().insert(Name::new("Info"), Object::Reference(new_info));
        }
    }
    Ok(dst)
}

fn parse_ver(v: &str) -> (u32, u32) {
    let mut it = v.split('.').map(|x| x.parse().unwrap_or(0));
    (it.next().unwrap_or(1), it.next().unwrap_or(4))
}

/// Merge all pages from `docs`, in order, into a single new `Document`.
pub fn merge_documents(docs: &[&Document]) -> Result<Document, PageOpError> {
    if docs.is_empty() {
        return Err(PageOpError::EmptyResult);
    }
    let mut version = String::from("1.4");
    for d in docs {
        let v = d.effective_version();
        if parse_ver(&v) > parse_ver(&version) {
            version = v;
        }
    }
    let mut out = Document::new(&version);
    let mut total = 0usize;
    for d in docs {
        let (p, _) = pages::pages(d)?;
        let indices: Vec<usize> = (0..p.len()).collect();
        total += append_pages(&mut out, d, &indices)?.len();
    }
    if total == 0 {
        return Err(PageOpError::EmptyResult);
    }
    Ok(out)
}

/// Parse a human-friendly 1-based page specification like `"1,3-5,2"` into
/// 0-based indices, checking against `page_count`.
pub fn parse_page_spec(spec: &str, page_count: usize) -> Result<Vec<usize>, PageOpError> {
    let mut out = Vec::new();
    for part in spec.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if let Some((a, b)) = part.split_once('-') {
            let start: usize = a
                .trim()
                .parse()
                .map_err(|_| PageOpError::InvalidOrder(format!("bad page number in {part:?}")))?;
            let end: usize = b
                .trim()
                .parse()
                .map_err(|_| PageOpError::InvalidOrder(format!("bad page number in {part:?}")))?;
            if start == 0 || end == 0 || start > end {
                return Err(PageOpError::InvalidOrder(format!("invalid page range {part:?}")));
            }
            if end > page_count {
                return Err(PageOpError::PageOutOfRange { index: end - 1, count: page_count });
            }
            for p in start..=end {
                out.push(p - 1);
            }
        } else {
            let p: usize = part
                .parse()
                .map_err(|_| PageOpError::InvalidOrder(format!("bad page number {part:?}")))?;
            if p == 0 {
                return Err(PageOpError::InvalidOrder("page numbers start at 1".into()));
            }
            if p > page_count {
                return Err(PageOpError::PageOutOfRange { index: p - 1, count: page_count });
            }
            out.push(p - 1);
        }
    }
    if out.is_empty() {
        return Err(PageOpError::EmptyResult);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::writer::{add_page, add_standard_font, ContentBuilder, WriteOptions};
    use crate::MemSource;

    fn numbered_doc(n: usize) -> Document {
        let mut doc = Document::new("2.0");
        let font = add_standard_font(&mut doc, "Helvetica");
        for i in 1..=n {
            let mut fonts = Dictionary::new();
            fonts.insert(Name::new("F1"), Object::Reference(font));
            let mut res = Dictionary::new();
            res.insert(Name::new("Font"), Object::Dictionary(fonts));
            let mut cb = ContentBuilder::new();
            cb.text("F1", 18.0, 72.0, 700.0, &format!("Page {i}"));
            add_page(&mut doc, pages::DEFAULT_MEDIA_BOX, res, cb.finish()).unwrap();
        }
        doc
    }

    fn page_text(doc: &Document, page: &Page) -> String {
        let mut it = crate::interp::Interpreter::new(doc, crate::extract::TextDevice::default());
        it.run_page(page).unwrap();
        crate::extract::lines(&it.device.chars).join("\n")
    }

    #[test]
    fn rotate_crop_delete_reorder_extract_merge() {
        let mut doc = numbered_doc(4);
        assert_eq!(rotate_page(&mut doc, 1, 90).unwrap(), 90);
        assert_eq!(rotate_page(&mut doc, 1, 90).unwrap(), 180);
        set_crop_box(&mut doc, 0, Rect { x0: 36.0, y0: 36.0, x1: 576.0, y1: 756.0 }).unwrap();
        delete_pages(&mut doc, &[2]).unwrap(); // removes Page 3 -> [1, 2, 4]
        reorder_pages(&mut doc, &[2, 0, 1]).unwrap(); // -> [4, 1, 2]

        let bytes = doc.to_bytes(&WriteOptions::default()).unwrap();
        let reopened = Document::from_source(Box::new(MemSource::new(bytes))).unwrap();
        let (p, rep) = pages::pages(&reopened).unwrap();
        assert!(rep.warnings.is_empty());
        assert_eq!(p.len(), 3);
        assert!(page_text(&reopened, &p[0]).contains("Page 4"));
        assert!(page_text(&reopened, &p[1]).contains("Page 1"));
        assert!(page_text(&reopened, &p[2]).contains("Page 2"));
        assert_eq!(p[2].rotate, 180);
        assert_eq!(p[1].crop_box.x0, 36.0);

        let extracted = extract_pages(&reopened, &[0, 2]).unwrap();
        let other = numbered_doc(2);
        let merged = merge_documents(&[&extracted, &other]).unwrap();
        let merged_bytes = merged.to_bytes(&WriteOptions { use_object_streams: true, ..Default::default() }).unwrap();
        let merged_doc = Document::from_source(Box::new(MemSource::new(merged_bytes))).unwrap();
        let (mp, _) = pages::pages(&merged_doc).unwrap();
        assert_eq!(mp.len(), 4);
        assert!(page_text(&merged_doc, &mp[0]).contains("Page 4"));
        assert!(page_text(&merged_doc, &mp[3]).contains("Page 2"));
    }

    #[test]
    fn balanced_tree_handles_many_pages() {
        let mut doc = numbered_doc(40);
        let rev: Vec<usize> = (0..40).rev().collect();
        reorder_pages(&mut doc, &rev).unwrap();
        let bytes = doc.to_bytes(&WriteOptions::default()).unwrap();
        let reopened = Document::from_source(Box::new(MemSource::new(bytes))).unwrap();
        let (p, rep) = pages::pages(&reopened).unwrap();
        assert!(rep.warnings.is_empty());
        assert_eq!(p.len(), 40);
        assert!(page_text(&reopened, &p[0]).contains("Page 40"));
        assert!(page_text(&reopened, &p[39]).contains("Page 1"));
    }
}
