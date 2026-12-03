def fb(t, s="", cls="", style=""):
    return f'<div class="box {cls}" style="{style}"><span class="b">{t}</span>' + (f'<br><span class="s">{s}</span>' if s else '') + '</div>'
DOWN = '<div class="c arrow">↓</div>'
RIGHT = '<div class="arrow" style="align-self:center">→</div>'

# ------------------------------------------------------------- catalog hub
items = [("/Pages", "page tree", "12", "acc"), ("/PageLabels", "number tree", "13", ""), ("/Outlines", "bookmarks", "13", ""),
         ("/Names", "name trees: /Dests, /EmbeddedFiles", "13, 16", ""), ("/Dests", "older named destinations", "13", ""),
         ("/Metadata", "XMP stream", "14", ""), ("/StructTreeRoot", "logical structure", "15", ""),
         ("/OCProperties", "layers", "16", "")]
D["6a2f9e14-b8c3"] = """<h1>The catalog is the root of everything in Part V</h1>
<div class="row" style="gap:10px;align-items:center">
 <div class="col" style="flex:.9;gap:8px">""" + fb("trailer", "/Root, /Info, /ID", "grey") + DOWN + fb("catalog", "/Type /Catalog", "acc") + DOWN + fb("Info dictionary", "from the trailer's /Info, not the catalog (Chapter 14)", "warm") + """</div>
 <div class="arrow" style="font-size:16px">→</div>
 <div class="col" style="flex:2;gap:5px">""" + "".join(
    f'<div class="row" style="gap:6px"><div class="box mono {c}" style="flex:1.1;padding:6px">{k}</div><div class="box s" style="flex:1.6;padding:6px">{d}</div><div class="box s c" style="flex:.6;padding:6px">ch. {ch}</div></div>'
    for k, d, ch, c in items) + """</div></div>
<div class="s" style="margin-top:10px">Only /Type and /Pages are required in the catalog (ISO 32000-2, Table 29). Everything else is optional, so every reader of these entries must cope with their absence.</div>"""

# ------------------------------------------------------------- page tree
def node(title, attrs, cls="grey"):
    return f'<div class="box {cls} c" style="padding:6px 8px"><span class="b mono" style="font-size:12px">{title}</span><br><span class="s">{attrs}</span></div>'
def leaf(n, res):
    return f'<div class="box green c" style="padding:5px 4px;flex:1"><span class="b">p{n}</span><br><span class="s" style="font-size:10.5px">{res}</span></div>'
D["7b3c0a25-c9d4"] = """<h1>Inheritance in the test file's page tree</h1>
<div class="col" style="gap:6px">
 <div style="align-self:center;width:330px">""" + node("2 0 R  /Pages, /Count 9", "/MediaBox Letter · /Resources (font F1)", "acc") + """</div>
 <div class="row" style="gap:8px;align-items:flex-start">
  <div class="col" style="flex:4;gap:6px">""" + node("3 0 R  /Pages, /Count 4", "/MediaBox A4 · /Rotate 90") + """
   <div class="row" style="gap:4px">""" + "".join(leaf(n, "A4, 90°") for n in range(1, 5)) + """</div></div>
  <div class="col" style="flex:1.2;gap:6px"><div style="height:44px"></div>""" + leaf(5, "own 300×300; crop clipped") + """</div>
  <div class="col" style="flex:4;gap:6px">""" + node("4 0 R  /Pages, /Count 4", "/CropBox [36 36 576 756]") + """
   <div class="row" style="gap:4px;align-items:flex-start">
    <div class="col" style="flex:2;gap:4px">""" + node("5 0 R  /Count 2", "nothing of its own") + """<div class="row" style="gap:4px">""" + leaf(6, "Letter, crop") + leaf(7, "Letter, crop") + """</div></div>
    """ + leaf(8, "Letter, crop") + leaf(9, "/Rotate −90 → 270") + """</div></div>
 </div>
</div>
<div class="col" style="gap:6px;margin-top:12px">
 <div class="box s"><span class="b">Only four attributes inherit:</span> /Resources, /MediaBox, /CropBox and /Rotate. A value on the page wins; otherwise pdf-core takes it from the nearest ancestor that has one.</div>
 <div class="box s"><span class="b">Page order</span> is the left-to-right order of the leaves, whatever the shape of the tree.</div>
</div>"""

