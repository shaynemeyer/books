//! Chapter 31 (AcroForms): filling and editing interactive form fields —
//! text fields, checkboxes, radio groups, combo boxes and list boxes — while
//! updating `/V`, `/AS`, `/I`, and regenerating `/AP /N` via Chapter 32.

use crate::annot_write::encode_pdf_text;
use crate::appearance::{
    acroform_dr_fonts, clear_need_appearances, generate_checkbox_ap, generate_listbox_ap,
    generate_radio_ap, generate_text_field_ap, DefaultAppearance,
};
use crate::document::{DocError, Document};
use crate::forms::{self, Field, FieldKind};
use crate::object::{Dictionary, Name, ObjRef, Object};
use std::fmt;

#[derive(Debug)]
pub enum FormEditError {
    Doc(DocError),
    NoAcroForm,
    FieldNotFound(String),
    WrongFieldType { name: String, expected: &'static str, found: FieldKind },
    ReadOnly(String),
    TooLong { name: String, max_len: usize, actual: usize },
    InvalidOption { name: String, value: String },
    MissingObject(String),
}

impl fmt::Display for FormEditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormEditError::Doc(e) => write!(f, "{e}"),
            FormEditError::NoAcroForm => write!(f, "document has no /AcroForm"),
            FormEditError::FieldNotFound(n) => write!(f, "form field {n:?} not found"),
            FormEditError::WrongFieldType { name, expected, found } => {
                write!(f, "field {name:?} is {found:?}, expected {expected}")
            }
            FormEditError::ReadOnly(n) => write!(f, "field {n:?} is read-only"),
            FormEditError::TooLong { name, max_len, actual } => {
                write!(f, "value for {name:?} has {actual} characters, exceeding /MaxLen {max_len}")
            }
            FormEditError::InvalidOption { name, value } => {
                write!(f, "{value:?} is not a valid option for field {name:?}")
            }
            FormEditError::MissingObject(n) => write!(f, "field {n:?} is not an indirect object"),
        }
    }
}

impl std::error::Error for FormEditError {}

impl From<DocError> for FormEditError {
    fn from(e: DocError) -> Self {
        FormEditError::Doc(e)
    }
}

/// Options controlling form-field edits.
#[derive(Debug, Clone)]
pub struct FillOptions {
    /// Generate PDF 2.0-compliant `/AP /N` appearance streams and clear `/NeedAppearances`.
    pub regenerate_appearance: bool,
    /// Allow modifying a field that has the ReadOnly flag (bit 1) set.
    pub force_readonly: bool,
}

impl Default for FillOptions {
    fn default() -> Self {
        Self { regenerate_appearance: true, force_readonly: false }
    }
}

fn find_field(doc: &Document, name: &str) -> Result<(Field, String), FormEditError> {
    let Some(form) = forms::form(doc)? else {
        return Err(FormEditError::NoAcroForm);
    };
    let form_da = form.da.unwrap_or_else(|| "/Helv 0 Tf 0 g".into());
    let field = form
        .fields
        .into_iter()
        .find(|f| f.name == name)
        .ok_or_else(|| FormEditError::FieldNotFound(name.into()))?;
    Ok((field, form_da))
}

fn check_readonly(field: &Field, opts: &FillOptions) -> Result<(), FormEditError> {
    if !opts.force_readonly && (field.flags & 1) != 0 {
        return Err(FormEditError::ReadOnly(field.name.clone()));
    }
    Ok(())
}

fn widget_bw(doc: &Document, wdict: &Dictionary) -> f64 {
    if let Some(bs) = wdict.get("BS").and_then(|o| doc.resolve(o).ok()) {
        if let Some(w) = bs.as_dict().and_then(|d| d.get("W")).and_then(Object::as_f64) {
            return w.max(0.0);
        }
    }
    1.0
}

fn widget_align_q(doc: &Document, field_id: ObjRef, wdict: &Dictionary) -> i64 {
    wdict
        .get("Q")
        .and_then(Object::as_i64)
        .or_else(|| {
            doc.get(field_id)
                .ok()
                .and_then(|o| o.as_dict().and_then(|d| d.get("Q")).and_then(Object::as_i64))
        })
        .unwrap_or(0)
}

