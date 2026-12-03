def flowbox(t, s="", cls=""):
    return f'<div class="box {cls}"><span class="b">{t}</span>' + (f'<br><span class="s">{s}</span>' if s else '') + '</div>'
ARROW = '<div class="c arrow">↓</div>'

# ---------------------------------------------------------------- free list
D["1d7e4c90-b2a5"] = """<h1>Free entries form a linked list</h1>
<div class="box grey mono" style="line-height:1.6">xref<br>0 10<br>
<span style="background:#fdf1e7">0000000005 65535 f</span> <span class="s">← object 0: next free is 5</span><br>
0000000020 00000 n<br>0000000100 00000 n<br>0000002649 00000 n<br>0000002721 00000 n<br>
<span style="background:#fdf1e7">0000000000 00010 f</span> <span class="s">← object 5: next free is 0, the end</span><br>
0000002878 00000 n<br>…</div>
<div class="row" style="gap:8px;align-items:center;margin-top:14px">
 <div class="box warm c" style="flex:1"><span class="b">object 0</span><br><span class="s mono">gen 65535</span></div><div class="arrow">→</div>
 <div class="box warm c" style="flex:1"><span class="b">object 5</span><br><span class="s mono">gen 10</span></div><div class="arrow">→</div>
 <div class="box grey c" style="flex:1"><span class="b">back to 0</span><br><span class="s">end of list</span></div>
</div>
<div class="s" style="margin-top:10px">From the first section of the PDF Association's incremental-save example. For a free entry, the first field is the number of the next free object, not an offset. The generation is the number to use if the object number is reused.</div>"""

# ---------------------------------------------------------------- lookup
D["83c2f5a1-6e09"] = """<h1>Fetching object N</h1>
<div class="col" style="gap:6px">""" + flowbox("doc.get(4 0 R)", "look up object 4 in the merged table", "acc") + ARROW + """
<div class="row" style="gap:10px">
 <div class="col" style="flex:1;gap:6px">
  <div class="lbl c">in use at an offset</div>
  <div class="box green s">Read <span class="mono">N G obj … endobj</span> there; resolve an indirect <span class="mono">/Length</span> through the same table; check the header says 4 0</div></div>
 <div class="col" style="flex:1;gap:6px">
  <div class="lbl c">compressed</div>
  <div class="box green s">Load and decode the object stream once, cache it, and parse the object at its position inside</div></div>
 <div class="col" style="flex:1;gap:6px">
  <div class="lbl c">free, missing or wrong generation</div>
  <div class="box warm s">The result is <span class="mono">null</span>, not an error: a reference to an undefined object is a reference to null</div></div>
</div>
<div class="box grey s">If the object found at the offset is not the one asked for, the table is wrong. <span class="mono">get</span> reports <span class="mono">WrongObject</span>; Chapter 8 makes sure that rarely happens after opening.</div>
</div>"""

# ---------------------------------------------------------------- incremental layout
def blk(t, s, cls, h=None):
    st = f"height:{h}px;" if h else ""
    return f'<div class="box {cls}" style="{st}border-radius:0;border-top:0"><span class="b mono">{t}</span> <span class="s">{s}</span></div>'
D["c6a0918f-3d74"] = """<h1>An incremental update appends; it never rewrites</h1>
<div class="row" style="gap:14px">
<div class="col" style="flex:1.25;gap:0">
 <div class="box acc" style="border-radius:9px 9px 0 0"><span class="b mono">%PDF-1.7</span> <span class="s">original header</span></div>""" + \
 blk("objects 1–9", "original body", "", 70) + blk("xref at 4287", "10 entries, 0–9", "warm") + blk("trailer", "no /Prev", "grey") + \
 blk("startxref 4287 / %%EOF", "the original end", "grey") + \
 '<div class="box green" style="border-radius:0;border-top:0;height:46px"><span class="b mono">objects 1, 6, 9</span> <span class="s">new copies, appended</span></div>' + \
 blk("xref at 5342", "4 entries: 0, 1, 6, 9", "warm") + blk("trailer /Prev 4287", "points back", "grey") + \
 '<div class="box grey" style="border-radius:0 0 9px 9px;border-top:0"><span class="b mono">startxref 5342 / %%EOF</span> <span class="s">the real end</span></div>' + \
"""</div>
<div class="col" style="flex:1;gap:8px">""" + \
 step(1, "Last startxref: 5342", "the newest section") + step(2, "Its trailer's /Prev: 4287", "the section before it") + \
 step(3, "No /Prev there: stop", "two sections in all") + step(4, "Merge, newest wins", "objects 1, 6, 9 come from the update; the rest from the original") + \
