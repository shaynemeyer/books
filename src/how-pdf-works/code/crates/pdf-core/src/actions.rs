//! Chapter 21: actions (ISO 32000-1, 12.6). An action is a dictionary
//! whose /S names what to do: go to a place, open a URI, run a named
//! command, submit a form, run JavaScript. Actions chain through /Next,
//! which may be one action or an array, so they form a tree. pdf-core reads
//! actions and reports them; it never performs them, and never runs
//! JavaScript.

use crate::document::{DocError, Document};
use crate::nav::{resolve_destination, Destination};
use crate::object::{Dictionary, ObjRef, Object};
use crate::text::{decode_text, text_of};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    GoTo(Option<Destination>),
    /// Another file: its file specification and the destination there.
    GoToR { file: Option<String>, dest: Option<Object>, new_window: Option<bool> },
    GoToE { file: Option<String> },
    Launch { file: Option<String> },
    Uri { uri: String, is_map: bool },
    /// NextPage, PrevPage, FirstPage, LastPage or a viewer's own names.
    Named(String),
    /// The script's text, as stored; never run.
    JavaScript(String),
    SubmitForm { url: Option<String>, flags: i64, fields: usize },
    ResetForm { flags: i64, fields: usize },
    ImportData { file: Option<String> },
    Hide { hide: bool },
    SetOcgState { entries: usize },
    /// Any other type, by name: Thread, Sound, Movie, Rendition, Trans,
    /// GoTo3DView, RichMediaExecute and anything unknown.
    Other(String),
}

/// One action and the actions that follow it.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionNode {
    pub action: Action,
    pub next: Vec<ActionNode>,
}

impl ActionNode {
    /// Depth-first: this action, then each of its /Next subtrees in order.
    pub fn flatten(&self) -> Vec<&Action> {
        let mut out = vec![&self.action];
        for n in &self.next {
            out.extend(n.flatten());
        }
        out
    }
}

/// What went wrong reading actions, kept rather than fatal.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActionReport {
    pub warnings: Vec<String>,
}

const MAX_ACTIONS: usize = crate::limits::ACTIONS;

/// The text of a file specification: a string, or a dictionary's /UF or /F.
pub fn file_spec(doc: &Document, o: Option<&Object>) -> Option<String> {
    match doc.resolve(o?).ok()? {
        Object::String(s) => Some(decode_text(&s.bytes)),
        Object::Dictionary(d) => text_of(d.get("UF")).or_else(|| text_of(d.get("F"))),
        _ => None,
    }
}

fn name(o: Option<&Object>) -> Option<String> {
    o.and_then(Object::as_name).map(|n| String::from_utf8_lossy(&n.0).into_owned())
}

fn count(doc: &Document, o: Option<&Object>) -> usize {
    o.and_then(|o| doc.resolve(o).ok()).and_then(|o| o.as_array().map(<[Object]>::len)).unwrap_or(0)
}

/// Read an action and its /Next tree. A /Next that leads back to an action
/// already read is reported and cut, so a loop cannot run forever.
pub fn read_action(doc: &Document, obj: &Object, report: &mut ActionReport) -> Result<Option<ActionNode>, DocError> {
    let mut seen = HashSet::new();
    let mut budget = MAX_ACTIONS;
    read(doc, obj, &mut seen, &mut budget, report)
}

