# Part VII diagrams (Chapters 21 to 23). Exec'd by build7.py.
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

def kv(rows, cls=""):
    return "".join(f'<div class="row" style="gap:6px"><div class="box mono {cls}" style="flex:none;width:118px;padding:4px 8px;font-size:11.5px">{k}</div><div class="box s" style="flex:1;padding:4px 8px">{v}</div></div>' for k, v in rows)

# ============================================================ Chapter 21
D["aa6ef4ed-3977"] = """<h1>An annotation: a rectangle on the page, with its own appearance</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div class="col" style="flex:.8;gap:6px">""" + fb("page", "/Annots [12 0 R 13 0 R … 25 0 R]", "grey mono") + DOWN + fb("annotation dictionary", "drawn after the page content, in /Annots order", "acc") + DOWN + fb("/AP /N appearance", "a form XObject, placed on /Rect", "green") + """</div>
 <div class="col" style="flex:1.5;gap:4px">""" + kv([
    ("/Subtype", "required: Text, Link, FreeText, Highlight, Widget, …"),
    ("/Rect", "required: where on the page, in default user space"),
    ("/Contents", "the text, or a description of a non-text annotation"),
    ("/NM, /M", "a name unique on the page; last-modified date"),
    ("/F", "flags (Figure 21.2)"),
    ("/AP, /AS", "appearance streams /N /R /D; /AS picks a state"),
    ("/C, /Border", "colour (0, 1, 3 or 4 numbers); border"),
    ("/A, /AA", "an action; additional actions by trigger"),
    ("/OC", "a layer that can hide it")], "acc") + """</div>
</div>"""

D["07fddfda-2166"] = """<h1>Annotation flags (/F), by bit</h1>
<div style="display:grid;grid-template-columns:repeat(5,1fr);gap:6px">""" + "".join(
    f'<div class="box {c}" style="padding:6px 8px"><span class="mono s">bit {b} · {1 << (b - 1)}</span><br><span class="b" style="font-size:12.5px">{n}</span><br><span class="s" style="font-size:11px">{d}</span></div>' for b, n, d, c in [
        (1, "Invisible", "unknown types only: do not show", "grey"), (2, "Hidden", "never show, print or interact", "warm"), (3, "Print", "print it", "green"), (4, "NoZoom", "keep its size when zooming", ""), (5, "NoRotate", "keep upright when the page rotates", ""),
        (6, "NoView", "not on screen, may print", "warm"), (7, "ReadOnly", "no interaction (not for widgets)", ""), (8, "Locked", "cannot be moved or deleted", ""), (9, "ToggleNoView", "invert NoView on some events", ""), (10, "LockedContents", "contents cannot change", "")]) + """</div>
<div class="row" style="gap:8px;margin-top:10px">""" + fb("annots-actions.pdf", "the red square has /F 2 (Hidden) and the DRAFT stamp /F 36 (Print + NoView): neither is drawn on screen, by pdf-core or by Poppler", "acc", "flex:1") + fb("shown_on_screen()", "Hidden and NoView both clear. Invisible matters only for subtypes the reader does not know.", "green mono", "flex:1") + "</div>"

markup = ["Text", "FreeText", "Line", "Square", "Circle", "Polygon", "PolyLine", "Highlight", "Underline", "Squiggly", "StrikeOut", "Stamp", "Caret", "Ink", "FileAttachment", "Sound", "Redact"]
other = ["Link", "Popup", "Movie", "Widget", "Screen", "PrinterMark", "TrapNet", "Watermark", "3D"]
chip = lambda t, c: f'<span class="box mono {c}" style="display:inline-block;padding:3px 8px;margin:3px;font-size:12px">{t}</span>'
D["49b4eac1-484a"] = """<h1>Annotation subtypes (ISO 32000-1, Table 169)</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div class="box" style="flex:1.5"><span class="b">Markup annotations</span><br><span class="s">a reviewer's marks: they can have an author (/T), a pop-up, replies (/IRT) and a subject</span><div style="margin-top:6px">""" + "".join(chip(t, "acc") for t in markup) + """</div></div>
 <div class="box" style="flex:1"><span class="b">Not markup</span><br><span class="s">navigation, form widgets and media</span><div style="margin-top:6px">""" + "".join(chip(t, "grey") for t in other) + """</div></div>
</div>
<div class="row" style="gap:8px;margin-top:10px">""" + fb("Highlight", "/QuadPoints: 8 numbers per quadrilateral, one per word or run of words", "", "flex:1") + fb("Text + Popup", "the pop-up's /Parent is the note; its /Contents, /M, /C and /T come from the note", "", "flex:1") + fb("Reply", "/IRT points at the annotation it answers, on the same page", "", "flex:1") + fb("Link", "/A or /Dest, not both; /H highlight mode", "", "flex:1") + "</div>"

