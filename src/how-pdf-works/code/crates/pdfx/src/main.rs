//! pdfx: inspect PDF files byte by byte.
//!
//!   pdfx info FILE
//!   pdfx hex FILE [--offset N] [--count N]
//!   pdfx obj FILE NUM [GEN]       object by number (Chapter 6)
//!   pdfx obj FILE @OFFSET         object at a byte offset (Chapter 5)
//!   pdfx xref FILE                cross-reference sections (Chapters 6 and 7)
//!   pdfx images FILE [DIR]        list image XObjects; write them to DIR (Chapter 10)
//!   pdfx pages FILE               page tree, boxes and labels (Chapters 12, 13)
//!   pdfx outline FILE             bookmarks and their destinations (Chapter 13)
//!   pdfx meta FILE                Info dictionary and XMP (Chapter 14)
//!   pdfx tags FILE                structure tree (Chapter 15)
//!   pdfx layers FILE              optional content groups (Chapter 16)
//!   pdfx attachments FILE [DIR]   embedded files; write them to DIR (Chapter 16)
//!   pdfx ops FILE PAGE [--trace]  content stream operators, or device calls (Chapter 17)
//!   pdfx pixels FILE PAGE DIR     decode the page's images to PNG (Chapter 18)
//!   pdfx fonts FILE PAGE          fonts on a page and how they map to text (Chapter 19)
//!   pdfx text FILE [PAGE]         extract text, in content order (Chapter 19)
//!   pdfx paint FILE PAGE          patterns, shadings, transparency used (Chapter 20)
//!   pdfx annots FILE              annotations on every page (Chapter 21)
//!   pdfx actions FILE             document, page and annotation actions (Chapter 21)
//!   pdfx form FILE                form fields and their values (Chapter 22)
//!   pdfx sigs FILE                check every signature (Chapter 23)
//!   pdfx sweep FILE...            run every reader over each file; report panics (Chapter 24)
//!   pdfx limits                   the library's resource limits (Chapter 24)
//!   pdfx bench FILE [RUNS] [OPTS]  time each stage of reading (Chapter 25)
//!   pdfx conform FILE [PROFILE]   PDF/A and PDF/UA claims and checks (Chapter 26)
//!   pdfx rewrite IN OUT [OPTS]    rewrite a PDF with classic or xref/obj streams (Chapter 27)
//!   pdfx build-sample OUT [OPTS]  build the Chapter 27 PDF 2.0 sample from scratch
//!   pdfx set-meta IN OUT [OPTS]   edit /Info metadata (full or --incremental, Chapter 28)
//!   pdfx rotate IN OUT PAGES DEG  rotate pages clockwise (Chapter 29)
//!   pdfx crop IN OUT PAGES X0 Y0 X1 Y1  set /CropBox on pages (Chapter 29)
//!   pdfx delete-pages IN OUT PAGES      remove pages from a PDF (Chapter 29)
//!   pdfx extract IN OUT PAGES     extract selected pages to a new PDF (Chapter 29)
//!   pdfx merge OUT IN1 IN2...     merge PDFs in order (Chapter 29)
//!   pdfx font-demo OUT FONT.ttf [TEXT...]  embed & subset TrueType in PDF 2.0 (Chapter 30)
//!   pdfx annotate IN OUT PAGE TYPE ...     add annotation with /AP /N (Chapter 31)
//!   pdfx fill-form IN OUT K=V... [OPTS]    fill AcroForm fields (Chapters 31–32)
//!   pdfx regen-ap IN OUT [--incremental]   regenerate /AP /N streams (Chapter 32)
//!   pdfx sign IN OUT --cert C --key K ...  sign incrementally with CMS (Chapter 33)
//!   pdfx redact IN OUT PAGE X0 Y0 X1 Y1    permanently redact a region (Chapter 33)
//!   pdfx render IN PAGE OUT.png [OPTS]     render a page to PNG / SVG (Volume 2)
//!
//! Numbers may be decimal or 0x-prefixed hex. Any command that opens a
//! document accepts `--password PW` for encrypted files (Chapter 11).

use pdf_core::{
    find_header, find_startxref, hex, read_indirect_at, ByteSource, Document, FileSource, ObjRef, Object,
    SectionKind, XrefEntry,
};
use std::process::ExitCode;

/// println!, but a closed pipe (`pdfx ops f.pdf 1 | head`) ends the
/// program quietly instead of panicking.
macro_rules! out {
    ($($arg:tt)*) => {{
        use std::io::Write;
        if writeln!(std::io::stdout(), $($arg)*).is_err() {
            std::process::exit(0);
        }
    }};
}
use std::sync::OnceLock;

static PASSWORD: OnceLock<Vec<u8>> = OnceLock::new();

fn open(path: &str) -> Result<Document, pdf_core::DocError> {
    Document::open_with_password(path, PASSWORD.get().map_or(&b""[..], Vec::as_slice))
}

type R = Result<(), Box<dyn std::error::Error>>;

fn usage() -> ExitCode {
    eprintln!(
        "usage:\n  pdfx info FILE\n  pdfx hex FILE [--offset N] [--count N]\n  pdfx obj FILE NUM [GEN]\n  pdfx obj FILE @OFFSET\n  pdfx xref FILE\n  pdfx images FILE [DIR]\n  pdfx pages|outline|meta|tags|layers FILE\n  pdfx attachments FILE [DIR]\n  pdfx ops FILE PAGE [--trace]\n  pdfx pixels FILE PAGE DIR\n  pdfx fonts|paint FILE PAGE\n  pdfx text FILE [PAGE]\n  pdfx annots|actions|form|sigs FILE\n  pdfx sweep FILE...\n  pdfx limits\n  pdfx bench FILE [RUNS] [--no-cache] [--threads N] [--file]\n  pdfx conform FILE [pdfa-2|pdfa-4|pdfua-1|pdfua-2]\n  pdfx rewrite IN OUT [--xref-stream] [--objstm] [--no-compress] [--gc] [--allow-decrypt] [--version V]\n  pdfx build-sample OUT [--xref-stream] [--objstm]\n  pdfx set-meta IN OUT [--title T] [--author A] [--subject S] [--incremental]\n  pdfx rotate IN OUT PAGES DEG [--incremental]\n  pdfx crop IN OUT PAGES X0 Y0 X1 Y1 [--incremental]\n  pdfx delete-pages IN OUT PAGES [--incremental]\n  pdfx extract IN OUT PAGES [--objstm]\n  pdfx merge OUT IN1 IN2... [--objstm]\n  pdfx font-demo OUT FONT.ttf [TEXT...]\n  pdfx annotate IN OUT PAGE note|highlight|freetext|link ... [--incremental]\n  pdfx fill-form IN OUT FIELD=VALUE... [--incremental] [--no-ap] [--force]\n  pdfx regen-ap IN OUT [--incremental]\n  pdfx sign IN OUT --cert CERT.pem --key KEY.pem [--alg rsa|ec] [--reason R] [--certify 1|2|3] [--rect PAGE X0 Y0 X1 Y1]\n  pdfx redact IN OUT PAGE X0 Y0 X1 Y1 [--label TEXT] [--keep-meta]\n  pdfx render IN PAGE OUT.png [--dpi N] [--svg OUT.svg] [--transparent] [--media-box] [--no-overprint] [--no-bpc] [--hint none|auto|native] [--no-annots] [--print]"
    );
    ExitCode::from(2)
}

fn parse_num(s: &str) -> Option<u64> {
    match s.strip_prefix("0x") {
        Some(h) => u64::from_str_radix(h, 16).ok(),
        None => s.parse().ok(),
    }
}