fn read(doc: &Document, obj: &Object, seen: &mut HashSet<ObjRef>, budget: &mut usize, report: &mut ActionReport) -> Result<Option<ActionNode>, DocError> {
    if let Some(r) = obj.as_reference() {
        if !seen.insert(r) {
            report.warnings.push(format!("action {r} is reached twice through /Next; the loop is cut"));
            return Ok(None);
        }
    }
    if *budget == 0 {
        report.warnings.push(format!("more than {MAX_ACTIONS} actions; the rest are ignored"));
        return Ok(None);
    }
    *budget -= 1;
    let Object::Dictionary(d) = doc.resolve(obj)? else {
        report.warnings.push(format!("an action is a {}, not a dictionary", obj.kind()));
        return Ok(None);
    };
    let action = parse(doc, &d)?;
    let mut next = Vec::new();
    match d.get("Next") {
        None => {}
        Some(n) => {
            // /Next is a dictionary or an array of them (12.6.2). Resolve a
            // reference to see which, keeping the reference for the check.
            let items: Vec<Object> = match (n, doc.resolve(n)?) {
                (_, Object::Array(a)) => a,
                (orig, _) => vec![orig.clone()],
            };
            for item in &items {
                if let Some(node) = read(doc, item, seen, budget, report)? {
                    next.push(node);
                }
            }
        }
    }
    Ok(Some(ActionNode { action, next }))
}

fn parse(doc: &Document, d: &Dictionary) -> Result<Action, DocError> {
    let get = |k: &str| d.get(k).map(|o| doc.resolve(o)).transpose();
    Ok(match name(d.get("S")).as_deref() {
        Some("GoTo") => Action::GoTo(match d.get("D") {
            Some(dest) => resolve_destination(doc, dest)?,
            None => None,
        }),
        Some("GoToR") => Action::GoToR {
            file: file_spec(doc, d.get("F")),
            dest: get("D")?,
            new_window: match get("NewWindow")? {
                Some(Object::Boolean(b)) => Some(b),
                _ => None,
            },
        },
        Some("GoToE") => Action::GoToE { file: file_spec(doc, d.get("F")) },
        Some("Launch") => Action::Launch { file: file_spec(doc, d.get("F")) },
        // URI is a 7-bit ASCII string (12.6.4.7); read it as bytes.
        Some("URI") => Action::Uri {
            uri: match get("URI")? {
                Some(Object::String(s)) => String::from_utf8_lossy(&s.bytes).into_owned(),
                _ => String::new(),
            },
            is_map: get("IsMap")? == Some(Object::Boolean(true)),
        },
        Some("Named") => Action::Named(name(d.get("N")).unwrap_or_default()),
        Some("JavaScript") => Action::JavaScript(match get("JS")? {
            Some(Object::String(s)) => decode_text(&s.bytes),
            Some(Object::Stream(s)) => match crate::filters::decode_stream(&s) {
                Ok(b) => decode_text(&b),
                Err(e) => format!("(script could not be decoded: {e})"),
            },
            _ => String::new(),
        }),
        Some("SubmitForm") => Action::SubmitForm {
            url: file_spec(doc, d.get("F")),
            flags: get("Flags")?.and_then(|o| o.as_i64()).unwrap_or(0),
            fields: count(doc, d.get("Fields")),
        },
        Some("ResetForm") => Action::ResetForm { flags: get("Flags")?.and_then(|o| o.as_i64()).unwrap_or(0), fields: count(doc, d.get("Fields")) },
        Some("ImportData") => Action::ImportData { file: file_spec(doc, d.get("F")) },
        Some("Hide") => Action::Hide { hide: get("H")? != Some(Object::Boolean(false)) },
        Some("SetOCGState") => Action::SetOcgState { entries: count(doc, d.get("State")) },
        Some(other) => Action::Other(other.to_string()),
        None => Action::Other(String::new()),
    })
}

/// Where an action can be attached, for reports.
#[derive(Debug, Clone, PartialEq)]
pub struct Trigger {
    /// "OpenAction", "catalog AA /WC", "page 3 AA /O", "names /JavaScript foo", ...
    pub at: String,
    pub action: ActionNode,
}

