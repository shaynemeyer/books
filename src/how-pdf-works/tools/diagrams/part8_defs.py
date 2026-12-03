# Part VIII diagrams (Chapters 24 to 26). Exec'd by build8.py, which
# defines D, CSS, step() and the REND folder holding the Poppler and
# Chrome renderings (see build8.py's docstring).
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

def bars(rows, unit, maxv, colour="#2f6fde", label_w=150, note_w=150):
    """rows: (label, value, note, colour or None)."""
    out = ""
    for lbl, v, note, c in rows:
        w = max(2, round(210 * v / maxv))
        out += (f'<div class="row" style="gap:8px;align-items:center;margin:3px 0"><div class="s" style="flex:none;width:{label_w}px;text-align:right">{lbl}</div>'
                f'<div style="flex:none;width:{w}px;height:16px;border-radius:3px;background:{c or colour}"></div>'
                f'<div class="mono s" style="flex:1;white-space:nowrap;font-size:11px">{note}</div></div>')
    return out

def table(head, rows, widths=None):
    th = "".join(f'<th style="text-align:left;padding:5px 8px;border-bottom:1.5px solid #c9cdd4;font-size:12px">{h}</th>' for h in head)
    tr = ""
    for r in rows:
        cls = r[-1] if isinstance(r[-1], dict) else {}
        cells = r[:-1] if cls else r
        bg = cls.get("bg", "")
        tr += f'<tr style="background:{bg}">' + "".join(f'<td style="padding:4px 8px;border-bottom:1px solid #e3e6ea;font-size:12px;vertical-align:top">{c}</td>' for c in cells) + "</tr>"
    return f'<table style="border-collapse:collapse;width:100%">{"<tr>" + th + "</tr>"}{tr}</table>'

# ============================================================ Chapter 24
D["652767e2-790f"] = """<h1>What a hostile file can do, and the defence against each</h1>
<div class="col" style="gap:8px">""" + "".join(
    f'<div class="row" style="gap:8px">{fb(t, s, c, "flex:1")}{RIGHT}{fb(dt, ds, "green", "flex:1.15")}</div>' for t, s, c, dt, ds in [
        ("A panic", "an index past the end, unwrap on None, a string sliced inside a character", "warm", "Return errors; find panics first", "fuzzing and mutation tests; catch_unwind only in test tools, never as error handling"),
        ("A stack overflow", "arrays in arrays, page trees, forms in forms, a chain of /Length references", "warm", "A depth limit on every recursion", "the process aborts on overflow: nothing can catch it"),
        ("Unbounded memory", "a stream that inflates to gigabytes, a huge image, a huge count", "warm", "A budget checked before allocating", "DECODED_BYTES, CONTENT_CACHE_BYTES, XMP_NODES"),
        ("Unbounded time", "/Prev, /Next or /Kids chains that loop; work that grows with the square of the input", "warm", "A visited set and an operation count", "each chain remembers where it has been; OPERATORS per page"),
    ]) + """</div>
<div class="box grey s" style="margin-top:10px">Safe Rust rules out the worst outcome: no out-of-bounds read or use after free, so a malformed file cannot turn a pdf-core bug into code execution.</div>"""

limits = [
    ("parser", [("OBJECT_NESTING", "256")]),
    ("document", [("MAX_LENGTH_CHAIN", "16"), ("CONTENT_CACHE_BYTES", "64 MiB")]),
    ("filters", [("DECODED_BYTES", "256 MiB")]),
    ("pages, trees, nav", [("PAGE_TREE_DEPTH", "64"), ("TREE_DEPTH", "64"), ("OUTLINE_DEPTH", "64")]),
    ("docinfo, xmp", [("STRUCTURE_DEPTH", "256"), ("XMP_DEPTH", "64"), ("XMP_NODES", "100,000")]),
    ("forms, actions", [("FIELD_DEPTH", "32"), ("ACTIONS", "1,000")]),
    ("colour, functions", [("COLOUR_SPACE_DEPTH", "6"), ("FUNCTION_DEPTH", "8")]),
    ("interp", [("SAVE_DEPTH", "256"), ("CONTENT_NESTING", "32"), ("OPERATORS", "10,000,000")]),
]
D["4e36cd94-4ac7"] = """<h1>Every limit in pdf-core, by module (src/limits.rs)</h1>
<div style="display:grid;grid-template-columns:repeat(2,1fr);gap:8px">""" + "".join(
    f'<div class="box"><span class="lbl">{m}</span>' + "".join(f'<div class="row" style="justify-content:space-between;margin-top:3px"><span class="mono" style="font-size:11.5px">{n}</span><span class="mono b" style="font-size:11.5px">{v}</span></div>' for n, v in items) + '</div>' for m, items in limits) + """</div>
<div class="row" style="gap:8px;margin-top:10px">""" + fb("New in Part VIII", "MAX_LENGTH_CHAIN (Section 24.6) and CONTENT_CACHE_BYTES (Section 25.2)", "acc", "flex:1") + fb("Not from ISO 32000", "every value is this library's choice; pdfx limits prints the table", "grey", "flex:1") + "</div>"