fn info(path: &str) -> R {
    let src = FileSource::open(path)?;
    let header = find_header(&src)?;
    out!("file size      {} bytes", src.len());
    out!("header         %PDF-{} at byte {}", header.version, header.offset);
    out!("binary marker  {}", if header.has_binary_marker { "yes" } else { "no" });
    match find_startxref(&src) {
        Ok(x) => out!("startxref      {x} (file byte {})", header.offset + x),
        Err(e) => out!("startxref      not found: {e}"),
    }
    let doc = open(path)?;
    out!("version        {} (header {})", doc.effective_version(), doc.version);
    out!("sections       {}", doc.xref.sections.len());
    out!("objects        {}", doc.xref.entries.len());
    if let Some(r) = doc.root_ref() {
        out!("root           {r}");
    }
    match &doc.security {
        None => out!("encrypted      no"),
        Some(h) => {
            let p = h.permissions;
            out!("encrypted      V {} R {}, strings {:?}, streams {:?}", h.v, h.r, h.string_method(), h.stream_method());
            out!("               opened with the {:?} password", h.auth);
            let yes = |b: bool| if b { "yes" } else { "no" };
            out!(
                "permissions    print {} (high quality {}), modify {}, copy {}, annotate {}, fill forms {}, accessibility {}, assemble {}",
                yes(p.print()), yes(p.print_high_quality()), yes(p.modify()), yes(p.copy()),
                yes(p.annotate()), yes(p.fill_forms()), yes(p.extract_for_accessibility()), yes(p.assemble())
            );
        }
    }
    match &doc.repaired {
        None => out!("repaired       no"),
        Some(rep) => {
            out!("repaired       yes: {}", rep.reason);
            out!("               found {} objects and {} trailer(s){}", rep.objects_found, rep.trailers_found,
                if rep.root_guessed { "; catalog found by /Type" } else { "" });
        }
    }
    Ok(())
}

fn hexdump(path: &str, offset: u64, count: u64) -> R {
    let src = FileSource::open(path)?;
    let bytes = src.read_vec(offset, count as usize)?;
    print!("{}", hex::dump(&bytes, offset));
    Ok(())
}

fn print_object(num: u32, generation: u16, span: Option<(u64, u64)>, object: &Object) {
    match span {
        Some((a, b)) if b > 0 => out!("{num} {generation} obj    % bytes {a}..{b}"),
        _ => out!("{num} {generation} obj    % in an object stream"),
    }
    out!("{object}");
    if let Object::Stream(s) = object {
        out!("% {} data bytes at {}, length from {:?}", s.data.len(), s.data_offset, s.length_source);
    }
    out!("endobj");
}

fn obj_at(path: &str, offset: u64) -> R {
    let src = FileSource::open(path)?;
    let base = find_header(&src)?.offset;
    let o = read_indirect_at(&src, base, offset, None)?;
    print_object(o.id.num, o.id.generation, Some(o.span), &o.object);
    Ok(())
}

fn obj_num(path: &str, num: u32, generation: u16) -> R {
    let doc = open(path)?;
    match doc.get_indirect(ObjRef::new(num, generation))? {
        Some(o) => print_object(num, generation, Some(o.span), &o.object),
        None => out!("{num} {generation} R is null: not in use in this file"),
    }
    Ok(())
}

fn xref(path: &str) -> R {
    let doc = open(path)?;
    if let Some(rep) = &doc.repaired {
        out!("% rebuilt by scanning: {}", rep.reason);
    }
    for (i, s) in doc.xref.sections.iter().enumerate() {
        let kind = match s.kind {
            SectionKind::Table => "table",
            SectionKind::Stream => "stream",
        };
        out!("section {i}: {kind} at {} with {} entries", s.offset, s.entries.len());
        out!("  trailer {}", s.trailer);
    }
    out!("merged:");
    for (n, e) in &doc.xref.entries {
        match e {
            XrefEntry::InUse { offset, generation } => out!("  {n:>5} {generation:>5}  in use at {offset}"),
            XrefEntry::Compressed { stream, index } => out!("  {n:>5}     0  in object stream {stream}, index {index}"),
            XrefEntry::Free { next, generation } => out!("  {n:>5} {generation:>5}  free, next {next}"),
        }
    }
    Ok(())
}

fn images(path: &str, dir: Option<&str>) -> R {
    use pdf_core::images::{export, identify};
    let doc = open(path)?;
    let nums: Vec<u32> = doc.xref.entries.keys().copied().collect();
    for num in nums {
        let Ok(Object::Stream(s)) = doc.get(ObjRef::new(num, 0)) else { continue };
        let Ok(info) = identify(&doc, &s) else { continue };
        let bpc = info.bits_per_component.map_or("?".to_string(), |b| b.to_string());
        let comps = info.components.map_or("?".to_string(), |c| c.to_string());
        out!(
            "{num:>5} 0 R  {}x{}  {comps} x {bpc}-bit  {:?}  {} bytes",
            info.width,
            info.height,
            info.codec,
            info.data.len()
        );
        for w in &info.warnings {
            out!("             warning: {w}");
        }
        if let Some(dir) = dir {
            let (ext, bytes) = export(&info);
            let out = std::path::Path::new(dir).join(format!("obj{num}.{ext}"));
            std::fs::create_dir_all(dir)?;
            std::fs::write(&out, bytes)?;
            out!("             wrote {}", out.display());
        }
    }
    Ok(())
}

fn pages_cmd(path: &str) -> R {
    use pdf_core::nav::page_labels;
    let doc = open(path)?;
    let (ps, report) = pdf_core::pages::pages(&doc)?;
    let labels = page_labels(&doc, ps.len())?;
    for (i, p) in ps.iter().enumerate() {
        let crop = if p.crop_box == p.media_box { String::new() } else { format!("  crop {}", p.crop_box) };
        let rot = if p.rotate == 0 { String::new() } else { format!("  rotate {}", p.rotate) };
        out!("{:>4}  {:<8} {}  {} x {} pt{crop}{rot}", i + 1, labels[i], p.id, p.media_box.width(), p.media_box.height());
    }
    for w in &report.warnings {
        out!("warning: {w}");
    }
    Ok(())
}

fn outline_cmd(path: &str) -> R {
    use pdf_core::nav::{outline, OutlineItem, Target};
    let doc = open(path)?;
    let (ps, _) = pdf_core::pages::pages(&doc)?;
    fn show(items: &[OutlineItem], depth: usize, ps: &[pdf_core::pages::Page]) {
        for it in items {
            let to = match &it.destination {
                Some(d) => match &d.target {
                    Target::Page(r) => match ps.iter().position(|p| p.id == *r) {
                        Some(i) => format!("page {} {:?}", i + 1, d.view),
                        None => format!("{r} (not a page) {:?}", d.view),
                    },
                    Target::PageNumber(n) => format!("page index {n} of another file"),
                },
                None => it.action.as_ref().map_or("no destination".to_string(), |a| format!("action /{a}")),
            };
            let mark = if it.children.is_empty() { "-" } else if it.open { "v" } else { ">" };
            out!("{}{mark} {}  -> {to}", "  ".repeat(depth), it.title.escape_debug());
            show(&it.children, depth + 1, ps);
        }
    }
    show(&outline(&doc)?, 0, &ps);
    Ok(())
}

fn meta_cmd(path: &str) -> R {
    use pdf_core::docinfo::{info, xmp};
    let doc = open(path)?;
    let i = info(&doc)?;
    out!("Info dictionary");
    for (k, v) in [("Title", &i.title), ("Author", &i.author), ("Subject", &i.subject), ("Keywords", &i.keywords), ("Creator", &i.creator), ("Producer", &i.producer)] {
        if let Some(v) = v {
            out!("  {k:<13}{v}");
        }
    }
    if let Some(d) = i.creation_date {
        out!("  {:<13}{d}", "CreationDate");
    }
    if let Some(d) = i.mod_date {
        out!("  {:<13}{d}", "ModDate");
    }
    match xmp(&doc)? {
        None => out!("XMP: none"),
        Some(Err(e)) => out!("XMP: could not parse: {e}"),
        Some(Ok(x)) => {
            out!("XMP");
            for p in &x.all {
                out!("  {} {} = {}", p.ns, p.name, p.values.join(" | "));
            }
        }
    }
    Ok(())
}

