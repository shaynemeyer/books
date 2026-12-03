//! Chapter 26: PDF/A and PDF/UA claims, and a subset of the checks they
//! imply.
//!
//! A file claims conformance in its XMP metadata: the PDF/A identification
//! schema (`pdfaid:part`, `conformance`, `rev`) and the PDF/UA one
//! (`pdfuaid:part`, `rev`). `claims` reads them. `check` runs the rules
//! below against a profile and reports each one as passed, failed or not
//! applicable.
//!
//! The rules are a subset. Each one carries the clause and test number
//! that the veraPDF validation profiles give the same requirement, so a
//! finding here can be compared with veraPDF's report. Rules that need a
//! font parser, an ICC parser, or a judgment about content (most of
//! PDF/UA) are not attempted. Passing this module's checks does not make a
//! file conforming; failing one means it is not.

use crate::document::{DocError, Document};
use crate::object::{Dictionary, ObjRef, Object, Stream};
use crate::xmp::Property;
use std::collections::HashSet;

pub const NS_PDFAID: &str = "http://www.aiim.org/pdfa/ns/id/";
pub const NS_PDFUAID: &str = "http://www.aiim.org/pdfua/ns/id/";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    PdfA2,
    PdfA4,
    PdfUa1,
    PdfUa2,
}

impl Profile {
    pub fn name(self) -> &'static str {
        match self {
            Profile::PdfA2 => "PDF/A-2",
            Profile::PdfA4 => "PDF/A-4",
            Profile::PdfUa1 => "PDF/UA-1",
            Profile::PdfUa2 => "PDF/UA-2",
        }
    }
    pub fn from_name(s: &str) -> Option<Profile> {
        Some(match s.to_ascii_lowercase().replace(['/', '-'], "").as_str() {
            "pdfa2" => Profile::PdfA2,
            "pdfa4" => Profile::PdfA4,
            "pdfua1" => Profile::PdfUa1,
            "pdfua2" => Profile::PdfUa2,
            _ => return None,
        })
    }
    fn is_a(self) -> bool {
        matches!(self, Profile::PdfA2 | Profile::PdfA4)
    }
}

/// What the XMP metadata says the file conforms to.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Claims {
    pub pdfa_part: Option<String>,
    pub pdfa_conformance: Option<String>,
    pub pdfa_rev: Option<String>,
    pub pdfua_part: Option<String>,
    pub pdfua_rev: Option<String>,
}

impl Claims {
    /// The profiles this module can check for the claims made.
    pub fn profiles(&self) -> Vec<Profile> {
        let mut out = Vec::new();
        match self.pdfa_part.as_deref() {
            Some("2") => out.push(Profile::PdfA2),
            Some("4") => out.push(Profile::PdfA4),
            _ => {}
        }
        match self.pdfua_part.as_deref() {
            Some("1") => out.push(Profile::PdfUa1),
            Some("2") => out.push(Profile::PdfUa2),
            _ => {}
        }
        out
    }
}

fn first(all: &[Property], ns: &str, name: &str) -> Option<String> {
    all.iter().find(|p| p.ns == ns && p.name == name).and_then(|p| p.values.first().cloned())
}