D["eda9eefc-72cd"] = """<h1>Fitting an appearance stream into /Rect</h1>
<div class="row" style="gap:10px;align-items:center">""" + "".join(
    f'<div class="col" style="flex:1;gap:4px;align-items:center">{svg}<div class="s c">{t}</div></div>' + (RIGHT if i < 3 else "") for i, (svg, t) in enumerate([
        ('<svg width="130" height="100"><rect x="20" y="50" width="90" height="20" fill="#e9f1fd" stroke="#2f6fde"/><text x="22" y="45" font-size="10">BBox 0 0 100 15</text></svg>', "1. the form's /BBox"),
        ('<svg width="130" height="100"><rect x="20" y="50" width="90" height="20" fill="#e9f1fd" stroke="#2f6fde" transform="rotate(-20 65 60)"/><text x="22" y="95" font-size="10">× /Matrix</text></svg>', "2. transformed by /Matrix"),
        ('<svg width="130" height="100"><rect x="20" y="50" width="90" height="20" fill="#e9f1fd" stroke="#2f6fde" transform="rotate(-20 65 60)"/><rect x="21" y="30" width="88" height="60" fill="none" stroke="#e3a06b" stroke-dasharray="4 3"/></svg>', "3. its bounding box"),
        ('<svg width="150" height="100"><rect x="10" y="40" width="130" height="30" fill="#e8f6ee" stroke="#4fa476"/><text x="14" y="85" font-size="10">/Rect [300 460 500 490]</text></svg>', "4. matrix A maps that box onto /Rect")])) + """</div>
<div class="box mono acc c" style="margin-top:10px">AA = Matrix × A &nbsp;&nbsp;·&nbsp;&nbsp; A scales and translates; it never rotates</div>
<div class="s" style="margin-top:8px">The FreeText note in annots-actions.pdf has a 100 × 15 box and a 200 × 30 rectangle, so A doubles everything: its 7-point text lands as 14-point text, 8 points in from the corner. The test checks those numbers through the text device.</div>"""

D["9d7bbc22-3eb8"] = """<h1>annots-actions.pdf page 1, as Poppler draws it</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div style="flex:none">""" + img("/tmp/rend/a-1.png", (90, 70, 800, 650), 380) + """</div>
 <div class="col" style="flex:1;gap:5px">""" + fb("Highlight", "its appearance: yellow at 40% with Multiply", "") + fb("Text note", "no appearance stream: Poppler draws its own icon for /Name /Comment", "") + fb("Five links", "blue borders from /Border [0 0 1] and /C; URI, GoTo, Named, JavaScript, Launch", "") + fb("FreeText, Square", "their appearance streams", "") + fb("Ink", "no appearance stream: Poppler strokes /InkList itself", "") + fb("Not drawn", "the Hidden square and the NoView stamp", "warm") + """</div>
</div>"""

D["886a15d0-5fd7"] = """<h1>Actions chain through /Next, and may loop</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div class="col" style="flex:1;gap:6px">""" + fb("Catalog /OpenAction", "", "grey mono") + DOWN + fb("JavaScript", "app.alert('Opened');  (2 0 R)", "acc") + """
  <div class="row" style="gap:6px">""" + fb("GoTo", "page 2, /Fit", "green", "flex:1") + fb("Named /FirstPage", "/Next → 2 0 R", "warm", "flex:1") + """</div>
  <div class="s">/Next is one action or an array, so actions form a tree; pdf-core visits it depth first.</div>
 </div>
 <div class="col" style="flex:1;gap:6px">
  <div class="lbl">read_action</div>
  <div class="box mono" style="font-size:11.5px;line-height:1.7">seen = {2 0 R}<br>2 0 R → JavaScript<br>&nbsp;&nbsp;3 0 R → GoTo<br>&nbsp;&nbsp;4 0 R → Named<br>&nbsp;&nbsp;&nbsp;&nbsp;2 0 R: already seen → cut, warn</div>
  """ + fb("Also bounded", "at most 1,000 actions per tree: this library's limit", "grey") + """
 </div>
</div>"""

