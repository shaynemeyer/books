"""Render the Part I diagrams for How PDF Works to PNG (1344 px wide, 2x)."""
import asyncio, sys
from pathlib import Path
from playwright.async_api import async_playwright

OUT = Path(sys.argv[1] if len(sys.argv) > 1 else "/home/claude/diagrams/out")
OUT.mkdir(parents=True, exist_ok=True)

CSS = """
*{box-sizing:border-box;margin:0;padding:0}
body{font-family:Inter,'Inter Display',Arial,sans-serif;color:#1d2330;background:#fff;-webkit-font-smoothing:antialiased}
#d{width:672px;padding:22px 22px 24px;background:#fff}
h1{font-size:17px;font-weight:700;margin-bottom:16px;letter-spacing:-.01em}
.box{border:1.5px solid #c9cdd4;border-radius:9px;padding:9px 12px;font-size:13px;background:#fff;line-height:1.35}
.acc{border-color:#2f6fde;background:#e9f1fd}
.grey{background:#eef0f2;border-color:#cfd3d9}
.warm{background:#fdf1e7;border-color:#e3a06b}
.green{background:#e8f6ee;border-color:#4fa476}
.b{font-weight:650}
.s{font-size:11.5px;color:#5a6270}
.mono{font-family:'DejaVu Sans Mono',monospace;font-size:12px}
.row{display:flex;gap:10px;align-items:stretch}
.col{display:flex;flex-direction:column;gap:10px}
.lbl{font-size:12px;color:#5a6270;font-weight:600;text-transform:none;letter-spacing:.01em}
.arrow{color:#3a4250;font-size:12px}
.c{text-align:center}
svg text{font-family:Inter,Arial,sans-serif}
"""

D = {}

# ---------------------------------------------------------------- book map
D["3f1c9a2e-7b41"] = """
<h1>How PDF Works, Volume 1: nine parts, one library</h1>
<div class="col">
 <div class="row">
  <div class="box acc" style="flex:1"><span class="b">I. Foundations</span><br><span class="s">What a PDF is; your workbench</span></div>
  <div class="box acc" style="flex:1"><span class="b">II. Bytes to Objects</span><br><span class="s">Lexer, object enum, indirect objects, streams</span></div>
  <div class="box acc" style="flex:1"><span class="b">III. Finding Things</span><br><span class="s">xref tables and streams, updates, repair</span></div>
 </div>
 <div class="c arrow">read I–III in order: they build the reading core</div>
 <div class="row">
  <div class="box" style="flex:1"><span class="b">IV. Decoding Data</span><br><span class="s">Filters, codecs, encryption</span></div>
  <div class="box" style="flex:1"><span class="b">V. The Document</span><br><span class="s">Catalog, pages, outlines, metadata, tags, layers</span></div>
  <div class="box" style="flex:1"><span class="b">VI. Page Content</span><br><span class="s">Operators, color, images, fonts, text</span></div>
 </div>
 <div class="row">
  <div class="box" style="flex:1"><span class="b">VII. Interactivity and Trust</span><br><span class="s">Annotations, forms, signatures</span></div>
  <div class="box" style="flex:1"><span class="b">VIII. Production</span><br><span class="s">Fuzzing, performance, PDF 2.0 in practice</span></div>
  <div class="box green" style="flex:1"><span class="b">IX. Writing PDFs</span><br><span class="s">Saving, page operations, signing; the road to Quire</span></div>
 </div>
 <div class="box grey c s">One Rust workspace grows through all nine parts: the <span class="mono">pdf-core</span> library and the <span class="mono">pdfx</span> inspector</div>
</div>"""

# ---------------------------------------------------------------- timeline
def tl(items):
    out = ['<div style="position:relative;padding-left:118px">',
           '<div style="position:absolute;left:104px;top:6px;bottom:6px;width:2px;background:#c9cdd4"></div>']
    for year, text, cls in items:
        dot = "#2f6fde" if cls == "acc" else ("#4fa476" if cls == "green" else "#8a919c")
        out.append(f'<div style="position:relative;margin-bottom:9px">'
                   f'<div style="position:absolute;left:-118px;width:96px;text-align:right;font-weight:700;font-size:13px;top:7px">{year}</div>'
                   f'<div style="position:absolute;left:-19px;top:11px;width:10px;height:10px;border-radius:50%;background:{dot}"></div>'
                   f'<div class="box {cls}">{text}</div></div>')
    out.append("</div>")
    return "".join(out)