D["79cf657a-256b"] = """<h1>The libFuzzer loop</h1>
<div class="row" style="gap:10px;align-items:stretch">
 <div class="col" style="flex:1;gap:6px">""" + fb("Corpus", "seeds from the test files, plus every input that reached new code", "acc") + DOWN + fb("Mutate", "flip, insert, erase, copy, cross over; insert tokens from pdf.dict", "") + DOWN + fb("Run the target", "fuzz_target!(|data| ...) calls pdf-core in the same process", "") + """</div>
 <div class="col" style="flex:1;gap:6px">""" + fb("New coverage?", "SanitizerCoverage marks each branch reached", "") + DOWN + fb("Yes: keep it", "the input joins the corpus and is mutated later", "green") + fb("No: drop it", "", "grey") + """</div>
 <div class="col" style="flex:1;gap:6px">""" + fb("Crash, timeout, or out of memory", "a panic; longer than -timeout; more than -rss_limit_mb", "warm") + DOWN + fb("Write the input to disk", "fuzz/artifacts/&lt;target&gt;/crash-&lt;sha1&gt;, timeout-…, oom-…", "warm mono") + DOWN + fb("Keep it as a test", "tests/fixtures/fuzz/, replayed by cargo test", "green") + """</div>
</div>"""

layers = ["lexer, parser", "xref, repair, document", "filters, predictors", "content interpreter", "fonts, text", "images, colour", "annots, forms, actions", "structure, XMP, nav", "CMS, X.509"]
reach = {"document": [1, 1, 1, 1, 1, 1, 1, 1, 1], "objects": [1, 0, 0, 0, 0, 0, 0, 0, 0], "filters": [0, 0, 1, 0, 0, 0, 0, 0, 0], "content": [1, 0, 0, 1, 1, 1, 0, 0, 0], "cms": [0, 0, 0, 0, 0, 0, 0, 0, 1]}
D["d818ee9e-69ba"] = """<h1>Five fuzz targets, and the layers each one reaches</h1>
<table style="border-collapse:collapse;width:100%"><tr><th></th>""" + "".join(f'<th class="mono" style="font-size:12px;padding:4px 6px">{t}</th>' for t in reach) + "</tr>" + "".join(
    f'<tr><td class="s" style="padding:4px 8px;text-align:right">{l}</td>' + "".join(f'<td style="padding:3px 6px"><div style="height:18px;border-radius:4px;background:{"#2f6fde" if reach[t][i] else "#eef0f2"}"></div></td>' for t in reach) + "</tr>" for i, l in enumerate(layers)) + """</table>
<div class="row" style="gap:8px;margin-top:10px">""" + fb("document", "slowest, widest: a whole file through exercise::everything", "acc", "flex:1") + fb("objects", "with an oracle: what is written must read back the same", "acc", "flex:1") + fb("the other three", "fast and deep in one layer each", "acc", "flex:1") + "</div>"

cells = [("32", "2"), ("30", "0"), ("EF", "�"), ("BF", ""), ("BD", ""), ("31", "1"), ("32", "2"), ("33", "3")]
D["22d01e64-9a62"] = """<h1>The certificate date that crashed the CMS parser</h1>
<div class="lbl">The content of a UTCTime, as a hostile certificate wrote it</div>
<div class="row" style="gap:4px;margin:6px 0 10px">""" + "".join(
    f'<div class="box mono c {"warm" if 2 <= i <= 4 else ""}" style="flex:1;padding:5px 0"><span class="s">{b}</span><br>{ch or "·"}</div>' for i, (b, ch) in enumerate(cells)) + """</div>
<div class="row" style="gap:10px">""" + fb("Before", "decode as UTF-8, replacing the bad byte with U+FFFD (3 bytes: EF BF BD), then slice the string at offsets 2..4 for the month. Offset 4 falls inside U+FFFD: <b>panic</b>, 'byte index is not a char boundary'.", "warm", "flex:1") + fb("After", "check the bytes: are the first 12 (UTCTime) or 14 (GeneralizedTime) ASCII digits? Only then format YYYY-MM-DDTHH:MM:SSZ. Otherwise return the text as it is.", "green", "flex:1") + """</div>
<div class="s" style="margin-top:8px">Found by the cms target within its first minute. A Rust string may only be sliced at a character boundary; bytes may be sliced anywhere.</div>"""

