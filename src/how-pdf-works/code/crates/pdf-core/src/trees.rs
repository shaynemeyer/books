//! Chapter 13: name trees and number trees. Both are sorted search trees
//! of dictionaries: intermediate nodes have /Kids and /Limits, leaves have
//! /Names (string keys) or /Nums (integer keys) as flat key-value arrays.

use crate::document::{DocError, Document};
use crate::object::{ObjRef, Object};
use std::collections::HashSet;

/// Deep enough for any real tree; a deeper one is treated as damaged.
const MAX_DEPTH: usize = crate::limits::TREE_DEPTH;

/// A tree key: a byte string in a name tree, an integer in a number tree.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Key {
    Name(Vec<u8>),
    Number(i64),
}

fn key_of(o: &Object) -> Option<Key> {
    match o {
        Object::String(s) => Some(Key::Name(s.bytes.clone())),
        Object::Integer(i) => Some(Key::Number(*i)),
        _ => None,
    }
}

/// Every key-value pair, in tree order. `leaf_key` is "Names" or "Nums".
/// Loops and over-deep trees stop the walk instead of failing it.
fn entries(doc: &Document, root: &Object, leaf_key: &str) -> Result<Vec<(Key, Object)>, DocError> {
    let mut out = Vec::new();
    let mut seen: HashSet<ObjRef> = HashSet::new();
    walk(doc, root, leaf_key, 0, &mut seen, &mut out)?;
    Ok(out)
}

fn walk(
    doc: &Document,
    node: &Object,
    leaf_key: &str,
    depth: usize,
    seen: &mut HashSet<ObjRef>,
    out: &mut Vec<(Key, Object)>,
) -> Result<(), DocError> {
    if depth > MAX_DEPTH {
        return Ok(());
    }
    if let Object::Reference(r) = node {
        if !seen.insert(*r) {
            return Ok(()); // a loop: this node was already visited
        }
    }
    let node = doc.resolve(node)?;
    let Some(d) = node.as_dict() else { return Ok(()) };
    if let Some(pairs) = d.get(leaf_key).map(|o| doc.resolve(o)).transpose()? {
        if let Some(a) = pairs.as_array() {
            for pair in a.chunks_exact(2) {
                if let Some(k) = key_of(&pair[0]) {
                    out.push((k, pair[1].clone()));
                }
            }
        }
    }
    if let Some(kids) = d.get("Kids").map(|o| doc.resolve(o)).transpose()? {
        for kid in kids.as_array().unwrap_or(&[]) {
            walk(doc, kid, leaf_key, depth + 1, seen, out)?;
        }
    }
    Ok(())
}

/// Look one key up, using /Limits to skip subtrees that cannot hold it.
fn lookup(doc: &Document, root: &Object, leaf_key: &str, key: &Key) -> Result<Option<Object>, DocError> {
    find(doc, root, leaf_key, key, 0, &mut HashSet::new())
}

fn find(
    doc: &Document,
    node: &Object,
    leaf_key: &str,
    key: &Key,
    depth: usize,
    seen: &mut HashSet<ObjRef>,
) -> Result<Option<Object>, DocError> {
    if depth > MAX_DEPTH {
        return Ok(None);
    }
    if let Object::Reference(r) = node {
        if !seen.insert(*r) {
            return Ok(None);
        }
    }
    let resolved = doc.resolve(node)?;
    let Some(d) = resolved.as_dict() else { return Ok(None) };
    if let Some(Object::Array(a)) = d.get(leaf_key).map(|o| doc.resolve(o)).transpose()? {
        let hit = a.chunks_exact(2).find(|p| key_of(&p[0]).as_ref() == Some(key));
        return Ok(hit.map(|p| p[1].clone()));
    }
    let Some(Object::Array(kids)) = d.get("Kids").map(|o| doc.resolve(o)).transpose()? else { return Ok(None) };
    for kid in &kids {
        let kd = doc.resolve(kid)?;
        let limits = kd.as_dict().and_then(|k| k.get("Limits")).and_then(Object::as_array).map(<[Object]>::to_vec);
        let inside = match limits.as_deref() {
            Some([lo, hi]) => match (key_of(lo), key_of(hi)) {
                (Some(lo), Some(hi)) => lo <= *key && *key <= hi,
                _ => true,
            },
            // No usable /Limits: this kid has to be searched.
            _ => true,
        };
        if inside {
            if let Some(v) = find(doc, kid, leaf_key, key, depth + 1, seen)? {
                return Ok(Some(v));
            }
        }
    }
    Ok(None)
}

pub fn name_tree_entries(doc: &Document, root: &Object) -> Result<Vec<(Vec<u8>, Object)>, DocError> {
    Ok(entries(doc, root, "Names")?
        .into_iter()
        .filter_map(|(k, v)| match k {
            Key::Name(n) => Some((n, v)),
            Key::Number(_) => None,
        })
        .collect())
}

pub fn number_tree_entries(doc: &Document, root: &Object) -> Result<Vec<(i64, Object)>, DocError> {
    Ok(entries(doc, root, "Nums")?
        .into_iter()
        .filter_map(|(k, v)| match k {
            Key::Number(n) => Some((n, v)),
            Key::Name(_) => None,
        })
        .collect())
}

pub fn name_tree_get(doc: &Document, root: &Object, key: &[u8]) -> Result<Option<Object>, DocError> {
    lookup(doc, root, "Names", &Key::Name(key.to_vec()))
}

pub fn number_tree_get(doc: &Document, root: &Object, key: i64) -> Result<Option<Object>, DocError> {
    lookup(doc, root, "Nums", &Key::Number(key))
}
