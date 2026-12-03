# Part VI diagrams (Chapters 17 to 20). Exec'd by build6.py, which supplies
# D, step() and the CSS classes.
import base64

def fb(t, s="", cls="", style=""):
    return f'<div class="box {cls}" style="{style}"><span class="b">{t}</span>' + (f'<br><span class="s">{s}</span>' if s else '') + '</div>'
DOWN = '<div class="c arrow">↓</div>'
RIGHT = '<div class="arrow" style="align-self:center">→</div>'

def chip(t, cls="", style=""):
    return f'<span class="box mono {cls}" style="display:inline-block;padding:3px 7px;margin:2px;{style}">{t}</span>'

def img(path, crop=None, width=628):
    from PIL import Image
    import io
    im = Image.open(path)
    if crop:
        im = im.crop(crop)
    buf = io.BytesIO()
    im.save(buf, "PNG")
    return f'<img style="width:{width}px;border:1px solid #cfd3d9;border-radius:6px;display:block" src="data:image/png;base64,{base64.b64encode(buf.getvalue()).decode()}">'

# ============================================================ Chapter 17
D["8402ad9c-5a35"] = """<h1>A content stream is operands, then an operator</h1>
<div class="box grey mono" style="font-size:13px;line-height:2">
<span style="background:#e9f1fd;padding:2px 4px;border-radius:4px">0 0 1</span> <span style="background:#fdf1e7;padding:2px 4px;border-radius:4px">rg</span>
&nbsp; <span style="background:#e9f1fd;padding:2px 4px;border-radius:4px">72 640 100 100</span> <span style="background:#fdf1e7;padding:2px 4px;border-radius:4px">re</span>
&nbsp; <span style="background:#fdf1e7;padding:2px 4px;border-radius:4px">f</span><br>
<span style="background:#e9f1fd;padding:2px 4px;border-radius:4px">/F1 12</span> <span style="background:#fdf1e7;padding:2px 4px;border-radius:4px">Tf</span>
&nbsp; <span style="background:#e9f1fd;padding:2px 4px;border-radius:4px">[(W) 120 (orld)]</span> <span style="background:#fdf1e7;padding:2px 4px;border-radius:4px">TJ</span>
&nbsp; <span style="background:#e9f1fd;padding:2px 4px;border-radius:4px">/Fm1</span> <span style="background:#fdf1e7;padding:2px 4px;border-radius:4px">Do</span>
</div>
<div class="row" style="margin-top:10px">
""" + fb("Operands", "ordinary PDF objects: numbers, names, strings, arrays, dictionaries. The Chapter 4 parser reads them.", "acc", "flex:1") + fb("Operator", "a bare keyword. It consumes the operands collected since the previous operator.", "warm", "flex:1") + fb("Inline image", "BI dictionary ID raw bytes EI: the one place where unparsed bytes sit in the stream.", "grey", "flex:1") + """
</div>
<div class="s" style="margin-top:10px">parse_content returns a list of items, each an operator with its operands and the byte offset where they start. Bad tokens become warnings, not failures: one bad token rarely spoils the whole page.</div>"""

fams = [
    ("General graphics state", "w J j M d ri i gs", 8, ""),
    ("Special graphics state", "q Q cm", 3, ""),
    ("Path construction", "m l c v y h re", 7, "acc"),
    ("Path painting", "S s f F f* B B* b b* n", 10, "acc"),
    ("Clipping paths", "W W*", 2, "acc"),
    ("Text objects", "BT ET", 2, "green"),
    ("Text state", "Tc Tw Tz TL Tf Tr Ts", 7, "green"),
    ("Text positioning", "Td TD Tm T*", 4, "green"),
    ("Text showing", "Tj TJ ' \"", 4, "green"),
    ("Type 3 fonts", "d0 d1", 2, "green"),
    ("Colour", "CS cs SC SCN sc scn G g RG rg K k", 12, "warm"),
    ("Shading patterns", "sh", 1, "warm"),
    ("Inline images", "BI ID EI", 3, "grey"),
    ("XObjects", "Do", 1, "grey"),
    ("Marked content", "MP DP BMC BDC EMC", 5, "grey"),
    ("Compatibility", "BX EX", 2, "grey"),
]
D["9d33fba8-814f"] = """<h1>The 73 operators of Annex A, by family</h1>
<div style="display:grid;grid-template-columns:1fr 1fr;gap:6px">""" + "".join(
    f'<div class="box {c}" style="padding:6px 10px;display:flex;justify-content:space-between;gap:8px"><span><span class="b" style="font-size:12.5px">{n}</span><br><span class="mono" style="font-size:11.5px">{ops}</span></span><span class="s" style="align-self:center">{k}</span></div>'
    for n, ops, k, c in fams) + """</div>
<div class="s" style="margin-top:8px">Blue: paths (Chapter 17). Green: text (Chapter 19). Orange: colour and shading (Chapters 18 and 20). Grey: the rest. The counts add up to 73.</div>"""

D["6548b0fe-164c"] = """<h1>One interpreter, many devices</h1>
<div class="row" style="align-items:center">
 <div class="col" style="flex:1.1;gap:6px">""" + fb("page /Contents", "one stream or an array, joined", "grey") + DOWN + fb("parse_content", "items: operators and inline images", "grey") + """</div>
 """ + RIGHT + """
 <div class="col" style="flex:1.5;gap:6px">
  <div class="box acc"><span class="b">Interpreter</span><br><span class="s">graphics state and its q/Q stack · current path and pending clip · text matrices · font cache · resources · form nesting · layer visibility · limits</span></div>
  <div class="box acc s" style="padding:6px 10px">runs forms and Type 3 glyphs by calling itself on their streams</div>
 </div>
 """ + RIGHT + """
 <div class="col" style="flex:1.3;gap:5px">
  <div class="box warm" style="padding:6px 10px"><span class="b mono">trait Device</span><br><span class="s mono" style="font-size:10.5px">fill_path · stroke_path · clip_path · show_glyph · draw_image · shade · begin_form · marked content · save/restore</span></div>
 </div>
</div>
<div class="row" style="margin-top:12px;gap:8px">""" + fb("TraceDevice", "pdfx ops --trace (17)", "green", "flex:1") + fb("PixelDevice", "pdfx pixels (18)", "green", "flex:1") + fb("TextDevice", "pdfx text (19)", "green", "flex:1") + fb("Inventory", "pdfx paint (20)", "green", "flex:1") + fb("Renderer", "Volume 2", "grey", "flex:1") + """</div>
<div class="s" style="margin-top:8px">Every Device method has an empty default, so each device implements only what it cares about. The interpreter never knows what marking the page means.</div>"""