D["5d8c0dad-b14f"] = """<h1>The round-trip oracle: parse, write, parse again, compare</h1>
<div class="row" style="gap:8px;align-items:center">""" + fb("bytes", "from the fuzzer", "grey", "flex:1") + RIGHT + fb("parse", "Object", "acc", "flex:1") + RIGHT + fb("Display", "PDF syntax", "acc", "flex:1") + RIGHT + fb("parse", "Object again", "acc", "flex:1") + RIGHT + fb("same?", "numbers by value, within 5×10⁻⁷", "green", "flex:1") + """</div>
<div class="col" style="gap:8px;margin-top:12px">
 <div class="row" style="gap:8px">""" + fb("Library bug", "a real near 9×10⁶³ was written as 64 digits with no point: an integer too big for i64, which the lexer rejects. Fix: keep “.0”. Also: more than 309 digits with a point overflow to infinity, written “inf”. Fix: the lexer reports it as out of range.", "warm", "flex:1") + fb("Oracle bug", "0.0976685 is written 0.097669: off by 5.0×10⁻⁷ plus binary rounding, just over the tolerance. The writer was right; the tolerance now allows for the rounding.", "grey", "flex:1") + """</div>
</div>"""

FUZZ_ROWS = [("document", "30 min", "171,267", "12,692", "0"), ("content", "30 min", "696,475", "3,066", "0"),
             ("objects", "10 min", "3,561,154", "775", "2 earlier: a huge real; an oracle bug"), ("filters", "10 min", "2,365,437", "976", "0"), ("cms", "10 min", "12,506", "1,446", "1 earlier: a date sliced inside a character")]
D["35ca7f8f-45d7"] = """<h1>The fuzzing campaign in numbers</h1>
""" + table(["Target", "Time run", "Inputs tried", "Coverage (branches)", "Crashes found"], [(f'<span class="mono">{a}</span>', b, c, d, e) for a, b, c, d, e in FUZZ_ROWS]) + """
<div class="row" style="gap:8px;margin-top:10px">""" + fb("Plus the corpus sweep", "1,239 files: one stack overflow (a cycle of /Length references)", "acc", "flex:1") + fb("Plus differential testing", "two more reading bugs: a bad page object, an indirect /CF", "acc", "flex:1") + fb("And on stable Rust", "25 mutants of every test file on every cargo test", "green", "flex:1") + """</div>
<div class="s" style="margin-top:6px">The final runs, after the fixes, on a 2-core x86-64 Linux machine with AddressSanitizer; earlier runs, before and during the fixes, add about 20 minutes per target. Coverage is libFuzzer's 'cov' count at the end of the run.</div>"""

D["f850964d-4109"] = """<h1>A cycle of indirect lengths, and how the reader breaks it</h1>
<div class="row" style="gap:14px;align-items:flex-start">
 <div class="col" style="flex:1;gap:6px">""" + fb("6 0 obj", "&lt;&lt; /Length 7 0 R &gt;&gt; stream …", "acc mono") + '<div class="c arrow">↓ needs 7 0 R &nbsp; ↑ needs 6 0 R</div>' + fb("7 0 obj", "&lt;&lt; /Length 6 0 R &gt;&gt; stream …", "acc mono") + """
  <div class="s">poppler-91414-0-54.pdf, in pdf.js's test files. Before the fix, reading either object recursed until the stack overflowed and the process aborted.</div></div>
 <div class="col" style="flex:1.1;gap:4px">
  <div class="lbl">Document.reading, a stack of objects being read</div>
  <div class="box mono" style="font-size:11.5px;line-height:1.75">get(6 0 R)&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reading = [6]<br>&nbsp;&nbsp;/Length 7 0 R → get(7 0 R)&nbsp;&nbsp;reading = [6, 7]<br>&nbsp;&nbsp;&nbsp;&nbsp;/Length 6 0 R: 6 is being read<br>&nbsp;&nbsp;&nbsp;&nbsp;→ length unknown: find endstream<br>&nbsp;&nbsp;7 0 R read; its value is not a number<br>&nbsp;&nbsp;→ length unknown: find endstream</div>
  """ + fb("Also refused", "a chain deeper than MAX_LENGTH_CHAIN (16)", "grey") + fb("Recorded", "stream.length_source = Searched", "green") + """</div>
</div>"""

