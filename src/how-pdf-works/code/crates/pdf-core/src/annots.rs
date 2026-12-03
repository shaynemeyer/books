//! Chapter 21: annotations (ISO 32000-1, 12.5). A page's /Annots array
//! lists objects drawn on top of its content: notes, highlights, links,
//! form widgets. Each has a /Rect on the page and, usually, appearance
//! streams that show it; a viewer that draws the appearance does not need
//! to understand the annotation type at all.

use crate::actions::{additional, read_action, ActionNode, ActionReport, Trigger};
use crate::content::Matrix;
use crate::document::{DocError, Document};
use crate::interp::{Device, Interpreter};
use crate::nav::{resolve_destination, Destination};
use crate::object::{Dictionary, ObjRef, Object, Stream};
use crate::pages::Page;
use crate::text::{text_of, Rect};

/// Annotation flags (Table 165), by bit position from 1.
pub const FLAGS: [(u32, &str); 10] = [
    (1, "Invisible"),
    (2, "Hidden"),
    (3, "Print"),
    (4, "NoZoom"),
    (5, "NoRotate"),
    (6, "NoView"),
    (7, "ReadOnly"),
    (8, "Locked"),
    (9, "ToggleNoView"),
    (10, "LockedContents"),
];

/// Markup annotations (Table 169): those that carry a reviewer's comments.
pub const MARKUP: [&str; 17] = [
    "Text", "FreeText", "Line", "Square", "Circle", "Polygon", "PolyLine", "Highlight", "Underline", "Squiggly", "StrikeOut", "Stamp", "Caret", "Ink",
    "FileAttachment", "Sound", "Redact",
];

pub fn flag_names(f: i64) -> Vec<&'static str> {
    FLAGS.iter().filter(|(bit, _)| f & (1 << (bit - 1)) != 0).map(|(_, n)| *n).collect()
}

#[derive(Debug, Clone)]
pub struct Annotation {
    pub id: Option<ObjRef>,
    pub subtype: String,
    pub rect: Rect,
    pub contents: Option<String>,
    /// /NM: a name unique on its page.
    pub name: Option<String>,
    pub flags: i64,
    /// /C: 0 (transparent), 1, 3 or 4 components.
    pub colour: Vec<f64>,
    /// /AS: the appearance state, for annotations with several.
    pub state: Option<String>,
    /// The normal appearance stream that /AS selects, if any.
    pub appearance: Option<(Option<ObjRef>, Stream)>,
    /// Link annotations: /Dest, or the /A action.
    pub dest: Option<Destination>,
    pub action: Option<ActionNode>,
    pub additional: Vec<Trigger>,
    /// Markup: /T (author), /Popup, /IRT (in reply to), /QuadPoints.
    pub author: Option<String>,
    pub popup: Option<ObjRef>,
    pub in_reply_to: Option<ObjRef>,
    pub quad_points: Vec<f64>,
    /// The whole dictionary, for anything not read above.
    pub dict: Dictionary,
}

impl Annotation {
    pub fn is_markup(&self) -> bool {
        MARKUP.contains(&self.subtype.as_str())
    }

    /// Hidden (bit 2) and NoView (bit 6) both keep an annotation off the
    /// screen (Table 165). Invisible (bit 1) only applies to types the
    /// reader does not know.
    pub fn shown_on_screen(&self) -> bool {
        self.flags & (1 << 1) == 0 && self.flags & (1 << 5) == 0
    }
}

fn nums(o: Option<&Object>) -> Vec<f64> {
    o.and_then(Object::as_array).map(|a| a.iter().filter_map(Object::as_f64).collect()).unwrap_or_default()
}

/// Read every annotation on a page. Entries that are not dictionaries are
/// reported and skipped.
pub fn annotations(doc: &Document, page: &Page, report: &mut ActionReport) -> Result<Vec<Annotation>, DocError> {
    let mut out = Vec::new();
    let Some(list) = page.dict.get("Annots") else { return Ok(out) };
    let list = match doc.resolve(list)? {
        Object::Array(a) => a,
        other => {
            report.warnings.push(format!("/Annots is a {}, not an array", other.kind()));
            return Ok(out);
        }
    };
    for item in &list {
        let id = item.as_reference();
        let Object::Dictionary(d) = doc.resolve(item)? else {
            report.warnings.push(format!("an /Annots entry is a {}", item.kind()));
            continue;
        };
        out.push(read_annotation(doc, id, d, report)?);
    }
    Ok(out)
}

