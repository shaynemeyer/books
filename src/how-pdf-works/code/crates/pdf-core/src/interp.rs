//! Chapter 17: the content stream interpreter. It runs a page's operators,
//! keeps the graphics state, and sends everything that marks the page to a
//! `Device`. The device decides what marking means: a renderer paints
//! pixels (Volume 2), a text extractor collects glyphs (Chapter 19), an
//! inventory counts what was used (Chapter 20).

use crate::color::ColorSpace;
use crate::content::{expand_inline_dict, parse_content, string_bytes, InlineImage, Item, Matrix, Op};
use crate::document::{DocError, Document};
use crate::filters::decode_stream;
use crate::fonts::{Font, FontKind, Glyph};
use crate::object::{Dictionary, Name, ObjRef, Object, Stream};
use crate::pages::Page;
use crate::text::Rect;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

// ------------------------------------------------------------------ paths

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Segment {
    MoveTo(f64, f64),
    LineTo(f64, f64),
    CurveTo(f64, f64, f64, f64, f64, f64),
    Close,
}

/// A path in user space. The CTM in the graphics state maps it to the page.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Path {
    pub segments: Vec<Segment>,
    current: Option<(f64, f64)>,
    start: Option<(f64, f64)>,
}

impl Path {
    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    pub fn rect(x: f64, y: f64, w: f64, h: f64) -> Path {
        let mut p = Path::default();
        p.move_to(x, y);
        p.line_to(x + w, y);
        p.line_to(x + w, y + h);
        p.line_to(x, y + h);
        p.close();
        p
    }

    fn move_to(&mut self, x: f64, y: f64) {
        self.segments.push(Segment::MoveTo(x, y));
        self.current = Some((x, y));
        self.start = Some((x, y));
    }

    fn line_to(&mut self, x: f64, y: f64) {
        self.segments.push(Segment::LineTo(x, y));
        self.current = Some((x, y));
    }

    fn curve_to(&mut self, c: [f64; 6]) {
        self.segments.push(Segment::CurveTo(c[0], c[1], c[2], c[3], c[4], c[5]));
        self.current = Some((c[4], c[5]));
    }

    fn close(&mut self) {
        if self.current.is_some() {
            self.segments.push(Segment::Close);
            self.current = self.start;
        }
    }