/// Set a text field's `/V` value, checking `ReadOnly` and `/MaxLen`, and
/// regenerating its widget `/AP /N` streams when requested.
pub fn set_text_field(
    doc: &mut Document,
    field_name: &str,
    value: &str,
    opts: &FillOptions,
) -> Result<(), FormEditError> {
    let (field, form_da) = find_field(doc, field_name)?;
    if field.kind != FieldKind::Text {
        return Err(FormEditError::WrongFieldType {
            name: field.name,
            expected: "Text",
            found: field.kind,
        });
    }
    check_readonly(&field, opts)?;
    if let Some(max_len) = field.max_len {
        let len = value.chars().count();
        if max_len > 0 && len > max_len as usize {
            return Err(FormEditError::TooLong {
                name: field.name,
                max_len: max_len as usize,
                actual: len,
            });
        }
    }
    let fid = field.id.ok_or_else(|| FormEditError::MissingObject(field.name.clone()))?;
    let Object::Dictionary(mut fdict) = doc.get(fid)? else {
        return Err(FormEditError::MissingObject(field.name));
    };
    fdict.insert(Name::new("V"), encode_pdf_text(value));
    doc.set(fid, Object::Dictionary(fdict));

    if opts.regenerate_appearance {
        let da = DefaultAppearance::parse(field.da.as_deref().unwrap_or(&form_da));
        let dr_fonts = acroform_dr_fonts(doc);
        for widget in &field.widgets {
            let Some(wid) = widget.id else { continue };
            let Object::Dictionary(mut wdict) = doc.get(wid)? else { continue };
            let mk = wdict.get("MK").and_then(|o| doc.resolve(o).ok()).and_then(|o| o.as_dict().cloned());
            let bw = widget_bw(doc, &wdict);
            let q = widget_align_q(doc, fid, &wdict);
            let ap_ref = generate_text_field_ap(
                doc,
                widget.rect,
                value,
                &da,
                q,
                field.flags,
                field.max_len,
                mk.as_ref(),
                bw,
                dr_fonts.as_ref(),
            );
            let mut ap = Dictionary::new();
            ap.insert(Name::new("N"), Object::Reference(ap_ref));
            wdict.insert(Name::new("AP"), Object::Dictionary(ap));
            doc.set(wid, Object::Dictionary(wdict));
        }
        clear_need_appearances(doc)?;
    }
    Ok(())
}

/// Toggle a checkbox field on or off. Discovers the widget's real on-state name
/// from `/AP /N` (falling back to `"Yes"`) so non-`/Yes` checkboxes work properly.
pub fn set_checkbox(
    doc: &mut Document,
    field_name: &str,
    checked: bool,
    opts: &FillOptions,
) -> Result<String, FormEditError> {
    let (field, _) = find_field(doc, field_name)?;
    if field.kind != FieldKind::CheckBox {
        return Err(FormEditError::WrongFieldType {
            name: field.name,
            expected: "CheckBox",
            found: field.kind,
        });
    }
    check_readonly(&field, opts)?;

    let on_state = field
        .widgets
        .iter()
        .find_map(|w| w.on_states.first().cloned())
        .unwrap_or_else(|| "Yes".into());
    let chosen = if checked { on_state.clone() } else { "Off".into() };

    let fid = field.id.ok_or_else(|| FormEditError::MissingObject(field.name.clone()))?;
    let Object::Dictionary(mut fdict) = doc.get(fid)? else {
        return Err(FormEditError::MissingObject(field.name));
    };
    fdict.insert(Name::new("V"), Object::Name(Name::new(&chosen)));
    doc.set(fid, Object::Dictionary(fdict));

    for widget in &field.widgets {
        let Some(wid) = widget.id else { continue };
        let Object::Dictionary(mut wdict) = doc.get(wid)? else { continue };
        let w_on = widget.on_states.first().cloned().unwrap_or_else(|| on_state.clone());
        let w_state = if checked { w_on.as_str() } else { "Off" };
        wdict.insert(Name::new("AS"), Object::Name(Name::new(w_state)));
        if opts.regenerate_appearance && !widget.has_appearance {
            let mk = wdict.get("MK").and_then(|o| doc.resolve(o).ok()).and_then(|o| o.as_dict().cloned());
            let bw = widget_bw(doc, &wdict);
            let states = generate_checkbox_ap(doc, widget.rect, &w_on, mk.as_ref(), bw);
            let mut ap = Dictionary::new();
            ap.insert(Name::new("N"), Object::Dictionary(states));
            wdict.insert(Name::new("AP"), Object::Dictionary(ap));
        }
        doc.set(wid, Object::Dictionary(wdict));
    }
    if opts.regenerate_appearance {
        clear_need_appearances(doc)?;
    }
    Ok(chosen)
}

