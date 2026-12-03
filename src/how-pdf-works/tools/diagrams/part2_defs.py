# ---------------------------------------------------------------- byte classes
def chip(t, cls=""):
    return f'<div class="box {cls} mono c" style="padding:6px 0;width:58px;font-size:12px">{t}</div>'
ws = "".join(chip(t, "grey") for t in ["NUL 00", "HT 09", "LF 0A", "FF 0C", "CR 0D", "SP 20"])
de = "".join(chip(t, "warm") for t in ["(", ")", "&lt;", "&gt;", "[", "]", "{", "}", "/", "%"])
D["4b2e91c7-0d3a"] = f"""<h1>Every byte is one of three kinds</h1>
<div class="col" style="gap:12px">
 <div><div class="lbl" style="margin-bottom:6px">White space: separates tokens (Table 1)</div><div class="row" style="gap:6px;flex-wrap:wrap">{ws}</div></div>
 <div><div class="lbl" style="margin-bottom:6px">Delimiters: end a token and often start one (Table 2)</div><div class="row" style="gap:6px;flex-wrap:wrap">{de}</div></div>
 <div><div class="lbl" style="margin-bottom:6px">Regular: everything else, read in runs</div><div class="box acc s">Letters, digits, <span class="mono">+ - . * #</span> and every byte from 128 to 255. A run of regular bytes is one token: <span class="mono">obj</span>, <span class="mono">612</span>, <span class="mono">-.002</span>, <span class="mono">Tj</span>.</div></div>
 <div class="row" style="gap:10px">
  <div class="box grey" style="flex:1"><span class="b mono">/Type/Catalog</span><br><span class="s">two names: the second <span class="mono">/</span> is a delimiter, so no space is needed</span></div>
  <div class="box warm" style="flex:1"><span class="b mono">1-2</span><br><span class="s">one run, not two numbers: <span class="mono">+ - .</span> never split numbers</span></div>
 </div>
</div>"""

# ---------------------------------------------------------------- dispatch
def disp(first, tok, note, cls=""):
    return (f'<div class="row" style="gap:8px;align-items:center"><div class="box mono c" style="width:120px">{first}</div>'
            f'<div class="arrow">→</div><div class="box {cls}" style="flex:1"><span class="b">{tok}</span> <span class="s">{note}</span></div></div>')
D["7c51d0a8-e2f4"] = """<h1>The first byte decides the kind of token</h1>
<div class="col" style="gap:7px">""" + \
 disp("[  ]", "ArrayStart, ArrayEnd", "") + \
 disp("&lt;&lt;  &gt;&gt;", "DictStart, DictEnd", "look at two bytes", "") + \
 disp("&lt;", "HexString", "pairs of hex digits up to &gt;", "acc") + \
 disp("(", "LiteralString", "balanced parentheses, escapes, line endings", "acc") + \
 disp("/", "Name", "regular bytes, with #xx escapes", "acc") + \
 disp("+ - . 0–9", "Integer or Real", "or a Keyword if the run is not a valid number", "acc") + \
 disp("% (comment)", "skipped", "everything to the end of the line counts as white space", "grey") + \
 disp("other regular", "Keyword", "true, null, obj, R, stream, Tj …", "") + \
 disp(")  &gt;  {  }", "error", "a stray closing delimiter; the caller decides what to do", "warm") + \
"""</div>"""

# ---------------------------------------------------------------- literal string
def pair(src, out, note, cls=""):
    return (f'<div class="row" style="gap:8px;align-items:center"><div class="box mono" style="flex:1.2">{src}</div><div class="arrow">→</div>'
            f'<div class="box {cls} mono" style="flex:1">{out}</div><div class="s" style="flex:1.3">{note}</div></div>')