fn tags_cmd(path: &str) -> R {
    use pdf_core::docinfo::{structure, Content};
    let doc = open(path)?;
    let (ps, _) = pdf_core::pages::pages(&doc)?;
    let page_no = |r: Option<ObjRef>| r.and_then(|r| ps.iter().position(|p| p.id == r)).map_or("?".to_string(), |i| (i + 1).to_string());
    fn show(c: &[Content], depth: usize, page_no: &dyn Fn(Option<ObjRef>) -> String) {
        for k in c {
            let pad = "  ".repeat(depth);
            match k {
                Content::Element(e) => {
                    let mapped = e.mapped.as_ref().map(|m| format!(" (= {m})")).unwrap_or_default();
                    let alt = e.alt.as_ref().map(|a| format!("  Alt: {a:?}")).unwrap_or_default();
                    out!("{pad}<{}>{mapped}{alt}", e.kind);
                    show(&e.kids, depth + 1, page_no);
                }
                Content::Mcid { page, mcid } => out!("{pad}marked content {mcid} on page {}", page_no(*page)),
                Content::Object { page, obj } => out!("{pad}object {obj} on page {}", page_no(*page)),
            }
        }
    }
    match structure(&doc)? {
        None => out!("no structure tree: the file is not tagged"),
        Some(c) => show(&c, 0, &page_no),
    }
    Ok(())
}

fn layers_cmd(path: &str) -> R {
    let doc = open(path)?;
    for l in pdf_core::docinfo::layers(&doc)? {
        out!("{}  {:<3} {}{}", l.id, if l.on { "on" } else { "off" }, l.name, if l.locked { "  (locked)" } else { "" });
    }
    Ok(())
}

fn attachments_cmd(path: &str, dir: Option<&str>) -> R {
    let doc = open(path)?;
    for a in pdf_core::docinfo::attachments(&doc)? {
        let size = a.data.as_ref().map_or_else(|e| format!("error: {e}"), |d| format!("{} bytes", d.len()));
        out!("{:?}  file {:?}  {}  {size}", a.key, a.filename, a.mime.as_deref().unwrap_or("?"));
        if let (Some(dir), Ok(data)) = (dir, &a.data) {
            // Use only the last path component: a name from the file must
            // not be able to write outside DIR.
            let name = std::path::Path::new(&a.filename).file_name().map(|n| n.to_owned()).unwrap_or_else(|| "attachment".into());
            std::fs::create_dir_all(dir)?;
            let out = std::path::Path::new(dir).join(name);
            std::fs::write(&out, data)?;
            out!("    wrote {}", out.display());
        }
    }
    Ok(())
}

fn page_of(doc: &Document, n: &str) -> Result<pdf_core::pages::Page, Box<dyn std::error::Error>> {
    let i: usize = n.parse().map_err(|_| format!("page number expected, got {n}"))?;
    if i == 0 {
        return Err("pages are numbered from 1".into());
    }
    pdf_core::pages::page(doc, i - 1)?.ok_or_else(|| format!("no page {i}").into())
}

fn report(r: &pdf_core::interp::InterpReport) {
    for w in &r.warnings {
        out!("warning: {w}");
    }
}

fn ops_cmd(path: &str, page: &str, trace: bool) -> R {
    use pdf_core::content::Item;
    use pdf_core::interp::{Interpreter, TraceDevice};
    let doc = open(path)?;
    let p = page_of(&doc, page)?;
    if trace {
        let mut it = Interpreter::new(&doc, TraceDevice::default());
        it.run_page(&p)?;
        for l in &it.device.lines {
            out!("{l}");
        }
        report(&it.report);
        return Ok(());
    }
    let data = pdf_core::interp::page_contents(&doc, &p.dict)?;
    let (items, rep) = pdf_core::content::parse_content(&data);
    let mut depth = 0usize;
    for item in &items {
        match item {
            Item::Op(op) => {
                if matches!(op.operator.as_str(), "Q" | "ET" | "EMC") {
                    depth = depth.saturating_sub(1);
                }
                let args: Vec<String> = op.operands.iter().map(|o| o.to_string()).collect();
                out!("{:>7}  {}{} {}", op.at, "  ".repeat(depth), args.join(" "), op.operator);
                if matches!(op.operator.as_str(), "q" | "BT" | "BMC" | "BDC") {
                    depth += 1;
                }
            }
            Item::InlineImage(img) => out!("{:>7}  {}BI {} ID <{} bytes> EI", img.at, "  ".repeat(depth), Object::Dictionary(img.dict.clone()), img.data.len()),
        }
    }
    for w in rep.warnings {
        out!("warning: {w}");
    }
    Ok(())
}

struct PixelDevice {
    dir: std::path::PathBuf,
    n: usize,
    lines: Vec<String>,
}

impl pdf_core::interp::Device for PixelDevice {
    fn draw_image(&mut self, doc: &Document, img: &pdf_core::interp::ImageSource, res: &pdf_core::Dictionary, gs: &pdf_core::interp::GraphicsState) {
        use pdf_core::interp::ImageSource;
        self.n += 1;
        let name = match img {
            ImageSource::XObject { id: Some(id), .. } => format!("img{}-obj{}", self.n, id.num),
            _ => format!("img{}-inline", self.n),
        };
        match pdf_core::raster::decode(doc, img, res, gs.fill.rgb()) {
            Ok(px) => {
                let out = self.dir.join(format!("{name}.png"));
                match std::fs::write(&out, pdf_core::raster::to_png(&px)) {
                    Ok(()) => self.lines.push(format!("{name}: {}x{}{} -> {}", px.width, px.height, if px.has_alpha() { " with alpha" } else { "" }, out.display())),
                    Err(e) => self.lines.push(format!("{name}: {e}")),
                }
            }
            Err(e) => self.lines.push(format!("{name}: not decoded: {e}")),
        }
    }
}

fn pixels_cmd(path: &str, page: &str, dir: &str) -> R {
    let doc = open(path)?;
    let p = page_of(&doc, page)?;
    std::fs::create_dir_all(dir)?;
    let mut it = pdf_core::interp::Interpreter::new(&doc, PixelDevice { dir: dir.into(), n: 0, lines: Vec::new() });
    it.run_page(&p)?;
    for l in &it.device.lines {
        out!("{l}");
    }
    report(&it.report);
    Ok(())
}

/// Fonts a page can use: its own and those of the forms it draws.
fn fonts_cmd(path: &str, page: &str) -> R {
    use pdf_core::fonts::Font;
    use std::rc::Rc;
    /// Fonts in the order they are first used, with glyph counts.
    struct Collect(Vec<(Rc<Font>, usize)>);
    impl pdf_core::interp::Device for Collect {
        fn show_glyph(&mut self, g: &pdf_core::interp::ShownGlyph, _gs: &pdf_core::interp::GraphicsState) {
            match self.0.iter_mut().find(|(f, _)| Rc::ptr_eq(f, &g.font)) {
                Some(e) => e.1 += 1,
                None => self.0.push((g.font.clone(), 1)),
            }
        }
    }
    let doc = open(path)?;
    let p = page_of(&doc, page)?;
    let mut it = pdf_core::interp::Interpreter::new(&doc, Collect(Vec::new()));
    it.run_page(&p)?;
    for (f, count) in &it.device.0 {
        out!("{} ({:?}), {count} glyphs shown", if f.base_font.is_empty() { "(no BaseFont)" } else { &f.base_font }, f.kind);
        if let Some(s) = f.standard {
            out!("    standard 14 font: {s}");
        }
        out!("    embedded: {}", f.embedded.as_deref().unwrap_or("no"));
        if let Some(m) = &f.cmap {
            out!("    encoding CMap: {}", m.name.as_deref().unwrap_or("embedded"));
        } else {
            out!("    encoding: {}", f.encoding_source);
        }
        if let Some((r, o)) = &f.cid_system_info {
            out!("    character collection: {r}-{o}");
        }
        out!("    ToUnicode: {}", if f.to_unicode.is_some() { "yes" } else { "no" });
        for w in &f.warnings {
            out!("    warning: {w}");
        }
    }
    Ok(())
}