cats = [("all three agree", 1145, 1147, "#4fa476"), ("pdf-core agrees with one", 42, 44, "#8cc4a3"), ("only pdf-core opens", 10, 10, "#2f6fde"), ("none opens", 17, 17, "#c9cdd4"), ("pdf-core disagrees with both", 15, 11, "#e3a06b"), ("pdf-core refuses, another opens", 10, 10, "#e3a06b")]
D["4811a27b-ae48"] = """<h1>Page counts from pdf-core, qpdf and Poppler on 1,239 files</h1>
<div class="s" style="margin-bottom:8px">1,111 files from pdf.js's test/pdfs and 128 from Corkami. Before and after this chapter's fixes.</div>
""" + "".join(f'<div class="row" style="gap:8px;align-items:center;margin:4px 0"><div class="s" style="flex:none;width:190px;text-align:right">{n}</div><div style="flex:none;width:{max(3, round(360 * a / 1147))}px;height:15px;background:{c};border-radius:3px"></div><div class="mono s">{a} → {b}</div></div>' for n, a, b, c in cats) + """
<div class="row" style="gap:6px;margin-top:10px">""" + fb("pdf-core was wrong", "now fixed: a bad page object (issue22011 and 3 more); an indirect /CF (issue7665)", "warm", "flex:1") + fb("pdf-core was right", "a /Pages cycle; /Length cycles; /Count 9999999999", "green", "flex:1") + fb("The standard vs kindness", "entries past /Size; no %PDF- header", "grey", "flex:1") + fb("Built to disagree", "Corkami: objects inside comments", "grey", "flex:1") + "</div>"

D["ebce7647-c6bf"] = """<h1>One unreadable page object in issue22011.pdf</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div class="col" style="flex:1;gap:6px">""" + fb("81 0 obj (page 40)", "&lt;&lt; /Type /Page … /Contents 82 0 R <b>)</b> &gt;&gt;", "warm mono") + fb("Before", "the page tree walk returned the parse error: 0 pages for the whole file", "warm") + fb("After", "57 pages; page 40 is blank, with the inherited /MediaBox, and a warning: “81 0 R in the page tree could not be read; kept as a blank page”", "green") + fb("Poppler", "skips the stray parenthesis and recovers page 40's content (right)", "grey") + """</div>
 <div style="flex:none">""" + img(f"{REND}/i22011b-40.png", (0, 0, 497, 260), 300) + """<div class="s c" style="margin-top:4px">page 40, drawn by Poppler's pdftoppm</div></div>
</div>"""

# ============================================================ Chapter 25
D["1fcb99bf-0b8e"] = """<h1>Five stages of reading book.pdf, before this chapter's changes</h1>
<div class="s" style="margin-bottom:8px">Parts I to VII of this book printed by Chrome 158: 195 pages, 18.7 MB. Medians of 5 runs; reads counted by CountingSource.</div>
""" + bars([("open", 5.06, "5 ms · 12,785 reads · 0.9 MB", None), ("every object", 37.2, "37 ms · 13,946 reads · 96 MB", None), ("page tree", 1.93, "2 ms · 225 reads · 0.9 MB", None),
            ("text of every page", 11844, "11,844 ms · 227,952 reads · 963 MB", "#e3a06b"), ("everything", 15786, "15,786 ms · 241,589 reads · 1,058 MB", "#e3a06b")], "ms", 15786, label_w=130) + """
<div class="box warm s" style="margin-top:10px">Text extraction read the 18.7 MB file more than fifty times over.</div>"""

D["6435f990-3cab"] = """<h1>Text of every page in book.pdf: time and reads after each change</h1>
""" + bars([("before", 11844, "11,844 ms · 227,952 reads · 963 MB", "#e3a06b"), ("+ fonts per document", 11721, "11,721 ms · 226,917 reads", "#e3a06b"), ("+ decoded content cache", 8278, "8,278 ms · 2,769 reads · 41 MB", "#2f6fde"),
            ("+ paints() = false", 734, "734 ms · 1,603 reads · 36 MB", "#4fa476"), ("+ glyph table (final)", 550, "550 ms", "#4fa476")], "ms", 11844, label_w=160) + """
<div class="row" style="gap:8px;margin-top:10px">""" + fb("The cause", "Chrome's Type 3 fonts: each glyph is a small content stream, and the interpreter read and inflated it every time the glyph was shown, 138 times for one stream on one page", "warm", "flex:1.3") + fb("The fixes", "decode each glyph procedure once; skip them for devices that do not paint", "green", "flex:1") + "</div>"