D["5fca0f19-0a9a"] = """<h1>Coordinates: matrices compose, innermost first</h1>
<div class="row" style="align-items:center;gap:6px">""" + fb("glyph space", "Type 3: FontMatrix", "green", "flex:1") + RIGHT + fb("text space", "[Tfs·Th 0 0 Tfs 0 Trise] × Tm", "green", "flex:1.2") + RIGHT + fb("form space", "form /Matrix", "grey", "flex:.9") + RIGHT + fb("user space", "CTM, changed by cm", "acc", "flex:1") + RIGHT + fb("device", "the device's own transform", "warm", "flex:1") + """</div>
<div class="box grey mono" style="margin-top:12px;font-size:12px;line-height:1.7">
a b c d e f &nbsp;→&nbsp; x′ = a·x + c·y + e &nbsp;&nbsp; y′ = b·x + d·y + f<br>
cm: &nbsp; CTM′ = M × CTM &nbsp;&nbsp;&nbsp;&nbsp;(the new matrix applies first)<br>
Trm = [Tfs·Th 0 0 Tfs 0 Trise] × Tm × CTM
</div>
<div class="row" style="margin-top:10px">""" + fb("Chrome's pages", "start with 0.24 0 0 −0.24 0 842.88 cm: CSS pixels, with y pointing down", "warm", "flex:1") + fb("pdf-core", "starts the CTM at the identity, so every coordinate it reports is in the page's default user space (points, y up)", "acc", "flex:1") + "</div>"

D["485546ed-7aef"] = """<h1>q saves the whole graphics state; Q puts it back</h1>
<div class="row" style="align-items:flex-start;gap:14px">
 <div class="col" style="flex:1;gap:6px">
  <div class="box mono grey" style="line-height:1.9;font-size:12px">q<br>&nbsp;&nbsp;/GSalpha gs<br>&nbsp;&nbsp;1 0 0 rg<br>&nbsp;&nbsp;300 500 100 100 re f<br>Q<br>0 g … <span class="s">(alpha 1 again)</span></div>
  <div class="s">Saves made inside a content stream and not restored are restored at its end. An extra Q is reported and ignored. More than 256 nested saves is refused: this library's limit, not the standard's.</div>
 </div>
 <div class="col" style="flex:1.4;gap:4px">
  <div class="lbl">The state that is saved (Table 52 initial values)</div>
  <div style="display:grid;grid-template-columns:1fr 1fr;gap:4px">""" + "".join(
    f'<div class="box {c}" style="padding:4px 8px;font-size:12px"><span class="b">{k}</span> <span class="s">{v}</span></div>' for k, v, c in [
        ("CTM", "identity here", "acc"), ("clip", "whole page", "acc"), ("stroke colour", "DeviceGray 0", "warm"), ("fill colour", "DeviceGray 0", "warm"),
        ("line width", "1.0", ""), ("cap / join", "0 / 0", ""), ("miter limit", "10.0", ""), ("dash", "solid", ""),
        ("rendering intent", "RelativeColorimetric", ""), ("blend mode", "Normal", "warm"), ("alpha CA / ca", "1.0", "warm"), ("soft mask", "None", "warm"),
        ("text state", "Tc Tw 0, Tz 100, TL 0, Tr 0, Ts 0", "green"), ("font, size", "none: Tf must come first", "green")]) + """</div>
  <div class="s">The text matrices are not in this list: BT resets them, and they live only inside a text object.</div>
 </div>
</div>"""

D["3b706bea-5087"] = """<h1>A path is built, painted, and only then clips</h1>
<div class="row" style="align-items:stretch;gap:6px">""" + "".join(
    f'<div class="box {c}" style="flex:1;padding:7px"><span class="mono b">{op}</span><br><span class="s">{d}</span></div>' + (RIGHT if i < 4 else "")
    for i, (op, d, c) in enumerate([
        ("72 500 200 100 re", "add a closed rectangle to the current path", "acc"),
        ("W", "mark the path as the next clip; nothing changes yet", "warm"),
        ("n", "end the path: paint nothing, then intersect the clip with it", "warm"),
        ("0 0.5 0 rg", "colour for what follows", ""),
        ("50 480 300 150 re f", "filled, but only inside the clip", "green")])) + """</div>
<div class="row" style="margin-top:12px">
 <div class="box grey" style="flex:1"><span class="b">Construction</span><br><span class="s mono">m l c v y h re</span><br><span class="s">v: first control point = current point. y: second control point = end point. re = m, three l, h.</span></div>
 <div class="box grey" style="flex:1"><span class="b">Painting</span><br><span class="s mono">S s f F f* B B* b b* n</span><br><span class="s">lowercase s, b, b* close first. f = F. * = even-odd rule, otherwise nonzero winding.</span></div>
 <div class="box grey" style="flex:1"><span class="b">Paths are in user space</span><br><span class="s">pdf-core keeps the points as written and hands the device the CTM with them.</span></div>
</div>"""

D["b6895544-feab"] = """<h1>Do on a form XObject, and the guard against loops</h1>
<div class="row" style="gap:14px;align-items:flex-start">
 <div class="col" style="flex:1.2;gap:5px">""" + step(1, "q", "save the graphics state") + step(2, "/Matrix × CTM", "default identity") + step(3, "clip to /BBox", "in form space") + step(4, "run the form's stream", "with the form's /Resources (old files: the page's)") + step(5, "Q", "restore") + """</div>
 <div class="col" style="flex:1;gap:6px">
  <div class="lbl">graphics.pdf, page 1</div>
  """ + fb("page", "/Fm1 Do", "grey") + DOWN + fb("Fm1 (14 0 R)", "grey square, then /Fm2 Do", "acc") + DOWN + fb("Fm2 (16 0 R)", "red square, then /Fm1 Do", "acc") + DOWN + fb("Fm1 again", "already being drawn: skipped, with a warning", "warm") + """
 </div>
</div>
<div class="s" style="margin-top:8px">The standard has no rule about a form that draws itself. pdf-core keeps a stack of the forms being drawn and refuses re-entry, and stops at 32 nested forms or Type 3 glyphs. Both limits are this library's choices.</div>"""

