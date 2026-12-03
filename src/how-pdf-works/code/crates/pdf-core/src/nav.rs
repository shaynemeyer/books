//! Chapter 13: destinations, the document outline (bookmarks) and page
//! labels.

use crate::document::{DocError, Document};
use crate::object::{ObjRef, Object};
use crate::text::{decode_text, text_of};
use crate::trees::{name_tree_get, number_tree_entries};
use std::collections::HashSet;

/// Where a destination points: a page in this file, or a page number in
/// another file (remote destinations use integers).
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    Page(ObjRef),
    PageNumber(i64),
}

/// How the page is shown (ISO 32000-2, Table 149). `None` keeps the
/// viewer's current value.
#[derive(Debug, Clone, PartialEq)]
pub enum View {
    Xyz { left: Option<f64>, top: Option<f64>, zoom: Option<f64> },
    Fit,
    FitH { top: Option<f64> },
    FitV { left: Option<f64> },
    FitR { left: f64, bottom: f64, right: f64, top: f64 },
    FitB,
    FitBH { top: Option<f64> },
    FitBV { left: Option<f64> },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Destination {
    pub target: Target,
    pub view: View,
}

/// Parse an explicit destination array: [page /XYZ left top zoom] and so on.
pub fn explicit_destination(a: &[Object]) -> Option<Destination> {
    let target = match a.first()? {
        Object::Reference(r) => Target::Page(*r),
        Object::Integer(n) => Target::PageNumber(*n),
        _ => return None,
    };
    let num = |i: usize| a.get(i).and_then(Object::as_f64);
    let view = match a.get(1)?.as_name()?.as_bytes() {
        // A zoom of 0 means the same as null: keep the current zoom.
        b"XYZ" => View::Xyz { left: num(2), top: num(3), zoom: num(4).filter(|&z| z != 0.0) },
        b"Fit" => View::Fit,
        b"FitH" => View::FitH { top: num(2) },
        b"FitV" => View::FitV { left: num(2) },
        b"FitR" => View::FitR { left: num(2)?, bottom: num(3)?, right: num(4)?, top: num(5)? },
        b"FitB" => View::FitB,
        b"FitBH" => View::FitBH { top: num(2) },
        b"FitBV" => View::FitBV { left: num(2) },
        _ => return None,
    };
    Some(Destination { target, view })
}

/// Resolve any form of destination: an array, a name (looked up in the
/// catalog's /Dests dictionary, PDF 1.1), a string (looked up in the
/// /Dests name tree, PDF 1.2), or a dictionary whose /D holds one of them.
pub fn resolve_destination(doc: &Document, dest: &Object) -> Result<Option<Destination>, DocError> {
    let mut d = doc.resolve(dest)?;
    // At most a few hops: name -> dictionary -> array.
    for _ in 0..4 {
        match d {
            Object::Array(a) => return Ok(explicit_destination(&a)),
            Object::Dictionary(dict) => match dict.get("D") {
                Some(inner) => d = doc.resolve(inner)?,
                None => return Ok(None),
            },
            Object::Name(n) => {
                let catalog = doc.catalog()?;
                let dests = catalog.get("Dests").map(|o| doc.resolve(o)).transpose()?;
                match dests.as_ref().and_then(Object::as_dict).and_then(|t| t.get(&String::from_utf8_lossy(n.as_bytes()))) {
                    Some(v) => d = doc.resolve(v)?,
                    None => return Ok(None),
                }
            }
            Object::String(s) => {
                let catalog = doc.catalog()?;
                let names = catalog.get("Names").map(|o| doc.resolve(o)).transpose()?;
                let Some(tree) = names.as_ref().and_then(Object::as_dict).and_then(|n| n.get("Dests")).cloned() else {
                    return Ok(None);
                };
                match name_tree_get(doc, &tree, &s.bytes)? {
                    Some(v) => d = doc.resolve(&v)?,
                    None => return Ok(None),
                }
            }
            _ => return Ok(None),
        }
    }
    Ok(None)
}

// ---------------------------------------------------------------- outline

#[derive(Debug, Clone)]
pub struct OutlineItem {
    pub id: ObjRef,
    pub title: String,
    /// Shown open (positive /Count) or closed (negative /Count).
    pub open: bool,
    pub destination: Option<Destination>,
    /// The /S of the action, when the item has /A instead of /Dest.
    pub action: Option<String>,
    pub children: Vec<OutlineItem>,
}

/// The outline as a tree. Each level is a linked list (/First, /Next);
/// a visited set stops loops, and depth is capped.
pub fn outline(doc: &Document) -> Result<Vec<OutlineItem>, DocError> {
    let catalog = doc.catalog()?;
    let Some(root) = catalog.get("Outlines").map(|o| doc.resolve(o)).transpose()? else { return Ok(Vec::new()) };
    let first = root.as_dict().and_then(|d| d.get("First")).and_then(Object::as_reference);
    let mut seen = HashSet::new();
    level(doc, first, 0, &mut seen)
}

fn level(doc: &Document, mut next: Option<ObjRef>, depth: usize, seen: &mut HashSet<ObjRef>) -> Result<Vec<OutlineItem>, DocError> {
    let mut items = Vec::new();
    if depth > crate::limits::OUTLINE_DEPTH {
        return Ok(items);
    }
    while let Some(id) = next {
        if !seen.insert(id) {
            break; // a loop in /Next or /First
        }
        let Object::Dictionary(d) = doc.get(id)? else { break };
        let title = text_of(d.get("Title").map(|o| doc.resolve(o)).transpose()?.as_ref()).unwrap_or_default();
        let open = d.get("Count").and_then(Object::as_i64).is_some_and(|c| c > 0);
        let mut destination = None;
        let mut action = None;
        if let Some(dest) = d.get("Dest") {
            destination = resolve_destination(doc, dest)?;
        } else if let Some(a) = d.get("A").map(|o| doc.resolve(o)).transpose()? {
            let ad = a.as_dict();
            action = ad.and_then(|a| a.get("S")).and_then(Object::as_name).map(|n| String::from_utf8_lossy(n.as_bytes()).into_owned());
            // A GoTo action carries an ordinary destination in /D.
            if action.as_deref() == Some("GoTo") {
                if let Some(dest) = ad.and_then(|a| a.get("D")) {
                    destination = resolve_destination(doc, dest)?;
                }
            }
        }
        let first = d.get("First").and_then(Object::as_reference);
        let children = level(doc, first, depth + 1, seen)?;
        items.push(OutlineItem { id, title, open, destination, action, children });
        next = d.get("Next").and_then(Object::as_reference);
    }
    Ok(items)
}

// ----------------------------------------------------------- page labels

/// The label of every page, from the /PageLabels number tree. Pages before
/// the first range (a damaged tree) are labelled with their number.
pub fn page_labels(doc: &Document, page_count: usize) -> Result<Vec<String>, DocError> {
    let catalog = doc.catalog()?;
    let Some(tree) = catalog.get("PageLabels").cloned() else {
        return Ok((1..=page_count).map(|n| n.to_string()).collect());
    };
    let mut ranges = number_tree_entries(doc, &tree)?;
    ranges.sort_by_key(|(k, _)| *k);
    let mut labels = Vec::with_capacity(page_count);
    for page in 0..page_count {
        let range = ranges.iter().rev().find(|(start, _)| *start as usize <= page);
        let label = match range {
            None => (page + 1).to_string(),
            Some((start, dict)) => {
                let d = doc.resolve(dict)?;
                let d = d.as_dict().cloned().unwrap_or_default();
                let prefix = d.get("P").and_then(|p| match p {
                    Object::String(s) => Some(decode_text(&s.bytes)),
                    _ => None,
                });
                let first = d.get("St").and_then(Object::as_i64).unwrap_or(1).max(1);
                let n = first + (page as i64 - start);
                let number = match d.get("S").and_then(Object::as_name).map(|s| s.as_bytes().to_vec()).as_deref() {
                    Some(b"D") => n.to_string(),
                    Some(b"R") => roman(n),
                    Some(b"r") => roman(n).to_lowercase(),
                    Some(b"A") => letters(n),
                    Some(b"a") => letters(n).to_lowercase(),
                    _ => String::new(), // no /S: the label is the prefix alone
                };
                format!("{}{number}", prefix.unwrap_or_default())
            }
        };
        labels.push(label);
    }
    Ok(labels)
}

/// Upper-case Roman numerals.
pub fn roman(mut n: i64) -> String {
    const TABLE: [(i64, &str); 13] = [
        (1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"),
        (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I"),
    ];
    let mut s = String::new();
    for (v, r) in TABLE {
        while n >= v {
            s.push_str(r);
            n -= v;
        }
    }
    s
}

/// A to Z, then AA to ZZ, then AAA to ZZZ: the letter repeats.
pub fn letters(n: i64) -> String {
    if n < 1 {
        return String::new();
    }
    let letter = (b'A' + ((n - 1) % 26) as u8) as char;
    let times = ((n - 1) / 26 + 1) as usize;
    std::iter::repeat_n(letter, times).collect()
}

impl std::fmt::Display for Destination {
    /// The destination as it would be written in a file: `7 0 R /XYZ 72 720 null`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let n = |v: &Option<f64>| v.map(|x| x.to_string()).unwrap_or_else(|| "null".into());
        match &self.target {
            Target::Page(r) => write!(f, "{r}")?,
            Target::PageNumber(p) => write!(f, "page index {p}")?,
        }
        match &self.view {
            View::Xyz { left, top, zoom } => write!(f, " /XYZ {} {} {}", n(left), n(top), n(zoom)),
            View::Fit => write!(f, " /Fit"),
            View::FitH { top } => write!(f, " /FitH {}", n(top)),
            View::FitV { left } => write!(f, " /FitV {}", n(left)),
            View::FitR { left, bottom, right, top } => write!(f, " /FitR {left} {bottom} {right} {top}"),
            View::FitB => write!(f, " /FitB"),
            View::FitBH { top } => write!(f, " /FitBH {}", n(top)),
            View::FitBV { left } => write!(f, " /FitBV {}", n(left)),
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::object::Name;

    #[test]
    fn label_styles() {
        assert_eq!(roman(4), "IV");
        assert_eq!(roman(1999), "MCMXCIX");
        assert_eq!(letters(1), "A");
        assert_eq!(letters(26), "Z");
        assert_eq!(letters(27), "AA");
        assert_eq!(letters(53), "AAA");
    }

    #[test]
    fn explicit_destinations() {
        let p = Object::Reference(ObjRef::new(4, 0));
        let n = |s: &str| Object::Name(Name::new(s));
        let d = explicit_destination(&[p.clone(), n("XYZ"), Object::Null, Object::Integer(700), Object::Integer(0)]).unwrap();
        assert_eq!(d.view, View::Xyz { left: None, top: Some(700.0), zoom: None });
        let d = explicit_destination(&[Object::Integer(2), n("FitH"), Object::Real(36.5)]).unwrap();
        assert_eq!(d.target, Target::PageNumber(2));
        assert!(explicit_destination(&[p, n("Spin")]).is_none());
    }
}