D["9578ca87-964f"] = """<h1>The caches a Document keeps</h1>
<div class="row" style="gap:10px;align-items:stretch">""" + fb("Objects", "every object get() parses, except streams; keyed by ObjRef", "acc", "flex:1") + fb("Object streams", "decoded and indexed once (Chapter 7)", "acc", "flex:1") + fb("Fonts", "loaded once, shared by every page's interpreter", "acc", "flex:1") + fb("Decoded content", "forms and Type 3 glyph procedures, up to CONTENT_CACHE_BYTES (64 MiB)", "acc", "flex:1") + """</div>
<div class="row" style="gap:10px;margin-top:10px">""" + fb("Cleared when repair replaces the table", "objects read through the old table may be wrong (Chapter 8)", "warm", "flex:1") + fb("Cleared when decryption is set up", "objects read before it are still encrypted (Chapter 11)", "warm", "flex:1") + fb("set_object_cache(false)", "turns them off: how pdfx bench --no-cache measures them", "grey mono", "flex:1") + """</div>
<div class="row" style="gap:10px;margin-top:10px">""" + fb("book.pdf, text", "550 ms with caches, 1,371 ms without", "green", "flex:1") + fb("text2000.pdf, text", "2,340 ms with, 2,329 ms without: one font, nothing to save", "grey", "flex:1") + fb("Part IX", "a writer must make the cache forget an object it replaces", "grey", "flex:1") + "</div>"

D["4aa508fa-af7e"] = """<h1>Time per glyph on text2000.pdf (12.3 million glyphs)</h1>
""" + bars([("read + inflate content", 75, "75 ms", "#c9cdd4"), ("interpret, no device: before", 3796, "3,796 ms · 309 ns a glyph", "#e3a06b"), ("interpret, no device: after", 1750, "1,750 ms · 142 ns a glyph", "#4fa476"),
            ("TextDevice: before", 4177, "4,177 ms · 340 ns a glyph", "#e3a06b"), ("TextDevice: after", 1960, "1,960 ms · 159 ns a glyph", "#4fa476")], "ms", 4177, label_w=190) + """
<div class="row" style="gap:8px;margin-top:10px">""" + fb("Before: per glyph", "encoding lookup, copy the glyph name, search the glyph list for Unicode, search the standard 14 widths", "warm", "flex:1") + fb("After: per font", "all 256 glyphs worked out once, the first time the font shows text; each glyph shown is a copy", "green", "flex:1") + "</div>"

D["c4aa8fc5-2672"] = """<h1>One Document per thread, over one shared buffer</h1>
<div class="row" style="gap:10px;align-items:center">
 <div style="flex:1">""" + fb("the file's bytes", "Arc&lt;[u8]&gt;: one copy in memory", "grey mono") + """</div>""" + RIGHT + """
 <div class="col" style="flex:1.6;gap:6px">""" + fb("thread 0: its own Document", "pages 1, 3, 5, …: its own caches", "acc") + fb("thread 1: its own Document", "pages 2, 4, 6, …: its own caches", "acc") + """</div>""" + RIGHT + """
 <div style="flex:.8">""" + fb("scope joins", "results summed", "green") + """</div>
</div>
<div class="s" style="margin:8px 0">A Document is not shared: its caches use RefCell (not Sync) and its fonts Rc (not Send).</div>
""" + bars([("book.pdf, 1 thread", 550, "550 ms", None), ("book.pdf, 2 threads", 364, "364 ms · 1.5×", "#4fa476"), ("text2000.pdf, 1 thread", 2340, "2,340 ms", None), ("text2000.pdf, 2 threads", 1422, "1,422 ms · 1.65×", "#4fa476")], "ms", 2340, label_w=160) + """
<div class="s">On a 2-core machine. Each thread opens the file and fills its own caches, so two threads are not twice as fast.</div>"""

D["96e9d6e5-0cf4"] = """<h1>Three ways to read a file, on book.pdf</h1>
<div class="row" style="gap:10px;align-items:stretch">""" + fb("MemSource", "the whole file in memory, shared through an Arc. Open 5.1 ms; text 550 ms.", "acc", "flex:1") + fb("FileSource", "a positioned read from the open file whenever the parser asks. Open 8.3 ms; text 561 ms.", "acc", "flex:1") + fb("Memory map (memmap2)", "the file looks like a slice. Not adopted: if the file changes while mapped, using the map is undefined behaviour.", "warm", "flex:1") + """</div>
<div class="box grey s" style="margin-top:10px">After the first read, the operating system's file cache holds the file anyway, so reading from it costs a system call per read: 2 per cent here. An editor's file is the one most likely to change underneath it.</div>"""

