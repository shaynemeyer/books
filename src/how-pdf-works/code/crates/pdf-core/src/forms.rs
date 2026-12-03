//! Chapter 22: interactive forms (ISO 32000-1, 12.7). The catalog's
//! /AcroForm lists the root fields. Fields form a tree; terminal fields
//! hold a value and own one or more widget annotations that show it. A
//! field and its only widget may share one dictionary.

use crate::actions::{additional, ActionReport, Trigger};
use crate::annots::normal_appearance;
use crate::document::{DocError, Document};
use crate::object::{Dictionary, ObjRef, Object};
use crate::text::{decode_text, text_of, Rect};
use std::collections::HashSet;

/// The entries a field inherits from its ancestors (12.7.4.1), plus the
/// variable-text ones (12.7.4.3) and MaxLen, which are also inheritable.
pub const INHERITABLE: [&str; 7] = ["FT", "Ff", "V", "DV", "DA", "Q", "MaxLen"];

/// Field flags (Ff) by bit position, per field type.
pub const COMMON_FLAGS: [(u32, &str); 3] = [(1, "ReadOnly"), (2, "Required"), (3, "NoExport")];
pub const BUTTON_FLAGS: [(u32, &str); 4] = [(15, "NoToggleToOff"), (16, "Radio"), (17, "Pushbutton"), (26, "RadiosInUnison")];
pub const TEXT_FLAGS: [(u32, &str); 7] =
    [(13, "Multiline"), (14, "Password"), (21, "FileSelect"), (23, "DoNotSpellCheck"), (24, "DoNotScroll"), (25, "Comb"), (26, "RichText")];
pub const CHOICE_FLAGS: [(u32, &str); 6] = [(18, "Combo"), (19, "Edit"), (20, "Sort"), (22, "MultiSelect"), (23, "DoNotSpellCheck"), (27, "CommitOnSelChange")];

fn bit(ff: i64, n: u32) -> bool {
    ff & (1 << (n - 1)) != 0
}

#[derive(Debug, Clone, PartialEq)]
pub enum FieldKind {
    PushButton,
    CheckBox,
    Radio,
    Text,
    ComboBox,
    ListBox,
    Signature,
    /// No /FT anywhere up the tree.
    Unknown,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    None,
    Text(String),
    /// A button's state: a name such as /Yes or /Off.
    Name(String),
    /// Several selected options in a multi-select list.
    List(Vec<String>),
    /// A signature field's /V: the signature dictionary's object.
    Signature(Option<ObjRef>),
}

#[derive(Debug, Clone)]
pub struct Widget {
    pub id: Option<ObjRef>,
    pub page: Option<ObjRef>,
    pub rect: Rect,
    /// /AS, and the on-state names in its /AP /N dictionary.
    pub state: Option<String>,
    pub on_states: Vec<String>,
    pub has_appearance: bool,
    /// The widget's /A action: a push button's submit or reset.
    pub action: Option<crate::actions::ActionNode>,
}

#[derive(Debug, Clone)]
pub struct Field {
    /// The fully qualified name: partial names joined with periods.
    pub name: String,
    pub id: Option<ObjRef>,
    pub kind: FieldKind,
    pub flags: i64,
    pub value: Value,
    pub default: Value,
    /// /TU, the name to show users.
    pub tooltip: Option<String>,
    /// Choice fields: (export value, display text).
    pub options: Vec<(String, String)>,
    pub selected: Vec<i64>,
    pub max_len: Option<i64>,
    pub da: Option<String>,
    pub widgets: Vec<Widget>,
    pub actions: Vec<Trigger>,
}

impl Field {
    pub fn flag_names(&self) -> Vec<&'static str> {
        let specific: &[(u32, &str)] = match self.kind {
            FieldKind::PushButton | FieldKind::CheckBox | FieldKind::Radio => &BUTTON_FLAGS,
            FieldKind::Text => &TEXT_FLAGS,
            FieldKind::ComboBox | FieldKind::ListBox => &CHOICE_FLAGS,
            _ => &[],
        };
        COMMON_FLAGS.iter().chain(specific).filter(|(b, _)| bit(self.flags, *b)).map(|(_, n)| *n).collect()
    }
}