D["e214ba72-db02"] = """<h1>Marked content, and the layer that is switched off</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div class="col" style="flex:1.3;gap:6px">
  <div class="box mono grey" style="font-size:12px;line-height:1.8">/OC /L1 BDC 0 1 0 rg … f EMC<br>/OC /L2 BDC 1 1 0 rg … f EMC<br>q … /ImHidden Do Q &nbsp;<span class="s">% image with /OC</span></div>
  """ + fb("/Properties in the resources", "L1 → 2 0 R (Hidden layer) · L2 → 3 0 R (Visible layer)", "", "") + """
  """ + fb("Catalog /OCProperties /D", "/OFF [2 0 R]: Hidden layer starts off", "acc") + """
 </div>
 <div class="col" style="flex:1;gap:6px">
  <div class="lbl">What the interpreter does</div>
  """ + step(1, "BDC pushes visible or not", "only /OC sequences can hide; BMC and other tags push visible") + step(2, "painting checks the stack", "every entry must be visible; the path is still consumed") + step(3, "EMC pops", "an unmatched EMC is reported") + step(4, "forms and images", "their own /OC entry is checked before drawing") + """
 </div>
</div>
<div class="s" style="margin-top:8px">Optional content membership dictionaries are checked by /P (AnyOn by default); /VE visibility expressions are not evaluated. The trace for page 1 has no green square and no image.</div>"""

D["f2a367cf-4cd2"] = """<h1>graphics.pdf page 1, drawn by Poppler's pdftoppm</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div style="flex:none">""" + img("/tmp/rend/g-1.png", (90, 60, 790, 770), 390) + """</div>
 <div class="col" style="flex:1;gap:5px">""" + fb("Top row", "DeviceRGB with a red stroke; Indexed; Separation; DeviceN; Lab; ICCBased", "") + fb("Second row", "a green rectangle clipped to 200 × 100; red at alpha 0.5 with Multiply", "") + fb("Curve", "c, v and y with a [6 3] dash", "") + fb("Bottom row", "only the yellow square: the green one is on the hidden layer", "") + fb("Grey and red", "Fm1 and Fm2; the third level is refused", "") + """
 <div class="s">Poppler converts the Separation's CMYK differently from pdf-core's simple formula (Chapter 18); everything else matches the trace.</div></div>
</div>"""

# ============================================================ Chapter 18
def fam(title, items, cls):
    return f'<div class="col" style="flex:1;gap:5px"><div class="box {cls} c b">{title}</div>' + "".join(
        f'<div class="box" style="padding:5px 8px"><span class="b mono" style="font-size:12px">{n}</span> <span class="s">{c}</span><br><span class="s">{d}</span></div>' for n, c, d in items) + "</div>"

D["9f3283f2-6420"] = """<h1>Colour space families</h1>
<div class="row" style="gap:8px;align-items:flex-start">""" + fam("Device", [
    ("DeviceGray", "1", "starts at 0 (black)"), ("DeviceRGB", "3", "starts at 0 0 0"), ("DeviceCMYK", "4", "starts at 0 0 0 1")], "acc") + fam("CIE-based", [
    ("CalGray", "1", "gray with a white point and gamma"), ("CalRGB", "3", "RGB with a matrix"), ("Lab", "3", "L* 0 to 100; a*, b* in /Range"), ("ICCBased", "1, 3 or 4", "an ICC profile; /Alternate if unsupported")], "green") + fam("Special", [
    ("Indexed", "1", "index into a table in a base space"), ("Separation", "1", "one named ink; tint transform to an alternate"), ("DeviceN", "n", "several inks; one function for all"), ("Pattern", "0 or n", "paint with a pattern; uncoloured tiling takes n")], "warm") + """</div>
<div class="s" style="margin-top:8px">CIE-based spaces start at 0, or at the nearest value in range. Separation and DeviceN start at tint 1.0. Indexed starts at index 0. G, RG and K set the space and the colour at once; CS and cs set only the space, and its initial colour.</div>"""

def sw(hexc, label, sub):
    return f'<div class="col" style="gap:3px;align-items:center;flex:1"><div style="width:58px;height:40px;border-radius:6px;border:1px solid #cfd3d9;background:{hexc}"></div><div class="s c mono" style="font-size:10.5px">{label}</div><div class="s c" style="font-size:10.5px">{sub}</div></div>'
D["4d227eae-5d63"] = """<h1>Every colour space ends in RGB for a screen</h1>
<div class="col" style="gap:6px">""" + "".join(
    f'<div class="row" style="gap:6px;align-items:center"><div class="box mono" style="flex:1.2;padding:5px 8px;font-size:11.5px">{a}</div>{RIGHT}<div class="box s" style="flex:2;padding:5px 8px">{b}</div>{RIGHT}<div style="flex:none;width:46px;height:30px;border-radius:5px;border:1px solid #cfd3d9;background:{h}"></div><div class="mono s" style="width:60px">{h}</div></div>'
    for a, b, h in [
        ("/CSI 1 sc", "Indexed: entry 1 of &lt;FF8000 0080FF&gt;, bytes over 255", "#0080ff"),
        ("/CSSep 0.5 sc", "Separation: Type 2 function → CMYK 0 .5 .5 0 → 1 − (c + k) …", "#ff8080"),
        ("/CSN 0.2 0.7 sc", "DeviceN: PostScript function { 1 exch sub exch 1 exch sub exch 1 } → RGB .8 .3 1", "#cc4dff"),
        ("/CSLab 50 20 −30 sc", "Lab → XYZ (two stages of 8.6.5.4) → linear sRGB → sRGB curve", "#7f6daa"),
        ("/CSICC 0 .5 1 sc", "ICCBased: the profile is not applied; its /Alternate DeviceRGB is", "#0080ff")]) + """</div>
<div class="s" style="margin-top:8px">The values are pdf-core's, from the trace of graphics.pdf page 1. scikit-image's lab2rgb gives the same Lab result. The CMYK formula is the simplest one, not a colour-managed conversion.</div>"""

def mini_svg(paths, w=150, h=90):
    return f'<svg width="{w}" height="{h}" viewBox="0 0 {w} {h}"><rect x="0.5" y="0.5" width="{w-1}" height="{h-1}" fill="#fff" stroke="#cfd3d9" rx="6"/>{paths}</svg>'