D["8d02e6b5-1f7c"] = "<h1>From a memo to a free ISO standard</h1>" + tl([
    ("1991", '<span class="b">The Camelot paper.</span> Warnock proposes "Interchange PostScript" so documents can be viewed and printed anywhere', ""),
    ("June 1993", '<span class="b">Acrobat 1.0 and PDF 1.0.</span> Adobe launches the product and publishes the format', "acc"),
    ("1996–2006", '<span class="b">PDF 1.1 to 1.7.</span> Adobe adds encryption, Flate, transparency, object streams, AES and more', ""),
    ("July 2008", '<span class="b">ISO 32000-1.</span> PDF 1.7 becomes an ISO standard; ISO takes over the format', "acc"),
    ("2017", '<span class="b">ISO 32000-2, PDF 2.0.</span> The first new version since ISO took over: UTF-8 strings, AES-256, deprecations', "acc"),
    ("Dec 2020", '<span class="b">ISO 32000-2:2020.</span> The dated revision with corrections; still the current PDF 2.0', ""),
    ("April 2023", '<span class="b">Free to download.</span> The PDF Association makes ISO 32000-2 available at no cost', "green"),
])

# ---------------------------------------------------------------- four parts of a file
def strip_seg(name, rng, cls, h, note):
    return (f'<div class="box {cls}" style="height:{h}px;display:flex;align-items:center;gap:12px">'
            f'<div style="width:150px"><span class="b">{name}</span><br><span class="s mono">{rng}</span></div>'
            f'<div class="s" style="flex:1">{note}</div></div>')

D["a47e0c13-55d9"] = """<h1>The four parts of Simple PDF 2.0 file.pdf (5,211 bytes)</h1>
<div class="col" style="gap:6px">""" + \
    strip_seg("Header", "bytes 0–15", "acc", 54, '<span class="mono">%PDF-2.0</span>, then a comment line with four bytes above 127') + \
    strip_seg("Body", "bytes 16–4850", "", 190, 'Nine indirect objects, <span class="mono">1 0 obj</span> to <span class="mono">9 0 obj</span>: the catalog, XMP metadata, the page tree, one page, two content streams, a font, its widths and its descriptor') + \
    strip_seg("Cross-reference table", "bytes 4851–5062", "warm", 70, '<span class="mono">xref</span>, then one 20-byte line per object: where it starts, its generation, in use or free') + \
    strip_seg("Trailer", "bytes 5063–5210", "grey", 70, '<span class="mono">trailer &lt;&lt; /Size 10 /Root 1 0 R … &gt;&gt;</span>, then <span class="mono">startxref 4851</span> and <span class="mono">%%EOF</span>') + \
"""</div>
<div class="s" style="margin-top:10px">Offsets measured in the file from the PDF Association's PDF 2.0 examples; checked with qpdf --show-xref.</div>"""