    /// Bounding box of the points (control points included), in user space.
    pub fn bounds(&self) -> Option<Rect> {
        let mut pts = Vec::new();
        for s in &self.segments {
            match *s {
                Segment::MoveTo(x, y) | Segment::LineTo(x, y) => pts.push((x, y)),
                Segment::CurveTo(a, b, c, d, e, f) => pts.extend([(a, b), (c, d), (e, f)]),
                Segment::Close => {}
            }
        }
        let (x0, y0) = pts.iter().fold((f64::MAX, f64::MAX), |m, p| (m.0.min(p.0), m.1.min(p.1)));
        let (x1, y1) = pts.iter().fold((f64::MIN, f64::MIN), |m, p| (m.0.max(p.0), m.1.max(p.1)));
        (!pts.is_empty()).then_some(Rect { x0, y0, x1, y1 })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FillRule {
    NonZero,
    EvenOdd,
}

// --------------------------------------------------------- graphics state

#[derive(Debug, Clone)]
pub struct Color {
    pub space: Rc<ColorSpace>,
    pub components: Vec<f64>,
    /// For the Pattern space: the pattern's resource name and object.
    pub pattern: Option<(String, Object)>,
}

impl Color {
    pub fn black() -> Color {
        Color { space: Rc::new(ColorSpace::DeviceGray), components: vec![0.0], pattern: None }
    }

    pub fn rgb(&self) -> [f64; 3] {
        self.space.to_rgb(&self.components)
    }
}

#[derive(Debug, Clone)]
pub struct TextState {
    pub char_spacing: f64,
    pub word_spacing: f64,
    /// Tz / 100.
    pub horizontal_scale: f64,
    pub leading: f64,
    pub font: Option<Rc<Font>>,
    pub size: f64,
    pub render_mode: i64,
    pub rise: f64,
    pub knockout: bool,
}

/// The graphics state (ISO 32000-1, Tables 52 and 53, initial values).
#[derive(Debug, Clone)]
pub struct GraphicsState {
    pub ctm: Matrix,
    pub line_width: f64,
    pub line_cap: i64,
    pub line_join: i64,
    pub miter_limit: f64,
    pub dash: (Vec<f64>, f64),
    pub rendering_intent: String,
    pub flatness: f64,
    pub stroke: Color,
    pub fill: Color,
    pub stroke_alpha: f64,
    pub fill_alpha: f64,
    pub blend_mode: String,
    /// The /SMask of the last ExtGState, unless it was /None.
    pub soft_mask: Option<Object>,
    /// The CTM in effect when `/SMask` was established by `gs` (ISO 32000-2 §11.6.5.1).
    pub soft_mask_ctm: Matrix,
    /// Monotonic identifier for the active soft mask (0 when none), enabling O(1) mask caching.
    pub soft_mask_id: u64,
    pub alpha_is_shape: bool,
    /// Overprint for stroking (`/OP`), nonstroking (`/op`), and mode (`/OPM`).
    pub stroke_overprint: bool,
    pub fill_overprint: bool,
    pub overprint_mode: i64,
    /// Black point compensation (`/UseBlackPtComp`: `"ON"`, `"OFF"`, or `"Default"`).
    pub black_point_compensation: String,
    pub text: TextState,
}

impl GraphicsState {
    pub fn new(ctm: Matrix) -> GraphicsState {
        GraphicsState {
            ctm,
            line_width: 1.0,
            line_cap: 0,
            line_join: 0,
            miter_limit: 10.0,
            dash: (Vec::new(), 0.0),
            rendering_intent: "RelativeColorimetric".into(),
            flatness: 1.0,
            stroke: Color::black(),
            fill: Color::black(),
            stroke_alpha: 1.0,
            fill_alpha: 1.0,
            blend_mode: "Normal".into(),
            soft_mask: None,
            soft_mask_ctm: Matrix::IDENTITY,
            soft_mask_id: 0,
            alpha_is_shape: false,
            stroke_overprint: false,
            fill_overprint: false,
            overprint_mode: 0,
            black_point_compensation: "Default".into(),
            text: TextState {
                char_spacing: 0.0,
                word_spacing: 0.0,
                horizontal_scale: 1.0,
                leading: 0.0,
                font: None,
                size: 0.0,
                render_mode: 0,
                rise: 0.0,
                knockout: true,
            },
        }
    }
}

// ----------------------------------------------------------------- device

/// One glyph being shown, with the text rendering matrix (text space to
/// the page's default user space).
#[derive(Debug, Clone)]
pub struct ShownGlyph {
    pub glyph: Glyph,
    pub trm: Matrix,
    pub font: Rc<Font>,
    pub render_mode: i64,
    pub font_size: f64,
}

pub enum ImageSource<'a> {
    XObject { id: Option<ObjRef>, stream: &'a Stream },
    /// An inline image, with its dictionary already expanded.
    Inline { dict: &'a Dictionary, data: &'a [u8] },
}

/// What a device sees. Every method has an empty default, so a device
/// implements only what it needs.
#[allow(unused_variables)]
pub trait Device {
    fn save(&mut self) {}
    fn restore(&mut self) {}
    fn fill_path(&mut self, path: &Path, rule: FillRule, gs: &GraphicsState) {}
    fn stroke_path(&mut self, path: &Path, gs: &GraphicsState) {}
    /// Intersect the clip with a path (after the painting operator, 8.5.4).
    fn clip_path(&mut self, path: &Path, rule: FillRule, gs: &GraphicsState) {}
    fn show_glyph(&mut self, g: &ShownGlyph, gs: &GraphicsState) {}
    /// At ET; `clip` is true if a clipping render mode (4 to 7) was used.
    fn end_text(&mut self, clip: bool) {}
    fn draw_image(&mut self, doc: &Document, image: &ImageSource, resources: &Dictionary, gs: &GraphicsState) {}
    /// `sh`: paint a shading over the current clip.
    fn shade(&mut self, doc: &Document, shading: &Object, gs: &GraphicsState) {}
    fn begin_form(&mut self, id: Option<ObjRef>, form: &Dictionary, gs: &GraphicsState) {}
    fn end_form(&mut self) {}
    fn begin_marked_content(&mut self, tag: &str, properties: Option<&Dictionary>) {}
    fn end_marked_content(&mut self) {}
    /// Called for every operator, before it runs.
    fn operator(&mut self, op: &Op, depth: usize) {}
    /// False for devices that only collect text, structure or counts:
    /// the interpreter then skips work that only paints, such as running
    /// Type 3 glyph procedures (Chapter 25).
    fn paints(&self) -> bool {
        true
    }
}

// ------------------------------------------------------------ interpreter

#[derive(Debug, Clone, Default)]
pub struct InterpReport {
    pub operators: usize,
    pub warnings: Vec<String>,
}

/// Limits that keep a hostile file from running forever. These numbers
/// are this library's choices, not the standard's.
pub const MAX_SAVE_DEPTH: usize = crate::limits::SAVE_DEPTH;
pub const MAX_NESTING: usize = crate::limits::CONTENT_NESTING;
pub const MAX_OPERATORS: usize = crate::limits::OPERATORS;

pub struct Interpreter<'a, D: Device> {
    doc: &'a Document,
    pub device: D,
    gs: GraphicsState,
    stack: Vec<GraphicsState>,
    path: Path,
    pending_clip: Option<FillRule>,
    tm: Matrix,
    tlm: Matrix,
    in_text: bool,
    text_clip: bool,
    fonts: HashMap<ObjRef, Rc<Font>>,
    nesting: Vec<Option<ObjRef>>,
    hidden: HashSet<ObjRef>,
    /// One entry per BMC/BDC: is the content inside it visible?
    marked: Vec<bool>,
    compat: usize,
    /// Inside a d1 Type 3 glyph: color operators are ignored.
    uncolored: bool,
    /// Monotonic counter for soft-mask instances established by `gs`.
    next_soft_mask_id: u64,
    pub report: InterpReport,
}

fn name_of(o: &Object) -> Option<String> {
    o.as_name().map(|n| String::from_utf8_lossy(&n.0).into_owned())
}

fn nums(op: &Op) -> Vec<f64> {
    op.operands.iter().filter_map(Object::as_f64).collect()
}

impl<'a, D: Device> Interpreter<'a, D> {
    pub fn new(doc: &'a Document, device: D) -> Self {
        let hidden = hidden_groups(doc);
        Interpreter {
            doc,
            device,
            gs: GraphicsState::new(Matrix::IDENTITY),
            stack: Vec::new(),
            path: Path::default(),
            pending_clip: None,
            tm: Matrix::IDENTITY,
            tlm: Matrix::IDENTITY,
            in_text: false,
            text_clip: false,
            fonts: HashMap::new(),
            nesting: Vec::new(),
            hidden,
            marked: Vec::new(),
            compat: 0,
            uncolored: false,
            next_soft_mask_id: 1,
            report: InterpReport::default(),
        }
    }