pub fn read_annotation(doc: &Document, id: Option<ObjRef>, d: Dictionary, report: &mut ActionReport) -> Result<Annotation, DocError> {
    let r = |k: &str| d.get(k).map(|o| doc.resolve(o)).transpose();
    let subtype = d.get("Subtype").and_then(Object::as_name).map(|n| String::from_utf8_lossy(&n.0).into_owned()).unwrap_or_default();
    let rect = r("Rect")?.and_then(|o| Rect::from_object(&o)).unwrap_or(Rect { x0: 0.0, y0: 0.0, x1: 0.0, y1: 0.0 });
    let state = d.get("AS").and_then(Object::as_name).map(|n| String::from_utf8_lossy(&n.0).into_owned());
    let appearance = normal_appearance(doc, &d, state.as_deref())?;
    let action = match d.get("A") {
        Some(a) => read_action(doc, a, report)?,
        None => None,
    };
    let dest = match d.get("Dest") {
        Some(x) => resolve_destination(doc, x)?,
        None => None,
    };
    let mut add = Vec::new();
    additional(doc, d.get("AA"), &format!("{subtype} annotation"), &mut add, report)?;
    Ok(Annotation {
        id,
        rect,
        contents: text_of(r("Contents")?.as_ref()),
        name: text_of(r("NM")?.as_ref()),
        flags: r("F")?.and_then(|o| o.as_i64()).unwrap_or(0),
        colour: nums(r("C")?.as_ref()),
        state,
        appearance,
        dest,
        action,
        additional: add,
        author: text_of(r("T")?.as_ref()),
        popup: d.get("Popup").and_then(Object::as_reference),
        in_reply_to: d.get("IRT").and_then(Object::as_reference),
        quad_points: nums(r("QuadPoints")?.as_ref()),
        subtype,
        dict: d,
    })
}

/// The normal appearance: /AP /N, which is a stream, or a dictionary of
/// streams keyed by state and chosen by /AS (12.5.5).
pub fn normal_appearance(doc: &Document, annot: &Dictionary, state: Option<&str>) -> Result<Option<(Option<ObjRef>, Stream)>, DocError> {
    let Some(Object::Dictionary(ap)) = annot.get("AP").map(|o| doc.resolve(o)).transpose()? else { return Ok(None) };
    let Some(n) = ap.get("N") else { return Ok(None) };
    let id = n.as_reference();
    Ok(match doc.resolve(n)? {
        Object::Stream(s) => Some((id, s)),
        Object::Dictionary(states) => {
            let Some(chosen) = state.and_then(|s| states.get(s)) else { return Ok(None) };
            let id = chosen.as_reference();
            match doc.resolve(chosen)? {
                Object::Stream(s) => Some((id, s)),
                _ => None,
            }
        }
        _ => None,
    })
}

/// The matrix that maps an appearance stream onto its annotation's
/// rectangle (12.5.5): transform /BBox by /Matrix, take the bounding box of
/// the result, and scale and translate that box onto /Rect. The returned
/// matrix A is applied after the form's own /Matrix.
pub fn appearance_matrix(form: &Dictionary, rect: &Rect) -> Option<Matrix> {
    let b = Rect::from_object(form.get("BBox")?)?;
    let m = form.get("Matrix").and_then(Object::as_array).and_then(Matrix::from_operands).unwrap_or(Matrix::IDENTITY);
    let corners = [(b.x0, b.y0), (b.x1, b.y0), (b.x1, b.y1), (b.x0, b.y1)].map(|(x, y)| m.apply(x, y));
    let x0 = corners.iter().map(|c| c.0).fold(f64::MAX, f64::min);
    let y0 = corners.iter().map(|c| c.1).fold(f64::MAX, f64::min);
    let x1 = corners.iter().map(|c| c.0).fold(f64::MIN, f64::max);
    let y1 = corners.iter().map(|c| c.1).fold(f64::MIN, f64::max);
    let (w, h) = (x1 - x0, y1 - y0);
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let (sx, sy) = (rect.width() / w, rect.height() / h);
    Some(Matrix([sx, 0.0, 0.0, sy, rect.x0 - x0 * sx, rect.y0 - y0 * sy]))
}

/// Draw the normal appearances of a page's visible annotations onto a
/// device, the way a viewer draws them over the page content.
pub fn draw_appearances<D: Device>(it: &mut Interpreter<'_, D>, annots: &[Annotation], page_resources: &Dictionary) {
    for a in annots.iter().filter(|a| a.shown_on_screen()) {
        let Some((id, s)) = &a.appearance else { continue };
        if let Some(m) = appearance_matrix(&s.dict, &a.rect) {
            it.draw_form_at(*id, s, m, page_resources);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object::Name;

    fn form(bbox: [f64; 4], matrix: Option<[f64; 6]>) -> Dictionary {
        let mut d = Dictionary::new();
        d.insert(Name::new("BBox"), Object::Array(bbox.iter().map(|v| Object::Real(*v)).collect()));
        if let Some(m) = matrix {
            d.insert(Name::new("Matrix"), Object::Array(m.iter().map(|v| Object::Real(*v)).collect()));
        }
        d
    }

    #[test]
    fn appearance_fits_rect() {
        let rect = Rect { x0: 100.0, y0: 200.0, x1: 300.0, y1: 250.0 };
        // A 0 0 100 25 box is scaled 2x and moved to the rectangle.
        let a = appearance_matrix(&form([0.0, 0.0, 100.0, 25.0], None), &rect).unwrap();
        assert_eq!(a.apply(0.0, 0.0), (100.0, 200.0));
        assert_eq!(a.apply(100.0, 25.0), (300.0, 250.0));
        // Rotated 90 degrees by /Matrix: the transformed box is 25 x 100.
        let m = [0.0, 1.0, -1.0, 0.0, 0.0, 0.0];
        let a = appearance_matrix(&form([0.0, 0.0, 100.0, 25.0], Some(m)), &rect).unwrap();
        let full = Matrix(m).then(&a);
        let (x, y) = full.apply(0.0, 0.0);
        assert_eq!((x.round(), y.round()), (300.0, 200.0));
    }

    #[test]
    fn flags() {
        assert_eq!(flag_names(4 | 2), vec!["Hidden", "Print"]);
    }
}