trig = [("Catalog", "/OpenAction · /AA: WC WS DS WP DP (will/did close, save, print)", "acc"), ("Names", "/JavaScript name tree: scripts run when the document opens", "acc"),
        ("Page", "/AA: O (opened), C (closed)", "green"), ("Annotation", "/A on activation · /AA: E X D U Fo Bl PO PC PV PI", "warm"), ("Form field", "/AA: K (keystroke), F (format), V (validate), C (calculate)", "warm")]
D["bd09f9ba-2aff"] = """<h1>Where actions hide in a document</h1>
<div class="col" style="gap:5px">""" + "".join(f'<div class="row" style="gap:6px"><div class="box {c} b" style="flex:none;width:120px;padding:6px 8px">{w}</div><div class="box s mono" style="flex:1;padding:6px 8px;font-size:11.5px">{d}</div></div>' for w, d, c in trig) + """</div>
<div class="row" style="gap:8px;margin-top:10px">""" + fb("pdfx actions", "lists the catalog, the name tree and every page; pdfx annots and pdfx form list the rest", "green", "flex:1") + fb("JavaScript, Launch, SubmitForm", "the actions that reach outside the document. pdf-core reads them and never runs them; a viewer should ask first", "warm", "flex:1.3") + "</div>"

# ============================================================ Chapter 22
def tnode(t, s, cls=""):
    return f'<div class="box {cls}" style="padding:5px 8px"><span class="b mono" style="font-size:12px">{t}</span><br><span class="s" style="font-size:11px">{s}</span></div>'
D["293eed23-0bb8"] = """<h1>The field tree in form.pdf</h1>
<div class="col" style="gap:6px">
 <div style="align-self:center;width:420px">""" + tnode("/AcroForm", "/Fields [11 roots] · /DA (/Helv 0 Tf 0 g) · /DR · /CO [total] · /SigFlags 1", "acc") + """</div>
 <div class="row" style="gap:8px;align-items:flex-start">
  <div class="col" style="flex:1.2;gap:5px">""" + tnode("name", "/T (name) /FT /Tx — a non-terminal field", "grey") + """<div class="row" style="gap:5px">""" + tnode("first", "/T (first) /V (Ada): name.first", "green") + tnode("last", "/T (last) /Ff 2: name.last", "green") + """</div><div class="s">FT comes down from name; the kids are field and widget in one dictionary.</div></div>
  <div class="col" style="flex:1.2;gap:5px">""" + tnode("colour", "/FT /Btn /Ff 49152 (Radio + NoToggleToOff) /V /green", "grey") + """<div class="row" style="gap:5px">""" + "".join(tnode(c, f"widget, /AS /{a}", "warm") for c, a in [("red", "Off"), ("green", "green"), ("blue", "Off")]) + """</div><div class="s">One field, three widgets with no /T: one value.</div></div>
  <div class="col" style="flex:1;gap:5px">""" + tnode("email", "/T /FT /Tx /MaxLen 40 /Rect … /Subtype /Widget", "green") + """<div class="s">A field with one widget, merged into one dictionary.</div></div>
 </div>
</div>
<div class="row" style="gap:8px;margin-top:10px">""" + fb("Inherited", "FT, Ff, V, DV (12.7.4.1); DA, Q and MaxLen too. The form's own /DA and /Q are the last fallback.", "acc", "flex:1.3") + fb("Fully qualified name", "partial names joined by periods; a partial name may not contain one", "", "flex:1") + "</div>"