"""</div></div>
<div class="s" style="margin-top:10px">Offsets from PDF 2.0 via incremental save.pdf. The update also adds /Version /2.0 to the new catalog, so a 1.7 header now describes a PDF 2.0 document.</div>"""

# ---------------------------------------------------------------- xref stream rows
def cellrow(cells):
    return '<div class="row" style="gap:3px">' + "".join(f'<div class="box {c} mono c" style="flex:{w};padding:5px 2px;border-radius:5px;font-size:11.5px">{t}</div>' for t, c, w in cells) + '</div>'
D["f4b9e3d0-1c67"] = """<h1>Decoding a cross-reference stream: W [1 2 1]</h1>
<div class="col" style="gap:6px">""" + \
 flowbox("46 bytes of Flate data", "/Filter /FlateDecode", "grey") + ARROW + \
 flowbox("60 bytes: 12 rows of 5", "/DecodeParms &lt;&lt; /Predictor 12 /Columns 4 &gt;&gt;: each row is a PNG tag byte (2 = Up) plus 4 bytes, each added to the byte above", "grey") + ARROW + \
 flowbox("12 rows of 4 bytes, split by /W [1 2 1]", "1 byte type, 2 bytes field 2, 1 byte field 3, big-endian", "acc") + \
"""</div>
<div class="row lbl" style="gap:3px;margin:12px 0 4px"><div style="flex:.6">object</div><div style="flex:1">type</div><div style="flex:2">field 2</div><div style="flex:1">field 3</div><div style="flex:3">meaning</div></div>
<div class="col" style="gap:4px">""" + \
 "".join(cellrow([(n, "grey", .6), (t, "warm", 1), (f2, "acc", 2), (f3, "green", 1), (m, "", 3)]) for n, t, f2, f3, m in [
   ("0", "00", "00 00", "00", "type 0: free, next 0"),
   ("1", "01", "00 0f", "00", "type 1: in use at byte 15"),
   ("2", "02", "00 01", "00", "type 2: in stream 1, index 0"),
   ("3", "02", "00 01", "01", "type 2: in stream 1, index 1"),
   ("8", "01", "02 36", "00", "type 1: in use at byte 566"),
 ]) + """
</div>
<div class="s" style="margin-top:10px">Real rows from the test file objstm-2.0.pdf, made with qpdf --object-streams=generate. Object 2 is the catalog, stored inside object stream 1.</div>"""

# ---------------------------------------------------------------- object stream
D["7a25d6e8-f041"] = """<h1>Inside an object stream</h1>
<div class="box grey mono" style="font-size:11.5px">1 0 obj &lt;&lt; /Type /ObjStm /N 6 /First 32 /Filter /FlateDecode … &gt;&gt; stream</div>
<div class="lbl" style="margin:10px 0 5px">After decoding:</div>
<div class="row" style="gap:3px">
 <div class="box warm mono" style="flex:1.4;font-size:11.5px">2 0 3 50 4 94 5 218 6 337 7 718<br><span class="s">N = 6 pairs: object, offset</span></div>
 <div class="box green mono" style="flex:2.6;font-size:11.5px">&lt;&lt; … /Type /Catalog &gt;&gt; &lt;&lt; … /Type /Pages &gt;&gt; …<br><span class="s">the objects, back to back, without obj or endobj</span></div>
</div>
<div class="row" style="gap:3px;margin-top:4px"><div class="s c" style="flex:1.4">bytes 0–31</div><div class="s" style="flex:2.6">byte 32 = /First: offsets count from here</div></div>
<div class="col" style="gap:6px;margin-top:12px">
 <div class="box s"><span class="b">Object 3</span> is the second pair: it starts at 32 + 50 = byte 82 of the decoded data. The xref stream calls that "stream 1, index 1".</div>
 <div class="box s"><span class="b">Not allowed inside:</span> streams, objects with a non-zero generation, the encryption dictionary, the object holding the object stream's own <span class="mono">/Length</span>, and (an erratum to PDF 2.0) the catalog of an encrypted document. Compressed objects always have generation 0.</div>
</div>"""

# ---------------------------------------------------------------- merge
def mrow(n, a, b, w, cls=""):
    return f'<div class="row" style="gap:4px"><div class="box grey mono c" style="flex:.6;padding:5px">{n}</div><div class="box mono c" style="flex:1;padding:5px">{a}</div><div class="box mono c" style="flex:1;padding:5px">{b}</div><div class="box {cls} c s" style="flex:1.4;padding:5px">{w}</div></div>'