/// Select `state` on a radio button group (updating parent `/V` and setting
/// `/AS` on every sibling widget so only the matching widget is active).
pub fn set_radio(
    doc: &mut Document,
    field_name: &str,
    state: &str,
    opts: &FillOptions,
) -> Result<(), FormEditError> {
    let (field, _) = find_field(doc, field_name)?;
    if field.kind != FieldKind::Radio {
        return Err(FormEditError::WrongFieldType {
            name: field.name,
            expected: "Radio",
            found: field.kind,
        });
    }
    check_readonly(&field, opts)?;

    let valid_states: Vec<String> = field
        .widgets
        .iter()
        .flat_map(|w| w.on_states.iter().cloned())
        .collect();
    if state != "Off" && !valid_states.is_empty() && !valid_states.iter().any(|s| s == state) {
        return Err(FormEditError::InvalidOption { name: field.name, value: state.into() });
    }

    let fid = field.id.ok_or_else(|| FormEditError::MissingObject(field.name.clone()))?;
    let Object::Dictionary(mut fdict) = doc.get(fid)? else {
        return Err(FormEditError::MissingObject(field.name));
    };
    fdict.insert(Name::new("V"), Object::Name(Name::new(state)));
    doc.set(fid, Object::Dictionary(fdict));

    for widget in &field.widgets {
        let Some(wid) = widget.id else { continue };
        let Object::Dictionary(mut wdict) = doc.get(wid)? else { continue };
        let matches = state != "Off" && widget.on_states.iter().any(|s| s == state);
        let w_state = if matches { state } else { "Off" };
        wdict.insert(Name::new("AS"), Object::Name(Name::new(w_state)));
        if opts.regenerate_appearance && !widget.has_appearance {
            let on_name = widget.on_states.first().cloned().unwrap_or_else(|| "On".into());
            let states = generate_radio_ap(doc, widget.rect, &on_name);
            let mut ap = Dictionary::new();
            ap.insert(Name::new("N"), Object::Dictionary(states));
            wdict.insert(Name::new("AP"), Object::Dictionary(ap));
        }
        doc.set(wid, Object::Dictionary(wdict));
    }
    if opts.regenerate_appearance {
        clear_need_appearances(doc)?;
    }
    Ok(())
}

