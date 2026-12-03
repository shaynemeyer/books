# Part IX-B diagrams (Chapters 30 to 33). Exec'd by build9b.py, which
# defines D, CSS, step() and the REND folder holding Poppler renderings.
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

def bars(rows, maxv, colour="#2f6fde", label_w=135):
    out = ""
    for lbl, v, note, c in rows:
        w = max(4, round(180 * v / maxv))
        out += (f'<div class="row" style="gap:8px;align-items:center;margin:4px 0">'
                f'<div class="s" style="flex:none;width:{label_w}px;text-align:right">{lbl}</div>'
                f'<div style="flex:none;width:{w}px;height:16px;border-radius:3px;background:{c or colour}"></div>'
                f'<div class="mono s" style="flex:1;font-size:11px">{note}</div></div>')
    return out

# ============================================================ Chapter 30
D["1e8fdfe6-9589"] = """<h1>The four-object Type 0 TrueType font chain in PDF</h1>
<div class="row" style="gap:8px;align-items:stretch">""" + \
fb("/Type0 font", "/Encoding /Identity-H<br>/BaseFont /ENPACE+DejaVuSans<br>/DescendantFonts · /ToUnicode", "acc", "flex:1") + RIGHT + \
fb("/CIDFontType2", "/CIDToGIDMap /Identity<br>/DW and /W [0 [w0 w1 …]]<br>Adobe-Identity-0", "acc", "flex:1") + RIGHT + \
fb("/FontDescriptor", "/Flags 32 · /FontBBox<br>/Ascent · /Descent · /StemV<br>/FontFile2 → subset stream", "", "flex:1") + """
</div>
<div class="row" style="gap:8px;margin-top:10px">""" + \
fb("Drawing path (content → glyphs)", "Content stream writes 2-byte big-endian subset GIDs (&lt;0028003C…&gt; Tj). Identity-H maps bytes straight to CIDs, and CIDToGIDMap /Identity maps CIDs straight to TrueType GIDs in /FontFile2.", "green", "flex:1.15") + \
fb("Copy/paste path (glyphs → Unicode)", "/ToUnicode CMap stream maps every 2-byte subset CID back to UTF-16BE code units (&lt;003C&gt; &lt;00E9&gt; for é, surrogate pairs for U+10000+).", "warm", "flex:1") + """
</div>"""

D["fc02bdde-6e5a"] = """<h1>Hand-written TrueType subsetting (zero external crates)</h1>
<div class="row" style="gap:8px;align-items:stretch;margin-bottom:10px">""" + \
step(1, "Parse tables &amp; cmap", "Read head, hhea, maxp, hmtx, loca, glyf, OS/2, post, name and cmap (fmt 4 &amp; 12).", "acc") + \
step(2, "Walk composite glyphs", "Keep GID 0 (.notdef), used GIDs, and recursively pull component GIDs (e.g. é → e + ´).", "warm") + \
step(3, "Remap &amp; checksum", "Pack GIDs 0..K, patch composite IDs, emit long loca + post v3 + head checkSumAdjustment.", "green") + """
</div>
<div class="lbl" style="margin-bottom:4px">Measured on DejaVuSans.ttf (6,253 glyphs → 73 retained glyphs for Chapter 30 sample)</div>""" + \
bars([
    ("Full DejaVuSans.ttf", 757076, "757,076 B (6,253 glyphs)", "#5a6270"),
    ("Subset .ttf (raw)", 14668, "14,668 B (73 glyphs, −98.1%)", "#2f6fde"),
    ("/FontFile2 (Flate)", 10785, "10,785 B in PDF (−98.6%)", "#4fa476"),
], 757076)

D["60766f2b-c3ed"] = f"""<h1>Unicode PDF 2.0 sample rendered by Poppler (ENPACE+DejaVuSans)</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div style="flex:none">{img(f"{REND}/font-1.png", crop=(55, 65, 955, 420), width=370)}</div>
 <div class="col" style="flex:1;gap:6px">
  <div class="lbl">Verified across tools</div>""" + \
  fb("Composite glyphs intact", "café, naïve, résumé, Zürich, São Paulo all render cleanly after composite component GID remapping.", "green") + \
  fb("pdftotext &amp; pdfx text", "Every accented letter, Greek symbol (α, β, γ, π, ∑, ∞) and currency sign (€, £, ¥) extracts identically via /ToUnicode.", "acc") + \
  fb("qpdf 12.4.2 --check", "0 syntax or stream errors; total PDF size 13,447 bytes.", "grey") + """
 </div>
</div>"""