D["0b8d4f27-e95c"] = """<h1>Merging sections: the newest entry wins</h1>
<div class="row lbl" style="gap:4px;margin-bottom:4px"><div style="flex:.6">object</div><div style="flex:1">original (4287)</div><div style="flex:1">update (5342)</div><div style="flex:1.4">merged</div></div>
<div class="col" style="gap:4px">""" + \
 mrow("1", "20", "4779", "4779, from the update", "green") + mrow("2", "100", "—", "100, from the original") + mrow("5", "free, gen 10", "—", "free: get() returns null", "warm") + \
 mrow("6", "2878", "4876", "4876, from the update", "green") + mrow("9", "3915", "5003", "5003, from the update", "green") + mrow("12", "—", "—", "missing: null", "warm") + \
"""</div>
<div class="col" style="gap:6px;margin-top:12px">
 <div class="box s">pdf-core reads the chain newest first, then applies it oldest first, so each later section overwrites the earlier entries for the same object.</div>
 <div class="box s">Two guards: a <span class="mono">/Prev</span> that points at a section already read is a loop and stops with an error, and entries at or above the newest trailer's <span class="mono">/Size</span> are dropped.</div>
</div>"""

# ---------------------------------------------------------------- damage table
def drow(name, damage, ours, qpdf, c1="green", c2="green"):
    return f'<div class="row" style="gap:6px"><div class="box mono" style="flex:1.1;padding:7px;font-size:11.5px">{name}</div><div class="box s" style="flex:1.3;padding:7px">{damage}</div><div class="box {c1} s" style="flex:1.3;padding:7px">{ours}</div><div class="box {c2} s" style="flex:1.3;padding:7px">{qpdf}</div></div>'
D["5e17a3c8-94bd"] = """<h1>Five damaged files, two readers</h1>
<div class="row lbl" style="gap:6px;margin-bottom:4px"><div style="flex:1.1">file</div><div style="flex:1.3">damage</div><div style="flex:1.3">pdf-core</div><div style="flex:1.3">qpdf 11.9.0</div></div>
<div class="col" style="gap:6px">""" + \
 drow("damaged-startxref", "startxref says 4000; the table is at 4851", "no xref at 4000: rebuilt, 9 objects, 1 trailer", "\"xref not found\": rebuilt, then checks pass") + \
 drow("damaged-shifted", "a comment line inserted before object 4; startxref corrected, table not", "object 4's offset lands on the comment: rebuilt at open", "skips the comment and reads object 4; object 5's offset fails later: rebuilt") + \
 drow("damaged-truncated", "cut off before the xref table and trailer", "no startxref: rebuilt, catalog found by /Type", "\"unable to find trailer dictionary\": gives up", "green", "warm") + \
 drow("damaged-objstm-startxref", "object-stream file; startxref says 3000, not 3666", "rebuilt: 5 direct objects, 6 from the object stream, xref stream dictionary as trailer", "\"xref not found\": rebuilt, then checks pass") + \
 drow("damaged-objstm-truncated", "object-stream file cut before its xref stream", "rebuilt; catalog found by /Type inside the object stream", "\"unable to find trailer dictionary\": gives up", "green", "warm") + \
"""</div>
<div class="s" style="margin-top:10px">All five are made from Simple PDF 2.0 file.pdf by tools/make-fixtures.py. Results from qpdf --check. Each reader repairs in its own way, so results differ.</div>"""

# ---------------------------------------------------------------- repair flow
D["9f60c2d7-4a18"] = """<h1>How pdf-core opens a file</h1>
<div class="col" style="gap:6px">""" + \
 step(1, "Find the header and the last startxref", "Chapter 2") + \
 step(2, "Load the section chain", "tables and streams, /Prev and /XRefStm, loop guard") + \
 step(3, "Sanity check", "every in-use entry points at its own N G obj; /Root is a catalog") + \
"""<div class="row" style="gap:10px;margin-top:4px">
 <div class="box green" style="flex:1"><span class="b">All passed</span><br><span class="s">Use the declared data. repaired = None.</span></div>
 <div class="box warm" style="flex:1.6"><span class="b">Anything failed: rebuild</span><br><span class="s">Pass 1: scan for N G obj at line starts (last copy wins) and trailer dictionaries. Pass 2: treat xref stream dictionaries as trailers and list the objects inside object streams. No /Root? Use the highest-numbered /Type /Catalog. Keep the reason in a RepairReport.</span></div>
</div>
<div class="box grey s" style="margin-top:4px">Repair never happens silently: <span class="mono">pdfx info</span> prints the report, and Quire will be able to warn before saving over a damaged file.</div>
</div>"""