# ------------------------------------------------------------- text strings
D["8c4d1b36-dae5"] = """<h1>Three ways to write the same text string</h1>
<div class="col" style="gap:8px">""" + "".join(
    f'<div class="row" style="gap:8px;align-items:center"><div class="box {c}" style="flex:1.1"><span class="b">{t}</span><br><span class="s">{s}</span></div>'
    f'<div class="box mono" style="flex:2;font-size:11.5px">{b}</div></div>' for t, s, c, b in [
        ("PDFDocEncoding", "the default: no marker", "grey", "52 E9 73 75 6D E9 &nbsp;20&nbsp; 92<br><span class='s'>R é s u m é ␣ ™ &nbsp;(0x92 is ™, not Latin-1)</span>"),
        ("UTF-16BE", "starts with FE FF", "acc", "FE FF 00 52 00 E9 … 21 22<br><span class='s'>two bytes per unit; surrogate pairs above U+FFFF</span>"),
        ("UTF-8 (PDF 2.0)", "starts with EF BB BF", "green", "EF BB BF 52 C3 A9 … E2 84 A2<br><span class='s'>one to four bytes per character</span>")]) + """</div>
<div class="row" style="gap:8px;margin-top:10px;align-items:center"><div class="arrow">↓ all three decode to</div><div class="box acc b c" style="flex:1">Résumé ™</div></div>
<div class="col" style="gap:6px;margin-top:10px">
 <div class="box s">PDFDocEncoding matches ISO Latin-1 except for 0x18–0x1F (accents), 0x80–0x9F (typographic characters) and 0xA0 (euro); 0x7F, 0x9F and 0xAD are undefined.</div>
 <div class="box s">Text strings appear outside content streams: titles, bookmarks, labels, alt text. Text on the page is encoded by fonts instead (Chapter 19).</div>
</div>"""

# ------------------------------------------------------------- name tree
D["9d5e2c47-ebf6"] = """<h1>Looking up (chap3) in a name tree</h1>
<div class="col" style="gap:6px">
 <div style="align-self:center;width:260px">""" + fb("root", "/Kids [kid 1, kid 2]", "acc") + """</div>
 <div class="row" style="gap:12px">
  <div class="col" style="flex:1;gap:6px">""" + fb("kid 1", "/Limits [(chap1) (chap2)]", "grey") + """
   <div class="box s mono" style="font-size:11px">/Names [(chap1) [p1 /Fit]<br>&nbsp;(chap2) &lt;&lt; /D [p5 /XYZ 0 792 null] &gt;&gt;]</div>
   <div class="box warm s">"chap3" &gt; "chap2": skipped without reading its /Names</div></div>
  <div class="col" style="flex:1;gap:6px">""" + fb("kid 2", "/Limits [(chap3) (chap3)]", "green") + """
   <div class="box s mono" style="font-size:11px">/Names [(chap3) [p8 /FitH 500]]</div>
   <div class="box green s">inside the limits: search here → [p8 /FitH 500]</div></div>
 </div>
</div>
<div class="s" style="margin-top:10px">Keys are strings, sorted in lexical order. A number tree is the same shape with integer keys in /Nums. pdf-core searches a kid whose /Limits are missing or unreadable, so a damaged tree costs speed, not correctness.</div>"""

# ------------------------------------------------------------- outline
def oi(t, extra, cls=""):
    return f'<div class="box {cls}" style="padding:6px 9px"><span class="b">{t}</span><br><span class="s mono" style="font-size:10.5px">{extra}</span></div>'