D["e83a6f12-9b05"] = """<h1>What the lexer does inside ( … )</h1>
<div class="row lbl" style="gap:8px;margin-bottom:4px"><div style="flex:1.2">Bytes in the file</div><div style="width:12px"></div><div style="flex:1">Decoded bytes</div><div style="flex:1.3">Rule</div></div>
<div class="col" style="gap:7px">""" + \
 pair("(balanced () ok)", "balanced () ok", "paired parentheses need no escape", "acc") + \
 pair("(unbalanced \\()", "unbalanced (", "a lone parenthesis is escaped", "acc") + \
 pair("(line \\n break)", "line &lt;LF&gt; break", "\\n \\r \\t \\b \\f stand for control bytes", "acc") + \
 pair("(octal \\234 code)", "octal &lt;9C&gt; code", "\\ddd is one byte in octal", "acc") + \
 pair("(line \\⏎break)", "line break", "backslash + end of line: both dropped", "green") + \
 pair("(a⏎b)  with CR, LF or CR LF", "a&lt;LF&gt;b", "any end of line becomes one LF", "green") + \
 pair("(\\q)", "q", "unknown escape: the backslash is ignored", "warm") + \
"""</div>
<div class="s" style="margin-top:10px">⏎ marks an end of line in the file; &lt;LF&gt; marks a single LF byte (0Ah) in the result.</div>"""

# ---------------------------------------------------------------- enum mapping
def m(pdf, rust, cls=""):
    return f'<div class="row" style="gap:8px;align-items:center"><div class="box mono" style="flex:1">{pdf}</div><div class="arrow">→</div><div class="box {cls} mono" style="flex:1.2">{rust}</div></div>'
D["2a9f6c3b-71e8"] = """<h1>Every PDF object type, plus references, becomes one enum</h1>
<div class="row lbl" style="gap:8px;margin-bottom:4px"><div style="flex:1">In the file</div><div style="width:12px"></div><div style="flex:1.2">enum Object</div></div>
<div class="col" style="gap:6px">""" + \
 m("null", "Null") + m("true  false", "Boolean(bool)") + m("612  -98", "Integer(i64)") + m("0.75  -.002", "Real(f64)") + \
 m("(Hello)  &lt;48656c&gt;", "String(PdfString { bytes, format })", "acc") + \
 m("/Type", "Name(Name(Vec&lt;u8&gt;))", "acc") + m("[ … ]", "Array(Vec&lt;Object&gt;)") + \
 m("&lt;&lt; … &gt;&gt;", "Dictionary(Dictionary)", "acc") + \
 m("&lt;&lt; … &gt;&gt; stream … endstream", "Stream(Stream { dict, data, … })", "acc") + \
 m("3 0 R", "Reference(ObjRef { num, generation })", "green") + \
"""</div>
<div class="s" style="margin-top:10px">Blue: types whose Rust shape is a deliberate choice, explained in the chapter. Green: not an object type of its own, but a pointer to one.</div>"""

# ---------------------------------------------------------------- lookahead
def tok(t, cls=""):
    return f'<div class="box {cls} mono c" style="padding:6px 10px">{t}</div>'
D["5d06b8e9-c4a1"] = """<h1>Three tokens, one object: telling 4 0 R from 0 0 612 396</h1>
<div class="col" style="gap:14px">
 <div><div class="lbl" style="margin-bottom:6px">/Kids [4 0 R]</div>
  <div class="row" style="gap:6px;align-items:center">""" + tok("4", "acc") + tok("0", "acc") + tok("R", "acc") + \
 """<div class="arrow">→</div><div class="box green">Reference(4 0 R)</div></div>
  <div class="s" style="margin-top:4px">integer, then an integer, then the keyword R: a reference</div></div>
 <div><div class="lbl" style="margin-bottom:6px">/MediaBox [0 0 612 396]</div>
  <div class="row" style="gap:6px;align-items:center">""" + tok("0", "acc") + tok("0", "") + tok("612", "") + \
 """<div class="arrow">→</div><div class="box">Integer(0)</div><div class="s">then rewind and start again at the second 0</div></div>
  <div class="s" style="margin-top:4px">the third token is not R, so the first 0 is just an integer</div></div>
 <div class="box grey s">The parser saves its position, reads two tokens ahead, and rewinds if the pattern does not match. A reference also needs an object number above 0 and a generation from 0 to 65535, so <span class="mono">0 0 R</span> is never read as a reference.</div>
</div>"""

