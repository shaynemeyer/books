# Part IX-A diagrams (Chapters 27 to 29). Exec'd by build9a.py, which
# defines D, CSS, step() and the REND folder holding the Poppler renderings.
import base64

def fb(t, s="", cls="", style=""):
    return f'<div class="box {cls}" style="{style}"><span class="b">{t}</span>' + (f'<br><span class="s">{s}</span>' if s else '') + '</div>'

DOWN = '<div class="c arrow">↓</div>'
RIGHT = '<div class="arrow" style="align-self:center">→</div>'

def img(path, crop=None, width=628):
    from PIL import Image
    import io
    im = Image.open(path)
    if crop:
        im = im.crop(crop)
    buf = io.BytesIO()
    im.save(buf, "PNG")
    return f'<img style="width:{width}px;border:1px solid #cfd3d9;border-radius:6px;display:block" src="data:image/png;base64,{base64.b64encode(buf.getvalue()).decode()}">'

def bars(rows, maxv, colour="#2f6fde", label_w=140):
    out = ""
    for lbl, v, note, c in rows:
        w = max(4, round(180 * v / maxv))
        out += (f'<div class="row" style="gap:8px;align-items:center;margin:4px 0">'
                f'<div class="s" style="flex:none;width:{label_w}px;text-align:right">{lbl}</div>'
                f'<div style="flex:none;width:{w}px;height:16px;border-radius:3px;background:{c or colour}"></div>'
                f'<div class="mono s" style="flex:1;font-size:11px">{note}</div></div>')
    return out

# ============================================================ Chapter 27
D["d419fe79-d758"] = """<h1>The in-memory edit overlay on Document</h1>
<div class="row" style="gap:10px;align-items:stretch">
 <div class="col" style="flex:1.1;gap:6px">
  <div class="lbl">Mutation calls (Quire or pdfx)</div>""" + \
  fb("doc.add(obj) / doc.set(id, obj)", "writes Put { generation, object } into edits", "acc") + \
  fb("doc.remove(id)", "writes Free { generation + 1 } into edits", "warm") + \
  fb("Cache invalidation", "drops id from object, content and objstm caches; clears font cache", "green") + """
 </div>
 <div class="arrow" style="align-self:center">→</div>
 <div class="col" style="flex:1.25;gap:6px">
  <div class="lbl">Document::get_indirect(r) lookup order</div>""" + \
  step(1, "Check edits overlay", "Put returns the edited object at once; Free returns None", "acc") + \
  step(2, "Check object cache", "previously parsed original objects", "") + \
  step(3, "Read original ByteSource", "disk file or MemSource via xref, untouched until saved", "grey") + """
 </div>
</div>
<div class="box grey s" style="margin-top:10px">Because every reader (pages, text extraction, forms, conformance) goes through <code>Document::get</code>, unsaved edits are visible immediately without rewriting the file first.</div>"""

D["0a55389a-1c8d"] = """<h1>Three ways to write the same 8-object PDF 2.0 sample</h1>
<div class="s" style="margin-bottom:8px">Measured on <code>pdfx build-sample</code> (1 page, 3 Standard 14 fonts, Flate content stream, Info dictionary).</div>""" + \
bars([
    ("Classic xref table", 1496, "1,496 B · 8 top-level objects + xref table", "#5a6270"),
    ("Cross-reference stream", 1416, "1,416 B · 8 top-level + /Type /XRef stream", "#2f6fde"),
    ("Xref + object stream", 1171, "1,171 B · 7 objects in 1 /ObjStm (−21.7%)", "#4fa476"),
], 1496) + """
<div class="row" style="gap:8px;margin-top:12px">""" + \
fb("Object stream rules", "Only gen-0 non-stream objects go inside /ObjStm (up to 100 per stream). Streams, /Encrypt and the /XRef stream stay top-level.", "acc", "flex:1") + \
fb("Garbage collection (--gc)", "BFS from /Root and /Info drops unreachable objects and renumbers survivors densely 1..=N before writing.", "green", "flex:1") + \
fb("Encrypted guard", "Encrypted files return WriteError::Encrypted unless allow_decrypt is opted in on full rewrite.", "warm", "flex:1") + """
</div>"""