t2 = mini_svg('<path d="M15 75 C 60 74, 100 60, 135 15" stroke="#2f6fde" stroke-width="2.5" fill="none"/><text x="18" y="20" font-size="11" fill="#5a6270">C0 + x^N (C1 − C0)</text>')
t3 = mini_svg('<path d="M15 75 L75 15" stroke="#2f6fde" stroke-width="2.5"/><path d="M75 15 L135 75" stroke="#4fa476" stroke-width="2.5"/><line x1="75" y1="10" x2="75" y2="82" stroke="#e3a06b" stroke-dasharray="3 3"/><text x="80" y="84" font-size="10" fill="#5a6270">Bounds</text>')
t0 = mini_svg("".join(f'<circle cx="{15+i*30}" cy="{v}" r="4" fill="#e3a06b"/>' for i, v in enumerate([70, 30, 50, 20, 60])) + '<path d="M15 70 L45 30 L75 50 L105 20 L135 60" stroke="#2f6fde" stroke-width="2" fill="none"/>')
t4 = mini_svg('<text x="12" y="22" font-size="11" font-family="DejaVu Sans Mono" fill="#1d2330">{ 1 exch sub }</text><text x="12" y="45" font-size="10.5" fill="#5a6270">stack: 0.25</text><text x="12" y="62" font-size="10.5" fill="#5a6270">→ 0.25 1 → 1 0.25</text><text x="12" y="79" font-size="10.5" fill="#5a6270">→ 0.75</text>')
D["77130af4-56b7"] = """<h1>Four kinds of function</h1>
<div class="row" style="gap:8px">""" + "".join(
    f'<div class="col" style="flex:1;gap:4px;align-items:center">{svg}<div class="b" style="font-size:12.5px">{t}</div><div class="s c">{d}</div></div>'
    for svg, t, d in [(t0, "Type 0: sampled", "a grid of samples; multilinear interpolation"), (t2, "Type 2: exponential", "one input; C0 to C1"),
                      (t3, "Type 3: stitching", "one input; subdomains, each its own function"), (t4, "Type 4: calculator", "PostScript subset: numbers, booleans, if, ifelse")]) + """</div>
<div class="box grey s" style="margin-top:10px">All four clip inputs to /Domain and outputs to /Range. Type 0 maps each input through /Encode into the sample grid and each output through /Decode. A shading or tint transform may also give an array of one-output functions, one per colour component.</div>"""

bits = "".join(f'<span class="mono" style="display:inline-block;width:38px;text-align:center;padding:3px 0;margin:1px;border-radius:4px;background:{c}">{b}</span>' for b, c in [("00", "#fde2e0"), ("01", "#e2f3e6"), ("10", "#e2ebfb"), ("11", "#eeeeee")])
D["3843ebe8-ec98"] = """<h1>From packed samples to colours</h1>
<div class="col" style="gap:8px">
 <div class="row" style="align-items:center;gap:8px"><div class="box mono" style="padding:6px 10px">0x1B = 0001 1011</div>""" + RIGHT + f"""<div class="box" style="padding:6px 10px">{bits}<br><span class="s">four 2-bit samples, most significant bits first</span></div>{RIGHT}
 <div class="row" style="gap:4px">""" + "".join(f'<div style="width:34px;height:34px;border-radius:5px;border:1px solid #cfd3d9;background:{c}"></div>' for c in ["#ff0000", "#00ff00", "#0000ff", "#ffffff"]) + """</div></div>
 <div class="row" style="gap:8px">""" + fb("Rows", "each row starts on a byte boundary: width × components × bits, rounded up to whole bytes", "acc", "flex:1") + fb("Decode", "y = Dmin + x × (Dmax − Dmin) / (2^bits − 1). Default [0 1] per component; Indexed [0 2^bits−1]", "acc", "flex:1.3") + fb("Colour space", "then turns the components into a colour; Indexed images convert each table entry once", "acc", "flex:1") + """</div>
 <div class="row" style="gap:8px">""" + fb("Im4: Decode [1 0 1 0 1 0]", "red and green samples come out cyan and magenta", "warm", "flex:1") + fb("Im5: 16 bits", "0x8000 → 128 of 255", "warm", "flex:1") + fb("Short data", "missing samples read as zero, a choice of this library", "grey", "flex:1") + """</div>
</div>
<div class="s" style="margin-top:8px">Image space puts (0, 0) at the top left; the image fills the unit square of user space, so cm sets its size and place. The pixels pdf-core produces are top row first, like PNG.</div>"""

def px(c, a=255):
    bg = "repeating-conic-gradient(#ddd 0 25%,#fff 0 50%) 0 0/10px 10px"
    return f'<div style="width:30px;height:30px;border-radius:4px;border:1px solid #cfd3d9;background:{bg};position:relative"><div style="position:absolute;inset:0;border-radius:3px;background:{c};opacity:{a/255:.3f}"></div></div>'
D["bdc6cf87-a013"] = """<h1>Four ways to make part of an image transparent</h1>
<div style="display:grid;grid-template-columns:1fr 1fr;gap:8px">""" + "".join(
    f'<div class="box {c}"><span class="b">{t}</span><br><span class="s">{d}</span><div class="row" style="gap:4px;margin-top:6px">{pix}</div></div>' for t, d, c, pix in [
        ("/ImageMask true (stencil)", "1-bit, no colour space. A 0 sample paints the current fill colour; a 1 leaves the page alone. Decode [1 0] swaps them. Im7: 0b11110000 with red set.", "acc", "".join(px("#ff0000", a) for a in [0, 0, 0, 0, 255, 255, 255, 255])),
        ("/Mask [min max …] (colour key)", "a range per component, compared with the raw samples before Decode. Im8 masks pure blue.", "acc", px("#0000ff", 0) + px("#00ff00")),
        ("/Mask stream (explicit mask)", "a separate stencil image; may have a different size. Im9: 0b10 → first pixel masked.", "warm", px("#ff0000", 0) + px("#0000ff")),
        ("/SMask (soft mask image)", "a DeviceGray image whose gray is the alpha. Overrides /Mask and the graphics state's soft mask. Im10: 0x00, 0x80.", "warm", px("#ff0000", 0) + px("#0000ff", 128))]) + """</div>
<div class="s" style="margin-top:8px">Pixels are drawn over a checkerboard to show alpha. The colour samples and the mask images match what pdfimages writes for the same objects; how the masks combine follows Table 89.</div>"""

D["3d287eac-bc73"] = """<h1>One CMYK image, two conversions</h1>
<div class="row" style="gap:14px;align-items:center">
 <div class="box mono" style="flex:1">Im6: two pixels<br>0 0 0 255 &nbsp;(black ink)<br>255 0 0 0 &nbsp;(cyan ink)</div>
 <div class="col" style="flex:1.6;gap:8px">
  <div class="row" style="align-items:center;gap:8px"><div class="b" style="width:120px;font-size:12.5px">pdf-core</div>""" + sw("#000000", "0 0 0", "") + sw("#00ffff", "0 255 255", "") + """<div class="s" style="flex:2">R = 1 − min(1, C + K), and so on</div></div>
  <div class="row" style="align-items:center;gap:8px"><div class="b" style="width:120px;font-size:12.5px">pdfimages -png</div>""" + sw("#231f20", "35 31 32", "") + sw("#00adef", "0 173 239", "") + """<div class="s" style="flex:2">a different, print-like conversion</div></div>
 </div>
</div>
<div class="s" style="margin-top:10px">Neither is wrong: DeviceCMYK says nothing about which inks or paper, so any conversion to a screen is an approximation. Volume 2 returns to this with ICC profiles. The tests pin pdf-core's formula, not Poppler's.</div>"""