/// Every document-level action: /OpenAction, the catalog's /AA, the
/// JavaScript name tree, and each page's /AA.
pub fn document_actions(doc: &Document, report: &mut ActionReport) -> Result<Vec<Trigger>, DocError> {
    let mut out = Vec::new();
    let catalog = doc.catalog()?;
    if let Some(oa) = catalog.get("OpenAction") {
        // /OpenAction is a destination (array) or an action (dictionary).
        match doc.resolve(oa)? {
            Object::Array(_) => out.push(Trigger { at: "OpenAction (destination)".into(), action: ActionNode { action: Action::GoTo(resolve_destination(doc, oa)?), next: vec![] } }),
            _ => {
                if let Some(a) = read_action(doc, oa, report)? {
                    out.push(Trigger { at: "OpenAction".into(), action: a });
                }
            }
        }
    }
    additional(doc, catalog.get("AA"), "catalog", &mut out, report)?;
    if let Some(Object::Dictionary(names)) = catalog.get("Names").map(|o| doc.resolve(o)).transpose()? {
        if let Some(tree) = names.get("JavaScript") {
            for (k, v) in crate::trees::name_tree_entries(doc, tree)? {
                if let Some(a) = read_action(doc, &v, report)? {
                    out.push(Trigger { at: format!("names /JavaScript ({})", decode_text(&k)), action: a });
                }
            }
        }
    }
    let (pages, _) = crate::pages::pages(doc)?;
    for (i, p) in pages.iter().enumerate() {
        additional(doc, p.dict.get("AA"), &format!("page {}", i + 1), &mut out, report)?;
    }
    Ok(out)
}

/// The entries of an additional-actions dictionary, in key order.
pub fn additional(doc: &Document, aa: Option<&Object>, owner: &str, out: &mut Vec<Trigger>, report: &mut ActionReport) -> Result<(), DocError> {
    let Some(aa) = aa else { return Ok(()) };
    let Object::Dictionary(d) = doc.resolve(aa)? else { return Ok(()) };
    let mut keys: Vec<_> = d.iter().collect();
    keys.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    for (k, v) in keys {
        if let Some(a) = read_action(doc, v, report)? {
            out.push(Trigger { at: format!("{owner} AA /{}", String::from_utf8_lossy(k.as_bytes())), action: a });
        }
    }
    Ok(())
}

impl std::fmt::Display for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let opt = |s: &Option<String>| s.clone().unwrap_or_else(|| "?".into());
        match self {
            Action::GoTo(Some(d)) => write!(f, "GoTo {d}"),
            Action::GoTo(None) => write!(f, "GoTo (destination not found)"),
            Action::GoToR { file, dest, .. } => write!(f, "GoToR {} {}", opt(file), dest.as_ref().map(|d| d.to_string()).unwrap_or_default()),
            Action::GoToE { file } => write!(f, "GoToE {}", opt(file)),
            Action::Launch { file } => write!(f, "Launch {}", opt(file)),
            Action::Uri { uri, is_map } => write!(f, "URI {uri}{}", if *is_map { " (IsMap)" } else { "" }),
            Action::Named(n) => write!(f, "Named /{n}"),
            Action::JavaScript(js) => {
                let one: String = js.split_whitespace().collect::<Vec<_>>().join(" ");
                let short: String = one.chars().take(60).collect();
                write!(f, "JavaScript ({} chars, not run): {short}{}", js.chars().count(), if one.chars().count() > 60 { "…" } else { "" })
            }
            Action::SubmitForm { url, flags, fields } => write!(f, "SubmitForm to {} (flags {flags}, {fields} fields listed)", opt(url)),
            Action::ResetForm { flags, fields } => write!(f, "ResetForm (flags {flags}, {fields} fields listed)"),
            Action::ImportData { file } => write!(f, "ImportData {}", opt(file)),
            Action::Hide { hide } => write!(f, "Hide ({})", if *hide { "hide" } else { "show" }),
            Action::SetOcgState { entries } => write!(f, "SetOCGState ({entries} entries)"),
            Action::Other(s) => write!(f, "{}", if s.is_empty() { "(no /S)" } else { s }),
        }
    }
}