# ---------------------------------------------------------------- object graph
D["c5b8f041-92ad"] = """<h1>The same file as a graph of objects</h1>
<svg width="628" height="330" viewBox="0 0 628 330" xmlns="http://www.w3.org/2000/svg">
<defs><marker id="a" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0,0L10,5L0,10z" fill="#3a4250"/></marker></defs>
<style>.n{fill:#fff;stroke:#c9cdd4;stroke-width:1.5}.na{fill:#e9f1fd;stroke:#2f6fde;stroke-width:1.5}.ng{fill:#eef0f2;stroke:#cfd3d9;stroke-width:1.5}
.t{font-size:13px;font-weight:650;fill:#1d2330}.u{font-size:11.5px;fill:#5a6270}.l{stroke:#3a4250;stroke-width:1.3;fill:none;marker-end:url(#a)}.k{font-size:11px;fill:#5a6270;font-family:'DejaVu Sans Mono',monospace}</style>
<rect class="ng" x="2" y="130" width="112" height="56" rx="9"/><text class="t" x="14" y="153">Trailer</text><text class="u" x="14" y="172">/Root 1 0 R</text>
<rect class="na" x="160" y="130" width="122" height="56" rx="9"/><text class="t" x="172" y="153">1 Catalog</text><text class="u" x="172" y="172">/Type /Catalog</text>
<rect class="n" x="160" y="10" width="122" height="56" rx="9"/><text class="t" x="172" y="33">2 Metadata</text><text class="u" x="172" y="52">XMP stream</text>
<rect class="na" x="330" y="130" width="122" height="56" rx="9"/><text class="t" x="342" y="153">3 Pages</text><text class="u" x="342" y="172">/Count 1</text>
<rect class="na" x="500" y="130" width="124" height="56" rx="9"/><text class="t" x="512" y="153">4 Page</text><text class="u" x="512" y="172">612 × 396 points</text>
<rect class="n" x="330" y="262" width="122" height="56" rx="9"/><text class="t" x="342" y="285">5, 6 Contents</text><text class="u" x="342" y="304">drawing operators</text>
<rect class="n" x="500" y="262" width="124" height="56" rx="9"/><text class="t" x="512" y="285">7 Font</text><text class="u" x="512" y="304">Helvetica</text>
<rect class="n" x="330" y="10" width="122" height="56" rx="9"/><text class="t" x="342" y="33">8 Widths</text><text class="u" x="342" y="52">9 FontDescriptor</text>
<path class="l" d="M114,158H156"/><text class="k" x="118" y="150">Root</text>
<path class="l" d="M221,130V70"/><text class="k" x="226" y="104">Metadata</text>
<path class="l" d="M282,158H326"/><text class="k" x="286" y="150">Pages</text>
<path class="l" d="M452,166H496"/><text class="k" x="460" y="182">Kids</text>
<path class="l" d="M496,146H456" stroke-dasharray="4 3"/><text class="k" x="454" y="140">Parent</text>
<path class="l" d="M530,186 C530,226 400,224 395,258"/><text class="k" x="420" y="228">Contents</text>
<path class="l" d="M580,186V258"/><text class="k" x="512" y="246">Resources</text>
<path class="l" d="M600,262 C626,200 626,40 456,38"/><text class="k" x="470" y="30">Widths, FontDescriptor</text>
</svg>
<div class="s">Blue boxes form the route every reader takes: trailer, catalog, page tree, page. Each arrow is an indirect reference such as <span class="mono">3 0 R</span>. The page also points back to its parent (dashed).</div>"""

# ---------------------------------------------------------------- how a reader opens a file
def step(n, title, body, cls=""):
    return (f'<div class="box {cls}" style="display:flex;gap:12px;align-items:flex-start">'
            f'<div style="flex:none;width:24px;height:24px;border-radius:50%;background:#2f6fde;color:#fff;font-weight:700;font-size:12.5px;display:flex;align-items:center;justify-content:center">{n}</div>'
            f'<div><span class="b">{title}</span><br><span class="s">{body}</span></div></div>')

D["e29b7d64-0a38"] = """<h1>How a reader opens a PDF: from the back</h1>
<div class="row" style="gap:14px">
<div class="col" style="flex:1.2;gap:8px">""" + \
    step(1, "Read the end of the file", 'Find the last <span class="mono">startxref</span> just before <span class="mono">%%EOF</span>') + \
    step(2, "Jump to the cross-reference data", 'The number after startxref is a byte offset: 4851 here') + \
    step(3, "Load the table, then the trailer", 'Each entry maps an object number to a byte offset') + \
    step(4, "Follow /Root to the catalog", 'From here on, objects are fetched by number, on demand') + \
"""</div>
<div class="col" style="flex:1;gap:0">
 <div class="lbl" style="margin-bottom:6px">The file, top to bottom</div>
 <div class="box acc mono" style="border-radius:9px 9px 0 0">%PDF-2.0</div>
 <div class="box mono" style="border-radius:0;border-top:0;height:120px;color:#5a6270">1 0 obj … endobj<br>2 0 obj … endobj<br>…<br>9 0 obj … endobj</div>
 <div class="box warm mono" style="border-radius:0;border-top:0">xref ← (2) (3)</div>
 <div class="box grey mono" style="border-radius:0 0 9px 9px;border-top:0">trailer /Root 1 0 R ← (4)<br>startxref 4851 ← (1)<br>%%EOF</div>
</div></div>
<div class="s" style="margin-top:10px">Reading from the back is what lets a viewer open a large file quickly: it never has to scan the body to find an object.</div>"""