D["ae6f3d58-fc07"] = """<h1>The outline is a tree of linked lists</h1>
<div class="row" style="gap:10px;align-items:flex-start">
 <div class="col" style="flex:.8;gap:6px">""" + oi("/Outlines", "/First → Front matter<br>/Last → Web site<br>/Count 5", "acc") + """</div>
 <div class="col" style="flex:2;gap:4px">""" + \
 oi("Front matter", "/Count 1 (open) · /Dest (chap1)") + \
 '<div style="margin-left:28px">' + oi("Préface", "/Parent → Front matter · /Dest [p2 /XYZ null null 0]", "grey") + '</div>' + \
 '<div class="s c">↓ /Next</div>' + oi("Chapter 1 – Start 🌈", "/A &lt;&lt; /S /GoTo /D (chap2) &gt;&gt; · UTF-16BE title") + \
 '<div class="s c">↓ /Next</div>' + oi("Appendix", "/Count −1 (closed) · /Dest /appendix") + \
 '<div style="margin-left:28px">' + oi("Appendix A", "/Dest (chap3)", "grey") + '</div>' + \
 '<div class="s c">↓ /Next</div>' + oi("Web site", "/A &lt;&lt; /S /URI /URI (https://pdfa.org/) &gt;&gt;", "warm") + \
"""</div></div>
<div class="s" style="margin-top:10px">Each item points to its first child (/First), its siblings (/Next, /Prev) and its parent. A positive /Count means open, negative closed. pdf-core follows /First and /Next with a visited set, so an item that links back to an earlier one ends the list instead of the program.</div>"""

# ------------------------------------------------------------- page labels
labels = ["i", "ii", "iii", "iv", "1", "2", "3", "A-8", "A-9"]
cls = ["warm"] * 4 + ["acc"] * 3 + ["green"] * 2
D["bf704e69-0d18"] = """<h1>Page labels: ranges in a number tree</h1>
<div class="box grey mono" style="font-size:11.5px">/PageLabels &lt;&lt; /Nums [0 &lt;&lt; /S /r &gt;&gt;  4 &lt;&lt; /S /D &gt;&gt;  7 &lt;&lt; /S /D /P (A-) /St 8 &gt;&gt;] &gt;&gt;</div>
<div class="row" style="gap:4px;margin-top:12px">""" + "".join(f'<div class="box c s" style="flex:1;padding:4px">index {i}</div>' for i in range(9)) + """</div>
<div class="row" style="gap:4px;margin-top:4px">""" + "".join(f'<div class="box {c} c b" style="flex:1;padding:8px 2px">{l}</div>' for l, c in zip(labels, cls)) + """</div>
<div class="row" style="gap:4px;margin-top:6px"><div class="s c" style="flex:4">key 0: lower-case Roman</div><div class="s c" style="flex:3">key 4: decimal, restarting at 1</div><div class="s c" style="flex:2">key 7: prefix "A-", starting at 8</div></div>
<div class="s" style="margin-top:12px">Each key is the index of the first page of a range, counted from 0, and the range runs until the next key. The labels here are the example in ISO 32000's section on page labels. Letters go A to Z, then AA to ZZ: the letter repeats rather than counting in base 26.</div>"""

# ------------------------------------------------------------- Info vs XMP
D["c0815f7a-1e29"] = """<h1>Two places for the same metadata</h1>
<div class="row" style="gap:12px">
 <div class="col" style="flex:1;gap:6px">""" + fb("Info dictionary", "trailer /Info · PDF strings and dates", "warm") + """
  <div class="box mono s" style="font-size:11px">/Title (Résumé of a test file ™)<br>/Author &lt;FEFF…&gt;<br>/CreationDate (D:20261202130700-08'00)</div>
  <div class="box s">Deprecated in PDF 2.0 except /CreationDate and /ModDate</div></div>
 <div class="col" style="flex:1;gap:6px">""" + fb("XMP metadata stream", "catalog /Metadata · XML, UTF-8", "acc") + """
  <div class="box mono s" style="font-size:11px">dc:title → rdf:Alt → x-default<br>dc:creator → rdf:Seq<br>xmp:CreateDate 2026-12-02T13:07:00-08:00</div>
  <div class="box s">The preferred method in PDF 2.0; namespaces matter, prefixes do not</div></div>
</div>
<div class="box grey s" style="margin-top:10px"><span class="b">When they disagree:</span> if the XMP's date stamp is the same as or later than /ModDate, the XMP is authoritative; if /ModDate is later, the Info values override the matching XMP ones, since a writer that ignores XMP probably made the last change.</div>"""