fn text_cmd(path: &str, page: Option<&str>) -> R {
    use pdf_core::extract::{coverage, lines, TextDevice};
    let doc = open(path)?;
    let list = match page {
        Some(n) => vec![page_of(&doc, n)?],
        None => pdf_core::pages::pages(&doc)?.0,
    };
    let (mut tu, mut gn, mut none) = (0, 0, 0);
    for (i, p) in list.iter().enumerate() {
        let mut it = pdf_core::interp::Interpreter::new(&doc, TextDevice::default());
        it.run_page(p)?;
        if i > 0 {
            out!("\u{c}");
        }
        for l in lines(&it.device.chars) {
            out!("{l}");
        }
        let c = coverage(&it.device.chars);
        (tu, gn, none) = (tu + c.0, gn + c.1, none + c.2);
    }
    eprintln!("characters: {tu} from ToUnicode, {gn} from glyph names, {none} unmapped");
    Ok(())
}

fn paint_cmd(path: &str, page: &str) -> R {
    let doc = open(path)?;
    let p = page_of(&doc, page)?;
    let mut it = pdf_core::interp::Interpreter::new(&doc, pdf_core::paint::Inventory::device(&doc));
    it.run_page(&p)?;
    for (what, n) in &it.device.inv.items {
        out!("{n:>5}  {what}");
    }
    for g in &it.device.inv.groups {
        out!("group  {g}");
    }
    report(&it.report);
    Ok(())
}

fn annots_cmd(path: &str) -> R {
    use pdf_core::annots::{annotations, flag_names};
    let doc = open(path)?;
    let (pages, _) = pdf_core::pages::pages(&doc)?;
    let mut report = pdf_core::actions::ActionReport::default();
    for (i, p) in pages.iter().enumerate() {
        for a in annotations(&doc, p, &mut report)? {
            let id = a.id.map(|r| r.to_string()).unwrap_or_else(|| "direct".into());
            let r = a.rect;
            out!("page {}  {id:>8}  {:<10} [{:.0} {:.0} {:.0} {:.0}]{}{}", i + 1, a.subtype, r.x0, r.y0, r.x1, r.y1,
                if a.is_markup() { "  markup" } else { "" },
                if a.flags != 0 { format!("  flags {}", flag_names(a.flags).join(",")) } else { String::new() });
            if let Some(c) = &a.contents {
                out!("        contents {c:?}{}", a.author.as_ref().map(|t| format!(" by {t:?}")).unwrap_or_default());
            }
            if let Some(r) = a.in_reply_to {
                out!("        in reply to {r}");
            }
            if !a.quad_points.is_empty() {
                out!("        {} quadrilateral(s)", a.quad_points.len() / 8);
            }
            match &a.appearance {
                Some((Some(id), _)) => out!("        appearance {id}{}", a.state.as_ref().map(|s| format!(" (state /{s})")).unwrap_or_default()),
                Some((None, _)) => out!("        appearance (direct)"),
                None => out!("        no appearance stream"),
            }
            if let Some(d) = &a.dest {
                out!("        destination {d}");
            }
            if let Some(act) = &a.action {
                for x in act.flatten() {
                    out!("        action {x}");
                }
            }
        }
    }
    for w in report.warnings {
        out!("warning: {w}");
    }
    Ok(())
}

fn actions_cmd(path: &str) -> R {
    let doc = open(path)?;
    let mut report = pdf_core::actions::ActionReport::default();
    for t in pdf_core::actions::document_actions(&doc, &mut report)? {
        out!("{}", t.at);
        for x in t.action.flatten() {
            out!("    {x}");
        }
    }
    for w in report.warnings {
        out!("warning: {w}");
    }
    Ok(())
}

fn form_cmd(path: &str) -> R {
    let doc = open(path)?;
    let Some(f) = pdf_core::forms::form(&doc)? else {
        out!("no interactive form");
        return Ok(());
    };
    out!("NeedAppearances {}  SigFlags {}{}", f.need_appearances, f.sig_flags, if f.has_xfa { "  (also has XFA, not read)" } else { "" });
    for x in &f.fields {
        out!("{:<16} {:<10} {}{}", x.name, format!("{:?}", x.kind), x.value, if x.flags != 0 { format!("  [{}]", x.flag_names().join(" ")) } else { String::new() });
        if !x.options.is_empty() {
            let o: Vec<String> = x.options.iter().map(|(e, d)| if e == d { e.clone() } else { format!("{e}={d}") }).collect();
            out!("{:<16} options {}", "", o.join(", "));
        }
        for w in &x.widgets {
            let r = w.rect;
            out!("{:<16} widget [{:.0} {:.0} {:.0} {:.0}]{}{}", "", r.x0, r.y0, r.x1, r.y1,
                w.state.as_ref().map(|s| format!(" /AS /{s}")).unwrap_or_default(),
                if w.on_states.is_empty() { String::new() } else { format!(" on: {}", w.on_states.join(",")) });
            if let Some(a) = &w.action {
                for act in a.flatten() {
                    out!("{:<16} action {act}", "");
                }
            }
        }
        for a in &x.actions {
            for act in a.action.flatten() {
                out!("{:<16} {}: {act}", "", a.at);
            }
        }
    }
    if !f.calculation_order.is_empty() {
        out!("calculation order: {}", f.calculation_order.join(", "));
    }
    for w in &f.warnings {
        out!("warning: {w}");
    }
    Ok(())
}

fn sigs_cmd(path: &str) -> R {
    use pdf_core::sigs::Check;
    let doc = open(path)?;
    let reports = pdf_core::sigs::signatures(&doc)?;
    if reports.is_empty() {
        out!("no signatures");
    }
    for r in reports {
        out!("{}  {}  {}", r.field, r.sub_filter, r.id.map(|i| i.to_string()).unwrap_or_default());
        out!("    signer   {}  ({})", r.signer.clone().unwrap_or_else(|| "?".into()), r.key.clone().unwrap_or_default());
        if let Some(t) = &r.time {
            out!("    time     {t}");
        }
        if let Some(reason) = &r.reason {
            out!("    reason   {reason}");
        }
        if let Some(p) = r.docmdp {
            out!("    certification signature, DocMDP P = {p}");
        }
        for (what, c) in &r.checks {
            let (mark, text) = match c {
                Check::Pass(t) => ("ok  ", t),
                Check::Fail(t) => ("FAIL", t),
                Check::Unknown(t) => ("??  ", t),
            };
            out!("    {mark} {what}: {text}");
        }
        for c in &r.chain {
            out!("    cert {c}");
        }
        for (n, what) in &r.later_objects {
            out!("    changed later: object {n} ({what})");
        }
        out!("    => {}", if r.intact() { "intact: signed bytes unchanged and the signature verifies (trust not checked)" } else { "NOT INTACT" });
    }
    Ok(())
}