    fn warn(&mut self, msg: String) {
        if self.report.warnings.len() < 1000 {
            self.report.warnings.push(msg);
        }
    }

    /// Run a page. The CTM starts as the identity: coordinates are reported
    /// in the page's default user space.
    pub fn run_page(&mut self, page: &Page) -> Result<(), DocError> {
        let data = page_contents(self.doc, &page.dict)?;
        let res = self.resources_of(&page.dict);
        self.gs = GraphicsState::new(Matrix::IDENTITY);
        self.run(&data, &res);
        Ok(())
    }

    fn resources_of(&self, d: &Dictionary) -> Dictionary {
        d.get("Resources").and_then(|r| self.doc.resolve(r).ok()).and_then(|r| r.as_dict().cloned()).unwrap_or_default()
    }

    /// Look up `name` in a resource category, keeping the reference.
    fn resource(&self, res: &Dictionary, category: &str, name: &str) -> Option<(Option<ObjRef>, Object)> {
        let cat = self.doc.resolve(res.get(category)?).ok()?;
        let entry = cat.as_dict()?.get(name)?.clone();
        let id = entry.as_reference();
        Some((id, self.doc.resolve(&entry).ok()?))
    }

    fn visible(&self) -> bool {
        self.marked.iter().all(|v| *v)
    }

    /// Run a content stream starting from an explicit graphics state and
    /// optional uncolored mode (used for tiling pattern cells, ISO 32000-2 §8.7.3).
    pub fn run_with_state(&mut self, data: &[u8], res: &Dictionary, initial_gs: GraphicsState, uncolored: bool) {
        let prev_gs = std::mem::replace(&mut self.gs, initial_gs);
        let prev_uncolored = self.uncolored;
        self.uncolored = uncolored;
        self.run(data, res);
        self.gs = prev_gs;
        self.uncolored = prev_uncolored;
    }

    /// Run a content stream with the given resources. Saves made inside it
    /// and not restored are restored at the end.
    pub fn run(&mut self, data: &[u8], res: &Dictionary) {
        let (items, parse) = parse_content(data);
        for w in parse.warnings {
            self.warn(w);
        }
        let depth = self.stack.len();
        let marked = self.marked.len();
        for item in &items {
            if self.report.operators >= MAX_OPERATORS {
                self.warn("operator limit reached".into());
                break;
            }
            self.report.operators += 1;
            match item {
                Item::Op(op) => {
                    self.device.operator(op, self.nesting.len());
                    self.execute(op, res);
                }
                Item::InlineImage(img) => self.inline_image(img, res),
            }
        }
        while self.stack.len() > depth {
            self.restore();
        }
        self.marked.truncate(marked);
    }

    fn save(&mut self) {
        if self.stack.len() >= MAX_SAVE_DEPTH {
            self.warn("q nested too deeply; ignored".into());
            return;
        }
        self.stack.push(self.gs.clone());
        self.device.save();
    }

    fn restore(&mut self) {
        match self.stack.pop() {
            Some(gs) => {
                self.gs = gs;
                self.device.restore();
            }
            None => self.warn("Q without q; ignored".into()),
        }
    }