# ---------------------------------------------------------------- parse tree
D["b17f4d2e-08c6"] = """<h1>Object 4, the page, as a tree</h1>
<svg width="628" height="300" viewBox="0 0 628 300" xmlns="http://www.w3.org/2000/svg">
<style>.n{fill:#fff;stroke:#c9cdd4;stroke-width:1.5}.a{fill:#e9f1fd;stroke:#2f6fde;stroke-width:1.5}.g{fill:#e8f6ee;stroke:#4fa476;stroke-width:1.5}
.t{font-size:12px;fill:#1d2330;font-family:'DejaVu Sans Mono',monospace}.k{font-size:11px;fill:#5a6270;font-family:'DejaVu Sans Mono',monospace}.l{stroke:#8a919c;stroke-width:1.2;fill:none}</style>
<rect class="a" x="244" y="6" width="140" height="32" rx="7"/><text class="t" x="258" y="27">Dictionary (5)</text>
<path class="l" d="M314,38 L48,82 M314,38 L160,82 M314,38 L292,82 M314,38 L430,82 M314,38 L566,82"/>
<text class="k" x="10" y="78">Type</text><text class="k" x="120" y="78">Parent</text><text class="k" x="262" y="78">MediaBox</text><text class="k" x="398" y="78">Contents</text><text class="k" x="530" y="78">Resources</text>
<rect class="n" x="6" y="86" width="90" height="30" rx="7"/><text class="t" x="16" y="106">Name Page</text>
<rect class="g" x="108" y="86" width="104" height="30" rx="7"/><text class="t" x="118" y="106">Ref 3 0 R</text>
<rect class="a" x="234" y="86" width="116" height="30" rx="7"/><text class="t" x="244" y="106">Array (4)</text>
<rect class="a" x="372" y="86" width="116" height="30" rx="7"/><text class="t" x="382" y="106">Array (2)</text>
<rect class="a" x="508" y="86" width="116" height="30" rx="7"/><text class="t" x="518" y="106">Dictionary</text>
<path class="l" d="M292,116 L250,160 M292,116 L280,160 M292,116 L310,160 M292,116 L340,160"/>
<rect class="n" x="236" y="162" width="28" height="26" rx="6"/><text class="t" x="245" y="180">0</text>
<rect class="n" x="266" y="162" width="28" height="26" rx="6"/><text class="t" x="275" y="180">0</text>
<rect class="n" x="296" y="162" width="40" height="26" rx="6"/><text class="t" x="303" y="180">612</text>
<rect class="n" x="338" y="162" width="40" height="26" rx="6"/><text class="t" x="345" y="180">396</text>
<path class="l" d="M430,116 L410,160 M430,116 L470,160"/>
<rect class="g" x="386" y="162" width="54" height="26" rx="6"/><text class="t" x="392" y="180">5 0 R</text>
<rect class="g" x="446" y="162" width="54" height="26" rx="6"/><text class="t" x="452" y="180">6 0 R</text>
<path class="l" d="M566,116 L566,160"/><text class="k" x="572" y="146">Font</text>
<rect class="a" x="508" y="162" width="116" height="26" rx="6"/><text class="t" x="518" y="180">Dictionary</text>
<path class="l" d="M566,188 L566,232"/><text class="k" x="572" y="218">F1</text>
<rect class="g" x="530" y="234" width="72" height="26" rx="6"/><text class="t" x="538" y="252">7 0 R</text>
</svg>
<div class="s">Every node is an <span class="mono">Object</span>. Containers (blue) own their children; references (green) are leaves that point elsewhere in the file. Nothing here has been fetched yet: that is Chapter 6's job.</div>"""

# ---------------------------------------------------------------- stream anatomy
def seg(label, rng, cls, flex):
    return f'<div class="box {cls}" style="flex:{flex};padding:7px 6px;border-radius:6px"><div class="mono" style="font-size:11.5px">{label}</div><div class="s mono" style="font-size:10.5px">{rng}</div></div>'