/// Run `exercise::everything` over each file, catching panics, and print
/// one line per file. Exit status 1 if anything panicked.
fn sweep_cmd(paths: &[String]) -> R {
    use std::panic;
    // Keep the default hook from printing a backtrace per panic; record the
    // message and where it happened instead.
    let last = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let hook_last = last.clone();
    panic::set_hook(Box::new(move |info| {
        let msg = info.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| info.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
        let at = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        *hook_last.lock().unwrap() = format!("{msg} at {at}");
    }));
    let budget = pdf_core::exercise::Budget::default();
    let mut panics = 0;
    for path in paths {
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(e) => {
                out!("error   {path}: {e}");
                continue;
            }
        };
        let result = panic::catch_unwind(|| {
            let t = std::time::Instant::now();
            let doc = Document::from_source(Box::new(pdf_core::MemSource::new(bytes)));
            doc.map(|d| (d.repaired.is_some(), pdf_core::exercise::everything(&d, &budget))).map_err(|e| (e.to_string(), t.elapsed()))
        });
        match result {
            Ok(Ok((repaired, s))) => out!(
                "ok      {:>8.1} ms  pages {:>4}  objects {:>6} ({} bad)  chars {:>7}  images {:>3}  annots {:>3}  fields {:>3}  sigs {}{}  {path}",
                s.elapsed.as_secs_f64() * 1000.0, s.pages, s.objects, s.object_errors, s.chars, s.images, s.annotations, s.fields, s.signatures,
                if repaired { "  repaired" } else { "" }
            ),
            Ok(Err((e, t))) => out!("no-open {:>8.1} ms  {e}  {path}", t.as_secs_f64() * 1000.0),
            Err(_) => {
                panics += 1;
                out!("PANIC   {}  {path}", last.lock().unwrap());
            }
        }
    }
    let _ = panic::take_hook();
    if panics > 0 {
        return Err(format!("{panics} file(s) panicked").into());
    }
    Ok(())
}

/// Time the stages of reading a file: open (header and cross-reference
/// table), every object, the page tree, the text of every page, and
/// `exercise::everything`. Each stage is run RUNS times on a fresh
/// Document and the median is printed, with the reads made from the source.
fn bench_cmd(path: &str, rest: &[String]) -> R {
    use std::time::Instant;
    let mut runs = 5usize;
    let mut cache = true;
    let mut threads = 1usize;
    let mut from_file = false;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--no-cache" => cache = false,
            "--file" => from_file = true,
            "--threads" => {
                i += 1;
                threads = rest.get(i).and_then(|t| t.parse().ok()).ok_or("--threads needs a number")?;
            }
            n => runs = n.parse().map_err(|_| format!("not a number: {n}"))?,
        }
        i += 1;
    }
    let bytes: std::sync::Arc<[u8]> = std::fs::read(path)?.into();
    let fresh = || -> Result<(Document, pdf_core::Counters), Box<dyn std::error::Error>> {
        let c = pdf_core::Counters::new(pdf_core::MemSource::new(bytes.clone()));
        let mut d = if from_file { Document::open(path)? } else { Document::from_source(Box::new(c.clone()))? };
        d.set_object_cache(cache);
        Ok((d, c))
    };
    type Stage = fn(&Document, usize) -> usize;
    let stages: [(&str, Stage); 5] = [
        ("open", |_, _| 0),
        ("every object", |d, _| d.xref.entries.keys().filter(|&&n| d.get(pdf_core::ObjRef::new(n, 0)).is_ok()).count()),
        ("page tree", |d, _| pdf_core::pages::pages(d).map(|p| p.0.len()).unwrap_or(0)),
        ("text of every page", |d, threads| text_all(d, threads)),
        ("everything", |d, _| {
            let b = pdf_core::exercise::Budget { max_pages: usize::MAX, max_objects: usize::MAX, decode_images: true };
            pdf_core::exercise::everything(d, &b).chars
        }),
    ];
    out!(
        "{path}: {} bytes, median of {runs} runs, object cache {}, {threads} thread(s), read from {}",
        bytes.len(),
        if cache { "on" } else { "off" },
        if from_file { "the file (reads not counted)" } else { "memory" }
    );
    out!("{:<20} {:>10} {:>10} {:>12} {:>10}", "stage", "ms", "reads", "bytes read", "result");
    for (name, f) in stages {
        let mut times = Vec::new();
        let mut last = (0, 0, 0);
        for _ in 0..runs {
            let t = Instant::now();
            let (d, c) = fresh()?;
            let opened = t.elapsed();
            let before = c.get();
            let t = Instant::now();
            let n = f(&d, threads);
            let el = if name == "open" { opened } else { t.elapsed() };
            let after = c.get();
            last = if name == "open" { (before.0, before.1, 0) } else { (after.0 - before.0, after.1 - before.1, n) };
            times.push(el.as_secs_f64() * 1000.0);
        }
        times.sort_by(f64::total_cmp);
        out!("{:<20} {:>10.2} {:>10} {:>12} {:>10}", name, times[times.len() / 2], last.0, last.1, last.2);
    }
    Ok(())
}

/// Extract every page's text, on `threads` threads. A Document is not
/// shared between threads (it uses RefCell for its caches); each thread
/// opens its own over the same bytes, which MemSource shares through an
/// Arc, and takes every n-th page.
fn text_all(doc: &Document, threads: usize) -> usize {
    let one = |d: &Document, pages: &[pdf_core::pages::Page], skip: usize, step: usize| -> usize {
        pages
            .iter()
            .skip(skip)
            .step_by(step)
            .map(|p| {
                let mut it = pdf_core::interp::Interpreter::new(d, pdf_core::extract::TextDevice::default());
                let _ = it.run_page(p);
                it.device.chars.len()
            })
            .sum()
    };
    let Ok((pages, _)) = pdf_core::pages::pages(doc) else { return 0 };
    if threads <= 1 {
        return one(doc, &pages, 0, 1);
    }
    let bytes: std::sync::Arc<[u8]> = doc.source().read_vec(0, doc.source().len() as usize).unwrap_or_default().into();
    std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|t| {
                let bytes = bytes.clone();
                s.spawn(move || {
                    let Ok(d) = Document::from_source(Box::new(pdf_core::MemSource::new(bytes))) else { return 0 };
                    let Ok((pages, _)) = pdf_core::pages::pages(&d) else { return 0 };
                    one(&d, &pages, t, threads)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap_or(0)).sum()
    })
}

fn limits_cmd() -> R {
    for l in pdf_core::limits::ALL {
        out!("{:<20} {:>12}  {:<10} {}", l.name, l.value, l.module, l.what);
    }
    Ok(())
}

fn conform_cmd(path: &str, profile: Option<&str>) -> R {
    use pdf_core::conformance::{check, claims, Outcome, Profile};
    let doc = open(path)?;
    let c = claims(&doc)?;
    let show = |o: &Option<String>| o.clone().unwrap_or_else(|| "-".into());
    out!("claims   PDF/A part {} conformance {} rev {};  PDF/UA part {} rev {}", show(&c.pdfa_part), show(&c.pdfa_conformance), show(&c.pdfa_rev), show(&c.pdfua_part), show(&c.pdfua_rev));
    let profiles = match profile {
        Some(p) => vec![Profile::from_name(p).ok_or_else(|| format!("unknown profile {p}"))?],
        None => c.profiles(),
    };
    if profiles.is_empty() {
        out!("no claim pdf-core can check (it checks PDF/A-2, PDF/A-4, PDF/UA-1 and PDF/UA-2)");
    }
    for p in profiles {
        let r = check(&doc, p)?;
        let failed = r.failed().count();
        out!("{}: {} rules checked, {} failed", p.name(), r.findings.len(), failed);
        for f in &r.findings {
            let mark = if f.outcome == Outcome::Pass { "ok  " } else { "FAIL" };
            out!("  {mark} {:<14} {}", f.rule, f.requirement);
            for d in &f.detail {
                out!("         {:<14} {d}", "");
            }
        }
    }
    Ok(())
}

fn save_doc(doc: &Document, out_path: &str, incremental: bool, opts: &pdf_core::WriteOptions) -> R {
    let mut file = std::fs::File::create(out_path)?;
    let report = if incremental {
        doc.save_incremental(&mut file, &pdf_core::IncrementalOptions::default())?
    } else {
        doc.write_to(&mut file, opts)?
    };
    let kind = match report.section_kind {
        SectionKind::Table => "xref table",
        SectionKind::Stream => "xref stream",
    };
    out!(
        "wrote {} ({} bytes, {} objects, {} objstms, {} at byte {})",
        out_path,
        report.bytes_written,
        report.objects_written,
        report.object_streams,
        kind,
        report.xref_offset
    );
    Ok(())
}