# ============================================================ Chapter 31
D["ae11b3b3-de78"] = """<h1>Adding and removing page annotations cleanly</h1>
<div class="row" style="gap:10px;align-items:stretch">
 <div class="col" style="flex:1;gap:6px">
  <div class="lbl">What annot_write wires up</div>""" + \
  fb("Page /Annots &amp; /P", "Appends indirect ref to page /Annots and points /P back to the page object.", "acc") + \
  fb("Text markup /QuadPoints", "Writes 8 coordinates per highlight/underline/strikeout box in ISO 32000-2 order: UL, UR, LL, LR.", "acc") + \
  fb("Linked /Popup lifecycle", "add_text_note optionally creates a /Popup child; remove_annotation drops both together.", "warm") + """
 </div>
 <div class="col" style="flex:1;gap:6px">
  <div class="lbl">Incremental-save friendly</div>""" + \
  step(1, "Edit only 1 page + new annot", "Original content streams and other pages stay untouched.", "green") + \
  step(2, "UTF-16BE when non-ASCII", "ASCII uses literal strings; Unicode comments write FEFF hex strings.", "") + \
  step(3, "Attach /AP /N at creation", "Calls Chapter 32's appearance generator so Poppler and Chrome draw it at once.", "green") + """
 </div>
</div>"""

D["f2e4457b-8008"] = """<h1>Filling AcroForm fields across merged and split trees</h1>
<div class="col" style="gap:8px">
 <div class="row" style="gap:8px">""" + \
 fb("Text fields (/FT /Tx)", "Checks ReadOnly (bit 1) and /MaxLen before writing /V; regenerates /AP /N for every widget.", "acc", "flex:1") + \
 fb("Checkboxes (/FT /Btn)", "Inspects widget /AP /N to discover the real on-state name (not always /Yes!), then sets /V and /AS.", "green", "flex:1") + """
 </div>
 <div class="row" style="gap:8px">""" + \
 fb("Radio groups (/Ff bit 16)", "Writes /V on the parent field and updates /AS across EVERY sibling widget (/state on one, /Off on the rest).", "warm", "flex:1") + \
 fb("Choice fields (/FT /Ch)", "Matches export value or display label in /Opt, updating both /V and /I selected indices (single or MultiSelect).", "acc", "flex:1") + """
 </div>
 <div class="box grey s">Every edit works in place on Document's edit overlay, so a filled form can be saved incrementally with <code>pdfx fill-form ... --incremental</code>.</div>
</div>"""

D["5d8c133a-e864"] = f"""<h1>Annotations added in three incremental saves, rendered by Poppler</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div style="flex:none">{img(f"{REND}/annots-1.png", crop=(65, 65, 955, 615), width=380)}</div>
 <div class="col" style="flex:1;gap:6px">
  <div class="lbl">Three incremental steps (1,496 B → 4,536 B)</div>""" + \
  step(1, "Highlight (9 0 R)", "Semi-transparent yellow /BM /Multiply over line 1.", "warm") + \
  step(2, "FreeText (11 0 R)", "Framed crimson callout using parsed /DA and wrapped text.", "acc") + \
  step(3, "Sticky note (13 0 R)", "Folded-corner vector icon + linked /Popup (14 0 R).", "green") + """
 </div>
</div>"""

# ============================================================ Chapter 32
D["09afdce4-7a42"] = """<h1>How /AP /N appearance streams replace /NeedAppearances</h1>
<div class="row" style="gap:8px;align-items:stretch">""" + \
fb("1. Inherit &amp; parse /DA", "Widget /DA → parent field → /AcroForm /DA.<br>Parse /Font, size (0 = auto-fit), and colour (g / rg / k).", "acc", "flex:1") + RIGHT + \
fb("2. Frame, clip &amp; layout", "Paint /MK /BG and /BC + /BS border; clip inside padding; wrap multiline or centre single-line using Standard 14 widths.", "acc", "flex:1.15") + RIGHT + \
fb("3. Emit /Tx Form XObject", "/Type /XObject /Subtype /Form with /BBox [0 0 w h], /Tx BMC … EMC, Flate-compressed; clear /NeedAppearances.", "green", "flex:1") + """
</div>
<div class="box warm s" style="margin-top:10px"><b>PDF 2.0 rule:</b> ISO 32000-2 removes <code>/NeedAppearances</code>. Viewers draw <code>/AP /N</code> directly — updating <code>/V</code> without regenerating <code>/AP /N</code> leaves stale pixels on screen.</div>"""

D["943ca047-6b8b"] = f"""<h1>form.pdf before and after pdfx fill-form (rendered by Poppler)</h1>
<div class="row" style="gap:10px;align-items:flex-start">
 <div class="col" style="flex:1;gap:4px">
  <div class="lbl">Before (original form.pdf — no text /AP /N)</div>
  {img(f"{REND}/form-before-1.png", crop=(70, 65, 650, 745), width=304)}
 </div>
 <div class="col" style="flex:1;gap:4px">
  <div class="lbl">After (filled incrementally + generated /AP /N)</div>
  {img(f"{REND}/form-after-1.png", crop=(70, 65, 650, 745), width=304)}
 </div>
</div>"""