/// Set one or more values on a combo box or list box (`/V` and `/I` indices),
/// matching either export values or display labels in `/Opt`.
pub fn set_choice(
    doc: &mut Document,
    field_name: &str,
    values: &[&str],
    opts: &FillOptions,
) -> Result<(), FormEditError> {
    let (field, form_da) = find_field(doc, field_name)?;
    if !matches!(field.kind, FieldKind::ComboBox | FieldKind::ListBox) {
        return Err(FormEditError::WrongFieldType {
            name: field.name,
            expected: "ComboBox or ListBox",
            found: field.kind,
        });
    }
    check_readonly(&field, opts)?;

    let editable_combo = field.kind == FieldKind::ComboBox && (field.flags & (1 << 18)) != 0;
    let multi_select = field.kind == FieldKind::ListBox && (field.flags & (1 << 21)) != 0;
    if values.len() > 1 && !multi_select {
        return Err(FormEditError::InvalidOption {
            name: field.name,
            value: "multiple selections require MultiSelect flag".into(),
        });
    }

    let mut exports: Vec<String> = Vec::with_capacity(values.len());
    let mut indices: Vec<i64> = Vec::new();
    for &v in values {
        if let Some((idx, (exp, _))) = field
            .options
            .iter()
            .enumerate()
            .find(|(_, (exp, disp))| exp == v || disp == v)
        {
            exports.push(exp.clone());
            indices.push(idx as i64);
        } else if editable_combo || field.options.is_empty() {
            exports.push(v.to_string());
        } else {
            return Err(FormEditError::InvalidOption { name: field.name, value: v.into() });
        }
    }

    let fid = field.id.ok_or_else(|| FormEditError::MissingObject(field.name.clone()))?;
    let Object::Dictionary(mut fdict) = doc.get(fid)? else {
        return Err(FormEditError::MissingObject(field.name));
    };
    if multi_select {
        fdict.insert(
            Name::new("V"),
            Object::Array(exports.iter().map(|s| encode_pdf_text(s)).collect()),
        );
    } else if let Some(first) = exports.first() {
        fdict.insert(Name::new("V"), encode_pdf_text(first));
    } else {
        fdict.remove("V");
    }
    if indices.is_empty() {
        fdict.remove("I");
    } else {
        fdict.insert(Name::new("I"), Object::Array(indices.into_iter().map(Object::Integer).collect()));
    }
    doc.set(fid, Object::Dictionary(fdict));

    if opts.regenerate_appearance {
        let da = DefaultAppearance::parse(field.da.as_deref().unwrap_or(&form_da));
        let dr_fonts = acroform_dr_fonts(doc);
        for widget in &field.widgets {
            let Some(wid) = widget.id else { continue };
            let Object::Dictionary(mut wdict) = doc.get(wid)? else { continue };
            let mk = wdict.get("MK").and_then(|o| doc.resolve(o).ok()).and_then(|o| o.as_dict().cloned());
            let bw = widget_bw(doc, &wdict);
            let ap_ref = if field.kind == FieldKind::ListBox {
                generate_listbox_ap(doc, widget.rect, &field.options, &exports, &da, mk.as_ref(), bw, dr_fonts.as_ref())
            } else {
                let first = exports.first().cloned().unwrap_or_default();
                let shown = field
                    .options
                    .iter()
                    .find(|(exp, _)| exp == &first)
                    .map(|(_, disp)| disp.clone())
                    .unwrap_or(first);
                let q = widget_align_q(doc, fid, &wdict);
                generate_text_field_ap(doc, widget.rect, &shown, &da, q, 0, None, mk.as_ref(), bw, dr_fonts.as_ref())
            };
            let mut ap = Dictionary::new();
            ap.insert(Name::new("N"), Object::Reference(ap_ref));
            wdict.insert(Name::new("AP"), Object::Dictionary(ap));
            doc.set(wid, Object::Dictionary(wdict));
        }
        clear_need_appearances(doc)?;
    }
    Ok(())
}

/// Dispatch a CLI `FIELD=VALUE` edit based on the field's `/FT` type.
pub fn set_field_str(
    doc: &mut Document,
    field_name: &str,
    raw_value: &str,
    opts: &FillOptions,
) -> Result<(), FormEditError> {
    let (field, _) = find_field(doc, field_name)?;
    match field.kind {
        FieldKind::Text => set_text_field(doc, field_name, raw_value, opts),
        FieldKind::CheckBox => {
            let checked = matches!(
                raw_value.to_ascii_lowercase().as_str(),
                "true" | "1" | "yes" | "on" | "checked"
            );
            set_checkbox(doc, field_name, checked, opts).map(|_| ())
        }
        FieldKind::Radio => set_radio(doc, field_name, raw_value, opts),
        FieldKind::ComboBox => set_choice(doc, field_name, &[raw_value], opts),
        FieldKind::ListBox => {
            let parts: Vec<&str> = raw_value.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
            set_choice(doc, field_name, &parts, opts)
        }
        other => Err(FormEditError::WrongFieldType {
            name: field.name,
            expected: "editable field",
            found: other,
        }),
    }
}