fn rewrite_cmd(in_path: &str, out_path: &str, flags: &[String]) -> R {
    let doc = open(in_path)?;
    let mut opts = pdf_core::WriteOptions::default();
    let mut i = 0;
    while i < flags.len() {
        match flags[i].as_str() {
            "--xref-stream" => opts.use_xref_stream = true,
            "--objstm" => {
                opts.use_xref_stream = true;
                opts.use_object_streams = true;
            }
            "--no-compress" => opts.compress_streams = false,
            "--gc" => opts.garbage_collect = true,
            "--allow-decrypt" => opts.allow_decrypt = true,
            "--version" if i + 1 < flags.len() => {
                i += 1;
                opts.version = Some(flags[i].clone());
            }
            other => return Err(format!("unknown rewrite option {other}").into()),
        }
        i += 1;
    }
    save_doc(&doc, out_path, false, &opts)
}

fn build_sample_cmd(out_path: &str, flags: &[String]) -> R {
    let doc = pdf_core::writer::build_sample_document()?;
    let mut opts = pdf_core::WriteOptions::default();
    for f in flags {
        match f.as_str() {
            "--xref-stream" => opts.use_xref_stream = true,
            "--objstm" => {
                opts.use_xref_stream = true;
                opts.use_object_streams = true;
            }
            "--no-compress" => opts.compress_streams = false,
            other => return Err(format!("unknown option {other}").into()),
        }
    }
    save_doc(&doc, out_path, false, &opts)
}

fn set_meta_cmd(in_path: &str, out_path: &str, flags: &[String]) -> R {
    let mut doc = open(in_path)?;
    let mut incremental = false;
    let mut updates: Vec<(&str, String)> = Vec::new();
    let mut i = 0;
    while i < flags.len() {
        match flags[i].as_str() {
            "--incremental" => incremental = true,
            "--title" if i + 1 < flags.len() => {
                i += 1;
                updates.push(("Title", flags[i].clone()));
            }
            "--author" if i + 1 < flags.len() => {
                i += 1;
                updates.push(("Author", flags[i].clone()));
            }
            "--subject" if i + 1 < flags.len() => {
                i += 1;
                updates.push(("Subject", flags[i].clone()));
            }
            other => return Err(format!("unknown set-meta option {other}").into()),
        }
        i += 1;
    }
    let (info_ref, mut info_dict) = match doc.trailer().get("Info").and_then(Object::as_reference) {
        Some(r) => match doc.get(r)? {
            Object::Dictionary(d) => (r, d),
            _ => (r, pdf_core::Dictionary::new()),
        },
        None => {
            let r = doc.alloc();
            doc.trailer_mut().insert(pdf_core::Name::new("Info"), Object::Reference(r));
            (r, pdf_core::Dictionary::new())
        }
    };
    for (k, v) in updates {
        info_dict.insert(
            pdf_core::Name::new(k),
            Object::String(pdf_core::PdfString::literal(v.into_bytes())),
        );
    }
    doc.set(info_ref, Object::Dictionary(info_dict));
    save_doc(&doc, out_path, incremental, &pdf_core::WriteOptions::default())
}

fn rotate_cmd(in_path: &str, out_path: &str, spec: &str, deg_str: &str, flags: &[String]) -> R {
    let mut doc = open(in_path)?;
    let deg: i64 = deg_str.parse()?;
    let (all, _) = pdf_core::pages::pages(&doc)?;
    let indices = pdf_core::page_ops::parse_page_spec(spec, all.len())?;
    for idx in indices {
        pdf_core::page_ops::rotate_page(&mut doc, idx, deg)?;
    }
    let incremental = flags.iter().any(|f| f == "--incremental");
    save_doc(&doc, out_path, incremental, &pdf_core::WriteOptions::default())
}

fn crop_cmd(in_path: &str, out_path: &str, spec: &str, coords: &[String]) -> R {
    let mut doc = open(in_path)?;
    let rect = pdf_core::text::Rect {
        x0: coords[0].parse()?,
        y0: coords[1].parse()?,
        x1: coords[2].parse()?,
        y1: coords[3].parse()?,
    };
    let (all, _) = pdf_core::pages::pages(&doc)?;
    let indices = pdf_core::page_ops::parse_page_spec(spec, all.len())?;
    for idx in indices {
        pdf_core::page_ops::set_crop_box(&mut doc, idx, rect)?;
    }
    let incremental = coords[4..].iter().any(|f| f == "--incremental");
    save_doc(&doc, out_path, incremental, &pdf_core::WriteOptions::default())
}

fn delete_pages_cmd(in_path: &str, out_path: &str, spec: &str, flags: &[String]) -> R {
    let mut doc = open(in_path)?;
    let (all, _) = pdf_core::pages::pages(&doc)?;
    let indices = pdf_core::page_ops::parse_page_spec(spec, all.len())?;
    pdf_core::page_ops::delete_pages(&mut doc, &indices)?;
    let incremental = flags.iter().any(|f| f == "--incremental");
    save_doc(&doc, out_path, incremental, &pdf_core::WriteOptions::default())
}

fn extract_cmd(in_path: &str, out_path: &str, spec: &str, flags: &[String]) -> R {
    let doc = open(in_path)?;
    let (all, _) = pdf_core::pages::pages(&doc)?;
    let indices = pdf_core::page_ops::parse_page_spec(spec, all.len())?;
    let extracted = pdf_core::page_ops::extract_pages(&doc, &indices)?;
    let mut opts = pdf_core::WriteOptions::default();
    if flags.iter().any(|f| f == "--objstm") {
        opts.use_xref_stream = true;
        opts.use_object_streams = true;
    }
    save_doc(&extracted, out_path, false, &opts)
}

fn merge_cmd(out_path: &str, rest: &[String]) -> R {
    let mut inputs = Vec::new();
    let mut opts = pdf_core::WriteOptions::default();
    for arg in rest {
        if arg == "--objstm" {
            opts.use_xref_stream = true;
            opts.use_object_streams = true;
        } else {
            inputs.push(open(arg)?);
        }
    }
    let refs: Vec<&Document> = inputs.iter().collect();
    let merged = pdf_core::page_ops::merge_documents(&refs)?;
    save_doc(&merged, out_path, false, &opts)
}

fn font_demo_cmd(out_path: &str, font_path: &str, lines: &[String]) -> R {
    let ttf = std::fs::read(font_path)?;
    let custom: Vec<&str> = lines.iter().map(String::as_str).collect();
    let (doc, emb) = pdf_core::font_write::build_unicode_font_sample(
        &ttf,
        if custom.is_empty() { None } else { Some(&custom) },
    )?;
    out!(
        "font {} ({} -> {} glyphs, {} B full -> {} B subset -> {} B Flate)",
        emb.base_font,
        emb.original_glyphs,
        emb.subset_glyphs,
        emb.full_font_bytes,
        emb.subset_font_bytes,
        emb.compressed_font_bytes
    );
    save_doc(&doc, out_path, false, &pdf_core::WriteOptions::default())
}