# ============================================================ Chapter 19
D["0f4c1202-ee9e"] = """<h1>From string bytes to glyphs, widths and text</h1>
<div class="row" style="gap:6px;align-items:stretch">""" + fb("string bytes", "&lt;41 81 41 80&gt;", "grey mono", "flex:.9") + RIGHT + fb("character codes", "simple fonts: one byte each. Type 0: split by the CMap's codespace ranges", "acc", "flex:1.3") + RIGHT + """
 <div class="col" style="flex:1.6;gap:5px">""" + fb("simple font", "code → glyph name (encoding + Differences)", "", "padding:6px") + fb("composite font", "code → CID (CMap) → glyph (CIDToGIDMap)", "", "padding:6px") + """</div>""" + RIGHT + """
 <div class="col" style="flex:1.4;gap:5px">""" + fb("width", "/Widths, /W, standard 14 metrics", "green", "padding:6px") + fb("text", "ToUnicode, else glyph name via the AGL", "green", "padding:6px") + """</div>
</div>
<div class="s" style="margin-top:10px">Drawing needs the glyph's outline, in the embedded font program; that is Volume 2. Layout and extraction need only the width and the text, which is all this chapter reads.</div>"""

D["26dcc655-426a"] = """<h1>Font types and what each brings</h1>
<div style="display:grid;grid-template-columns:1.1fr 1fr 1fr 1fr;gap:4px;font-size:12px">""" + "".join(
    f'<div class="box {"grey b" if r == 0 else ""}" style="padding:5px 8px">{c}</div>' for r, row in enumerate([
        ("Type", "Codes", "Widths", "Glyphs"),
        ("Type1, MMType1", "1 byte; encoding", "/Widths, or standard 14", "FontFile, FontFile3 /Type1C"),
        ("TrueType", "1 byte; encoding or cmap", "/Widths", "FontFile2"),
        ("Type3", "1 byte; /Differences", "/Widths × /FontMatrix", "content streams in /CharProcs"),
        ("Type0 + CIDFontType0", "CMap: 1 to 4 bytes", "/W, /DW (1000)", "FontFile3 /CIDFontType0C"),
        ("Type0 + CIDFontType2", "CMap: 1 to 4 bytes", "/W, /DW (1000)", "FontFile2 + /CIDToGIDMap")]) for c in row) + """</div>
<div class="row" style="margin-top:10px;gap:8px">""" + fb("text-fonts.pdf", "F1 Helvetica, no widths · F2 Times-Roman with Differences · F3 Type 3 · F4 Type 0 Identity-H · F5 Type 0 with its own CMap", "acc", "flex:2") + fb("Standard 14", "Times, Helvetica, Courier (4 styles each), Symbol, ZapfDingbats", "green", "flex:1.2") + "</div>"

cells = "".join(
    f'<div class="box {c}" style="padding:4px 6px;font-size:11.5px"><span class="mono b">{code}</span><br><span class="mono">{n}</span><br><span class="s">{t}</span></div>'
    for code, n, t, c in [("1", "f_i", "fi", "warm"), ("2", "quotedblleft", "“", "warm"), ("3", "uni20AC", "€", "warm"), ("4", "A.swash", "A", "warm"), ("65", "A", "A", ""), ("128", "Euro", "€", ""), ("150", "endash", "–", ""), ("223", "germandbls", "ß", "")])
D["a548b77e-2fc0"] = """<h1>A simple font's encoding: a base table with Differences on top</h1>
<div class="row" style="gap:10px;align-items:flex-start">
 <div class="col" style="flex:1;gap:6px">""" + fb("/BaseEncoding /WinAnsiEncoding", "256 slots of glyph names, from Annex D", "acc") + fb("/Differences [1 /f_i /quotedblleft /uni20AC /A.swash]", "a code, then names for it and the codes after it", "warm mono") + fb("No /Encoding at all", "Symbol and ZapfDingbats: their own. Otherwise StandardEncoding, unless the font is symbolic and embedded (its program's encoding, not read here)", "grey") + """</div>
 <div class="col" style="flex:1.2;gap:4px"><div class="lbl">F2's result (orange: from Differences)</div><div style="display:grid;grid-template-columns:repeat(4,1fr);gap:4px">""" + cells + """</div></div>
</div>
<div class="s" style="margin-top:8px">The tables in encodings.rs come from pdf.js and were checked against Annex D's Table D.2. In WinAnsiEncoding, every unused code above octal 40 maps to bullet (note 3 of Table D.2).</div>"""

D["1b47f0e8-4368"] = """<h1>Glyph name to text: the AGL algorithm</h1>
<div class="box mono acc c" style="font-size:13px">Lcommaaccent_uni20AC0308_u1040C.alternate</div>
<div class="row" style="gap:8px;margin-top:8px">""" + step(1, "Drop from the first period", "<span class='mono'>.alternate</span> goes") + step(2, "Split on underscores", "three components") + step(3, "Map each, join", "U+013B U+20AC U+0308 U+1040C") + """</div>
<div class="row" style="gap:6px;margin-top:8px">""" + "".join(f'<div class="box {c}" style="flex:1;padding:6px"><span class="b" style="font-size:12px">{t}</span><br><span class="s">{d}</span></div>' for t, d, c in [
    ("ZapfDingbats font?", "its own list first: a9 → ✠", "grey"), ("In the AGL?", "4,281 names: Lcommaaccent → Ļ", "green"),
    ("uni + groups of 4", "uppercase hex, BMP only, no surrogates", "acc"), ("u + 4 to 6 hex", "any scalar value: u1040C", "acc"), ("Otherwise", "nothing", "grey")]) + """</div>
<div class="s" style="margin-top:8px">The example is the specification's own. <span class="mono">f_i</span> becomes "fi" by the same rule; <span class="mono">uni20ac</span> (lower case) maps to nothing.</div>"""