D["0265299b-9861"] = """<h1>Field types and their flags</h1>
<div style="display:grid;grid-template-columns:1fr 1fr;gap:8px">""" + "".join(
    f'<div class="box {c}"><span class="b">{t}</span> <span class="mono s">{ft}</span><br><span class="s">{d}</span><div style="margin-top:5px">' + "".join(f'<span class="box mono" style="display:inline-block;padding:2px 6px;margin:2px;font-size:11px">{b} {n}</span>' for b, n in flags) + "</div></div>" for t, ft, d, c, flags in [
        ("Buttons", "/FT /Btn", "check box, radio group or push button, told apart by flags", "acc", [(15, "NoToggleToOff"), (16, "Radio"), (17, "Pushbutton"), (26, "RadiosInUnison")]),
        ("Text", "/FT /Tx", "a string, or from PDF 1.5 a stream; /MaxLen limits it", "green", [(13, "Multiline"), (14, "Password"), (21, "FileSelect"), (23, "DoNotSpellCheck"), (24, "DoNotScroll"), (25, "Comb"), (26, "RichText")]),
        ("Choice", "/FT /Ch", "list box or combo box; /Opt lists the options", "warm", [(18, "Combo"), (19, "Edit"), (20, "Sort"), (22, "MultiSelect"), (23, "DoNotSpellCheck"), (27, "CommitOnSelChange")]),
        ("Signature", "/FT /Sig", "/V is a signature dictionary (Chapter 23)", "grey", []),
    ]) + """</div>
<div class="box s" style="margin-top:8px">All types: bit 1 ReadOnly, bit 2 Required, bit 3 NoExport. Bit n has the value 2<sup>n−1</sup>: /Ff 49152 is bits 15 and 16, a radio group that cannot be switched off.</div>"""

D["cee6e3e9-7994"] = """<h1>Button and choice values</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div class="col" style="flex:1;gap:6px"><div class="lbl">Check box: agree</div>
  """ + fb("/V /Yes · /AS /Yes", "the value is a name; the widget's /AS picks the appearance", "acc mono") + fb("/AP /N &lt;&lt; /Yes … /Off … &gt;&gt;", "one stream per state; Off is the off state", "mono") + """<div class="lbl" style="margin-top:4px">Radio group: colour</div>""" + fb("/V /green", "the on state of the selected widget; the others are /Off. When /V and /AS disagree, /AS decides the appearance (PDF 2.0 errata)", "warm") + """</div>
 <div class="col" style="flex:1;gap:6px"><div class="lbl">Combo box: country</div>
  """ + fb("/Opt [[(NZ) (New Zealand)] [(UK) (United Kingdom)] …]", "pairs: export value, then the text shown", "mono") + fb("/V (UK)", "the export value is stored", "acc mono") + """<div class="lbl" style="margin-top:4px">List box: toppings (MultiSelect)</div>""" + fb("/V [(Cheese) (Basil)] · /I [0 2]", "an array of values, and the selected indexes in /Opt, ascending", "warm mono") + """</div>
</div>"""

D["69111bed-c01f"] = """<h1>form.pdf, as Poppler draws it</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div style="flex:none">""" + img("/tmp/rend/f-1.png", (90, 80, 700, 730), 360) + """</div>
 <div class="col" style="flex:1;gap:5px">""" + fb("No appearance streams for text and choice fields", "so Poppler builds its own from /DA. /Helv 0 Tf means auto size: the list box's text fills the box", "warm") + fb("The check box", "has a ZapfDingbats appearance in the file, drawn here at 12 points in a 14-point box", "") + fb("The radio group", "only the green widget's /AS is on", "") + fb("Chapter 32", "writes appearance streams, so that every viewer shows the same thing", "acc") + """</div>
</div>"""

D["a1d82ef9-bfd8"] = """<h1>Three readings of the same forms</h1>
<div style="display:grid;grid-template-columns:1.2fr 1fr 1fr 1fr;gap:4px;font-size:12px">""" + "".join(
    f'<div class="box {"grey b" if r == 0 else ""}" style="padding:5px 8px">{c}</div>' for r, row in enumerate([
        ("", "pdf-core", "qpdf --json", "pypdf"),
        ("form.pdf fields", "12 terminal fields", "14 entries: one per widget, so colour 3 times", "—"),
        ("country /Opt pairs", "(UK, United Kingdom) …", "choices: [] for pairs", "—"),
        ("toppings /V", "[Cheese, Basil]", "[u:Cheese, u:Basil]", "—"),
        ("ReportLab radio kids", "widgets (no /T)", "—", "fields: name, subscribe, size, language"),
        ("ReportLab flags", "subscribe Required; size Required + Radio", "—", "/Ff 2 and 49154")]) for c in row) + """</div>
<div class="s" style="margin-top:8px">ReportLab repeats /FT on each radio widget, so a reader that treats any kid with /FT as a field finds three "size" fields. pdf-core treats a kid as a field only if it has /T, has kids, or is not a widget. qpdf 11.9.0; pypdf 6.17.0; ReportLab 5.0.1.</div>"""