pub fn claims(doc: &Document) -> Result<Claims, DocError> {
    let Some(Ok(x)) = crate::docinfo::xmp(doc)? else { return Ok(Claims::default()) };
    Ok(Claims {
        pdfa_part: first(&x.all, NS_PDFAID, "part"),
        pdfa_conformance: first(&x.all, NS_PDFAID, "conformance"),
        pdfa_rev: first(&x.all, NS_PDFAID, "rev"),
        pdfua_part: first(&x.all, NS_PDFUAID, "part"),
        pdfua_rev: first(&x.all, NS_PDFUAID, "rev"),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Pass,
    Fail,
}

#[derive(Debug, Clone)]
pub struct Finding {
    /// Clause and test number in the veraPDF profile, e.g. "6.1.3-2".
    pub rule: &'static str,
    /// What the rule requires, in this library's words.
    pub requirement: &'static str,
    pub outcome: Outcome,
    /// Where it failed (up to a few places), or a note.
    pub detail: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Report {
    pub profile: Profile,
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn failed(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| f.outcome == Outcome::Fail)
    }
}

/// Collects findings: `rule(id, requirement)` then any number of
/// `fail(detail)`; a rule with no failures passes.
struct Out {
    findings: Vec<Finding>,
}

impl Out {
    fn rule(&mut self, rule: &'static str, requirement: &'static str) {
        self.findings.push(Finding { rule, requirement, outcome: Outcome::Pass, detail: Vec::new() });
    }
    fn fail(&mut self, detail: impl Into<String>) {
        let f = self.findings.last_mut().expect("rule before fail");
        f.outcome = Outcome::Fail;
        if f.detail.len() < 5 {
            f.detail.push(detail.into());
        }
    }
    fn check(&mut self, rule: &'static str, requirement: &'static str, ok: bool, detail: impl Into<String>) {
        self.rule(rule, requirement);
        if !ok {
            self.fail(detail);
        }
    }
}

fn name(o: Option<&Object>) -> Option<String> {
    o.and_then(Object::as_name).map(|n| String::from_utf8_lossy(&n.0).into_owned())
}

// ----------------------------------------------------------- object walk

/// Every dictionary and stream reachable from the trailer, each indirect
/// object once, with the key it was found under and its parent's key.
struct Node {
    id: Option<ObjRef>,
    parent_key: String,
    key: String,
    dict: Dictionary,
    stream: Option<Stream>,
}

const MAX_NODES: usize = 200_000;

fn walk(doc: &Document) -> Vec<Node> {
    let mut out = Vec::new();
    let mut seen: HashSet<ObjRef> = HashSet::new();
    // (object, id if indirect, parent key, key)
    let mut stack: Vec<(Object, Option<ObjRef>, String, String)> = vec![(Object::Dictionary(doc.trailer().clone()), None, String::new(), "trailer".into())];
    while let Some((obj, id, parent_key, key)) = stack.pop() {
        if out.len() >= MAX_NODES {
            break;
        }
        match obj {
            Object::Reference(r) => {
                if seen.insert(r) {
                    if let Ok(o) = doc.get(r) {
                        stack.push((o, Some(r), parent_key, key));
                    }
                }
            }
            Object::Array(items) => {
                for item in items.into_iter().rev() {
                    stack.push((item, None, parent_key.clone(), key.clone()));
                }
            }
            Object::Dictionary(d) => {
                for (k, v) in d.iter().collect::<Vec<_>>().into_iter().rev() {
                    // /Parent and /P point back up the tree; following them
                    // adds nothing and loses the more useful key.
                    if !matches!(k.as_bytes(), b"Parent" | b"P" | b"Prev" | b"Last" | b"IRT" | b"Popup") || !matches!(v, Object::Reference(_)) {
                        stack.push((v.clone(), None, key.clone(), String::from_utf8_lossy(k.as_bytes()).into_owned()));
                    }
                }
                out.push(Node { id, parent_key, key, dict: d, stream: None });
            }
            Object::Stream(s) => {
                for (k, v) in s.dict.iter().collect::<Vec<_>>().into_iter().rev() {
                    stack.push((v.clone(), None, key.clone(), String::from_utf8_lossy(k.as_bytes()).into_owned()));
                }
                out.push(Node { id, parent_key, key, dict: s.dict.clone(), stream: Some(s) });
            }
            _ => {}
        }
    }
    out
}

fn at(n: &Node) -> String {
    match n.id {
        Some(id) => format!("{id}"),
        None => format!("/{} in /{}", n.key, n.parent_key),
    }
}

// ------------------------------------------------------- content checks

/// Fonts used for rendering, glyphs with no Unicode mapping, and content
/// outside both tagged content and artifacts, for every page.
#[derive(Default)]
struct ContentScan {
    /// (base font, embedded, kind is Type3) for fonts shown in a mode other than 3.
    fonts: Vec<(String, bool, bool)>,
    unmapped: Vec<String>,
    untagged: usize,
    /// One entry per BMC/BDC: Some(true) tagged (MCID), Some(false) artifact, None neither.
    marks: Vec<Option<bool>>,
}

impl ContentScan {
    fn covered(&self) -> bool {
        self.marks.iter().any(Option::is_some)
    }
}

impl crate::interp::Device for ContentScan {
    fn begin_marked_content(&mut self, tag: &str, p: Option<&Dictionary>) {
        let mark = if tag == "Artifact" {
            Some(false)
        } else if p.and_then(|p| p.get("MCID")).is_some() {
            Some(true)
        } else {
            None
        };
        self.marks.push(mark);
    }
    fn end_marked_content(&mut self) {
        self.marks.pop();
    }
    fn show_glyph(&mut self, g: &crate::interp::ShownGlyph, _gs: &crate::interp::GraphicsState) {
        if !self.covered() {
            self.untagged += 1;
        }
        if g.render_mode != 3 {
            let f = &g.font;
            let entry = (f.base_font.clone(), f.embedded.is_some(), f.kind == crate::fonts::FontKind::Type3);
            if !self.fonts.contains(&entry) {
                self.fonts.push(entry);
            }
        }
        if g.glyph.source == crate::fonts::TextSource::None && self.unmapped.len() < 5 && !self.unmapped.contains(&g.font.base_font) {
            self.unmapped.push(g.font.base_font.clone());
        }
    }
    fn fill_path(&mut self, _p: &crate::interp::Path, _r: crate::interp::FillRule, _gs: &crate::interp::GraphicsState) {
        if !self.covered() {
            self.untagged += 1;
        }
    }
    fn stroke_path(&mut self, _p: &crate::interp::Path, _gs: &crate::interp::GraphicsState) {
        if !self.covered() {
            self.untagged += 1;
        }
    }
    fn draw_image(&mut self, _d: &Document, _i: &crate::interp::ImageSource, _r: &Dictionary, _gs: &crate::interp::GraphicsState) {
        if !self.covered() {
            self.untagged += 1;
        }
    }
}

// ------------------------------------------------------------------ check

/// Run every rule of `profile` that this module implements.
pub fn check(doc: &Document, profile: Profile) -> Result<Report, DocError> {
    let mut o = Out { findings: Vec::new() };
    let catalog = doc.catalog()?;
    let claims = claims(doc)?;
    let nodes = walk(doc);
    let (pages, _) = crate::pages::pages(doc)?;
    let mut scan = ContentScan::default();
    for p in pages.iter().take(500) {
        let mut it = crate::interp::Interpreter::new(doc, std::mem::take(&mut scan));
        it.run_page(p)?;
        scan = it.device;
    }
    let mut report = crate::actions::ActionReport::default();
    let mut annots = Vec::new();
    for p in &pages {
        for a in crate::annots::annotations(doc, p, &mut report)? {
            annots.push((p.dict.clone(), a));
        }
    }
    if profile.is_a() {
        check_a(doc, profile, &claims, &catalog, &nodes, &scan, &annots, &mut o)?;
    } else {
        check_ua(doc, profile, &claims, &catalog, &pages, &scan, &annots, &mut o)?;
    }
    Ok(Report { profile, findings: o.findings })
}

/// Rule numbers: PDF/A-2 first, PDF/A-4 second.
fn pick(p: Profile, a2: &'static str, a4: &'static str) -> &'static str {
    if p == Profile::PdfA2 { a2 } else { a4 }
}

#[allow(clippy::too_many_arguments)]
fn check_a(
    doc: &Document,
    p: Profile,
    claims: &Claims,
    catalog: &Dictionary,
    nodes: &[Node],
    scan: &ContentScan,
    annots: &[(Dictionary, crate::annots::Annotation)],
    o: &mut Out,
) -> Result<(), DocError> {
    let a4 = p == Profile::PdfA4;
    let src = doc.source();
    let head = src.read_vec(0, 64).map_err(DocError::Io)?;

    // 6.1.2: header at byte 0, right version, binary marker.
    let major = if a4 { b'2' } else { b'1' };
    let line_end = head.iter().position(|&b| b == b'\r' || b == b'\n').unwrap_or(head.len());
    let header_ok = doc.base == 0 && line_end == 8 && head.starts_with(b"%PDF-") && head[5] == major && head[6] == b'.' && head[7].is_ascii_digit() && (a4 || head[7] <= b'7');
    o.check("6.1.2-1", "the header is at byte 0 and names the right version", header_ok, String::from_utf8_lossy(&head[..line_end.min(16)]).into_owned());
    let mut i = line_end;
    while i < head.len() && (head[i] == b'\r' || head[i] == b'\n') {
        i += 1;
    }
    let marker = head.get(i) == Some(&b'%') && head.len() > i + 4 && head[i + 1..i + 5].iter().all(|&b| b > 127);
    o.check("6.1.2-2", "a comment of four bytes above 127 follows the header", marker, "no binary marker");

    // 6.1.3: trailer.
    let id_ok = matches!(doc.trailer().get("ID"), Some(Object::Array(a)) if !a.is_empty());
    o.check("6.1.3-1", "the trailer has a file identifier, /ID", id_ok, "no /ID");
    o.check("6.1.3-2", "the file is not encrypted", doc.trailer().get("Encrypt").is_none(), "/Encrypt in the trailer");
    let len = src.len();
    let tail = src.read_vec(len.saturating_sub(1024), 1024).map_err(DocError::Io)?;
    let after = tail.windows(5).rposition(|w| w == b"%%EOF").map(|e| &tail[e + 5..]);
    let after_ok = matches!(after, Some(b"" | b"\n" | b"\r" | b"\r\n"));
    o.check("6.1.3-3", "nothing follows the last %%EOF but one end-of-line", after_ok, format!("{} bytes after %%EOF", after.map_or(0, <[u8]>::len)));
    if a4 {
        let info = doc.trailer().get("Info").map(|i| doc.resolve(i)).transpose()?;
        let piece = catalog.get("PieceInfo").is_some();
        o.check("6.1.3-4", "no Info dictionary unless the catalog has /PieceInfo", info.is_none() || piece, "/Info present");
        if let Some(Object::Dictionary(d)) = &info {
            o.check("6.1.3-5", "an Info dictionary holds only /ModDate", d.len() == 1 && d.get("ModDate").is_some(), format!("{} entries", d.len()));
        }
    }

    // Streams: length, external data, filters.
    o.rule(pick(p, "6.1.7.1-1", "6.1.6.1-1"), "every stream's /Length is right");
    for n in nodes {
        if let (Some(s), Some(_)) = (&n.stream, n.id) {
            if s.length_source == crate::object::LengthSource::Searched {
                o.fail(format!("{}: /Length does not match", at(n)));
            }
        }
    }
    o.rule(pick(p, "6.1.7.1-3", "6.1.6.1-2"), "no stream refers to external data (/F, /FFilter, /FDecodeParms)");
    for n in nodes.iter().filter(|n| n.stream.is_some()) {
        if ["F", "FFilter", "FDecodeParms"].iter().any(|k| n.dict.get(k).is_some()) {
            o.fail(at(n));
        }
    }
    o.rule(pick(p, "6.1.7.2-1", "6.1.6.2-1"), "only standard filters, and not LZWDecode");
    for n in nodes.iter().filter(|n| n.stream.is_some()) {
        let names: Vec<String> = match n.dict.get("Filter") {
            Some(Object::Array(a)) => a.iter().filter_map(|x| name(Some(x))).collect(),
            other => name(other).into_iter().collect(),
        };
        for f in names {
            let ok = matches!(f.as_str(), "ASCIIHexDecode" | "ASCII85Decode" | "FlateDecode" | "RunLengthDecode" | "CCITTFaxDecode" | "JBIG2Decode" | "DCTDecode" | "JPXDecode");
            if !ok {
                o.fail(format!("{}: /{f}", at(n)));
            }
        }
    }
    if a4 {
        let v = name(catalog.get("Version"));
        let ok = v.as_deref().is_none_or(|v| v.len() == 3 && v.starts_with("2.") && v.as_bytes()[2].is_ascii_digit());
        o.check("6.1.12-1", "a catalog /Version, if present, is 2.x", ok, format!("/Version /{}", v.unwrap_or_default()));
    }

    // Output intents.
    let intents = catalog.get("OutputIntents").map(|x| doc.resolve(x)).transpose()?;
    let pdfa_intents = intents
        .as_ref()
        .and_then(Object::as_array)
        .map(|a| a.iter().filter_map(|i| doc.resolve(i).ok()).filter(|i| i.as_dict().and_then(|d| name(d.get("S"))).as_deref() == Some("GTS_PDFA1")).count())
        .unwrap_or(0);
    if a4 {
        o.check("6.2.3-4", "at most one PDF/A output intent", pdfa_intents <= 1, format!("{pdfa_intents} output intents with /S /GTS_PDFA1"));
    }

    // Graphics state, images, forms.
    o.rule("6.2.5-1", "no transfer functions (/TR) in graphics state dictionaries");
    for n in nodes.iter().filter(|n| n.parent_key == "ExtGState" || n.dict.type_name().as_deref() == Some("ExtGState")) {
        if n.dict.get("TR").is_some() {
            o.fail(at(n));
        }
    }
    o.rule(pick(p, "6.2.8-1", "6.2.7.1-1"), "no image has /Alternates");
    let images: Vec<&Node> = nodes.iter().filter(|n| n.stream.is_some() && name(n.dict.get("Subtype")).as_deref() == Some("Image")).collect();
    for n in &images {
        if n.dict.get("Alternates").is_some() {
            o.fail(at(n));
        }
    }
    o.rule(pick(p, "6.2.8-3", "6.2.7.1-3"), "no image asks to be interpolated");
    for n in &images {
        if matches!(n.dict.get("Interpolate"), Some(Object::Boolean(true))) {
            o.fail(at(n));
        }
    }
    o.rule(pick(p, "6.2.9-2", "6.2.8.2-1"), "no reference XObjects (/Ref in a form)");
    for n in nodes.iter().filter(|n| n.stream.is_some() && name(n.dict.get("Subtype")).as_deref() == Some("Form")) {
        if n.dict.get("Ref").is_some() {
            o.fail(at(n));
        }
    }

    // Fonts.
    o.rule(pick(p, "6.2.11.4.1-1", "6.2.10.4.1-1"), "every font used for rendering is embedded");
    for (base, embedded, type3) in &scan.fonts {
        if !embedded && !type3 {
            o.fail(format!("{base} is not embedded"));
        }
    }

    // Annotations and forms.
    o.rule("6.3.1-1", "only permitted annotation types");
    let allowed: &[&str] = &["Text", "Link", "FreeText", "Line", "Square", "Circle", "Polygon", "PolyLine", "Highlight", "Underline", "Squiggly", "StrikeOut", "Stamp", "Caret", "Ink", "Popup", "Widget", "PrinterMark", "TrapNet", "Watermark", "Redact"];
    for (_, a) in annots {
        let extra_a4 = a4 && a.subtype == "Projection";
        let extra_a2 = !a4 && a.subtype == "FileAttachment";
        if !allowed.contains(&a.subtype.as_str()) && !extra_a4 && !extra_a2 {
            o.fail(format!("/{} at {}", a.subtype, a.id.map_or("a direct object".into(), |i| i.to_string())));
        }
    }
    o.rule("6.3.2-1", "every annotation but a pop-up has flags (/F)");
    for (_, a) in annots {
        let zero = a.rect.width() == 0.0 && a.rect.height() == 0.0;
        if a.subtype != "Popup" && a.dict.get("F").is_none() && !(a4 && zero) {
            o.fail(format!("/{} at {}", a.subtype, a.id.map_or("a direct object".into(), |i| i.to_string())));
        }
    }
    o.rule("6.3.2-2", "annotation flags have Print set and Invisible, Hidden, NoView and ToggleNoView clear");
    for (_, a) in annots {
        if a.dict.get("F").is_some() && (a.flags & 0b1_0010_0011 != 0 || a.flags & 4 == 0) {
            o.fail(format!("/{} with flags {}", a.subtype, a.flags));
        }
    }
    o.rule("6.4.1-1", if a4 { "no widget annotation has an action (/A)" } else { "no widget annotation has /A or /AA" });
    for (_, a) in annots.iter().filter(|(_, a)| a.subtype == "Widget") {
        if a.dict.get("A").is_some() || (!a4 && a.dict.get("AA").is_some()) {
            o.fail(format!("widget at {}", a.id.map_or("a direct object".into(), |i| i.to_string())));
        }
    }
    let acro = catalog.get("AcroForm").map(|x| doc.resolve(x)).transpose()?.and_then(|x| x.as_dict().cloned());
    let need = acro.as_ref().is_some_and(|f| matches!(f.get("NeedAppearances"), Some(Object::Boolean(true))));
    o.check(pick(p, "6.4.1-3", "6.4.1-2"), "/NeedAppearances is absent or false", !need, "/NeedAppearances true");
    let xfa = acro.as_ref().is_some_and(|f| f.get("XFA").is_some());
    o.check("6.4.2-1", "no XFA forms", !xfa, "/XFA in /AcroForm");
    o.check("6.4.2-2", "no /NeedsRendering in the catalog", catalog.get("NeedsRendering").is_none(), "/NeedsRendering present");

    // Actions: any dictionary under /A, /OpenAction, /Next or in /AA.
    let action_nodes: Vec<&Node> = nodes.iter().filter(|n| matches!(n.key.as_str(), "A" | "OpenAction" | "Next") || n.parent_key == "AA").filter(|n| n.dict.get("S").is_some()).collect();
    let permitted: &[&str] = if a4 {
        &["GoTo", "GoToR", "GoToE", "Thread", "URI", "Named", "SubmitForm", "JavaScript", "RichMediaExecute", "GoToDp"]
    } else {
        &["GoTo", "GoToR", "GoToE", "Thread", "URI", "Named", "SubmitForm"]
    };
    o.rule(pick(p, "6.5.1-1", "6.6.1-1"), if a4 { "no forbidden actions (Launch, Sound, Movie, ResetForm, ImportData, Hide, ...)" } else { "no forbidden actions (Launch, JavaScript, ResetForm, Hide, ...)" });
    for n in &action_nodes {
        let s = name(n.dict.get("S")).unwrap_or_default();
        if !permitted.contains(&s.as_str()) {
            o.fail(format!("/{s} at {}", at(n)));
        }
    }
    o.rule(pick(p, "6.5.1-2", "6.6.1-2"), "named actions only NextPage, PrevPage, FirstPage, LastPage");
    for n in action_nodes.iter().filter(|n| name(n.dict.get("S")).as_deref() == Some("Named")) {
        let nm = name(n.dict.get("N")).unwrap_or_default();
        if !matches!(nm.as_str(), "NextPage" | "PrevPage" | "FirstPage" | "LastPage") {
            o.fail(format!("/{nm} at {}", at(n)));
        }
    }
    if !a4 {
        o.check("6.5.2-1", "no additional actions (/AA) on the catalog", catalog.get("AA").is_none(), "/AA in the catalog");
    }

    // Metadata and identification.
    let packet = crate::docinfo::xmp_packet(doc)?;
    o.check(pick(p, "6.6.2.1-1", "6.7.2.1-1"), "the catalog has an XMP /Metadata stream", packet.is_some(), "no /Metadata");
    if let Some(x) = &packet {
        let header = x.find("<?xpacket").and_then(|s| x[s..].find("?>").map(|e| &x[s..s + e])).unwrap_or("");
        o.check(pick(p, "6.6.2.1-2", "6.7.2.1-2"), "the xpacket header has no bytes attribute", !header.contains("bytes="), header.to_string());
        o.check(pick(p, "6.6.2.1-3", "6.7.2.1-3"), "the xpacket header has no encoding attribute", !header.contains("encoding="), header.to_string());
    }
    o.check(pick(p, "6.6.4-1", "6.7.3-1"), "the XMP has the PDF/A identification schema", claims.pdfa_part.is_some(), "no pdfaid:part");
    let want = if a4 { "4" } else { "2" };
    o.check(pick(p, "6.6.4-2", "6.7.3-2"), "pdfaid:part names this part", claims.pdfa_part.as_deref() == Some(want), format!("pdfaid:part {:?}", claims.pdfa_part));
    if a4 {
        let ok = claims.pdfa_conformance.as_deref().is_none_or(|c| c == "E" || c == "F");
        o.check("6.7.3-3", "pdfaid:conformance is absent, E or F", ok, format!("{:?}", claims.pdfa_conformance));
        o.check("6.7.3-5", "pdfaid:rev is 2020", claims.pdfa_rev.as_deref() == Some("2020"), format!("{:?}", claims.pdfa_rev));
    } else {
        let ok = matches!(claims.pdfa_conformance.as_deref(), Some("A" | "B" | "U"));
        o.check("6.6.4-3", "pdfaid:conformance is A, B or U", ok, format!("{:?}", claims.pdfa_conformance));
    }

    // Embedded files and optional content.
    let specs: Vec<&Node> = nodes.iter().filter(|n| n.dict.get("EF").is_some()).collect();
    o.rule(pick(p, "6.8-2", "6.9-2"), "embedded file specifications have /F and /UF");
    for n in &specs {
        if n.dict.get("F").is_none() || n.dict.get("UF").is_none() {
            o.fail(at(n));
        }
    }
    if a4 {
        o.rule("6.9-4", "embedded file specifications have /AFRelationship");
        for n in &specs {
            if n.dict.get("AFRelationship").is_none() {
                o.fail(at(n));
            }
        }
    }
    o.rule(pick(p, "6.9-1", "6.10-1"), "optional content configurations have a /Name");
    if let Some(Object::Dictionary(ocp)) = catalog.get("OCProperties").map(|x| doc.resolve(x)).transpose()? {
        let mut configs: Vec<Object> = ocp.get("D").cloned().into_iter().collect();
        if let Some(Object::Array(a)) = ocp.get("Configs").map(|x| doc.resolve(x)).transpose()? {
            configs.extend(a);
        }
        for c in configs {
            if let Ok(Object::Dictionary(d)) = doc.resolve(&c) {
                if d.get("Name").is_none() {
                    o.fail("a configuration without /Name");
                }
            }
        }
    }
    o.check(pick(p, "6.11-1", "6.12-1"), "no /Requirements in the catalog", catalog.get("Requirements").is_none(), "/Requirements present");
    Ok(())
}

/// The standard structure type an element maps to through /RoleMap.
fn struct_type(doc: &Document, role_map: &Dictionary, elem: &Object) -> Option<String> {
    let d = doc.resolve(elem).ok()?;
    let mut t = name(d.as_dict()?.get("S"))?;
    for _ in 0..8 {
        match role_map.get(&t).and_then(|x| name(Some(x))) {
            Some(next) if next != t => t = next,
            _ => break,
        }
    }
    Some(t)
}

#[allow(clippy::too_many_arguments)]
fn check_ua(
    doc: &Document,
    p: Profile,
    claims: &Claims,
    catalog: &Dictionary,
    pages: &[crate::pages::Page],
    scan: &ContentScan,
    annots: &[(Dictionary, crate::annots::Annotation)],
    o: &mut Out,
) -> Result<(), DocError> {
    let ua2 = p == Profile::PdfUa2;
    let ua = |one: &'static str, two: &'static str| if ua2 { two } else { one };

    let want = if ua2 { "2" } else { "1" };
    o.check("5-2", "pdfuaid:part names this part", claims.pdfua_part.as_deref() == Some(want), format!("pdfuaid:part {:?}", claims.pdfua_part));
    if ua2 {
        o.check("5-5", "pdfuaid:rev is 2024", claims.pdfua_rev.as_deref() == Some("2024"), format!("{:?}", claims.pdfua_rev));
    }
    let mark_info = catalog.get("MarkInfo").map(|x| doc.resolve(x)).transpose()?.and_then(|x| x.as_dict().cloned()).unwrap_or_default();
    o.check("6.2-1", "/MarkInfo has /Marked true", matches!(mark_info.get("Marked"), Some(Object::Boolean(true))), "not marked");
    if !ua2 {
        o.check("7.1-4", "/MarkInfo /Suspects is not true", !matches!(mark_info.get("Suspects"), Some(Object::Boolean(true))), "/Suspects true");
    }
    let root = catalog.get("StructTreeRoot").map(|x| doc.resolve(x)).transpose()?.and_then(|x| x.as_dict().cloned());
    o.check(ua("7.1-11", "8.2.1-1"), "the catalog has a structure tree (/StructTreeRoot)", root.is_some(), "no /StructTreeRoot");
    let title = crate::docinfo::xmp(doc)?.and_then(Result::ok).and_then(|x| x.title);
    o.check(ua("7.1-9", "8.11.1-1"), "the XMP has a dc:title", title.is_some(), "no dc:title");
    let prefs = catalog.get("ViewerPreferences").map(|x| doc.resolve(x)).transpose()?.and_then(|x| x.as_dict().cloned()).unwrap_or_default();
    o.check(ua("7.1-10", "8.11.2-1"), "/ViewerPreferences has /DisplayDocTitle true", matches!(prefs.get("DisplayDocTitle"), Some(Object::Boolean(true))), "title not displayed");
    let lang = crate::text::text_of(catalog.get("Lang"));
    if ua2 {
        o.check("8.4.4-1", "the catalog has a non-empty /Lang", lang.as_deref().is_some_and(|l| !l.is_empty()), "no /Lang");
    }
    if let Some(l) = &lang {
        let ok = !l.is_empty() && l.split('-').enumerate().all(|(i, part)| (1..=8).contains(&part.len()) && part.chars().all(|c| if i == 0 { c.is_ascii_alphabetic() } else { c.is_ascii_alphanumeric() }));
        o.check(ua("7.2-29", "8.4.4-2"), "/Lang is a language tag", ok, format!("/Lang ({l})"));
    }

    // Structure: figures need alternate text.
    if let Ok(Some(tree)) = crate::docinfo::structure(doc) {
        o.rule(ua("7.3-1", "8.2.5.28.2-1"), "every Figure has /Alt or /ActualText");
        let mut stack: Vec<&crate::docinfo::Content> = tree.iter().collect();
        while let Some(c) = stack.pop() {
            if let crate::docinfo::Content::Element(e) = c {
                let t = e.mapped.as_deref().unwrap_or(&e.kind);
                if t == "Figure" && e.alt.as_deref().is_none_or(str::is_empty) && e.actual_text.is_none() {
                    o.fail(format!("Figure {}", e.id.map_or("(direct)".into(), |i| i.to_string())));
                }
                stack.extend(e.kids.iter());
            }
        }
    }

    // Annotations: tab order, tagging, descriptions.
    o.rule(ua("7.18.3-1", "8.9.3.3-1"), if ua2 { "pages with annotations have /Tabs (A, W or S)" } else { "pages with annotations have /Tabs /S" });
    for (i, pg) in pages.iter().enumerate() {
        if annots.iter().any(|(d, _)| d == &pg.dict) {
            let tabs = name(pg.dict.get("Tabs"));
            let ok = if ua2 { matches!(tabs.as_deref(), Some("A" | "W" | "S")) } else { tabs.as_deref() == Some("S") };
            if !ok {
                o.fail(format!("page {} has /Tabs {:?}", i + 1, tabs));
            }
        }
    }
    let parent_tree = root.as_ref().and_then(|r| r.get("ParentTree")).cloned();
    let role_map = root.as_ref().and_then(|r| r.get("RoleMap")).map(|x| doc.resolve(x)).transpose()?.and_then(|x| x.as_dict().cloned()).unwrap_or_default();
    let parent_type = |a: &crate::annots::Annotation| -> Option<String> {
        let key = a.dict.get("StructParent")?.as_i64()?;
        let elem = crate::trees::number_tree_get(doc, parent_tree.as_ref()?, key).ok()??;
        struct_type(doc, &role_map, &elem)
    };
    let visible = |a: &crate::annots::Annotation| a.flags & 2 == 0;
    o.rule(ua("7.18.5-1", "8.2.5.20-1"), if ua2 { "links are inside Link or Reference structure elements" } else { "links are inside Link structure elements" });
    for (_, a) in annots.iter().filter(|(_, a)| a.subtype == "Link" && visible(a)) {
        let t = parent_type(a);
        let ok = matches!(t.as_deref(), Some("Link")) || (ua2 && matches!(t.as_deref(), Some("Reference")));
        if !ok {
            o.fail(format!("link {} is under {:?}", a.id.map_or("(direct)".into(), |i| i.to_string()), t));
        }
    }
    if !ua2 {
        o.rule("7.18.5-2", "links have a description in /Contents");
        for (_, a) in annots.iter().filter(|(_, a)| a.subtype == "Link" && visible(a)) {
            if a.contents.as_deref().is_none_or(str::is_empty) {
                o.fail(format!("link {}", a.id.map_or("(direct)".into(), |i| i.to_string())));
            }
        }
    }
    o.rule(ua("7.18.4-1", "8.10.1-1"), "widgets are inside Form structure elements");
    for (_, a) in annots.iter().filter(|(_, a)| a.subtype == "Widget" && visible(a)) {
        let t = parent_type(a);
        if t.as_deref() != Some("Form") {
            o.fail(format!("widget {} is under {:?}", a.id.map_or("(direct)".into(), |i| i.to_string()), t));
        }
    }

    // Content.
    o.check(ua("7.1-3", "8.2.2-1"), "all content is tagged or marked as an artifact", scan.untagged == 0, format!("{} drawing operations outside both", scan.untagged));
    o.rule(ua("7.21.4.1-1", "8.4.5.5.1-1"), "every font used for rendering is embedded");
    for (base, embedded, type3) in &scan.fonts {
        if !embedded && !type3 {
            o.fail(format!("{base} is not embedded"));
        }
    }
    o.rule(ua("7.21.7-1", "8.4.5.8-1"), "every glyph shown maps to Unicode");
    for f in &scan.unmapped {
        o.fail(format!("{f} has glyphs with no Unicode mapping"));
    }
    Ok(())
}