D["5246c3bf-16dd"] = """<h1>pdf-core as a WebAssembly module</h1>
<div class="row" style="gap:12px;align-items:stretch">
 <div class="col" style="flex:1;gap:6px"><div class="lbl">JavaScript (tools/wasm/pdf.mjs)</div>""" + "".join(step(i + 1, t, d) for i, (t, d) in enumerate([
    ("Instantiate", "WebAssembly.instantiate(bytes): no imports"), ("Reserve memory", "p = pdf_alloc(n)"), ("Copy the PDF in", "new Uint8Array(memory.buffer, p, n).set(pdf)"), ("Extract", "pages = pdf_extract_text(p, n)"), ("Read the result", "re-read memory.buffer: growth detached the old one; TextDecoder on ptr, len")])) + """</div>
 <div class="col" style="flex:1;gap:6px"><div class="lbl">The module (crates/pdf-wasm), 722 KB</div>""" + fb("linear memory", "the PDF's bytes, Rust's heap and the result buffer, all in one array", "grey") + fb("pdf_extract_text", "Document over a MemSource → pages → TextDevice → lines", "acc") + fb("result", "&quot;pages N\\n&quot; then the text, UTF-8", "acc mono") + fb("What changed in pdf-core", "one cfg branch: FileSource::read_at returns 'unsupported' on platforms that are neither Unix nor Windows", "green") + """</div>
</div>"""

D["737109a0-c245"] = """<h1>pdf-core running in Chrome 158</h1>
""" + img(f"{REND}/wasm-chrome.png", None, 628) + """
<div class="s" style="margin-top:6px">tools/wasm/index.html with chrome-graphics.pdf: the same text, byte for byte, as pdfx text prints natively.</div>"""

D["cc7db7d4-2b3e"] = """<h1>Text extraction natively, in Node and in Chrome</h1>
<div class="lbl">book.pdf (195 pages)</div>
""" + bars([("native", 560, "531–589 ms", None), ("Node 22", 699, "679–719 ms", "#4fa476"), ("Chrome 158", 663, "618–708 ms", "#e3a06b")], "ms", 3200, label_w=110) + """
<div class="lbl" style="margin-top:8px">text2000.pdf (2,000 pages)</div>
""" + bars([("native", 2220, "2,218–2,223 ms", None), ("Node 22", 3032, "3,018–3,047 ms", "#4fa476"), ("Chrome 158", 2850, "2,526–3,175 ms", "#e3a06b")], "ms", 3200, label_w=110) + """
<div class="s" style="margin-top:6px">Ranges over three runs after a first, warm-up run. Bars show the middle of each range. The extracted text was identical in all three.</div>"""

# ============================================================ Chapter 26
changes = [("Text strings may be UTF-8, with a byte order mark", "12"), ("A catalog /Version later than the header wins", "7"), ("/ID required in every file", "6"), ("RC4 and 128-bit AES deprecated; revision 6 only", "11"),
           ("Info dictionary: all but the dates deprecated", "14"), ("XFA forms deprecated", "1"), ("Type 1 xref rows: field 2 defaults to 0", "7"), ("An encrypted document's catalog not in an object stream", "7"),
           ("Inline image data: the rule after ID sharpened", "17"), ("Radio buttons: /V shall equal /AS", "22"), ("Signatures: ETSI subfilters added, two old ones deprecated", "23"), ("Long-term validation: DSS and document timestamps", "23")]
D["13b3ca40-58fd"] = """<h1>What PDF 2.0 changed, as this book met it</h1>
<div style="display:grid;grid-template-columns:1fr 1fr;gap:6px">""" + "".join(
    f'<div class="box row" style="gap:8px;align-items:center;padding:6px 10px"><div class="mono b" style="flex:none;width:58px;color:#2f6fde">Ch. {c}</div><div class="s" style="color:#1d2330">{t}</div></div>' for t, c in changes) + """</div>
<div class="box grey s" style="margin-top:10px">Corpus of Chapter 24: 11 of 1,239 files have a %PDF-2.0 header; 477 say 1.7, 265 say 1.4, 216 say 1.6. A reader must read both.</div>"""