# ============================================================ Chapter 23
D["de500461-fc65"] = """<h1>What a signature's /ByteRange covers</h1>
<svg width="628" height="150" viewBox="0 0 628 150">
 <rect x="10" y="40" width="250" height="40" fill="#e8f6ee" stroke="#4fa476"/><text x="18" y="65" font-size="12">signed: 0 … 6933</text>
 <rect x="260" y="40" width="160" height="40" fill="#fdf1e7" stroke="#e3a06b"/><text x="268" y="58" font-size="11" font-family="DejaVu Sans Mono">&lt;3082089e06…000000&gt;</text><text x="268" y="74" font-size="10.5" fill="#5a6270">/Contents: not signed</text>
 <rect x="420" y="40" width="110" height="40" fill="#e8f6ee" stroke="#4fa476"/><text x="426" y="65" font-size="12">13565 … 14670</text>
 <rect x="530" y="40" width="88" height="40" fill="#eef0f2" stroke="#cfd3d9" stroke-dasharray="4 3"/><text x="536" y="58" font-size="11">later update</text><text x="536" y="74" font-size="10.5" fill="#5a6270">not covered</text>
 <text x="10" y="28" font-size="12" font-family="DejaVu Sans Mono">/ByteRange [0 6933 13565 1105]</text>
 <path d="M10 95 L10 105 L530 105 L530 95" fill="none" stroke="#1d2330"/><text x="200" y="122" font-size="11">the file as it was when signed: %PDF- to that revision's %%EOF</text>
 <text x="10" y="142" font-size="10.5" fill="#5a6270">signed-rsa.pdf has no later update: 0 + 6933 + (13565 − 6933) + 1105 = 14670 bytes, the whole file.</text>
</svg>
<div class="row" style="gap:8px;margin-top:4px">""" + fb("Checks", "starts at 0 · two ranges · the gap is exactly the hex string, < to > · ends inside the file", "acc", "flex:1") + fb("Why a gap", "the signature cannot sign itself, so its own value is left out and padded with zeros to a fixed size", "", "flex:1") + "</div>"

D["b5c3e5a9-3e39"] = """<h1>Inside /Contents: CMS SignedData</h1>
<div class="row" style="gap:10px;align-items:flex-start">
 <div class="col" style="flex:1.3;gap:3px">""" + "".join(
    f'<div class="box {c}" style="padding:4px 8px;margin-left:{d * 16}px;font-size:12px"><span class="mono">{t}</span> <span class="s">{s}</span></div>' for d, t, s, c in [
        (0, "ContentInfo", "SEQUENCE", "grey"), (1, "contentType", "1.2.840.113549.1.7.2 signedData", ""), (1, "[0] SignedData", "", "acc"),
        (2, "digestAlgorithms", "SET { sha256 }", ""), (2, "encapContentInfo", "id-data, no content: detached", ""), (2, "[0] certificates", "the signer's, and its CA's", "green"),
        (2, "signerInfos", "SET OF SignerInfo", "acc"), (3, "sid", "issuer + serial: which certificate", ""), (3, "digestAlgorithm", "sha256", ""),
        (3, "[0] signedAttrs", "contentType · messageDigest · signingTime", "warm"), (3, "signatureAlgorithm", "rsaEncryption / ecdsa-with-SHA256", ""), (3, "signature", "OCTET STRING", "warm"), (3, "[1] unsignedAttrs", "optional: a timestamp token", "grey")]) + """</div>
 <div class="col" style="flex:1;gap:6px">""" + fb("messageDigest", "the hash of the byte range. Compare it with your own hash of those bytes.", "warm") + fb("signature", "over the DER of signedAttrs, re-tagged from [0] to SET OF (RFC 5652, 5.4)", "warm") + fb("certificates", "X.509: subject, issuer, validity, public key, and the issuer's signature", "green") + """</div>
</div>"""