D["d985f526-d437"] = """<h1>Appearance stream recipes across widget and annotation types</h1>
<div style="display:grid;grid-template-columns:repeat(2,1fr);gap:8px">""" + \
fb("Text, Comb &amp; Combo fields", "<code>/Tx BMC</code> clipped box; left/centre/right <code>/Q</code> alignment; auto-size when <code>Tf</code> is 0; multiline word wrap; evenly spaced cells for comb fields.", "acc") + \
fb("List boxes (/FT /Ch)", "Draws every <code>/Opt</code> row top-to-bottom and fills selected rows with a blue highlight bar and white text.", "acc") + \
fb("Checkboxes &amp; Radio buttons", "Emits both on-state and <code>/Off</code> streams: stroked checkmark or 4-segment cubic Bézier circle + dot — no external symbol font required.", "green") + \
fb("Highlights, Notes &amp; Signatures", "<code>/ExtGState</code> (<code>/BM /Multiply</code>, <code>/ca 0.45</code>) over <code>/QuadPoints</code>; vector sticky-note icon; green-framed signature stamp.", "warm") + """
</div>"""

# ============================================================ Chapter 33
D["94fb04ef-c852"] = """<h1>Two-pass incremental PDF signing behind the Signer trait</h1>
<div class="row" style="gap:10px;align-items:stretch">
 <div class="col" style="flex:1.15;gap:6px">
  <div class="lbl">Two-pass byte-range patching (sign.rs)</div>""" + \
  step(1, "Append placeholders incrementally", "Write /Sig widget + /ByteRange [0 111… 222… 333…] + zeroed /Contents &lt;0000…&gt; (8 KiB).", "acc") + \
  step(2, "Patch /ByteRange in place", "Overwrite with exact byte offsets, space-padded to identical width so zero offsets shift.", "acc") + \
  step(3, "Hash, call Signer, patch /Contents", "SHA-256 the two ranges → DER SignedAttributes (0x31 SET) → Signer::sign → hex DER in /Contents.", "green") + """
 </div>
 <div class="col" style="flex:0.95;gap:6px">
  <div class="lbl">Why Signer is a trait (Quire)</div>""" + \
  fb("Zero crypto crates added", "Pure-Rust DER + RFC 5652 CMS SignedData builder inside pdf-core (MSRV 1.85).", "green") + \
  fb("Constant-time OS keys in Quire", "Plug into macOS Security.framework (Keychain) and Windows CNG — zero extra commercial licenses.", "acc") + \
  fb("No secrets in num-bigint", "Avoids timing side-channels; pdfx &amp; tests use local openssl CLI for RSA-2048 &amp; P-256.", "warm") + """
 </div>
</div>"""

D["00a458c9-506c"] = f"""<h1>Dual-signed PDF (RSA-2048 DocMDP + ECDSA P-256), rendered by Poppler</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div style="flex:none">{img(f"{REND}/signed-1.png", crop=(65, 65, 955, 610), width=355)}</div>
 <div class="col" style="flex:1;gap:6px">
  <div class="lbl">Three independent verifiers agree</div>""" + \
  fb("pdfx sigs (pdf-core)", "CertSig (RSA-2048, DocMDP P=2): intact.<br>WitnessSig (ECDSA P-256): intact.", "acc") + \
  fb("Poppler 26.12.0 pdfsig -nocert", "Signature #1: Signature is Valid.<br>Signature #2: Signature is Valid.", "green") + \
  fb("OpenSSL cms -verify -binary", "Both extracted DER SignedData blobs exit 0: CMS Verification successful.", "green") + """
 </div>
</div>"""

D["c286e06a-8d62"] = f"""<h1>True content-stream redaction vs. fake black boxes</h1>
<div class="row" style="gap:10px;align-items:flex-start;margin-bottom:8px">
 <div class="col" style="flex:1;gap:4px">
  <div class="lbl">Before (subsetted DejaVuSans PDF)</div>
  {img(f"{REND}/redact-before-1.png", crop=(65, 65, 955, 420), width=304)}
 </div>
 <div class="col" style="flex:1;gap:4px">
  <div class="lbl">After pdfx redact (18 glyphs excised)</div>
  {img(f"{REND}/redact-after-1.png", crop=(65, 65, 955, 420), width=304)}
 </div>
</div>
<div class="row" style="gap:8px">""" + \
fb("Glyph-level TJ excision", "Removes intersecting glyphs and emits a negative TJ shift so '(do not distribute)' stays at its exact X position.", "acc", "flex:1") + \
fb("Zero bytes survive", "Strips /ActualText, intersecting /Annots, /Thumb, /Info, /Metadata &amp; /StructTreeRoot, then forces a compacted full rewrite (--gc). Zero matches for 'ORION' or '7742' in pdftotext or any decoded stream.", "green", "flex:1.2") + """
</div>"""