D["0ad95bbc-588a"] = """<h1>A composite font: CMap, CID, CIDFont, glyph</h1>
<div class="row" style="gap:6px;align-items:stretch">
 <div class="col" style="flex:1.3;gap:5px">""" + fb("Type 0 font", "/Encoding: a CMap · /DescendantFonts [one CIDFont] · /ToUnicode", "acc") + fb("CMap codespace", "<span class='mono'>&lt;00&gt;–&lt;80&gt;</span> one byte · <span class='mono'>&lt;8140&gt;–&lt;9FFC&gt;</span> two bytes", "warm") + """</div>""" + RIGHT + """
 <div class="col" style="flex:1.6;gap:4px"><div class="lbl">Splitting &lt;41 81 41 80&gt;</div>""" + "".join(
    f'<div class="row" style="gap:4px;align-items:center"><span class="box mono" style="padding:3px 6px">{c}</span><span class="arrow">→</span><span class="s">{d}</span></div>' for c, d in [
        ("41", "1-byte range matches first → cidrange &lt;00&gt;&lt;7F&gt; 1 → CID 66"), ("81 41", "no 1-byte match; 2-byte range → &lt;8140&gt; 633 → CID 634"), ("80", "cidchar &lt;80&gt; 999 → CID 999")]) + """</div>
</div>
<div class="row" style="gap:6px;margin-top:10px">""" + fb("CIDFont /W", "<span class='mono'>c [w1 w2 …]</span> or <span class='mono'>first last w</span>; else /DW, default 1000", "green", "flex:1") + fb("CIDToGIDMap", "Type 2 only: CID → glyph index; /Identity by default", "green", "flex:1") + fb("Identity-H / -V", "two-byte codes, CID = code. For embedded fonts only", "grey", "flex:1") + fb("Other predefined CMaps", "Adobe's data files; not bundled, so read as 2 bytes with a warning", "grey", "flex:1") + "</div>"

D["56dd150e-2ad7"] = """<h1>Placing glyphs: text matrix, advance, TJ adjustment</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div class="col" style="flex:1.2;gap:6px">
  <div class="box mono grey" style="font-size:12px;line-height:1.8">BT /F1 12 Tf 72 720 Td … <br>0 −20 Td [(W) 120 (orld)] TJ</div>
  """ + fb("After each glyph", "tx = ((w0 − Tj/1000) × Tfs + Tc + Tw) × Th<br>Tm ← translate(tx, 0) × Tm", "acc mono") + fb("Tw", "only for the single-byte code 32, never inside multi-byte codes", "warm") + fb("Td / TD / T* / ' / \"", "move the line matrix Tlm and reset Tm to it; TD also sets TL = −ty", "") + """
 </div>
 <div class="col" style="flex:1;gap:4px"><div class="lbl">Line 2, Helvetica 12 pt</div>""" + "".join(
    f'<div class="row" style="gap:6px;align-items:center"><span class="box mono" style="padding:3px 7px;width:46px;text-align:center">{g}</span><span class="s">{d}</span></div>' for g, d in [
        ("W", "at x = 72; W is 944 units: +11.328"), ("120", "TJ number: −120/1000 × 12 = −1.44"), ("o", "at 81.888"), ("…", "orld kerned")]) + """
  <svg width="270" height="60" viewBox="0 0 270 60"><line x1="10" y1="45" x2="260" y2="45" stroke="#cfd3d9"/><text x="10" y="40" font-size="34" font-family="Arial">W</text><text x="49" y="40" font-size="34" font-family="Arial" fill="#2f6fde">orld</text><line x1="10" y1="50" x2="10" y2="58" stroke="#e3a06b" stroke-width="2"/><line x1="54" y1="50" x2="54" y2="58" stroke="#e3a06b" stroke-width="2"/><line x1="49" y1="50" x2="49" y2="58" stroke="#2f6fde" stroke-width="2"/></svg>
  <div class="s">orange: where W's advance ends; blue: where o starts</div>
 </div>
</div>"""

D["93d3f46a-72a4"] = """<h1>Where the text comes from, in order</h1>
<div class="col" style="gap:6px">""" + step(1, "/ActualText on a marked-content sequence", "replaces the text of every glyph inside it: Chrome wraps one Chinese glyph in /Span &lt;&lt; /ActualText (文) &gt;&gt; BDC") + step(2, "/ToUnicode CMap", "bfchar and bfrange map codes to UTF-16; one code may give several characters") + step(3, "Glyph name through the AGL", "simple fonts with standard encodings or Differences names") + step(4, "A predefined CMap's character collection", "registry–ordering–UCS2 tables; not bundled in pdf-core") + step(5, "Nothing", "U+FFFD, counted as unmapped") + """</div>
<div class="row" style="gap:8px;margin-top:8px">""" + fb("text-fonts.pdf", "12 characters from ToUnicode, the rest from glyph names, none unmapped", "green", "flex:1") + fb("chrome-graphics.pdf", "all 116 from ToUnicode or ActualText: Chrome writes ToUnicode for every font, even its Type 3 fonts", "green", "flex:1") + "</div>"

D["517d22e3-c637"] = """<h1>Glyphs in, lines out</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div style="flex:none">""" + img("/tmp/rend/t-1.png", (95, 80, 420, 740), 250) + """</div>
 <div class="col" style="flex:1;gap:6px">
  <div class="box mono grey" style="font-size:11.5px;line-height:1.55">Hello, World!<br>World kerned<br>a b<br>squeezed<br>line one<br>line two<br>line three<br>spaced out up<br>invisible text<br>fi“€A<br>■▲<br>Ωμέγα αβ<br>ABCΩ<br>In a form</div>
  """ + fb("Rules (this library's own)", "content order · new line when the baseline moves more than half the glyph size · a space when the gap is more than 0.15 of it", "acc") + fb("Same as pdftotext -raw", "line for line, for this page and chrome-graphics.pdf", "green") + """
 </div>
</div>
<div class="s" style="margin-top:6px">Left: Poppler's rendering. The invisible line (Tr 3) is extracted but not drawn; Poppler's substitute for Times-Roman has no € or A.swash, but the text is still known.</div>"""

# ============================================================ Chapter 20
D["701d20d9-77de"] = """<h1>Three ways to paint something that is not one colour</h1>
<div class="row" style="gap:8px;align-items:stretch">""" + "".join(
    f'<div class="col box {c}" style="flex:1;gap:4px"><span class="b">{t}</span><span class="mono" style="font-size:11.5px">{code}</span><span class="s">{d}</span></div>' for t, code, d, c in [
        ("sh operator", "q … re W n /ShAx sh Q", "paints a shading over the whole clip; the current colour is not used", "acc"),
        ("Shading pattern", "/Pattern cs /PRad scn … f", "a shading used as a paint: whatever is filled or stroked shows the gradient", "warm"),
        ("Tiling pattern", "/Pattern cs /PTile scn … f", "a small cell, repeated every XStep × YStep; coloured (PaintType 1) or uncoloured (2)", "green")]) + """</div>
<div class="row" style="gap:8px;margin-top:8px">""" + fb("Pattern matrix", "maps pattern space to the default space of the pattern's parent content stream, not to the CTM in force when it is used", "grey", "flex:1.4") + fb("Uncoloured tiling", "[/Pattern /DeviceRGB] as the colour space; scn gives the colour, then the pattern name", "grey", "flex:1") + "</div>"