    fn execute(&mut self, op: &Op, res: &Dictionary) {
        let n = nums(op);
        let need = |k: usize| n.len() >= k;
        match op.operator.as_str() {
            // ---- graphics state
            "q" => self.save(),
            "Q" => self.restore(),
            "cm" => match Matrix::from_operands(&op.operands) {
                Some(m) => self.gs.ctm = m.then(&self.gs.ctm),
                None => self.warn(format!("cm needs six numbers at {}", op.at)),
            },
            "w" if need(1) => self.gs.line_width = n[0],
            "J" if need(1) => self.gs.line_cap = n[0] as i64,
            "j" if need(1) => self.gs.line_join = n[0] as i64,
            "M" if need(1) => self.gs.miter_limit = n[0],
            "d" => {
                if let (Some(a), Some(p)) = (op.operands.first().and_then(Object::as_array), op.operands.get(1).and_then(Object::as_f64)) {
                    self.gs.dash = (a.iter().filter_map(Object::as_f64).collect(), p);
                }
            }
            "ri" => {
                if let Some(r) = op.operands.first().and_then(name_of) {
                    self.gs.rendering_intent = r;
                }
            }
            "i" if need(1) => self.gs.flatness = n[0],
            "gs" => {
                let name = op.operands.first().and_then(name_of).unwrap_or_default();
                match self.resource(res, "ExtGState", &name) {
                    Some((_, Object::Dictionary(d))) => self.ext_gstate(&d),
                    _ => self.warn(format!("ExtGState /{name} not found")),
                }
            }
            // ---- path construction
            "m" if need(2) => self.path.move_to(n[0], n[1]),
            "l" if need(2) => {
                if self.path.current.is_none() {
                    self.warn(format!("l with no current point at {}", op.at));
                    self.path.move_to(n[0], n[1]);
                } else {
                    self.path.line_to(n[0], n[1]);
                }
            }
            "c" if need(6) => self.curve([n[0], n[1], n[2], n[3], n[4], n[5]], op.at),
            "v" if need(4) => {
                let (x, y) = self.path.current.unwrap_or((n[0], n[1]));
                self.curve([x, y, n[0], n[1], n[2], n[3]], op.at);
            }
            "y" if need(4) => self.curve([n[0], n[1], n[2], n[3], n[2], n[3]], op.at),
            "h" => self.path.close(),
            "re" if need(4) => {
                let r = Path::rect(n[0], n[1], n[2], n[3]);
                self.path.segments.extend(r.segments);
                self.path.current = Some((n[0], n[1]));
                self.path.start = Some((n[0], n[1]));
            }
            // ---- painting
            "S" => self.paint(true, None),
            "s" => {
                self.path.close();
                self.paint(true, None)
            }
            "f" | "F" => self.paint_fill(FillRule::NonZero, false),
            "f*" => self.paint_fill(FillRule::EvenOdd, false),
            "B" => self.paint_fill(FillRule::NonZero, true),
            "B*" => self.paint_fill(FillRule::EvenOdd, true),
            "b" => {
                self.path.close();
                self.paint_fill(FillRule::NonZero, true)
            }
            "b*" => {
                self.path.close();
                self.paint_fill(FillRule::EvenOdd, true)
            }
            "n" => self.paint(false, None),
            "W" => self.pending_clip = Some(FillRule::NonZero),
            "W*" => self.pending_clip = Some(FillRule::EvenOdd),
            // ---- color
            "CS" | "cs" => {
                let stroke = op.operator == "CS";
                if let Some(o) = op.operands.first() {
                    match ColorSpace::load(self.doc, o, Some(res)) {
                        Ok(cs) => {
                            let c = Color { components: cs.initial(), space: Rc::new(cs), pattern: None };
                            self.set_color(stroke, c);
                        }
                        Err(e) => self.warn(format!("{}: {e}", op.operator)),
                    }
                }
            }
            "SC" | "SCN" | "sc" | "scn" => {
                let stroke = op.operator.starts_with('S');
                let mut c = if stroke { self.gs.stroke.clone() } else { self.gs.fill.clone() };
                c.components = n.clone();
                if let Some(Object::Name(p)) = op.operands.last() {
                    let pname = String::from_utf8_lossy(&p.0).into_owned();
                    match self.resource(res, "Pattern", &pname) {
                        Some((_, obj)) => c.pattern = Some((pname, obj)),
                        None => self.warn(format!("pattern /{pname} not found")),
                    }
                }
                self.set_color(stroke, c);
            }
            "G" | "g" if need(1) => self.set_device(op.operator == "G", "DefaultGray", ColorSpace::DeviceGray, &n[..1], res),
            "RG" | "rg" if need(3) => self.set_device(op.operator == "RG", "DefaultRGB", ColorSpace::DeviceRGB, &n[..3], res),
            "K" | "k" if need(4) => self.set_device(op.operator == "K", "DefaultCMYK", ColorSpace::DeviceCMYK, &n[..4], res),
            "sh" => {
                let name = op.operands.first().and_then(name_of).unwrap_or_default();
                match self.resource(res, "Shading", &name) {
                    Some((_, sh)) => {
                        if self.visible() {
                            self.device.shade(self.doc, &sh, &self.gs);
                        }
                    }
                    None => self.warn(format!("shading /{name} not found")),
                }
            }
            // ---- text objects and state
            "BT" => {
                if self.in_text {
                    self.warn(format!("BT inside a text object at {}", op.at));
                }
                self.in_text = true;
                self.text_clip = false;
                self.tm = Matrix::IDENTITY;
                self.tlm = Matrix::IDENTITY;
            }
            "ET" => {
                self.in_text = false;
                self.device.end_text(self.text_clip);
            }
            "Tc" if need(1) => self.gs.text.char_spacing = n[0],
            "Tw" if need(1) => self.gs.text.word_spacing = n[0],
            "Tz" if need(1) => self.gs.text.horizontal_scale = n[0] / 100.0,
            "TL" if need(1) => self.gs.text.leading = n[0],
            "Tr" if need(1) => self.gs.text.render_mode = n[0] as i64,
            "Ts" if need(1) => self.gs.text.rise = n[0],
            "Tf" => {
                let name = op.operands.first().and_then(name_of).unwrap_or_default();
                self.gs.text.size = op.operands.get(1).and_then(Object::as_f64).unwrap_or(0.0);
                self.gs.text.font = self.font(res, &name);
            }
            "Td" if need(2) => self.next_line(n[0], n[1]),
            "TD" if need(2) => {
                self.gs.text.leading = -n[1];
                self.next_line(n[0], n[1]);
            }
            "Tm" => {
                if let Some(m) = Matrix::from_operands(&op.operands) {
                    self.tm = m;
                    self.tlm = m;
                }
            }
            "T*" => self.next_line(0.0, -self.gs.text.leading),
            "Tj" => {
                if let Some(s) = op.operands.first().and_then(string_bytes) {
                    self.show(s, res);
                }
            }
            "'" => {
                self.next_line(0.0, -self.gs.text.leading);
                if let Some(s) = op.operands.first().and_then(string_bytes) {
                    self.show(s, res);
                }
            }
            "\"" if op.operands.len() == 3 => {
                self.gs.text.word_spacing = op.operands[0].as_f64().unwrap_or(0.0);
                self.gs.text.char_spacing = op.operands[1].as_f64().unwrap_or(0.0);
                self.next_line(0.0, -self.gs.text.leading);
                if let Some(s) = string_bytes(&op.operands[2]) {
                    self.show(s, res);
                }
            }
            "TJ" => {
                if let Some(arr) = op.operands.first().and_then(Object::as_array) {
                    for item in arr {
                        match item {
                            Object::String(s) => self.show(&s.bytes, res),
                            o => {
                                if let Some(adj) = o.as_f64() {
                                    self.adjust(adj);
                                }
                            }
                        }
                    }
                }
            }
            // ---- XObjects
            "Do" => {
                let name = op.operands.first().and_then(name_of).unwrap_or_default();
                match self.resource(res, "XObject", &name) {
                    Some((id, Object::Stream(s))) => self.xobject(id, &s, res),
                    _ => self.warn(format!("XObject /{name} not found")),
                }
            }
            // ---- marked content
            "BMC" => {
                let tag = op.operands.first().and_then(name_of).unwrap_or_default();
                self.marked.push(true);
                self.device.begin_marked_content(&tag, None);
            }
            "BDC" => {
                let tag = op.operands.first().and_then(name_of).unwrap_or_default();
                let props = match op.operands.get(1) {
                    Some(Object::Dictionary(d)) => Some(d.clone()),
                    Some(Object::Name(n)) => match self.resource(res, "Properties", &String::from_utf8_lossy(&n.0)) {
                        Some((id, Object::Dictionary(mut d))) => {
                            // Keep the OCG's own reference so visibility can be checked.
                            if let Some(id) = id {
                                d.insert(Name::new("__ref"), Object::Reference(id));
                            }
                            Some(d)
                        }
                        _ => None,
                    },
                    _ => None,
                };
                let shown = tag != "OC" || props.as_ref().is_none_or(|p| self.oc_visible(p));
                self.marked.push(shown);
                self.device.begin_marked_content(&tag, props.as_ref());
            }
            "EMC" => {
                if self.marked.pop().is_none() {
                    self.warn(format!("EMC without BMC/BDC at {}", op.at));
                } else {
                    self.device.end_marked_content();
                }
            }
            "MP" | "DP" => {}
            // ---- Type 3 glyphs
            "d0" => {}
            "d1" => self.uncolored = true,
            // ---- compatibility
            "BX" => self.compat += 1,
            "EX" => self.compat = self.compat.saturating_sub(1),
            other => {
                if crate::content::operand_count(other).is_some() {
                    self.warn(format!("{other} at {} has bad operands", op.at));
                } else if self.compat == 0 {
                    self.warn(format!("unknown operator {other} at {}", op.at));
                }
            }
        }
    }