# ---------------------------------------------------------------- xref entry anatomy
cells = [("0000002547", "10-digit byte offset", "acc", 10), (" ", "space", "grey", 1), ("00000", "5-digit generation", "warm", 5),
         (" ", "space", "grey", 1), ("n", "in use", "green", 1), ("\\r\\n", "2-byte end of line", "grey", 2)]
row = "".join(f'<div class="box {c} mono c" style="flex:{w};padding:8px 2px;border-radius:6px">{t if t.strip() else "SP"}</div>' for t, _, c, w in cells)
labs = "".join(f'<div class="s c" style="flex:{w}">{l}</div>' for _, l, _, w in cells)
D["5b6f3e90-c4d1"] = f"""<h1>One cross-reference entry is exactly 20 bytes</h1>
<div class="row" style="gap:4px">{row}</div>
<div class="row" style="gap:4px;margin-top:6px">{labs}</div>
<div class="box grey mono" style="margin-top:16px;line-height:1.55">xref<br>0 10 <span class="s">← first object number, how many entries follow</span><br>0000000000 65535 f <span class="s">← object 0: head of the free list</span><br>0000000016 00000 n <span class="s">← object 1 starts at byte 16</span><br>0000000096 00000 n<br>0000002547 00000 n <span class="s">← object 3 starts at byte 2547</span></div>
<div class="s" style="margin-top:10px">Because every entry has the same length, a reader can jump straight to the entry for object N without reading the others.</div>"""

# ---------------------------------------------------------------- workspace
D["71d4a8c2-3e6b"] = """<h1>The workspace you build in this book</h1>
<div class="row" style="gap:14px">
 <div class="col" style="flex:1">
  <div class="box grey mono" style="line-height:1.6">how-pdf-works/<br>├─ Cargo.toml <span class="s">workspace</span><br>├─ .gitattributes<br>├─ .github/workflows/ci.yml<br>└─ crates/<br>&nbsp;&nbsp;&nbsp;├─ pdf-core/ <span class="s">library</span><br>&nbsp;&nbsp;&nbsp;│&nbsp;&nbsp;├─ src/<br>&nbsp;&nbsp;&nbsp;│&nbsp;&nbsp;└─ tests/fixtures/<br>&nbsp;&nbsp;&nbsp;└─ pdfx/ <span class="s">command-line tool</span></div>
 </div>
 <div class="col" style="flex:1;gap:8px">
  <div class="row" style="gap:8px">
   <div class="box green" style="flex:1"><span class="b">Quire (later)</span><br><span class="s">Desktop app on macOS, Windows and Linux</span></div>
   <div class="box" style="flex:1"><span class="b">pdfx</span><br><span class="s">Thin tool: arguments in, text out</span></div>
  </div>
  <div class="c arrow">both depend on ↓</div>
  <div class="box acc"><span class="b">pdf-core</span><br><span class="s">All the PDF knowledge. No printing, no file paths in its core logic.</span></div>
 </div>
</div>
<div class="s" style="margin-top:10px">One Cargo.lock and one target folder for the whole workspace. pdfx and Quire sit on the same library, so a bug fixed for one is fixed for both.</div>"""

# ---------------------------------------------------------------- byte source
D["9e0b25f7-d813"] = """<h1>The parser asks for bytes; it never opens files</h1>
<div class="col" style="gap:8px">
 <div class="row">
  <div class="box" style="flex:1"><span class="b">FileSource</span><br><span class="s">macOS, Linux: <span class="mono">read_at</span> (leaves the cursor alone)<br>Windows: <span class="mono">seek_read</span> (moves the cursor)</span></div>
  <div class="box" style="flex:1"><span class="b">MemSource</span><br><span class="s">Bytes already in memory: tests, downloads, a file Quire received by drag and drop</span></div>
  <div class="box grey" style="flex:1"><span class="b">Host buffer (later)</span><br><span class="s">Bytes handed over by Tauri or a WebAssembly host</span></div>
 </div>
 <div class="c arrow">all implement ↓</div>
 <div class="box acc c"><span class="b mono">trait ByteSource</span><br><span class="s mono">fn len(&amp;self) -&gt; u64 · fn read_at(&amp;self, offset, buf) -&gt; io::Result&lt;usize&gt;</span></div>
 <div class="c arrow">used by ↓</div>
 <div class="row">
  <div class="box" style="flex:1"><span class="b">find_header</span><br><span class="s">first 1,024 bytes</span></div>
  <div class="box" style="flex:1"><span class="b">find_startxref</span><br><span class="s">last 1,024 bytes</span></div>
  <div class="box grey" style="flex:1"><span class="b">lexer, parser, xref</span><br><span class="s">Chapters 3 to 7</span></div>
 </div>
</div>"""