D["9bf9aa45-fdeb"] = """<h1>The PDF/A and PDF/UA families</h1>
<div class="row" style="gap:10px;align-items:stretch">""" + "".join(
    f'<div class="col" style="flex:1;gap:6px"><div class="box grey c b">{base}</div>{DOWN}' + "".join(fb(n, d, c) for n, d, c in items) + "</div>" for base, items in [
        ("PDF 1.4", [("PDF/A-1 (2005)", "levels a, b", "acc")]),
        ("PDF 1.7 · ISO 32000-1", [("PDF/A-2", "levels a, b, u", "acc"), ("PDF/A-3", "as PDF/A-2, plus any attachments", "acc"), ("PDF/UA-1", "ISO 14289-1: 2012, revised 2014", "green")]),
        ("PDF 2.0 · ISO 32000-2", [("PDF/A-4 (2020)", "no level, or 4e (3D) or 4f (embedded files); pdfaid:rev 2020", "acc"), ("PDF/UA-2 (2024)", "ISO 14289-2; pdfuaid:rev 2024; free from the PDF Association", "green")])]) + """</div>
<div class="row" style="gap:8px;margin-top:10px">""" + fb("PDF/A: archiving", "the file's appearance must survive without the tools that made it", "acc", "flex:1") + fb("PDF/UA: accessibility", "the file must be usable with assistive technology", "green", "flex:1") + "</div>"

D["2b78f8da-d654"] = """<h1>Where a file claims conformance</h1>
<div class="row" style="gap:10px;align-items:flex-start">
 <div class="col" style="flex:1.6;gap:6px;min-width:0">""" + fb("Catalog", "/Metadata 12 0 R", "grey mono") + DOWN + fb("XMP packet (Chapter 14)", "parsed and matched by namespace URI", "acc") + """
  """ + fb("pdfaid", "http://www.aiim.org/pdfa/ns/id/ · part, conformance, rev", "acc mono") + fb("pdfuaid", "http://www.aiim.org/pdfua/ns/id/ · part, rev", "green mono") + """</div>
 <div class="col" style="flex:1;gap:6px;min-width:0"><div class="lbl">conformance::claims(doc)</div>
  <div class="box mono" style="font-size:11.5px;line-height:1.7">Claims {<br>&nbsp;&nbsp;pdfa_part: Some("4"),<br>&nbsp;&nbsp;pdfa_conformance: None,<br>&nbsp;&nbsp;pdfa_rev: Some("2020"),<br>&nbsp;&nbsp;pdfua_part: Some("2"),<br>&nbsp;&nbsp;pdfua_rev: Some("2024"),<br>}</div>
  """ + fb("profiles()", "[PdfA4, PdfUa2]: the claims pdf-core can check (PDF/A-2 and -4, PDF/UA-1 and -2)", "green mono") + """</div>
</div>"""

D["09b00236-8d19"] = """<h1>How conformance::check works</h1>
<div class="row" style="gap:10px;align-items:stretch">""" + fb("1. Object walk", "every dictionary and stream reachable from the trailer, once, with the key it was found under: streams, ExtGState, images, forms, file specs, actions", "acc", "flex:1") + fb("2. Content scan", "a device over every page: fonts used for rendering, glyphs with no Unicode, drawing outside tags and artifacts", "acc", "flex:1") + fb("3. Annotations", "flags, subtypes, actions, and their structure element through the parent tree", "acc", "flex:1") + """</div>
""" + DOWN + """
<div class="row" style="gap:10px;align-items:stretch">""" + fb("Rules", "PDF/A-2: 32 · PDF/A-4: 37 · PDF/UA-1: 15 · PDF/UA-2: 15", "", "flex:1") + RIGHT + fb("Findings", "rule number as veraPDF numbers it, pass or fail, and where", "green", "flex:1") + RIGHT + fb("check-rule-ids.py", "every number looked up in veraPDF's profiles: 99 of 99 found", "grey", "flex:1") + """</div>
<div class="box mono s" style="margin-top:10px">FAIL 6.2.10.4.1-1   every font used for rendering is embedded<br>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Helvetica is not embedded</div>"""

D["68d881de-abf4"] = """<h1>conform.pdf, as Poppler draws it, and its structure tree</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div style="flex:none">""" + img(f"{REND}/conform-1.png", (0, 0, 910, 600), 330) + """</div>
 <div class="col" style="flex:1;gap:5px">""" + fb("Document", "", "grey") + '<div style="margin-left:18px" class="col">' + fb("H1 · MCID 0", "“Conformance”", "acc") + fb("P · MCID 1", "the paragraph", "acc") + fb("Figure · MCID 2", "/Alt (A blue square)", "acc") + fb("Link · MCID 3 + OBJR", "the text and the link annotation, /Contents set", "acc") + """</div>
  """ + fb("Artifact", "the grey bar: marked, not tagged", "grey") + fb("Also", "PDF 2.0 header, /ID, no Info; XMP with dc:title, pdfaid 4/2020, pdfuaid 2/2024; sRGB output intent; DejaVu Sans subset with ToUnicode; /Lang, /DisplayDocTitle, /Tabs /S", "green") + """</div>
</div>"""