# ------------------------------------------------------------- structure
D["d1926a8b-2f3a"] = """<h1>Structure tree and page content point at each other</h1>
<div class="row" style="gap:12px;align-items:stretch">
 <div class="col" style="flex:1;gap:5px">
  <div class="lbl">Structure tree</div>""" + \
 fb("Document", "", "acc") + \
 '<div style="margin-left:18px" class="col">' + fb("Heading → /RoleMap → H1", "/K 0 · /Pg p1", "green") + fb("P", "/K [1]", "green") + fb("Figure", "/K &lt;&lt;/Type /MCR /MCID 2&gt;&gt; · /Alt", "green") + """</div></div>
 <div class="col" style="flex:1.2;gap:5px">
  <div class="lbl">Page 1's content stream</div>
  <div class="box mono" style="font-size:11px;line-height:1.7">/H1 &lt;&lt; /MCID 0 &gt;&gt; BDC … (Page 1) Tj … EMC<br>/P &lt;&lt; /MCID 1 &gt;&gt; BDC … (A paragraph.) Tj … EMC<br>/Figure &lt;&lt; /MCID 2 &gt;&gt; BDC … re f EMC</div>
  <div class="lbl" style="margin-top:6px">Back from content to structure</div>
  <div class="box s">page /StructParents 0 → /ParentTree number tree, key 0 → [Heading P Figure] → index by MCID</div>
 </div></div>
<div class="s" style="margin-top:10px">An MCID (marked-content identifier) is unique within one content stream. Down the tree, /K says which marked content an element owns; up from the content, the parent tree answers "which element is this?" without searching. Chapter 17 reads the BDC operators.</div>"""

# ------------------------------------------------------------- layers
D["e2a37b9c-304b"] = """<h1>Which layers start visible</h1>
<div class="box grey mono" style="font-size:11.5px">/OCProperties &lt;&lt; /OCGs [Draft Notes] /D &lt;&lt; /BaseState /OFF /ON [Notes] /Locked [Draft] /Order [Draft Notes] &gt;&gt; &gt;&gt;</div>
<div class="col" style="gap:6px;margin-top:10px">""" + \
 step(1, "Every group starts at /BaseState", "ON unless the configuration says OFF (or Unchanged): here OFF") + \
 step(2, "/ON and /OFF override it for the groups they list", "Notes is switched ON") + \
 step(3, "/Locked and /Order are for the viewer's user interface", "Draft cannot be toggled; /Order is the display order, and unlisted groups are not shown") + \
"""</div>
<div class="row" style="gap:8px;margin-top:10px"><div class="box warm c" style="flex:1"><span class="b">Draft watermark</span><br><span class="s">off · locked</span></div><div class="box green c" style="flex:1"><span class="b">Notes – reviewer</span><br><span class="s">on</span></div></div>
<div class="s" style="margin-top:10px">Content joins a group through an /OC entry on an XObject or annotation, or a BDC /OC sequence in a content stream; an optional content membership dictionary (/OCMD) can combine groups with AnyOn, AllOn, AnyOff or AllOff. The state lives in the viewer, not in the file.</div>"""

# ------------------------------------------------------------- attachments
D["f3b48cad-415c"] = """<h1>From the catalog to an attached file</h1>
<div class="row" style="gap:6px;align-items:stretch">""" + \
 fb("catalog", "/Names", "acc", "flex:.8") + RIGHT + \
 fb("names dictionary", "/EmbeddedFiles: a name tree", "", "flex:1") + RIGHT + \
 fb("file specification", "/F (notes.txt) · /UF &lt;FEFF…&gt; · /Desc · /EF", "", "flex:1.3") + RIGHT + \
 fb("embedded file stream", "/Subtype /text#2Fplain · /Params &lt;&lt;/Size 780&gt;&gt; · Flate", "green", "flex:1.3") + \
"""</div>
<div class="col" style="gap:6px;margin-top:12px">
 <div class="box s"><span class="b">The key and the file name differ.</span> The name tree key is (notes.txt); the file is called "notes – ü.txt" in /UF, which PDF 1.7 added for names in any language. /F stays for older readers.</div>
 <div class="box s"><span class="b">/Subtype</span> is a MIME type written as a name, so the slash is escaped: text#2Fplain is text/plain (Chapter 3).</div>
 <div class="box warm s"><span class="b">Writing one out:</span> <span class="mono">pdfx attachments</span> keeps only the last component of the name, so a name like ../../.bashrc cannot write outside the chosen folder.</div>
</div>"""