hexb = "30 82 08 9e 06 09 2a 86 48 86 f7 0d 01 07 02 a0 82 08 8f 30 82 08 8b 02 01 01 31 0f 30 0d 06 09 60 86 48 01 65 03 04 02 01 05 00".split()
groups = [(0, 4, "SEQUENCE, long length: 0x89e = 2206 bytes", "#e2ebfb"), (4, 15, "OID 1.2.840.113549.1.7.2: signedData", "#fdf1e7"), (15, 19, "[0] constructed, 2191 bytes", "#e2f3e6"),
          (19, 23, "SEQUENCE: SignedData", "#e2ebfb"), (23, 26, "INTEGER 1: version", "#eeeeee"), (26, 28, "SET, 15 bytes", "#e2ebfb"), (28, 30, "SEQUENCE", "#e2ebfb"), (30, 41, "OID 2.16.840.1.101.3.4.2.1: SHA-256", "#fdf1e7"), (41, 43, "NULL", "#eeeeee")]
D["ef653ef5-1ba1"] = """<h1>DER: tag, length, value, all the way down</h1>
<div class="box mono" style="font-size:12.5px;line-height:2">""" + "".join(
    f'<span style="background:{c};padding:2px 3px;border-radius:3px;margin-right:4px">{" ".join(hexb[a:b])}</span>' for a, b, _, c in groups) + """</div>
<div style="display:grid;grid-template-columns:1fr 1fr;gap:4px;margin-top:8px">""" + "".join(
    f'<div class="row" style="gap:6px;align-items:center"><span style="width:14px;height:14px;border-radius:3px;background:{c};flex:none"></span><span class="mono s" style="font-size:11px">{" ".join(hexb[a:b][:3])}{"…" if b - a > 3 else ""}</span><span class="s">{t}</span></div>' for a, b, t, c in groups) + """</div>
<div class="row" style="gap:8px;margin-top:10px">""" + fb("Tag", "class (2 bits), constructed (1 bit), number (5 bits): 30 = SEQUENCE, 31 = SET, a0 = [0]", "acc", "flex:1") + fb("Length", "below 128: one byte. Otherwise 0x80 + the number of length bytes: 82 08 9e", "acc", "flex:1") + fb("OID", "first byte 40X + Y (2a = 1.2), then base 128 with a continuation bit (86 48 = 840)", "acc", "flex:1") + """</div>
<div class="s" style="margin-top:6px">The first 43 bytes of signed-rsa.pdf's /Contents. der.rs reads definite lengths and one-byte tags only, which is all CMS and X.509 need, and rejects anything else.</div>"""

D["2e4853a0-ef7d"] = """<h1>Checking a signature, step by step</h1>
<div class="col" style="gap:5px">""" + step(1, "The byte range", "[0 a b c], the gap exactly the /Contents hex string, inside the file") + step(2, "Parse the CMS", "SignedData, the first SignerInfo, the certificate it names by issuer and serial") + step(3, "Digest the signed bytes", "hash bytes 0..a and b..b+c with the signer's digest algorithm; compare with messageDigest (adbe.pkcs7.sha1: with the encapsulated SHA-1)") + step(4, "Verify the signature value", "hash the signed attributes as a SET; check with the certificate's RSA or P-256 key") + step(5, "Walk the certificates", "within the signature: who signed each one, up to a self-signed one or a missing issuer") + step(6, "Look past the signed revision", "bytes after b+c are later updates: list the objects they change; with DocMDP P = 1, any change fails") + """</div>
<div class="row" style="gap:8px;margin-top:8px">""" + fb("intact()", "steps 1, 3 and 4 passed: the signed bytes are unchanged and the key made the signature", "green", "flex:1") + fb("Not checked", "whether to trust the certificate: no trust anchors, no revocation, no timestamp", "warm", "flex:1") + "</div>"