fn annotate_cmd(in_path: &str, out_path: &str, page_str: &str, kind: &str, rest: &[String]) -> R {
    let mut doc = open(in_path)?;
    let page_idx = page_str.parse::<usize>()?.checked_sub(1).ok_or("page numbers start at 1")?;
    let incremental = rest.iter().any(|a| a == "--incremental");
    let pos: Vec<&str> = rest.iter().filter(|a| a.as_str() != "--incremental").map(String::as_str).collect();
    if pos.len() < 5 {
        return Err("annotate requires X0 Y0 X1 Y1 plus content arguments".into());
    }
    let rect = pdf_core::text::Rect {
        x0: pos[0].parse()?,
        y0: pos[1].parse()?,
        x1: pos[2].parse()?,
        y1: pos[3].parse()?,
    };
    let id = match kind {
        "note" => {
            let author = pos.get(4).copied().unwrap_or("Reviewer");
            let text = pos.get(5).copied().unwrap_or("");
            pdf_core::annot_write::add_text_note(&mut doc, page_idx, rect, author, text, [1.0, 0.88, 0.25], true, None)?
        }
        "highlight" | "underline" | "strikeout" => {
            let sub = match kind {
                "highlight" => "Highlight",
                "underline" => "Underline",
                _ => "StrikeOut",
            };
            let author = pos.get(4).copied().unwrap_or("Reviewer");
            let text = pos.get(5).copied().unwrap_or("");
            pdf_core::annot_write::add_text_markup(&mut doc, page_idx, sub, &[rect], author, text, [1.0, 0.94, 0.35])?
        }
        "freetext" => {
            let text = pos[4];
            pdf_core::annot_write::add_freetext(&mut doc, page_idx, rect, text, "/Helv 11 Tf 0.70 0.15 0.12 rg", [0.70, 0.15, 0.12])?
        }
        "link" => pdf_core::annot_write::add_link_uri(&mut doc, page_idx, rect, pos[4])?,
        other => return Err(format!("unknown annotation type {other}").into()),
    };
    out!("added {kind} annotation {id}");
    save_doc(&doc, out_path, incremental, &pdf_core::WriteOptions::default())
}

fn fill_form_cmd(in_path: &str, out_path: &str, rest: &[String]) -> R {
    let mut doc = open(in_path)?;
    let mut incremental = false;
    let mut opts = pdf_core::form_write::FillOptions::default();
    let mut pairs: Vec<(&str, &str)> = Vec::new();
    for arg in rest {
        match arg.as_str() {
            "--incremental" => incremental = true,
            "--no-ap" => opts.regenerate_appearance = false,
            "--force" => opts.force_readonly = true,
            kv => {
                let (k, v) = kv.split_once('=').ok_or_else(|| format!("expected FIELD=VALUE, got {kv}"))?;
                pairs.push((k, v));
            }
        }
    }
    for (k, v) in pairs {
        pdf_core::form_write::set_field_str(&mut doc, k, v, &opts)?;
    }
    save_doc(&doc, out_path, incremental, &pdf_core::WriteOptions::default())
}

fn regen_ap_cmd(in_path: &str, out_path: &str, flags: &[String]) -> R {
    let mut doc = open(in_path)?;
    let count = pdf_core::appearance::regenerate_all_appearances(&mut doc)?;
    out!("regenerated {count} appearance(s)");
    let incremental = flags.iter().any(|f| f == "--incremental");
    save_doc(&doc, out_path, incremental, &pdf_core::WriteOptions::default())
}

struct OpensslCliSigner {
    alg: pdf_core::sign::SignAlgorithm,
    chain: Vec<Vec<u8>>,
    key_path: String,
}

impl pdf_core::sign::Signer for OpensslCliSigner {
    fn algorithm(&self) -> pdf_core::sign::SignAlgorithm {
        self.alg
    }
    fn certificate_chain(&self) -> &[Vec<u8>] {
        &self.chain
    }
    fn sign(&self, message: &[u8]) -> Result<Vec<u8>, String> {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let mut child = Command::new("openssl")
            .args(["dgst", "-sha256", "-sign", &self.key_path])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("failed to launch openssl: {e}"))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(message).map_err(|e| e.to_string())?;
        }
        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).into_owned());
        }
        Ok(out.stdout)
    }
}

fn sign_cmd(in_path: &str, out_path: &str, rest: &[String]) -> R {
    let mut doc = open(in_path)?;
    let mut cert_path = None;
    let mut key_path = None;
    let mut alg = pdf_core::sign::SignAlgorithm::RsaSha256;
    let mut opts = pdf_core::sign::SignOptions::default();
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--cert" if i + 1 < rest.len() => {
                i += 1;
                cert_path = Some(rest[i].clone());
            }
            "--key" if i + 1 < rest.len() => {
                i += 1;
                key_path = Some(rest[i].clone());
            }
            "--alg" if i + 1 < rest.len() => {
                i += 1;
                alg = match rest[i].as_str() {
                    "rsa" => pdf_core::sign::SignAlgorithm::RsaSha256,
                    "ec" | "p256" => pdf_core::sign::SignAlgorithm::EcdsaP256Sha256,
                    other => return Err(format!("unknown algorithm {other} (use rsa or ec)").into()),
                };
            }
            "--field" if i + 1 < rest.len() => {
                i += 1;
                opts.field_name = rest[i].clone();
            }
            "--reason" if i + 1 < rest.len() => {
                i += 1;
                opts.reason = Some(rest[i].clone());
            }
            "--location" if i + 1 < rest.len() => {
                i += 1;
                opts.location = Some(rest[i].clone());
            }
            "--certify" if i + 1 < rest.len() => {
                i += 1;
                opts.certify_docmdp = Some(rest[i].parse()?);
            }
            "--rect" if i + 5 < rest.len() => {
                let p = rest[i + 1].parse::<usize>()?.checked_sub(1).ok_or("page numbers start at 1")?;
                let rect = pdf_core::text::Rect {
                    x0: rest[i + 2].parse()?,
                    y0: rest[i + 3].parse()?,
                    x1: rest[i + 4].parse()?,
                    y1: rest[i + 5].parse()?,
                };
                opts.visible = Some((p, rect));
                i += 5;
            }
            other => return Err(format!("unknown sign option {other}").into()),
        }
        i += 1;
    }
    let cert_pem = std::fs::read_to_string(cert_path.ok_or("missing --cert CERT.pem")?)?;
    let chain = pdf_core::sign::decode_pem_chain(&cert_pem)?;
    let key_path = key_path.ok_or("missing --key KEY.pem")?;
    let signer = OpensslCliSigner { alg, chain, key_path };
    let (bytes, rep) = pdf_core::sign::sign_document(&mut doc, &signer, &opts)?;
    std::fs::write(out_path, &bytes)?;
    out!(
        "signed {} ({} bytes, CMS {} bytes, signer {:?}, ByteRange {:?})",
        out_path,
        rep.total_bytes,
        rep.cms_bytes,
        rep.signer_cn,
        rep.byte_range
    );
    Ok(())
}

fn redact_cmd(in_path: &str, out_path: &str, page_str: &str, rest: &[String]) -> R {
    let mut doc = open(in_path)?;
    let page_idx = page_str.parse::<usize>()?.checked_sub(1).ok_or("page numbers start at 1")?;
    if rest.len() < 4 {
        return Err("redact requires X0 Y0 X1 Y1".into());
    }
    let rect = pdf_core::text::Rect {
        x0: rest[0].parse()?,
        y0: rest[1].parse()?,
        x1: rest[2].parse()?,
        y1: rest[3].parse()?,
    };
    let mut red = pdf_core::redact::Redaction::black(page_idx, rect);
    let mut opts = pdf_core::redact::RedactOptions::default();
    let mut i = 4;
    while i < rest.len() {
        match rest[i].as_str() {
            "--label" if i + 1 < rest.len() => {
                i += 1;
                red.label = Some(rest[i].clone());
            }
            "--keep-meta" => opts.strip_metadata = false,
            other => return Err(format!("unknown redact option {other}").into()),
        }
        i += 1;
    }
    let (bytes, rep) = pdf_core::redact::redact_to_bytes(&mut doc, &[red], &opts)?;
    std::fs::write(out_path, &bytes)?;
    out!(
        "redacted {} ({} bytes: {} glyphs, {} paths, {} images, {} annots removed)",
        out_path,
        bytes.len(),
        rep.glyphs_removed,
        rep.paths_removed,
        rep.images_removed,
        rep.annots_removed
    );
    Ok(())
}