def shade_svg(kind):
    if kind == 1:
        g = '<defs><linearGradient id="a1" x1="0" y1="1" x2="1" y2="0"><stop offset="0" stop-color="#e53935"/><stop offset="1" stop-color="#fdd835"/></linearGradient></defs><rect x="10" y="10" width="100" height="60" fill="url(#a1)"/>'
    elif kind == 2:
        g = '<defs><linearGradient id="a2"><stop offset="0" stop-color="#e53935"/><stop offset=".5" stop-color="#fdd835"/><stop offset="1" stop-color="#1e5bb3"/></linearGradient></defs><rect x="10" y="10" width="100" height="60" fill="url(#a2)"/>'
    elif kind == 3:
        g = '<defs><radialGradient id="a3"><stop offset="0" stop-color="#fff"/><stop offset="1" stop-color="#2e7d32"/></radialGradient></defs><rect x="10" y="10" width="100" height="60" fill="#2e7d32"/><circle cx="60" cy="40" r="30" fill="url(#a3)"/>'
    elif kind in (4, 5):
        pts = "10,70 60,10 110,70" if kind == 4 else "10,70 60,10 110,10"
        g = f'<polygon points="{pts}" fill="#e9f1fd" stroke="#2f6fde"/>' + ("" if kind == 4 else '<polygon points="10,70 110,70 110,10" fill="#e8f6ee" stroke="#4fa476"/>') + "".join(f'<circle cx="{x}" cy="{y}" r="4" fill="{c}"/>' for (x, y), c in zip([(10, 70), (60, 10), (110, 70)] if kind == 4 else [(10, 70), (60, 10), (110, 10), (110, 70)], ["#e53935", "#1e5bb3", "#4fa476", "#fdd835"]))
    else:
        g = '<path d="M10 70 C 30 50, 40 60, 60 70 C 80 60, 95 50, 110 70 L110 10 C 90 25, 75 15, 60 10 C 40 20, 25 15, 10 10 Z" fill="#fdf1e7" stroke="#e3a06b"/>' + ('<path d="M35 15 L35 65 M85 15 L85 65" stroke="#e3a06b" stroke-dasharray="2 2"/>' if kind == 7 else "")
    return f'<svg width="120" height="80" viewBox="0 0 120 80">{g}</svg>'
D["8392494a-4c26"] = """<h1>The seven shading types</h1>
<div style="display:grid;grid-template-columns:repeat(4,1fr);gap:6px">""" + "".join(
    f'<div class="box c" style="padding:6px">{shade_svg(k)}<br><span class="b" style="font-size:12px">{k}. {n}</span><br><span class="s">{d}</span></div>' for k, n, d in [
        (1, "Function-based", "colour = f(x, y) over /Domain, placed by /Matrix"), (2, "Axial", "colour along a line, /Extend past the ends"),
        (3, "Radial", "between two circles; later circles cover earlier"), (4, "Free-form triangles", "vertices with colours; flags join triangles"),
        (5, "Lattice triangles", "a grid of vertices, /VerticesPerRow"), (6, "Coons patches", "12 control points: four curved edges; colours at the corners"),
        (7, "Tensor-product patches", "16 control points; type 6 is its special case")]) + """<div class="box grey s" style="padding:8px">Types 1 to 3 are dictionaries with a /Function. Types 4 to 7 are streams of packed vertex data: /BitsPerCoordinate, /BitsPerComponent, /BitsPerFlag, /Decode. pdf-core evaluates 1 to 3 at any point and lists 4 to 7.</div></div>"""

D["b41d13dc-1eff"] = """<h1>Axial and radial: from a point to a colour</h1>
<div class="row" style="gap:12px">
 <div class="col" style="flex:1;gap:6px">
  <svg width="300" height="120" viewBox="0 0 300 120"><defs><linearGradient id="g"><stop offset="0" stop-color="#e53935"/><stop offset=".5" stop-color="#fdd835"/><stop offset="1" stop-color="#1e5bb3"/></linearGradient></defs>
  <rect x="50" y="20" width="200" height="60" fill="url(#g)"/><rect x="10" y="20" width="40" height="60" fill="#e53935" opacity=".35"/><rect x="250" y="20" width="40" height="60" fill="#1e5bb3" opacity=".35"/>
  <line x1="50" y1="100" x2="250" y2="100" stroke="#1d2330" stroke-width="1.5"/><circle cx="50" cy="100" r="3"/><circle cx="250" cy="100" r="3"/><circle cx="100" cy="100" r="3" fill="#2f6fde"/>
  <text x="38" y="117" font-size="10">x0=72</text><text x="230" y="117" font-size="10">x1=272</text><text x="86" y="93" font-size="10" fill="#2f6fde">s=0.25</text><text x="12" y="14" font-size="10" fill="#5a6270">Extend</text><text x="252" y="14" font-size="10" fill="#5a6270">Extend</text></svg>
  <div class="box mono acc" style="font-size:11.5px">s = ((x1−x0)(x−x0) + (y1−y0)(y−y0)) / |p1 − p0|²<br>t = t0 + (t1 − t0) s</div>
  <div class="s">ShAx: s = 0.25 gives t = 0.25, the first half of a stitching function: orange (1, 0.5, 0).</div>
 </div>
 <div class="col" style="flex:1;gap:6px">
  <svg width="300" height="120" viewBox="0 0 300 120"><circle cx="150" cy="60" r="55" fill="#2e7d32" opacity=".15" stroke="#2e7d32"/><circle cx="150" cy="60" r="30" fill="none" stroke="#2e7d32" stroke-dasharray="3 3"/><circle cx="150" cy="60" r="3"/><circle cx="176" cy="75" r="3" fill="#2f6fde"/><text x="180" y="78" font-size="10" fill="#2f6fde">p</text><text x="155" y="20" font-size="10">r1</text></svg>
  <div class="box mono acc" style="font-size:11.5px">centre and radius move linearly with s;<br>solve |p − c(s)| = r(s), take the largest s</div>
  <div class="s">A quadratic in s. The largest root wins because later circles are painted over earlier ones. /Extend decides what happens outside 0 to 1.</div>
 </div>
</div>"""