faults = [("no /ID", "6.1.3-1", ""), ("an Info dictionary", "6.1.3-4, 6.1.3-5", ""), ("Helvetica, not embedded", "6.2.10.4.1-1", "8.4.5.5.1-1"), ("that text not tagged", "", "8.2.2-1"),
          ("an image with /Interpolate true", "6.2.7.1-3", "8.2.2-1"), ("a link with no /F flags", "6.3.2-1", ""), ("…and a Launch action", "6.6.1-1", ""), ("…and no structure element", "", "8.2.5.20-1"),
          ("/NeedAppearances true", "6.4.1-2", ""), ("pdfaid:conformance B, no rev", "6.7.3-3, 6.7.3-5", ""), ("Figure without /Alt", "", "8.2.5.28.2-1"), ("no /Lang", "", "8.4.4-1"),
          ("/DisplayDocTitle false", "", "8.11.2-1"), ("no dc:title", "", "8.11.1-1"), ("no /Tabs on the page", "", "8.9.3.3-1"), ("pdfuaid with no rev", "", "5-5")]
D["c0e1b09e-df7a"] = """<h1>conform-broken.pdf: each fault, and the rule it breaks</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div style="flex:none">""" + img(f"{REND}/broken-1.png", (0, 0, 910, 640), 250) + """</div>
 <div style="flex:1">""" + table(["Fault", "PDF/A-4", "PDF/UA-2"], [(a, f'<span class="mono">{b}</span>', f'<span class="mono">{c}</span>') for a, b, c in faults]) + """</div>
</div>
<div class="s" style="margin-top:6px">10 PDF/A-4 rules and 9 PDF/UA-2 rules fail; the tests list them exactly.</div>"""

mh = [("01-005", "Content is neither marked as Artifact nor tagged as real content", "Machine"), ("01-001", "Artifact is tagged as real content", "Human"), ("06-003", "Metadata stream does not contain dc:title", "Machine"),
      ("06-004", "dc:title does not clearly identify the document", "Human"), ("07-002", "DisplayDocTitle has a value of false", "Machine"), ("13-004", "Figure tag alternative or replacement text missing", "Machine"),
      ("13-001", "Graphics other than text and artifacts are not tagged as Figure", "Human")]
D["93d420ad-4dd5"] = """<h1>Machine checks and human checks (Matterhorn Protocol 1.02)</h1>
""" + table(["ID", "Failure condition (shortened)", "How"], [(f'<span class="mono">{a}</span>', b, f'<span class="b" style="color:{"#2f6fde" if c == "Machine" else "#b8641e"}">{c}</span>') for a, b, c in mh]) + """
<div class="row" style="gap:8px;margin-top:10px">""" + fb("31 checkpoints, 136 failure conditions", "87 can be decided by software alone; 47 usually need human judgment", "acc", "flex:1.3") + fb("pdfx conform", "checks a few of the machine ones; a pass means “not broken in ways a program can see”", "grey", "flex:1") + "</div>"

corpus = [("issue13242.pdf", "A-2b", "PDF/A-2: all 32 pass", "green"), ("issue19532.pdf", "A-2b", "PDF/A-2: all 32 pass", "green"), ("bug2025674.pdf", "A-2u", "6.1.2-1 fails: a %PDF-2.0 header", "warm"),
          ("bug1937438_af_from_latex.pdf", "UA-2", "PDF/UA-2: all 15 pass", "green"), ("bug1997343.pdf", "A-4f, UA-2", "all pass", "green"), ("bug1937438_mml_from_latex.pdf", "A-4, UA-2", "UA-2 8.11.1-1 fails: no dc:title", "warm"),
          ("bug2009627.pdf", "A-4f, UA-2", "UA-2 8.11.1-1 fails: no dc:title", "warm"), ("11 more files", "A-1 or A-3", "claims reported, not checked", "grey")]
D["15137718-4a4a"] = """<h1>Corpus files that claim PDF/A or PDF/UA</h1>
""" + table(["File", "Claims", "What pdf-core's checks found"], [(f'<span class="mono" style="font-size:11.5px">{a}</span>', b, c, {"bg": {"green": "#f1f9f4", "warm": "#fdf6ef", "grey": "#f5f6f7"}[d]}) for a, b, c, d in corpus]) + """
<div class="s" style="margin-top:6px">18 of Chapter 24's 1,239 files make a claim. The failures were confirmed by reading the files directly. The four PDF/UA-2 files were made by LaTeX (LuaTeX), according to their metadata.</div>"""