D["1f9397e5-809a"] = """<h1>The two signature algorithms, verified by hand</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div class="col" style="flex:1;gap:6px"><div class="lbl">RSA, PKCS #1 v1.5 (RFC 8017)</div>
  """ + fb("m = s<sup>e</sup> mod n", "s: the signature, k bytes, below n", "acc mono") + """
  <div class="box mono" style="font-size:11px;line-height:1.7"><span style="background:#eeeeee;padding:1px 3px">00 01</span> <span style="background:#fdf1e7;padding:1px 3px">ff ff … ff</span> <span style="background:#eeeeee;padding:1px 3px">00</span> <span style="background:#e2ebfb;padding:1px 3px">30 31 30 0d 06 09 60 86 48 01 65 03 04 02 01 05 00 04 20</span> <span style="background:#e2f3e6;padding:1px 3px">hash</span></div>
  <div class="s">At least 8 bytes of ff. The blue prefix is DigestInfo for SHA-256. Build the expected block and compare all of it.</div>
 </div>
 <div class="col" style="flex:1;gap:6px"><div class="lbl">ECDSA on P-256 (SEC 1, 4.1.4)</div>
  """ + step(1, "1 ≤ r, s ≤ n − 1", "") + step(2, "e = the hash's leftmost 256 bits", "") + step(3, "u1 = e·s⁻¹, u2 = r·s⁻¹ mod n", "") + step(4, "R = u1·G + u2·Q", "invalid if R is the point at infinity") + step(5, "valid if x(R) mod n = r", "") + """
 </div>
</div>
<div class="s" style="margin-top:8px">Public-key operations use no secrets, so plain big-integer code is safe here; num-bigint does the arithmetic. P-256's constants are from SEC 2. Signing is another matter, and Chapter 33 leaves it to a library.</div>"""

D["9fe5eb5e-0b37"] = """<h1>Signing, then saving again</h1>
<div class="row" style="gap:6px;align-items:stretch">""" + fb("Revision 1", "form.pdf as written", "grey", "flex:1") + RIGHT + fb("Revision 2: the signature", "signature dictionary, field /V, appended; the byte range covers revisions 1 and 2", "green", "flex:1.4") + RIGHT + fb("Revision 3: an update", "email field changed; catalog and metadata rewritten", "warm", "flex:1.2") + """</div>
<div class="box mono" style="margin-top:10px;font-size:11.5px;line-height:1.6">$ pdfx sigs signed-then-updated.pdf<br>&nbsp;&nbsp;&nbsp;&nbsp;?? coverage: the file has 1341 bytes after the signed revision, changing 3 object(s) …<br>&nbsp;&nbsp;&nbsp;&nbsp;changed later: object 3 (field "email")<br>&nbsp;&nbsp;&nbsp;&nbsp;changed later: object 13 (/Catalog)<br>&nbsp;&nbsp;&nbsp;&nbsp;changed later: object 28 (/Metadata)</div>
<div class="row" style="gap:8px;margin-top:10px">""" + fb("DocMDP P = 1", "no changes permitted", "warm", "flex:1") + fb("P = 2 (default)", "filling in forms, instantiating page templates, signing", "", "flex:1") + fb("P = 3", "as 2, plus annotations: create, delete, modify", "", "flex:1") + """</div>
<div class="s" style="margin-top:6px">The signature still verifies: its bytes are untouched. Whether the later change is acceptable is a policy question. pyHanko classifies this one as form filling.</div>"""

rows = [
    ("signed-rsa", ("intact", "g"), ("Signature is Valid", "g"), ("verification ok", "g"), ("intact, valid", "g")),
    ("signed-ec (P-256, CAdES)", ("intact", "g"), ("Signature is Valid", "g"), ("verification ok", "g"), ("intact, valid", "g")),
    ("signed-certified", ("intact, DocMDP 1", "g"), ("Signature is Valid", "g"), ("—", ""), ("intact, valid", "g")),
    ("signed-then-updated", ("intact, 3 changes later", "a"), ("Signature is Valid; not total document signed", "a"), ("—", ""), ("intact, form filling", "a")),
    ("signed-tampered", ("FAIL: digest", "w"), ("Digest Mismatch", "w"), ("content verify error", "w"), ("intact: False", "w")),
]
cls = {"g": "green", "a": "acc", "w": "warm", "": ""}
D["2e538487-80a9"] = """<h1>Four tools, five signed files</h1>
<div style="display:grid;grid-template-columns:1.25fr 1fr 1fr 1fr 1fr;gap:4px;font-size:12px">""" + "".join(
    f'<div class="box grey b" style="padding:5px 7px">{h}</div>' for h in ["", "pdfx sigs", "pdfsig 24.02", "openssl cms", "pyHanko 0.38.2"]) + "".join(
    f'<div class="box" style="padding:5px 7px">{r[0]}</div>' + "".join(f'<div class="box {cls[c]}" style="padding:5px 7px">{t}</div>' for t, c in r[1:]) for r in rows) + """</div>
<div class="s" style="margin-top:8px">None of the tools trusts the test CA by default. Given it, OpenSSL verifies the RSA chain; pyHanko still reports "not trusted", because its default policy requires the non-repudiation key usage, which the test certificate lacks. Trust is policy, not structure.</div>"""