D["789071a3-c8d1"] = f"""<h1>Built from scratch: pdfx build-sample rendered by Poppler</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div style="flex:none">{img(f"{REND}/sample-1.png", crop=(30, 50, 905, 450), width=325)}</div>
 <div class="col" style="flex:1;gap:6px">
  <div class="lbl">The 8 indirect objects written</div>
  <div class="box mono" style="font-size:10.5px;line-height:1.65">1 0 obj  /Catalog → /Pages 2 0 R<br>2 0 obj  /Pages /Kids [7 0 R] /Count 1<br>3 0 obj  /Font Helvetica-Bold<br>4 0 obj  /Font Helvetica<br>5 0 obj  /Font Courier<br>6 0 obj  Flate content stream<br>7 0 obj  /Page /Contents 6 0 R<br>8 0 obj  /Info (Title, Producer)</div>""" + \
  fb("Verified by second opinions", "qpdf 12.4.2 --check: 0 errors; Poppler 26.12.0 pdfinfo, pdftotext and pdftoppm agree across all 3 modes.", "green") + """
 </div>
</div>"""

# ============================================================ Chapter 28
D["edc87e30-e467"] = """<h1>Anatomy of an incremental save (ISO 32000-2 §7.5.6)</h1>
<div class="col" style="gap:6px">
 <div class="row" style="gap:8px;align-items:stretch">""" + \
 fb("Original file bytes (0 .. orig_len)", "Copied byte-for-byte from ByteSource, including any pre-header offset (doc.base). Never modified.", "grey", "flex:1.45") + \
 fb("Appended edits only", "Modified/added objects + free entries, offsets relative to doc.base.", "acc", "flex:1") + """
 </div>
 <div class="row" style="gap:8px;align-items:stretch">""" + \
 fb("Section-kind matching rule", "Classic xref table after a table; /Type /XRef stream after a stream. Mixing a table on top of a stream breaks ISO 32000-2.", "acc", "flex:1") + \
 fb("/Prev and /ID", "/Prev points to the previous startxref offset. ID[0] stays permanent; ID[1] updates for the new revision.", "green", "flex:1") + \
 fb("Safety refusals", "Refuses repaired files (no trustworthy /Prev), encrypted files, and brand-new documents (use write_to).", "warm", "flex:1") + """
 </div>
</div>"""

D["f59fd44c-b317"] = """<h1>Shadowing a compressed object inside objstm-2.0.pdf</h1>
<div class="row" style="gap:10px;align-items:center">
 <div class="col" style="flex:1;gap:6px">
  <div class="lbl">Original revision (bytes 0..3,925)</div>""" + \
  fb("Object stream 10 0 obj", "holds 1 0 R, 2 0 R, 3 0 R (/Page, /Rotate 0), …", "grey") + \
  fb("Xref stream #1", "3 0 R → type 2 (in stream 10, index 2)", "grey mono") + """
 </div>
 <div class="arrow">→</div>
 <div class="col" style="flex:1.15;gap:6px">
  <div class="lbl">Appended update (rotate page 1 by 90°)</div>""" + \
  fb("3 0 obj (top-level uncompressed)", "&lt;&lt; /Type /Page … /Rotate 90 &gt;&gt;", "acc mono") + \
  fb("Xref stream #2 (/Prev → #1)", "/Index [3 1 12 1] — 3 0 R is now type 1 (InUse); old ObjStm 10 stays untouched.", "green") + """
 </div>
</div>"""