#[derive(Debug, Clone, Default)]
pub struct Form {
    pub fields: Vec<Field>,
    pub need_appearances: bool,
    /// Bit 1 SignaturesExist, bit 2 AppendOnly.
    pub sig_flags: i64,
    /// Fully qualified names in calculation order (/CO).
    pub calculation_order: Vec<String>,
    pub da: Option<String>,
    /// The form also has XFA data, which pdf-core does not read.
    pub has_xfa: bool,
    pub warnings: Vec<String>,
}

const MAX_DEPTH: usize = crate::limits::FIELD_DEPTH;

fn name_of(o: &Object) -> Option<String> {
    o.as_name().map(|n| String::from_utf8_lossy(&n.0).into_owned())
}

fn value_of(doc: &Document, o: Option<&Object>, kind: &FieldKind) -> Value {
    let Some(o) = o else { return Value::None };
    if *kind == FieldKind::Signature {
        return Value::Signature(o.as_reference());
    }
    match doc.resolve(o).unwrap_or(Object::Null) {
        Object::String(s) => Value::Text(decode_text(&s.bytes)),
        // From PDF 1.5 a text field's value may be a stream (errata, 12.7.5.3).
        Object::Stream(s) => Value::Text(crate::filters::decode_stream(&s).map(|b| decode_text(&b)).unwrap_or_default()),
        Object::Name(n) => Value::Name(String::from_utf8_lossy(&n.0).into_owned()),
        Object::Array(a) => Value::List(a.iter().filter_map(|x| text_of(Some(x))).collect()),
        _ => Value::None,
    }
}

/// Read the form: walk /Fields, carrying inheritable entries down, and
/// collect terminal fields with their widgets.
pub fn form(doc: &Document) -> Result<Option<Form>, DocError> {
    let catalog = doc.catalog()?;
    let Some(Object::Dictionary(af)) = catalog.get("AcroForm").map(|o| doc.resolve(o)).transpose()? else { return Ok(None) };
    let mut f = Form {
        need_appearances: af.get("NeedAppearances") == Some(&Object::Boolean(true)),
        sig_flags: af.get("SigFlags").and_then(|o| doc.resolve(o).ok()).and_then(|o| o.as_i64()).unwrap_or(0),
        da: text_of(af.get("DA")),
        has_xfa: af.get("XFA").is_some(),
        ..Form::default()
    };
    // Page objects by widget, from each page's /Annots, for widgets
    // without /P.
    let (pages, _) = crate::pages::pages(doc)?;
    let mut widget_page = std::collections::HashMap::new();
    for p in &pages {
        if let Some(Object::Array(a)) = p.dict.get("Annots").map(|o| doc.resolve(o)).transpose()? {
            for w in a.iter().filter_map(Object::as_reference) {
                widget_page.entry(w).or_insert(p.id);
            }
        }
    }
    let mut inherited = Dictionary::new();
    if let Some(da) = af.get("DA") {
        inherited.insert(crate::object::Name::new("DA"), da.clone());
    }
    if let Some(q) = af.get("Q") {
        inherited.insert(crate::object::Name::new("Q"), q.clone());
    }
    let roots = af.get("Fields").map(|o| doc.resolve(o)).transpose()?.and_then(|o| o.as_array().map(<[Object]>::to_vec)).unwrap_or_default();
    let mut seen = HashSet::new();
    let mut report = ActionReport::default();
    for r in &roots {
        walk(doc, r, "", &inherited, 0, &mut seen, &widget_page, &mut f, &mut report)?;
    }
    if let Some(Object::Array(co)) = af.get("CO").map(|o| doc.resolve(o)).transpose()? {
        for r in co.iter().filter_map(Object::as_reference) {
            match f.fields.iter().find(|x| x.id == Some(r)) {
                Some(x) => f.calculation_order.push(x.name.clone()),
                None => f.warnings.push(format!("/CO lists {r}, which is not a terminal field")),
            }
        }
    }
    f.warnings.extend(report.warnings);
    Ok(Some(f))
}