def blend_py(mode, cb, cs):
    import math
    hl = lambda b, s: b * 2 * s if s <= .5 else b + (2 * s - 1) - b * (2 * s - 1)
    return {"Normal": cs, "Multiply": cb * cs, "Screen": cb + cs - cb * cs, "Overlay": hl(cs, cb), "Darken": min(cb, cs), "Lighten": max(cb, cs),
            "ColorDodge": min(1, cb / (1 - cs)) if cs < 1 else 1, "ColorBurn": 1 - min(1, (1 - cb) / cs) if cs > 0 else 0, "HardLight": hl(cb, cs),
            "SoftLight": cb - (1 - 2 * cs) * cb * (1 - cb) if cs <= .5 else cb + (2 * cs - 1) * ((((16 * cb - 12) * cb + 4) * cb if cb <= .25 else math.sqrt(cb)) - cb),
            "Difference": abs(cb - cs), "Exclusion": cb + cs - 2 * cb * cs}[mode]
def blend_strip(mode):
    src = (0.95, 0.72, 0.02)  # the source colour, #f2b705
    stops = []
    for i in range(11):
        cb = i / 10
        r, g, b = (blend_py(mode, cb, c) for c in src)
        stops.append(f'<stop offset="{i/10}" stop-color="rgb({round(r*255)},{round(g*255)},{round(b*255)})"/>')
    return f'<svg width="130" height="22"><defs><linearGradient id="b{mode}">{"".join(stops)}</linearGradient></defs><rect width="130" height="22" rx="4" fill="url(#b{mode})"/></svg>'
D["0a4e5bb9-dab8"] = """<h1>The separable blend modes, over a gray backdrop</h1>
<div class="row" style="gap:6px;align-items:center;margin-bottom:6px"><span class="s" style="width:92px">backdrop</span><svg width="130" height="14"><defs><linearGradient id="bk"><stop offset="0" stop-color="#000"/><stop offset="1" stop-color="#fff"/></linearGradient></defs><rect width="130" height="14" rx="3" fill="url(#bk)"/></svg><span class="s">black to white, source</span><div style="width:22px;height:14px;background:#f2b705;border-radius:3px"></div><span class="s">#f2b705</span></div>
<div style="display:grid;grid-template-columns:1fr 1fr;gap:4px 16px">""" + "".join(
    f'<div class="row" style="gap:6px;align-items:center"><span class="mono" style="width:92px;font-size:12px">{m}</span>{blend_strip(m)}<span class="s" style="font-size:10.5px">{d}</span></div>' for m, d in [
        ("Normal", "source wins"), ("Multiply", "cb × cs: darkens"), ("Screen", "cb + cs − cb·cs"), ("Overlay", "HardLight(cs, cb)"), ("Darken", "min"), ("Lighten", "max"),
        ("ColorDodge", "cb / (1 − cs)"), ("ColorBurn", "1 − (1 − cb)/cs"), ("HardLight", "multiply or screen"), ("SoftLight", "gentler HardLight"), ("Difference", "|cb − cs|"), ("Exclusion", "cb + cs − 2·cb·cs")]) + """</div>
<div class="s" style="margin-top:8px">Strips computed from Table 136's formulas, the same ones paint::blend implements. Compatible behaves as Normal. Hue, Saturation, Color and Luminosity work on the whole colour and are left to Volume 2.</div>"""

D["f88118c3-12f8"] = """<h1>Soft masks and transparency groups</h1>
<div class="row" style="gap:10px;align-items:flex-start">
 <div class="col" style="flex:1;gap:5px"><div class="lbl">GSsoft: a luminosity soft mask</div>""" + fb("ExtGState", "/SMask &lt;&lt; /S /Luminosity /G … &gt;&gt;", "acc mono") + DOWN + fb("/G: a transparency group XObject", "draws a gray axial shading, white to black", "warm") + DOWN + fb("luminosity → mask", "white = opaque, black = transparent; /BC backdrop, /TR transfer", "") + DOWN + fb("the blue fill fades out", "everything painted while the mask is set", "green") + """</div>
 <div class="col" style="flex:1;gap:5px"><div class="lbl">FmGroup: an isolated group</div>""" + fb("Form /Group", "&lt;&lt; /S /Transparency /CS /DeviceRGB /I true /K false &gt;&gt;", "acc mono") + fb("/I isolated", "composite against a transparent backdrop, not the page", "") + fb("/K knockout", "later objects overwrite earlier ones instead of compositing", "") + fb("/CS", "the space blending happens in; inherited if absent", "") + fb("inside", "red, then blue at ca 0.6 with Screen", "green") + """</div>
</div>
<div class="s" style="margin-top:8px">Blending: Cr = (1 − αs/αr) Cb + (αs/αr) [(1 − αb) Cs + αb B(Cb, Cs)]. The inventory reports masks and groups; compositing them into pixels is Volume 2.</div>"""

D["014e29ee-74df"] = """<h1>graphics.pdf page 3, drawn by Poppler's pdftoppm</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div style="flex:none">""" + img("/tmp/rend/g-3.png", (90, 60, 790, 1000), 380) + """</div>
 <div class="col" style="flex:1;gap:5px">""" + fb("Axial (sh)", "stitched red → yellow → blue, extended both ways", "") + fb("Radial pattern", "white centre to green, /Extend [false true]", "") + fb("Tiling", "coloured cell; uncoloured cell in red; function-based shading from a 2 × 2 sampled function", "") + fb("Soft mask", "blue fading to nothing", "") + fb("Group", "red and blue overlapping with Screen", "") + fb("Mesh", "one Gouraud triangle", "") + """</div>
</div>"""

D["a35071c3-771c"] = """<h1>How Chrome writes CSS paint as PDF</h1>
<div class="row" style="gap:12px;align-items:flex-start">
 <div style="flex:none">""" + img("/tmp/rend/c-1.png", (20, 20, 330, 510), 250) + """</div>
 <div class="col" style="flex:1;gap:5px">""" + fb("Page", "0.24 0 0 −0.24 0 842.88 cm, then one form XObject marked as an isolated transparency group", "acc") + fb("linear- and radial-gradient", "shading patterns /P3 (axial) and /P5 (radial), used with scn and f", "") + fb("opacity: .5", "a nested group drawn after gs with /ca 0.5", "") + fb("mix-blend-mode: multiply", "a nested group drawn after gs with /BM /Multiply", "") + fb("Text", "Type 0 fonts with Identity-H and ToUnicode; the two Chinese glyphs in Type 3 fonts, one wrapped in /ActualText", "green") + """</div>
</div>
<div class="s" style="margin-top:6px">From pdfx ops, pdfx paint and pdfx fonts on chrome-graphics.pdf, made with Chrome for Testing 158.</div>"""