D["9c4e7a15-3f82"] = """<h1>Object 6 byte by byte: a 165-byte stream</h1>
<div class="row" style="gap:3px">""" + \
 seg("6 0 obj", "3587", "grey", 1.1) + seg("&lt;&lt; /Length 165 &gt;&gt;", "3596", "acc", 2.1) + seg("stream", "3615", "warm", 1) + \
 seg("CR LF", "3621", "grey", .7) + seg("165 data bytes", "3623–3787", "green", 3) + seg("CR LF", "3788", "grey", .7) + \
 seg("endstream", "3790", "warm", 1.3) + seg("endobj", "3801", "grey", 1) + \
"""</div>
<div class="col" style="gap:8px;margin-top:14px">
 <div class="box s"><span class="b">The dictionary</span> is parsed like any other, and must be direct. Its <span class="mono">/Length</span> says how many bytes follow.</div>
 <div class="box s"><span class="b">After <span class="mono">stream</span></span> comes CR LF or LF, never CR alone. The data starts on the next byte, 3623.</div>
 <div class="box s"><span class="b">The data</span> is taken by count, not by searching: 3623 + 165 = 3788. The bytes could be anything, including the word endstream.</div>
 <div class="box s"><span class="b">The end of line before <span class="mono">endstream</span></span> is not part of the data, so <span class="mono">/Length</span> does not count it.</div>
</div>
<div class="s" style="margin-top:10px">Offsets from Simple PDF 2.0 file.pdf, as reported by pdfx obj.</div>"""

# ---------------------------------------------------------------- length decision
D["0e6d29b4-a7c3"] = """<h1>Where the stream's length comes from</h1>
<div class="col" style="gap:8px">
 <div class="box acc c"><span class="b">Read the dictionary's /Length</span></div>
 <div class="row" style="gap:10px">
  <div class="col" style="flex:1;gap:6px"><div class="lbl c">a direct integer</div><div class="box green"><span class="b">Direct</span><br><span class="s">Use it, if endstream follows</span></div></div>
  <div class="col" style="flex:1;gap:6px"><div class="lbl c">a reference, like 9 0 R</div><div class="box green"><span class="b">Resolved</span><br><span class="s">Ask the resolver for object 9's value (Chapter 6 supplies one)</span></div></div>
  <div class="col" style="flex:1;gap:6px"><div class="lbl c">missing or unresolvable</div><div class="box warm"><span class="b">Searched</span><br><span class="s">Look for endstream and trim the end of line before it</span></div></div>
 </div>
 <div class="box grey s">Check in every case: after the claimed length, skip any end-of-line bytes and expect the keyword <span class="mono">endstream</span>. If it is not there, the length is wrong, so fall back to searching and record <span class="mono">LengthSource::Searched</span>. Chapter 8 counts how often that happens, because a wrong length is a sign of a damaged file.</div>
</div>"""

# ---------------------------------------------------------------- window
D["6f3b80c1-d59e"] = """<h1>Reading an object without reading the whole file</h1>
<div class="col" style="gap:8px">""" + \
 step(1, "Read 4,096 bytes at the object's offset", "Enough for almost every object that is not a large stream") + \
 step(2, "Parse N G obj … endobj from that buffer", "The lexer and parser work on a slice; they never touch the file") + \
 step(3, "Ran out of bytes? Double the window and try again", "Only UnexpectedEof triggers a retry; any other error is final") + \
 step(4, "Stop at the end of the file", "If the object is still incomplete there, the error is real") + \
"""</div>
<div class="row" style="gap:4px;margin-top:14px;align-items:flex-end">
 <div class="box acc c s" style="width:40px">4 KiB</div><div class="box acc c s" style="width:80px">8 KiB</div><div class="box acc c s" style="width:160px">16 KiB</div><div class="box grey c s" style="flex:1">… up to the rest of the file</div>
</div>
<div class="s" style="margin-top:10px">Doubling means a 1 MiB object costs eight retries, not hundreds. Chapter 25 replaces this with reads that go straight to the data.</div>"""