# ---------------------------------------------------------------- offset start
D["2c7a6d19-b0e4"] = """<h1>When the PDF does not start at byte 0</h1>
<div class="row" style="gap:0;margin-bottom:6px">
 <div class="box grey" style="flex:1.1;border-radius:9px 0 0 9px"><span class="b">656 bytes of other data</span><br><span class="s">comment lines starting with #</span></div>
 <div class="box acc" style="flex:2.9;border-radius:0 9px 9px 0;border-left:0"><span class="b">PDF data: %PDF-2.0 … %%EOF</span><br><span class="s">header at file byte 656</span></div>
</div>
<svg width="628" height="70" viewBox="0 0 628 70"><defs><marker id="b" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0,0L10,5L0,10z" fill="#3a4250"/></marker></defs>
<line x1="172" y1="8" x2="172" y2="60" stroke="#2f6fde" stroke-width="2"/><text x="178" y="20" font-size="11.5" fill="#2f6fde" font-weight="600">offset 0 for the PDF</text>
<line x1="0" y1="8" x2="0" y2="60" stroke="#8a919c" stroke-width="2"/><text x="6" y="56" font-size="11.5" fill="#5a6270">file byte 0</text>
<path d="M172,42 H540" stroke="#3a4250" stroke-width="1.3" marker-end="url(#b)"/><text x="300" y="36" font-size="11.5" fill="#1d2330">startxref 4248, counted from here</text>
<line x1="544" y1="8" x2="544" y2="60" stroke="#e3a06b" stroke-width="2"/><text x="470" y="64" font-size="11.5" fill="#5a6270">xref at file byte 4904</text>
</svg>
<div class="box warm s" style="margin-top:8px">Rule used by pdf-core: every offset inside the PDF is added to the header's position. For an ordinary file that position is 0, so nothing changes. For this file it is 656, and 656 + 4248 = 4904.</div>"""

# ---------------------------------------------------------------- testing loop
D["d4e81b37-6a5f"] = """<h1>Three checks on every change</h1>
<div class="row" style="gap:12px">
 <div class="col" style="flex:1;gap:8px">
  <div class="lbl">1. Unit tests</div>
  <div class="box acc"><span class="b">Small byte strings</span><br><span class="s">Hand-written inputs that hit one rule each: a header without a marker, a startxref with no number</span></div>
 </div>
 <div class="col" style="flex:1;gap:8px">
  <div class="lbl">2. Real files</div>
  <div class="box acc"><span class="b">tests/fixtures</span><br><span class="s">The PDF Association's PDF 2.0 examples, with the offsets we expect written into the tests</span></div>
 </div>
 <div class="col" style="flex:1;gap:8px">
  <div class="lbl">3. A second opinion</div>
  <div class="box acc"><span class="b">qpdf</span><br><span class="s">Compare pdfx output with an established tool on the same file</span></div>
 </div>
</div>
<div class="c arrow" style="margin:10px 0">all three run on ↓</div>
<div class="row">
 <div class="box grey c" style="flex:1"><span class="b mono">ubuntu-latest</span></div>
 <div class="box grey c" style="flex:1"><span class="b mono">macos-latest</span></div>
 <div class="box grey c" style="flex:1"><span class="b mono">windows-latest</span></div>
</div>
<div class="s" style="margin-top:10px">The qpdf comparison runs by hand for now; Chapter 24 automates it. The CI matrix catches code that only works on one operating system, such as the two read_at paths.</div>"""


async def main():
    async with async_playwright() as p:
        b = await p.chromium.launch(executable_path="/usr/bin/google-chrome", args=["--no-sandbox"])
        pg = await b.new_page(device_scale_factor=2, viewport={"width": 720, "height": 900})
        for wid, body in D.items():
            await pg.set_content(f"<html><head><style>{CSS}</style></head><body><div id='d'>{body}</div></body></html>")
            await pg.wait_for_timeout(120)
            await (await pg.query_selector("#d")).screenshot(path=str(OUT / f"{wid}.png"))
            print(wid)
        await b.close()

asyncio.run(main())