D["e9497eb1-1c34"] = """<h1>What a signature check can and cannot tell you</h1>
<div class="row" style="gap:10px;align-items:flex-start">
 <div class="col" style="flex:1;gap:5px"><div class="lbl">pdf-core checks</div>""" + "".join(fb(t, d, "green") for t, d in [("Integrity", "the signed bytes are what was signed"), ("Signature", "the certificate's key made it"), ("Chain in the file", "which certificate signed which"), ("Later updates", "what changed after signing"), ("DocMDP", "the certifier's permission level")]) + """</div>
 <div class="col" style="flex:1;gap:5px"><div class="lbl">left to a validator</div>""" + "".join(fb(t, d, "warm") for t, d in [("Trust", "does the chain end at an anchor you trust?"), ("Revocation", "CRL and OCSP: was the certificate revoked?"), ("Time", "a timestamp token proves when; signingTime is only claimed"), ("Long-term validation", "PDF 2.0's DSS and document timestamps"), ("Policy", "key usage, algorithms, what changes are acceptable")]) + """</div>
</div>"""

D["02843d0b-f55c"] = """<h1>SubFilter values and what they mean</h1>
<div class="col" style="gap:5px">""" + "".join(
    f'<div class="row" style="gap:6px"><div class="box mono {c}" style="flex:none;width:190px;padding:5px 8px;font-size:12px">{n}</div><div class="box s" style="flex:1;padding:5px 8px">{d}</div></div>' for n, d, c in [
        ("adbe.x509.rsa_sha1", "PDF 1.3: a raw RSA signature with the certificates in /Cert. Deprecated in PDF 2.0", "grey"),
        ("adbe.pkcs7.detached", "PDF 1.3: CMS SignedData over the byte range, no encapsulated content. signed-rsa.pdf", "acc"),
        ("adbe.pkcs7.sha1", "PDF 1.4: the SHA-1 of the byte range is the encapsulated content. Deprecated in PDF 2.0", "grey"),
        ("ETSI.CAdES.detached", "PDF 2.0: CAdES (CMS with extra signed attributes); signed-ec.pdf", "green"),
        ("ETSI.RFC3161", "PDF 2.0: an RFC 3161 timestamp token rather than a person's signature", "green")]) + """</div>"""

D["4b387902-25b4"] = """<h1>From a signature field to a certificate</h1>
<div class="row" style="gap:6px;align-items:stretch">""" + fb("AcroForm field", "/FT /Sig /T (sig)", "grey mono", "flex:1") + RIGHT + fb("/V: signature dictionary", "/Type /Sig /Filter /Adobe.PPKLite /SubFilter /ByteRange /Contents /M /Reason /Location /Reference", "acc mono", "flex:1.6") + RIGHT + fb("/Contents", "CMS SignedData, DER, zero padded", "warm", "flex:1") + RIGHT + fb("certificate", "subject “Test Signer (RSA)”, RSA 2048, issued by the test CA", "green", "flex:1.2") + """</div>
<div class="row" style="gap:8px;margin-top:10px">""" + fb("/Reference", "transform methods: DocMDP (certification, one per document, first), UR, FieldMDP", "", "flex:1") + fb("/AcroForm /SigFlags", "bit 1 SignaturesExist, bit 2 AppendOnly: save incrementally or break signatures", "", "flex:1") + fb("All direct", "with a byte range digest, every value in the signature dictionary must be direct", "", "flex:1") + "</div>"