/// Is a kid a field rather than only a widget? A kid with a partial name
/// /T or kids of its own is a field. A widget without /T is a widget, even
/// if it repeats /FT (ReportLab's radio buttons do).
fn is_field(d: &Dictionary) -> bool {
    let widget = d.get("Subtype").and_then(name_of).as_deref() == Some("Widget");
    d.get("T").is_some() || d.get("Kids").is_some() || (d.get("FT").is_some() && !widget)
}

#[allow(clippy::too_many_arguments)]
fn walk(
    doc: &Document,
    node: &Object,
    parent_name: &str,
    inherited: &Dictionary,
    depth: usize,
    seen: &mut HashSet<ObjRef>,
    widget_page: &std::collections::HashMap<ObjRef, ObjRef>,
    f: &mut Form,
    report: &mut ActionReport,
) -> Result<(), DocError> {
    let id = node.as_reference();
    if let Some(r) = id {
        if !seen.insert(r) {
            f.warnings.push(format!("field {r} appears twice in the field tree; skipped"));
            return Ok(());
        }
    }
    if depth > MAX_DEPTH {
        f.warnings.push("field tree is too deep".into());
        return Ok(());
    }
    let Object::Dictionary(d) = doc.resolve(node)? else { return Ok(()) };
    let mut here = inherited.clone();
    for k in INHERITABLE {
        if let Some(v) = d.get(k) {
            here.insert(crate::object::Name::new(k), v.clone());
        }
    }
    let partial = text_of(d.get("T"));
    if partial.as_deref().is_some_and(|p| p.contains('.')) {
        f.warnings.push(format!("partial name {:?} contains a period", partial.as_deref().unwrap()));
    }
    let name = match (&partial, parent_name.is_empty()) {
        (Some(p), true) => p.clone(),
        (Some(p), false) => format!("{parent_name}.{p}"),
        (None, _) => parent_name.to_string(),
    };
    let kids = d.get("Kids").map(|o| doc.resolve(o)).transpose()?.and_then(|o| o.as_array().map(<[Object]>::to_vec)).unwrap_or_default();
    // Kids that are fields make this a non-terminal field; kids that are
    // only widgets belong to this field.
    let mut widget_kids = Vec::new();
    for k in &kids {
        let kd = doc.resolve(k)?;
        match kd.as_dict() {
            Some(kd) if is_field(kd) => walk(doc, k, &name, &here, depth + 1, seen, widget_page, f, report)?,
            Some(_) => widget_kids.push(k.clone()),
            None => {}
        }
    }
    let terminal = kids.is_empty() || !widget_kids.is_empty();
    if !terminal {
        return Ok(());
    }
    let ft = here.get("FT").and_then(name_of);
    let ff = here.get("Ff").and_then(|o| doc.resolve(o).ok()).and_then(|o| o.as_i64()).unwrap_or(0);
    let kind = match ft.as_deref() {
        Some("Btn") if bit(ff, 17) => FieldKind::PushButton,
        Some("Btn") if bit(ff, 16) => FieldKind::Radio,
        Some("Btn") => FieldKind::CheckBox,
        Some("Tx") => FieldKind::Text,
        Some("Ch") if bit(ff, 18) => FieldKind::ComboBox,
        Some("Ch") => FieldKind::ListBox,
        Some("Sig") => FieldKind::Signature,
        _ => FieldKind::Unknown,
    };
    // Widgets: the kids, or the field itself when merged with its widget.
    let widget_objs: Vec<Object> = if widget_kids.is_empty() { node.as_reference().map(Object::Reference).into_iter().collect() } else { widget_kids };
    let mut widgets = Vec::new();
    for w in &widget_objs {
        let wid = w.as_reference();
        let Object::Dictionary(wd) = doc.resolve(w)? else { continue };
        if wd.get("Subtype").and_then(name_of).as_deref() != Some("Widget") && wid == id && widget_objs.len() == 1 && wd.get("Rect").is_none() {
            continue; // a field with no widget at all
        }
        let state = wd.get("AS").and_then(name_of);
        let on_states = match wd.get("AP").map(|o| doc.resolve(o)).transpose()? {
            Some(Object::Dictionary(ap)) => match ap.get("N").map(|o| doc.resolve(o)).transpose()? {
                Some(Object::Dictionary(n)) => n.iter().map(|(k, _)| String::from_utf8_lossy(k.as_bytes()).into_owned()).filter(|k| k != "Off").collect(),
                _ => vec![],
            },
            _ => vec![],
        };
        widgets.push(Widget {
            id: wid,
            page: wd.get("P").and_then(Object::as_reference).or_else(|| wid.and_then(|w| widget_page.get(&w).copied())),
            rect: wd.get("Rect").and_then(|o| doc.resolve(o).ok()).and_then(|o| Rect::from_object(&o)).unwrap_or(Rect { x0: 0.0, y0: 0.0, x1: 0.0, y1: 0.0 }),
            has_appearance: normal_appearance(doc, &wd, state.as_deref())?.is_some(),
            action: match wd.get("A") {
                Some(a) => crate::actions::read_action(doc, a, report)?,
                None => None,
            },
            state,
            on_states,
        });
    }
    let options = match d.get("Opt").map(|o| doc.resolve(o)).transpose()? {
        Some(Object::Array(a)) => a
            .iter()
            .map(|o| match doc.resolve(o).unwrap_or(Object::Null) {
                Object::Array(pair) if pair.len() == 2 => (text_of(pair.first()).unwrap_or_default(), text_of(pair.get(1)).unwrap_or_default()),
                other => {
                    let t = text_of(Some(&other)).unwrap_or_default();
                    (t.clone(), t)
                }
            })
            .collect(),
        _ => vec![],
    };
    let mut actions = Vec::new();
    additional(doc, d.get("AA"), &format!("field {name}"), &mut actions, report)?;
    let mut field = Field {
        id,
        kind: kind.clone(),
        flags: ff,
        value: value_of(doc, here.get("V"), &kind),
        default: value_of(doc, here.get("DV"), &kind),
        tooltip: text_of(d.get("TU")),
        options,
        selected: d.get("I").and_then(Object::as_array).map(|a| a.iter().filter_map(Object::as_i64).collect()).unwrap_or_default(),
        max_len: here.get("MaxLen").and_then(|o| doc.resolve(o).ok()).and_then(|o| o.as_i64()),
        da: text_of(here.get("DA")),
        widgets,
        actions,
        name,
    };
    if kind == FieldKind::PushButton && !matches!(field.value, Value::None) {
        f.warnings.push(format!("push button {} has a /V, which it shall not use", field.name));
        field.value = Value::None;
    }
    // Buttons: /V should equal the widget's /AS; when they differ, /AS
    // decides the appearance (errata, 12.7.5.2.4).
    if matches!(kind, FieldKind::CheckBox | FieldKind::Radio) {
        let on: Vec<&str> = field.widgets.iter().filter_map(|w| w.state.as_deref()).filter(|s| *s != "Off").collect();
        if let Value::Name(v) = &field.value {
            if v != "Off" && !on.contains(&v.as_str()) {
                f.warnings.push(format!("{}: /V is /{v} but no widget's /AS is", field.name));
            }
        }
    }
    f.fields.push(field);
    Ok(())
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::None => write!(f, "(none)"),
            Value::Text(t) => write!(f, "{t:?}"),
            Value::Name(n) => write!(f, "/{n}"),
            Value::List(l) => write!(f, "{l:?}"),
            Value::Signature(Some(r)) => write!(f, "signature {r}"),
            Value::Signature(None) => write!(f, "signature (direct)"),
        }
    }
}