D["b5de1def-4890"] = """<h1>Incremental save on signed-rsa.pdf preserves the signature</h1>
<div class="col" style="gap:8px">
 <div class="row" style="gap:4px;font-size:11.5px">
  <div class="box green c" style="flex:1.4"><b>Signed bytes [0..6933]</b><br><span class="s">original PDF before /Contents</span></div>
  <div class="box grey c" style="flex:0.8"><b>/Contents</b><br><span class="s">CMS hex</span></div>
  <div class="box green c" style="flex:0.9"><b>[13565..14670]</b><br><span class="s">original trailer</span></div>
  <div class="box acc c" style="flex:0.9"><b>[14670..14904]</b><br><span class="s">+234 B update</span></div>
 </div>
 <div class="row" style="gap:8px">""" + \
 fb("Poppler pdfsig -nocert", "Signed Ranges: [0 - 6933], [13565 - 14670] · Not total document signed · <b>Signature Validation: Signature is Valid.</b>", "green", "flex:1.1") + \
 fb("pdfx sigs", "intact() == true (byte range, SHA-256 digest and RSA verify pass) · later_objects lists the added /Info object.", "acc", "flex:1") + """
 </div>
</div>"""

# ============================================================ Chapter 29
D["f0a7b10d-7d47"] = """<h1>Materialising inherited attributes &amp; balancing the page tree</h1>
<div class="row" style="gap:10px;align-items:stretch">
 <div class="col" style="flex:1;gap:6px">
  <div class="lbl">Before moving or deleting a page</div>""" + \
  fb("Ancestor /Pages node", "may hold /Resources, /MediaBox, /CropBox or /Rotate", "warm") + DOWN + \
  fb("Materialise onto each /Page", "copy missing inheritable entries onto the leaf page dict before changing /Parent", "acc") + """
 </div>
 <div class="arrow" style="align-self:center">→</div>
 <div class="col" style="flex:1.1;gap:6px">
  <div class="lbl">Balanced tree builder (fanout = 16)</div>""" + \
  fb("Root /Pages (reuses existing ObjRef)", "/Count = total leaves; depth ≤ 3 even at 4,096 pages", "green") + DOWN + \
  fb("Intermediate /Pages nodes", "groups of up to 16 kids, each updating /Parent and /Count", "green") + """
 </div>
</div>"""

D["d660e192-4c7e"] = """<h1>Cross-document deep copy and ObjRef remapping</h1>
<div class="row" style="gap:10px;align-items:center">
 <div class="col" style="flex:1;gap:6px">
  <div class="lbl">Source document</div>""" + \
  fb("Selected /Page (e.g. 5 0 R)", "points to /Contents 6 0 R, /Resources 7 0 R, /Parent 2 0 R, /Link → unselected page 9 0 R", "grey") + """
 </div>
 <div class="arrow">→</div>
 <div class="col" style="flex:1.2;gap:6px">
  <div class="lbl">ObjectCopier rules</div>""" + \
  step(1, "Pre-allocate in map before recursing", "breaks reference cycles (A → B → A) without overflowing", "acc") + \
  step(2, "Skip /Parent → /Pages, /StructParents, /B", "and turn references to unselected pages into null", "warm") + \
  step(3, "Keep per-page /Resources isolated", "no font or XObject name collisions across merged files", "green") + """
 </div>
</div>"""

D["0699ebd9-7611"] = f"""<h1>Page operations verified visually with Poppler</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div class="col" style="flex:1;gap:4px">
  <div class="lbl">pdfx crop on built sample (48 520 564 750)</div>
  {img(f"{REND}/crop-1.png", width=308)}
  <div class="s">Rendered with <code>pdftoppm -cropbox</code>: only the header banner and checklist remain inside /CropBox.</div>
 </div>
 <div class="col" style="flex:1;gap:4px">
  <div class="lbl">pdfx rotate doc-features.pdf 1 90 --incremental</div>
  <div class="row" style="gap:6px;align-items:center">
   {img(f"{REND}/orig-doc-1.png", width=155)}
   <div class="arrow">→</div>
   {img(f"{REND}/rot-1.png", width=110)}
  </div>
  <div class="s">Left: original landscape page 1 (1053×744 px). Right: rotated 90° clockwise to portrait (744×1053 px) by appending one page object.</div>
 </div>
</div>"""