    fn curve(&mut self, c: [f64; 6], at: usize) {
        if self.path.current.is_none() {
            self.warn(format!("curve with no current point at {at}"));
            self.path.move_to(c[0], c[1]);
        }
        self.path.curve_to(c);
    }

    fn paint_fill(&mut self, rule: FillRule, stroke: bool) {
        self.paint(stroke, Some(rule));
    }

    /// Paint (or not), then apply a pending clip, then end the path.
    fn paint(&mut self, stroke: bool, fill: Option<FillRule>) {
        let path = std::mem::take(&mut self.path);
        if self.visible() && !path.is_empty() {
            if let Some(rule) = fill {
                self.device.fill_path(&path, rule, &self.gs);
            }
            if stroke {
                self.device.stroke_path(&path, &self.gs);
            }
        }
        if let Some(rule) = self.pending_clip.take() {
            self.device.clip_path(&path, rule, &self.gs);
        }
    }

    fn set_color(&mut self, stroke: bool, c: Color) {
        if self.uncolored {
            return;
        }
        if stroke { self.gs.stroke = c } else { self.gs.fill = c }
    }

    fn set_device(&mut self, stroke: bool, default_name: &str, fallback: ColorSpace, c: &[f64], res: &Dictionary) {
        let cs = ColorSpace::load_default(self.doc, default_name, fallback, Some(res));
        self.set_color(stroke, Color { space: Rc::new(cs), components: c.to_vec(), pattern: None });
    }