fn render_cmd(in_path: &str, page_str: &str, out_path: &str, rest: &[String]) -> R {
    let doc = open(in_path)?;
    let page_idx = page_str.parse::<usize>()?.checked_sub(1).ok_or("page numbers start at 1")?;
    let mut opts = pdf_render::RenderOptions::default();
    let mut svg_out: Option<String> = None;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--dpi" if i + 1 < rest.len() => {
                i += 1;
                opts.dpi = rest[i].parse()?;
            }
            "--svg" if i + 1 < rest.len() => {
                i += 1;
                svg_out = Some(rest[i].clone());
            }
            "--transparent" => opts.background = pdf_render::pixmap::Rgba8::TRANSPARENT,
            "--media-box" => opts.use_crop_box = false,
            "--no-overprint" => opts.overprint_preview = false,
            "--no-bpc" => opts.default_bpc = false,
            "--no-annots" => opts.render_annotations = false,
            "--print" => opts.print_mode = true,
            "--hint" if i + 1 < rest.len() => {
                i += 1;
                opts.hint_mode = match rest[i].as_str() {
                    "none" => pdf_render::font::HintMode::None,
                    "auto" => pdf_render::font::HintMode::Auto,
                    "native" => pdf_render::font::HintMode::Native,
                    other => return Err(format!("unknown hint mode {other} (use none, auto, or native)").into()),
                };
            }
            other => return Err(format!("unknown render option {other}").into()),
        }
        i += 1;
    }
    let rendered = pdf_render::render_page(&doc, page_idx, &opts)?;
    let png = rendered.pixmap.to_png();
    std::fs::write(out_path, &png)?;
    out!(
        "rendered {} ({}x{} at {} DPI, {} bytes PNG; fills={}, strokes={}, clips={}, glyphs={}/{}, images={}/{}, shadings={}, patterns={}, groups={}, smasks={}, annots={})",
        out_path,
        rendered.pixmap.width(),
        rendered.pixmap.height(),
        opts.dpi,
        png.len(),
        rendered.stats.paths_filled,
        rendered.stats.paths_stroked,
        rendered.stats.clips_applied,
        rendered.stats.glyphs_drawn,
        rendered.stats.glyphs_seen,
        rendered.stats.images_drawn,
        rendered.stats.images_seen,
        rendered.stats.shadings_drawn,
        rendered.stats.patterns_drawn,
        rendered.stats.groups_entered,
        rendered.stats.soft_masks_applied,
        rendered.stats.annotations_drawn
    );
    if let Some(svg_path) = svg_out {
        let svg = pdf_render::render_page_svg(&doc, page_idx, &opts)?;
        std::fs::write(&svg_path, &svg)?;
        out!("wrote debug SVG {} ({} bytes)", svg_path, svg.len());
    }
    Ok(())
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|a| a == "--password") {
        if i + 1 >= args.len() {
            return usage();
        }
        let pw = args.remove(i + 1);
        args.remove(i);
        let _ = PASSWORD.set(pw.into_bytes());
    }
    let result = match args.first().map(String::as_str) {
        Some("info") if args.len() == 2 => info(&args[1]),
        Some("xref") if args.len() == 2 => xref(&args[1]),
        Some("images") if args.len() == 2 || args.len() == 3 => images(&args[1], args.get(2).map(String::as_str)),
        Some("pages") if args.len() == 2 => pages_cmd(&args[1]),
        Some("outline") if args.len() == 2 => outline_cmd(&args[1]),
        Some("meta") if args.len() == 2 => meta_cmd(&args[1]),
        Some("tags") if args.len() == 2 => tags_cmd(&args[1]),
        Some("layers") if args.len() == 2 => layers_cmd(&args[1]),
        Some("attachments") if args.len() == 2 || args.len() == 3 => attachments_cmd(&args[1], args.get(2).map(String::as_str)),
        Some("ops") if args.len() == 3 => ops_cmd(&args[1], &args[2], false),
        Some("ops") if args.len() == 4 && args[3] == "--trace" => ops_cmd(&args[1], &args[2], true),
        Some("pixels") if args.len() == 4 => pixels_cmd(&args[1], &args[2], &args[3]),
        Some("fonts") if args.len() == 3 => fonts_cmd(&args[1], &args[2]),
        Some("text") if args.len() == 2 || args.len() == 3 => text_cmd(&args[1], args.get(2).map(String::as_str)),
        Some("paint") if args.len() == 3 => paint_cmd(&args[1], &args[2]),
        Some("annots") if args.len() == 2 => annots_cmd(&args[1]),
        Some("actions") if args.len() == 2 => actions_cmd(&args[1]),
        Some("form") if args.len() == 2 => form_cmd(&args[1]),
        Some("sigs") if args.len() == 2 => sigs_cmd(&args[1]),
        Some("sweep") if args.len() >= 2 => sweep_cmd(&args[1..]),
        Some("limits") if args.len() == 1 => limits_cmd(),
        Some("bench") if args.len() >= 2 => bench_cmd(&args[1], &args[2..]),
        Some("conform") if args.len() == 2 || args.len() == 3 => conform_cmd(&args[1], args.get(2).map(String::as_str)),
        Some("rewrite") if args.len() >= 3 => rewrite_cmd(&args[1], &args[2], &args[3..]),
        Some("build-sample") if args.len() >= 2 => build_sample_cmd(&args[1], &args[2..]),
        Some("set-meta") if args.len() >= 3 => set_meta_cmd(&args[1], &args[2], &args[3..]),
        Some("rotate") if args.len() >= 5 => rotate_cmd(&args[1], &args[2], &args[3], &args[4], &args[5..]),
        Some("crop") if args.len() >= 8 => crop_cmd(&args[1], &args[2], &args[3], &args[4..]),
        Some("delete-pages") if args.len() >= 4 => delete_pages_cmd(&args[1], &args[2], &args[3], &args[4..]),
        Some("extract") if args.len() >= 4 => extract_cmd(&args[1], &args[2], &args[3], &args[4..]),
        Some("merge") if args.len() >= 4 => merge_cmd(&args[1], &args[2..]),
        Some("font-demo") if args.len() >= 3 => font_demo_cmd(&args[1], &args[2], &args[3..]),
        Some("annotate") if args.len() >= 5 => annotate_cmd(&args[1], &args[2], &args[3], &args[4], &args[5..]),
        Some("fill-form") if args.len() >= 4 => fill_form_cmd(&args[1], &args[2], &args[3..]),
        Some("regen-ap") if args.len() >= 3 => regen_ap_cmd(&args[1], &args[2], &args[3..]),
        Some("sign") if args.len() >= 5 => sign_cmd(&args[1], &args[2], &args[3..]),
        Some("redact") if args.len() >= 8 => redact_cmd(&args[1], &args[2], &args[3], &args[4..]),
        Some("render") if args.len() >= 4 => render_cmd(&args[1], &args[2], &args[3], &args[4..]),
        Some("hex") if args.len() >= 2 => {
            let (mut offset, mut count) = (0, 256);
            let mut rest = args[2..].iter();
            while let Some(flag) = rest.next() {
                let value = rest.next().and_then(|v| parse_num(v));
                match (flag.as_str(), value) {
                    ("--offset", Some(v)) => offset = v,
                    ("--count", Some(v)) => count = v,
                    _ => return usage(),
                }
            }
            hexdump(&args[1], offset, count)
        }
        Some("obj") if args.len() == 3 && args[2].starts_with('@') => match parse_num(&args[2][1..]) {
            Some(off) => obj_at(&args[1], off),
            None => return usage(),
        },
        Some("obj") if args.len() == 3 || args.len() == 4 => {
            let num = parse_num(&args[2]).and_then(|n| u32::try_from(n).ok());
            let generation = match args.get(3) {
                Some(g) => parse_num(g).and_then(|g| u16::try_from(g).ok()),
                None => Some(0),
            };
            match (num, generation) {
                (Some(n), Some(g)) => obj_num(&args[1], n, g),
                _ => return usage(),
            }
        }
        _ => return usage(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pdfx: {e}");
            ExitCode::FAILURE
        }
    }
}