    fn ext_gstate(&mut self, d: &Dictionary) {
        let has_nonstroke_op = d.get("op").is_some();
        for (k, v) in d.iter() {
            let v = self.doc.resolve(v).unwrap_or(Object::Null);
            match k.as_bytes() {
                b"LW" => self.gs.line_width = v.as_f64().unwrap_or(self.gs.line_width),
                b"LC" => self.gs.line_cap = v.as_i64().unwrap_or(self.gs.line_cap),
                b"LJ" => self.gs.line_join = v.as_i64().unwrap_or(self.gs.line_join),
                b"ML" => self.gs.miter_limit = v.as_f64().unwrap_or(self.gs.miter_limit),
                b"D" => {
                    if let Some([a, p]) = v.as_array() {
                        self.gs.dash = (a.as_array().unwrap_or(&[]).iter().filter_map(Object::as_f64).collect(), p.as_f64().unwrap_or(0.0));
                    }
                }
                b"RI" => self.gs.rendering_intent = name_of(&v).unwrap_or_default(),
                b"FL" => self.gs.flatness = v.as_f64().unwrap_or(1.0),
                b"OP" => {
                    if let Object::Boolean(b) = v {
                        self.gs.stroke_overprint = b;
                        // ISO 32000-2 Table 57: /OP sets both stroking and nonstroking
                        // overprint when /op is absent from the same ExtGState dictionary.
                        if !has_nonstroke_op {
                            self.gs.fill_overprint = b;
                        }
                    }
                }
                b"op" => {
                    if let Object::Boolean(b) = v {
                        self.gs.fill_overprint = b;
                    }
                }
                b"OPM" => self.gs.overprint_mode = v.as_i64().unwrap_or(self.gs.overprint_mode),
                b"UseBlackPtComp" => {
                    if let Some(name) = name_of(&v) {
                        self.gs.black_point_compensation = name;
                    }
                }
                b"CA" => self.gs.stroke_alpha = v.as_f64().unwrap_or(1.0),
                b"ca" => self.gs.fill_alpha = v.as_f64().unwrap_or(1.0),
                b"AIS" => self.gs.alpha_is_shape = v == Object::Boolean(true),
                b"TK" => self.gs.text.knockout = v != Object::Boolean(false),
                // BM may be an array; use the first mode (an older form).
                b"BM" => {
                    self.gs.blend_mode = match &v {
                        Object::Array(a) => a.first().and_then(name_of),
                        o => name_of(o),
                    }
                    .unwrap_or_else(|| "Normal".into())
                }
                b"SMask" => {
                    if name_of(&v).as_deref() == Some("None") {
                        self.gs.soft_mask = None;
                        self.gs.soft_mask_ctm = Matrix::IDENTITY;
                        self.gs.soft_mask_id = 0;
                    } else {
                        self.gs.soft_mask = Some(v);
                        self.gs.soft_mask_ctm = self.gs.ctm;
                        self.gs.soft_mask_id = self.next_soft_mask_id;
                        self.next_soft_mask_id = self.next_soft_mask_id.wrapping_add(1).max(1);
                    }
                }
                b"Font" => {
                    if let Some([f, size]) = d.get("Font").and_then(Object::as_array) {
                        if let (Some(id), Some(size)) = (f.as_reference(), size.as_f64()) {
                            self.gs.text.font = self.font_by_ref(id);
                            self.gs.text.size = size;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // ---- text

    fn font(&mut self, res: &Dictionary, name: &str) -> Option<Rc<Font>> {
        match self.resource(res, "Font", name) {
            Some((Some(id), _)) => self.font_by_ref(id),
            Some((None, Object::Dictionary(d))) => Some(Rc::new(Font::load(self.doc, &d))),
            _ => {
                self.warn(format!("font /{name} not found"));
                None
            }
        }
    }

    fn font_by_ref(&mut self, id: ObjRef) -> Option<Rc<Font>> {
        if let Some(f) = self.fonts.get(&id) {
            return Some(f.clone());
        }
        // Loaded by an earlier page? Parsing an embedded font program is
        // the most expensive step of reading a page (Chapter 25).
        if let Some(f) = self.doc.cached_font(id) {
            self.fonts.insert(id, f.clone());
            return Some(f);
        }
        let d = self.doc.get(id).ok()?.as_dict()?.clone();
        let f = Rc::new(Font::load(self.doc, &d));
        for w in &f.warnings {
            self.report.warnings.push(format!("font {id}: {w}"));
        }
        self.fonts.insert(id, f.clone());
        self.doc.remember_font(id, f.clone());
        Some(f)
    }

    fn next_line(&mut self, tx: f64, ty: f64) {
        self.tlm = Matrix::translate(tx, ty).then(&self.tlm);
        self.tm = self.tlm;
    }

    /// A number in a TJ array: thousandths of a text space unit, subtracted
    /// from the position (9.4.3).
    fn adjust(&mut self, n: f64) {
        let t = &self.gs.text;
        let vertical = t.font.as_ref().is_some_and(|f| f.is_vertical());
        let shift = -n / 1000.0 * t.size;
        self.tm = if vertical { Matrix::translate(0.0, shift) } else { Matrix::translate(shift * t.horizontal_scale, 0.0) }.then(&self.tm);
    }

    fn show(&mut self, s: &[u8], res: &Dictionary) {
        let Some(font) = self.gs.text.font.clone() else {
            self.warn("text shown with no font set".into());
            return;
        };
        if !self.in_text {
            self.warn("text shown outside BT/ET".into());
        }
        let vertical = font.is_vertical();
        for g in font.glyphs(s) {
            let t = &self.gs.text;
            let th = t.horizontal_scale;
            let trm = Matrix([t.size * th, 0.0, 0.0, t.size, 0.0, t.rise]).then(&self.tm).then(&self.gs.ctm);
            if t.render_mode >= 4 {
                self.text_clip = true;
            }
            let spacing = t.char_spacing + if g.word_space { t.word_spacing } else { 0.0 };
            let advance = if vertical {
                Matrix::translate(0.0, g.height * t.size + spacing)
            } else {
                Matrix::translate((g.width * t.size + spacing) * th, 0.0)
            };
            let shown = ShownGlyph { glyph: g, trm, font: font.clone(), render_mode: t.render_mode, font_size: t.size };
            if self.visible() {
                self.device.show_glyph(&shown, &self.gs);
                if font.kind == FontKind::Type3 && shown.render_mode != 3 && shown.render_mode != 7 && self.device.paints() {
                    self.type3_glyph(&font, &shown, res);
                }
            }
            self.tm = advance.then(&self.tm);
        }
    }

    /// Run a Type 3 glyph's content stream. Glyph space maps to text space
    /// by the FontMatrix, so the glyph's CTM is FontMatrix x Trm (9.6.5).
    fn type3_glyph(&mut self, font: &Rc<Font>, g: &ShownGlyph, res: &Dictionary) {
        let Some(name) = g.glyph.name.as_deref() else { return };
        let Some(procs) = &font.char_procs else { return };
        if self.nesting.len() >= MAX_NESTING {
            self.warn("Type 3 glyphs nested too deeply".into());
            return;
        }
        // A glyph is drawn many times; its procedure is read and inflated
        // once (Chapter 25).
        let decoded = match procs.get(name) {
            Some(Object::Reference(r)) => self.doc.decoded_content(Some(*r), None),
            Some(Object::Stream(s)) => self.doc.decoded_content(None, Some(s)),
            _ => return,
        };
        let data = match decoded {
            Ok(d) => d,
            Err(e) => return self.warn(format!("Type 3 glyph /{name}: {e}")),
        };
        let glyph_res = font.resources.clone().unwrap_or_else(|| res.clone());
        let (saved_tm, saved_tlm, saved_in_text, saved_unc) = (self.tm, self.tlm, self.in_text, self.uncolored);
        self.save();
        self.gs.ctm = font.font_matrix.then(&g.trm);
        self.in_text = false;
        self.nesting.push(None);
        self.run(&data, &glyph_res);
        self.nesting.pop();
        self.restore();
        (self.tm, self.tlm, self.in_text, self.uncolored) = (saved_tm, saved_tlm, saved_in_text, saved_unc);
    }

    // ---- XObjects and images

    fn xobject(&mut self, id: Option<ObjRef>, s: &Stream, res: &Dictionary) {
        if let Some(oc) = s.dict.get("OC").and_then(|o| self.doc.resolve(o).ok()) {
            if let Some(d) = oc.as_dict() {
                let mut d = d.clone();
                if let Some(r) = s.dict.get("OC").and_then(Object::as_reference) {
                    d.insert(Name::new("__ref"), Object::Reference(r));
                }
                if !self.oc_visible(&d) {
                    return;
                }
            }
        }
        match s.dict.get("Subtype").and_then(name_of).as_deref() {
            Some("Image") => {
                if self.visible() {
                    self.device.draw_image(self.doc, &ImageSource::XObject { id, stream: s }, res, &self.gs);
                }
            }
            Some("Form") => self.form(id, s, res),
            Some("PS") => self.warn("PostScript XObject ignored".into()),
            other => self.warn(format!("XObject with /Subtype {other:?} ignored")),
        }
    }

    /// Draw a form with the CTM set to `ctm` (then the form's own /Matrix
    /// applies first): how annotation appearances are placed (12.5.5).
    pub fn draw_form_at(&mut self, id: Option<ObjRef>, s: &Stream, ctm: Matrix, res: &Dictionary) {
        self.save();
        self.gs.ctm = ctm;
        self.form(id, s, res);
        self.restore();
    }

    /// Run a form XObject (8.10): save, concatenate /Matrix, clip to
    /// /BBox, run with its own resources, restore.
    fn form(&mut self, id: Option<ObjRef>, s: &Stream, res: &Dictionary) {
        if let Some(fid) = id.filter(|_| self.nesting.contains(&id)) {
            self.warn(format!("form {fid} draws itself; skipped"));
            return;
        }
        if self.nesting.len() >= MAX_NESTING {
            self.warn("forms nested too deeply".into());
            return;
        }
        let data = match self.doc.decoded_content(id, Some(s)) {
            Ok(d) => d,
            Err(e) => return self.warn(format!("form: {e}")),
        };
        // Forms without /Resources fall back to the page's (allowed for
        // files before PDF 1.2).
        let form_res = match s.dict.get("Resources") {
            Some(_) => self.resources_of(&s.dict),
            None => res.clone(),
        };
        let saved_path = std::mem::take(&mut self.path);
        self.save();
        if let Some(m) = s.dict.get("Matrix").and_then(|m| self.doc.resolve(m).ok()).and_then(|m| m.as_array().and_then(Matrix::from_operands)) {
            self.gs.ctm = m.then(&self.gs.ctm);
        }
        if let Some(bbox) = s.dict.get("BBox").and_then(|b| self.doc.resolve(b).ok()).and_then(|b| Rect::from_object(&b)) {
            let p = Path::rect(bbox.x0, bbox.y0, bbox.x1 - bbox.x0, bbox.y1 - bbox.y0);
            self.device.clip_path(&p, FillRule::NonZero, &self.gs);
        }
        self.device.begin_form(id, &s.dict, &self.gs);
        // ISO 32000-2 §11.6.6: a transparency group XObject (/Group /S /Transparency)
        // resets group-level transparency parameters before running its children so
        // they apply once when compositing the group onto its backdrop at end_form.
        let is_transparency_group = s
            .dict
            .get("Group")
            .and_then(|g| self.doc.resolve(g).ok())
            .and_then(|g| g.as_dict().and_then(|d| d.get("S")).and_then(name_of))
            .as_deref()
            == Some("Transparency");
        if is_transparency_group {
            self.gs.fill_alpha = 1.0;
            self.gs.stroke_alpha = 1.0;
            self.gs.blend_mode = "Normal".into();
            self.gs.soft_mask = None;
            self.gs.soft_mask_ctm = Matrix::IDENTITY;
            self.gs.soft_mask_id = 0;
            self.gs.alpha_is_shape = false;
        }
        self.nesting.push(id);
        self.run(&data, &form_res);
        self.nesting.pop();
        self.device.end_form();
        self.restore();
        self.path = saved_path;
    }

    fn inline_image(&mut self, img: &InlineImage, res: &Dictionary) {
        if !self.visible() {
            return;
        }
        let dict = expand_inline_dict(&img.dict);
        self.device.draw_image(self.doc, &ImageSource::Inline { dict: &dict, data: &img.data }, res, &self.gs);
    }

    // ---- optional content

    /// Is an optional content group or membership dictionary on?
    fn oc_visible(&self, d: &Dictionary) -> bool {
        let id = d.get("__ref").and_then(Object::as_reference);
        match d.get("Type").and_then(name_of).as_deref() {
            Some("OCMD") => {
                let groups: Vec<ObjRef> = match d.get("OCGs") {
                    Some(Object::Reference(r)) => match self.doc.get(*r) {
                        Ok(Object::Array(a)) => a.iter().filter_map(Object::as_reference).collect(),
                        _ => vec![*r],
                    },
                    Some(Object::Array(a)) => a.iter().filter_map(Object::as_reference).collect(),
                    _ => return true,
                };
                let on: Vec<bool> = groups.iter().map(|g| !self.hidden.contains(g)).collect();
                // /VE (visibility expressions) is not evaluated; /P is.
                match d.get("P").and_then(name_of).as_deref() {
                    Some("AllOn") => on.iter().all(|v| *v),
                    Some("AnyOff") => on.iter().any(|v| !*v),
                    Some("AllOff") => on.iter().all(|v| !*v),
                    _ => on.is_empty() || on.iter().any(|v| *v),
                }
            }
            _ => id.is_none_or(|id| !self.hidden.contains(&id)),
        }
    }
}

/// The groups that are off in the default configuration.
fn hidden_groups(doc: &Document) -> HashSet<ObjRef> {
    crate::docinfo::layers(doc).unwrap_or_default().into_iter().filter(|l| !l.on).map(|l| l.id).collect()
}

/// A page's content: one stream or an array of them, decoded and joined.
/// A newline goes between streams, since a stream boundary is also a token
/// boundary (7.8.2).
pub fn page_contents(doc: &Document, page: &Dictionary) -> Result<Vec<u8>, DocError> {
    let mut out = Vec::new();
    let Some(c) = page.get("Contents") else { return Ok(out) };
    let list = match doc.resolve(c)? {
        Object::Array(a) => a,
        other => vec![other],
    };
    for item in list {
        if let Object::Stream(s) = doc.resolve(&item)? {
            match decode_stream(&s) {
                Ok(d) => out.extend_from_slice(&d),
                Err(e) => out.extend_from_slice(format!("% content stream could not be decoded: {e}").as_bytes()),
            }
            out.push(b'\n');
        }
    }
    Ok(out)
}

// ------------------------------------------------------ a recording device

/// A device that records what it is sent, as one line per call. Used by
/// `pdfx ops --trace` and the tests.
#[derive(Debug, Default)]
pub struct TraceDevice {
    pub lines: Vec<String>,
}

fn pts(p: &Path, m: &Matrix) -> String {
    p.segments
        .iter()
        .map(|s| match *s {
            Segment::MoveTo(x, y) => {
                let (x, y) = m.apply(x, y);
                format!("M{x:.1},{y:.1}")
            }
            Segment::LineTo(x, y) => {
                let (x, y) = m.apply(x, y);
                format!("L{x:.1},{y:.1}")
            }
            Segment::CurveTo(_, _, _, _, x, y) => {
                let (x, y) = m.apply(x, y);
                format!("C..{x:.1},{y:.1}")
            }
            Segment::Close => "Z".into(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn hex(rgb: [f64; 3]) -> String {
    let b = crate::color::to_bytes(rgb);
    format!("#{:02x}{:02x}{:02x}", b[0], b[1], b[2])
}

impl Device for TraceDevice {
    fn fill_path(&mut self, path: &Path, rule: FillRule, gs: &GraphicsState) {
        let paint = match &gs.fill.pattern {
            Some((n, _)) => format!("pattern /{n}"),
            None => hex(gs.fill.rgb()),
        };
        self.lines.push(format!("fill {rule:?} {paint} alpha {} {}: {}", gs.fill_alpha, gs.blend_mode, pts(path, &gs.ctm)));
    }
    fn stroke_path(&mut self, path: &Path, gs: &GraphicsState) {
        self.lines.push(format!("stroke {} w {}: {}", hex(gs.stroke.rgb()), gs.line_width, pts(path, &gs.ctm)));
    }
    fn clip_path(&mut self, path: &Path, rule: FillRule, gs: &GraphicsState) {
        self.lines.push(format!("clip {rule:?}: {}", pts(path, &gs.ctm)));
    }
    fn show_glyph(&mut self, g: &ShownGlyph, _gs: &GraphicsState) {
        let (x, y) = g.trm.apply(0.0, 0.0);
        self.lines.push(format!("glyph {:?} at {x:.1},{y:.1} mode {}", g.glyph.text, g.render_mode));
    }
    fn draw_image(&mut self, _doc: &Document, image: &ImageSource, _res: &Dictionary, gs: &GraphicsState) {
        let what = match image {
            ImageSource::XObject { id: Some(id), .. } => format!("{id}"),
            ImageSource::XObject { id: None, .. } => "direct".into(),
            ImageSource::Inline { .. } => "inline".into(),
        };
        self.lines.push(format!("image {what} ctm {}", gs.ctm));
    }
    fn shade(&mut self, _doc: &Document, _sh: &Object, gs: &GraphicsState) {
        self.lines.push(format!("shade ctm {}", gs.ctm));
    }
    fn begin_form(&mut self, id: Option<ObjRef>, _f: &Dictionary, gs: &GraphicsState) {
        self.lines.push(format!("form {} ctm {}", id.map(|i| i.to_string()).unwrap_or_default(), gs.ctm));
    }
    fn end_form(&mut self) {
        self.lines.push("end form".into());
    }
    fn begin_marked_content(&mut self, tag: &str, _p: Option<&Dictionary>) {
        self.lines.push(format!("begin /{tag}"));
    }
    fn end_marked_content(&mut self) {
        self.lines.push("end".into());
    }
}
