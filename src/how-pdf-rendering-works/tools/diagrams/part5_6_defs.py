# Parts V and VI diagrams for How PDF Rendering Works (Chapters 11 to 15).
# Executed by build3.py, which supplies D, CSS, step() and REND.
import base64
import io
from PIL import Image


def fb(t, s="", cls="", style=""):
    return f'<div class="box {cls}" style="{style}"><span class="b">{t}</span>' + (f'<br><span class="s">{s}</span>' if s else "") + "</div>"


DOWN = '<div class="c arrow">↓</div>'
RIGHT = '<div class="arrow" style="align-self:center">→</div>'


def img(path, crop=None, width=300, border=True, crisp=False):
    im = Image.open(path)
    if crop:
        im = im.crop(crop)
    buf = io.BytesIO()
    im.save(buf, "PNG")
    cls = ["embed-img"]
    if not border:
        cls.append("no-border")
    if crisp:
        cls.append("crisp")
    return f'<img class="{" ".join(cls)}" style="width:{width}px" src="data:image/png;base64,{base64.b64encode(buf.getvalue()).decode()}">'


# ============================================================ Updated Figure 0.1
D["e4a19c20-4b11"] = """<h1>Volume 2: eight parts from content stream to Quire pixels</h1>
<div class="box grey" style="margin-bottom:10px;padding:8px 12px">
  <span class="b">Volume 1 (pdf-core)</span> <span class="s">— parses file, decrypts streams, resolves resources, runs <code>Interpreter</code> → emits <code>Device</code> callbacks</span>
</div>
<div style="display:grid;grid-template-columns:1fr 1fr;gap:8px">""" + "".join([
    fb("Part I · From Objects to Pixels (Ch. 1–2)", "Device trait, page transforms, premultiplied Pixmap, pixel diffs — published", "acc"),
    fb("Part II · Geometry (Ch. 3–6)", "Bézier flattening, analytic scanline fill, stroking, clipping — published", "acc"),
    fb("Part III · Color (Ch. 7–8)", "CIE/Bradford, pure-Rust ICC via moxcms, BPC, Separation, overprint — published", "acc"),
    fb("Part IV · Images (Ch. 9–10)", "JPEG, JPEG 2000, JBIG2, CCITT codecs, resampling &amp; /Matte masks — published", "acc"),
    fb("Part V · Text (Ch. 11–13)", "TrueType/CFF/Type 1 via skrifa, glyph cache, Tr 0–7, Type 3 &amp; fallback — published", "acc"),
    fb("Part VI · Paint (Ch. 14–15)", "Shading Types 1–7 (axial, radial, Gouraud, Coons, tensor) &amp; tiling patterns — published", "acc"),
    fb("Part VII · Transparency (Ch. 16–17)", "All 16 blend modes, isolated &amp; knockout groups, alpha &amp; luminosity SMasks", "grey"),
    fb("Part VIII · Into Quire (Ch. 18–21)", "Annotations &amp; forms, tiles &amp; threads, reference pixel-diff suite, GPU look-ahead", "grey"),
]) + """</div>
<div class="s" style="margin-top:10px">Teal cards are complete and verified in this release (six pure-Rust permissive crates, zero duplicates, Rust 1.85 MSRV). Gray cards follow in Milestone 4.</div>"""


# ============================================================ Chapter 11
D["1a8d4e21-3f90"] = """<h1>From PDF character codes to vector glyph outlines via skrifa</h1>
<div class="row" style="gap:8px;align-items:stretch">
  <div class="col" style="flex:1.08;gap:7px">""" + \
    fb("1. PDF Font Program (§9.9)", "<b>FontFile2</b>: TrueType <code>glyf</code> (quadratic)<br><b>FontFile3</b>: OpenType, bare <code>Type1C</code>, <code>CIDFontType0C</code><br><b>FontFile</b>: PostScript Type 1 (<code>eexec</code> + PFB framing)", "blue") + \
    fb("2. Character Code → GlyphId", "<b>Type 0</b>: CMap → CID → <code>/CIDToGIDMap</code> (or CFF CID)<br><b>TrueType (§9.6.5.4)</b>: non-symbolic (3,1) Unicode / <code>post</code> / (1,0); symbolic (3,0)<br><b>Type 1 / CFF</b>: glyph name → native PS encoding", "acc") + """
  </div>""" + RIGHT + """
  <div class="col" style="flex:0.95;gap:7px;justify-content:center">""" + \
    fb("3. skrifa::ScalerFont + PathSink", "<code>move_to</code>, <code>line_to</code>, <code>curve_to</code>, <code>close</code>.<br><code>quad_to</code> elevates quadratic (p0, q, p2) to exact cubic:<br><span class='mono'>c1 = p0 + ⅔(q−p0), c2 = p2 + ⅔(q−p2)</span>", "warm") + DOWN + \
    fb("4. Unified Rasterizer &amp; Stroker", "Normalized by <code>1 / units_per_em</code> → concatenated with <code>T_rm × page_matrix</code> → feeds Ch. 3–6 pipeline!", "green") + """
  </div>
</div>"""


D["2b9e5f32-4a01"] = f"""<h1>All four embedded PDF font formats rendered by pdf-render</h1>
<div class="row" style="gap:10px;align-items:flex-start;justify-content:space-between">
  <div class="col" style="gap:5px;align-items:center;flex:1.2">
    <div class="lbl">TrueType (FontFile2)</div>
    {img(f"{REND}/tr-p1-ours.png", crop=(42, 48, 326, 206), width=176)}
    <div class="s c">Quadratic <code>glyf</code> → cubic</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:0.95">
    <div class="lbl">Bare CFF (Type1C)</div>
    {img(f"{REND}/tr-p1-ours.png", crop=(336, 48, 520, 206), width=124)}
    <div class="s c">Type 2 cubic charstrings</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:0.8">
    <div class="lbl">Type 1 (FontFile)</div>
    {img(f"{REND}/tr-p1-ours.png", crop=(556, 48, 704, 206), width=102)}
    <div class="s c"><code>eexec</code> decrypted</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1.15">
    <div class="lbl">Type 0 + CIDToGIDMap</div>
    {img(f"{REND}/tr-p1-ours.png", crop=(718, 48, 976, 206), width=168)}
    <div class="s c">Binary CID → GID stream</div>
  </div>
</div>"""


# ============================================================ Chapter 12
D["3c0f6a43-5b12"] = f"""<h1>Subpixel glyph caching and unhinted vs. auto-hinted outlines</h1>
<div class="row" style="gap:12px;align-items:stretch">
  <div class="col" style="flex:1.1;gap:8px">""" + \
    fb("GlyphCacheKey (4 × 4 subpixel phases)", "<span class='mono'>(font_id, gid, mat[4] @ 1/16 px, sub_x ∈ 0..4, sub_y ∈ 0..4, hint_mode)</span><br>Quantizing origin to quarter-pixel bins keeps kerning crisp while capping unique bitmaps per glyph to 16.", "acc") + \
    fb("Bounded memory &amp; fast path", "Caches filled glyphs up to 128 ppem (capped at 4,096 entries / 16 MiB). Display headlines, stroked glyphs, and pattern fills bypass the cache and rasterize directly.", "grey") + f"""
  </div>
  <div class="col" style="flex:0.95;gap:8px;align-items:center;justify-content:center">
    <div class="row" style="gap:10px;align-items:flex-start">
      <div class="col" style="gap:4px;align-items:center">
        <div class="lbl">HintMode::None (4×)</div>
        {img(f"{REND}/tr-p1-ours.png", crop=(50, 160, 96, 198), width=124, crisp=True)}
        <div class="s c">Pure PDF vector edges</div>
      </div>
      <div class="col" style="gap:4px;align-items:center">
        <div class="lbl">HintMode::Auto (4×)</div>
        {img(f"{REND}/tr-p1-auto.png", crop=(50, 160, 96, 198), width=124, crisp=True)}
        <div class="s c">Light vertical grid-fit</div>
      </div>
    </div>
    <div class="s c">11 pt DejaVu Sans at 144 DPI (22 ppem) cropped 4× to show vertical stem sharpening.</div>
  </div>
</div>"""


D["4d1a7b54-6c23"] = f"""<h1>All eight PDF text rendering modes (Tr 0–7, ISO 32000-2 Table 104)</h1>
<div class="col" style="gap:10px;align-items:center">
  {img(f"{REND}/tr-p1-ours.png", crop=(36, 250, 1020, 502), width=620)}
  <div style="display:grid;grid-template-columns:repeat(4,1fr);gap:6px;width:100%">""" + "".join([
      fb("Tr 0 · Fill", "Solid fill with <code>gs.fill</code>", "acc", "padding:6px 8px"),
      fb("Tr 1 · Stroke", "Outline stroke in user space", "warm", "padding:6px 8px"),
      fb("Tr 2 · Fill + Stroke", "Fill first, then stroke on top", "blue", "padding:6px 8px"),
      fb("Tr 3 · Invisible", "Advances Tm; paints nothing", "grey", "padding:6px 8px"),
      fb("Tr 4 · Fill + Clip", "Accumulates clip until ET", "acc", "padding:6px 8px"),
      fb("Tr 5 · Stroke + Clip", "Stroke + gradient through clip", "warm", "padding:6px 8px"),
      fb("Tr 6 · Fill+Stroke+Clip", "Both paints + ET clip union", "blue", "padding:6px 8px"),
      fb("Tr 7 · Clip only", "Invisible glyph masks shading", "green", "padding:6px 8px"),
  ]) + """</div>
</div>"""


D["5e2b8c65-7d34"] = f"""<h1>Text state geometry: Tz scaling, Tc tracking, Ts rise, and Tm rotation</h1>
<div class="row" style="gap:12px;align-items:center">
  <div class="col" style="gap:5px;align-items:center">
    {img(f"{REND}/tr-p1-ours.png", crop=(42, 560, 700, 816), width=400)}
  </div>
  <div class="col" style="flex:1;gap:8px">
    {fb("Text Rendering Matrix (T_rm)", "<span class='mono'>T_rm = [T_fs·T_h  0  0  T_fs  0  T_rise] × T_m × CTM</span><br>All horizontal scaling (<code>Tz</code>), rise (<code>Ts</code>), and rotation (<code>Tm</code>) fold into one 2×3 affine matrix per glyph (§9.4.4).", "acc")}
    {fb("Advance vs. outline", "<code>Tc</code> and <code>Tw</code> shift <code>T_m</code> between glyphs without stretching shapes, while <code>Tz 75</code> and <code>Tz 130</code> scale the glyph outlines themselves.", "warm")}
  </div>
</div>"""


# ============================================================ Chapter 13
D["6f3c9d76-8e45"] = f"""<h1>Type 3 user-defined glyph procedures: d0 (colored) vs. d1 (uncolored)</h1>
<div class="row" style="gap:12px;align-items:center">
  <div class="col" style="flex:1.05;gap:8px">
    {fb("d0 · Colored glyph (§9.6.4)", "Stream sets its own colors (teal square + gold inner square). Enclosing text color does not override it.", "acc")}
    {fb("d1 · Uncolored glyph (§9.6.4)", "Sets <code>uncolored = true</code>: color operators inside the glyph stream are ignored so the exact same diamond paints teal once and crimson next.", "warm")}
    {fb("Re-entrant CTM", "<code>Interpreter::type3_glyph</code> saves state and sets <code>gs.ctm = FontMatrix × T_rm</code> so normal path and image ops paint the glyph.", "grey")}
  </div>
  <div class="col" style="gap:8px;align-items:center">
    <div class="lbl">text-render.pdf (d0 emblem + d1 teal &amp; red)</div>
    {img(f"{REND}/tr-p1-ours.png", crop=(740, 580, 1050, 770), width=230)}
    <div class="lbl">text-fonts.pdf (d1 black square + d0 red triangle)</div>
    {img(f"{REND}/text-fonts-ours.png", crop=(125, 560, 275, 650), width=170)}
  </div>
</div>"""


D["7a4d0e87-9f56"] = f"""<h1>Standard 14 substitution: SystemFontResolver vs. Poppler on macOS</h1>
<div class="row" style="gap:10px;align-items:flex-start">
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">pdf-render (TTC weight/style matching)</div>
    {img(f"{REND}/tr-p2-ours.png", crop=(24, 24, 1056, 480), width=306)}
    <div class="s c">Selects true Bold, Oblique, and Italic faces inside macOS <code>.ttc</code> collections + metrics-matched width scaling.</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">Poppler pdftoppm 26.12.0</div>
    {img(f"{REND}/tr-pop-2.png", crop=(24, 24, 1056, 480), width=306)}
    <div class="s c">Identical Symbol, ZapfDingbats, and <code>/Differences</code> (€, fi, —, “”); local fontconfig fell back to Regular for Bold/Oblique.</div>
  </div>
</div>"""


# ============================================================ Chapter 14
D["8b5e1f98-0a67"] = f"""<h1>Analytic shadings: Function-based (1), Axial (2), and Radial (3)</h1>
<div class="row" style="gap:10px;align-items:flex-start;justify-content:space-between">
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">Type 1 · Function-based</div>
    {img(f"{REND}/ps-p1-ours.png", crop=(48, 48, 364, 274), width=196)}
    <div class="s c">Inverts <code>Matrix × CTM</code> → Type 4 PS wave in <code>[0,1]²</code></div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">Type 2 · Axial + Extend</div>
    {img(f"{REND}/ps-p1-ours.png", crop=(382, 48, 698, 274), width=196)}
    <div class="s c">3-stop stitching; <code>Extend [false true]</code> leaves corner white</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">Type 3 · Radial + Background</div>
    {img(f"{REND}/ps-p1-ours.png", crop=(716, 48, 1032, 274), width=196)}
    <div class="s c">Largest quadratic root <code>s</code> with <code>r(s) ≥ 0</code> over navy <code>/Background</code></div>
  </div>
</div>
<div class="box grey s" style="margin-top:10px">Radial solver (§8.7.4.5.4): solves <code>A·s² − 2B·s + C = 0</code> where <code>A = Δx² + Δy² − Δr²</code>, testing roots from largest to smallest so outer circles cleanly paint over inner ones.</div>"""


D["9c6f2a09-1b78"] = f"""<h1>Triangle mesh shadings: Free-form (Type 4) and Lattice (Type 5)</h1>
<div class="row" style="gap:12px;align-items:flex-start">
  <div class="col" style="gap:6px;align-items:center;flex:1">
    <div class="lbl">Type 4 · Free-form Gouraud (flags 0, 1, 2)</div>
    {img(f"{REND}/ps-p1-ours.png", crop=(64, 290, 490, 565), width=296)}
    <div class="s c">Flag <code>0</code> starts a triangle <code>(a,b,c)</code>; flag <code>1</code> connects to <code>(b,c)</code>; flag <code>2</code> fans around <code>(a,c)</code>.</div>
  </div>
  <div class="col" style="gap:6px;align-items:center;flex:1">
    <div class="lbl">Type 5 · Lattice Gouraud (VerticesPerRow = 3)</div>
    {img(f"{REND}/ps-p1-ours.png", crop=(550, 290, 1034, 565), width=296)}
    <div class="s c">No edge flags: each adjacent row quad splits into 2 Gouraud triangles with top-left edge tie-breaking.</div>
  </div>
</div>"""


D["0d7a3b10-2c89"] = f"""<h1>Bicubic patch meshes: Coons (Type 6) and Tensor-product (Type 7)</h1>
<div class="row" style="gap:12px;align-items:flex-start">
  <div class="col" style="gap:6px;align-items:center;flex:1">
    <div class="lbl">pdf-render (Types 6 &amp; 7)</div>
    {img(f"{REND}/ps-p1-ours.png", crop=(36, 570, 1044, 845), width=306)}
    <div class="s c">Left: 2-patch Coons wave (flag 2 edge share). Right: 16-pt Tensor patch with pulled interior highlight.</div>
  </div>
  <div class="col" style="gap:6px;align-items:center;flex:1">
    <div class="lbl">Poppler pdftoppm 26.12.0</div>
    {img(f"{REND}/ps-pop-1.png", crop=(36, 570, 1044, 845), width=306)}
    <div class="s c">Full 7-shading page matches Poppler at <b>RMSE 8.953</b> with only <b>0.32%</b> of pixels differing by &gt; 12.</div>
  </div>
</div>
<div class="box acc s" style="margin-top:10px">Unifying insight (§8.7.4.5.8): every 12-point Coons patch promotes algebraically to a 16-point bicubic Tensor-product patch via <code>p11 = (−4p00 + 6(p01+p10) − 2(p03+p30) + 3(p31+p13) − p33)/9</code>, so Types 6 and 7 share one adaptive Bernstein tessellator!</div>"""


# ============================================================ Chapter 15
D["1e8b4c21-3d9a"] = """<h1>Tiling pattern pipeline: parent space, fast cell cache, and exact re-entry</h1>
<div class="row" style="gap:8px;align-items:stretch">
  <div class="col" style="flex:1.05;gap:7px">""" + \
    fb("Parent Content Stream Space (§8.7.2)", "<code>pat_to_dev = Pattern.Matrix × parent_ctm × page_matrix</code><br>Anchored to the page or enclosing Form XObject — immune to <code>cm</code> transforms applied to the filled path!", "blue") + \
    fb("PaintType 1 vs. PaintType 2 (§8.7.3)", "<b>PaintType 1 (Colored)</b>: cell stream specifies its own colors.<br><b>PaintType 2 (Uncolored)</b>: runs with <code>uncolored = true</code> using the underlying color supplied to <code>scn</code>/<code>SCN</code>.", "warm") + """
  </div>""" + RIGHT + """
  <div class="col" style="flex:1;gap:7px">""" + \
    fb("Fast Path · Cached Offscreen Cell", "Axis-aligned, non-overlapping tiles render <b>once</b> into a transparent cell <code>Pixmap</code> and blit across every covered tile.", "acc") + \
    fb("Exact Path · Direct Re-entrant Stamp", "Rotated, sheared, fractional-step, or overlapping cells run <code>Interpreter::run_with_state</code> per visible tile clipped to its <code>/BBox</code> (depth cap 8, max 4,096 tiles).", "green") + """
  </div>
</div>"""


D["2f9c5d32-4eab"] = f"""<h1>Tiling patterns and pattern-painted text rendered by pdf-render</h1>
<div class="col" style="gap:8px;align-items:center">
  {img(f"{REND}/ps-p2-ours.png", crop=(36, 48, 1044, 595), width=620)}
  <div style="display:grid;grid-template-columns:repeat(4,1fr);gap:6px;width:100%">""" + "".join([
      fb("Colored (PaintType 1)", "20×20 cached cell tile", "acc", "padding:6px 8px"),
      fb("Rotated 30° /Matrix", "Anchored despite path <code>cm</code>", "blue", "padding:6px 8px"),
      fb("Uncolored · Crimson", "<code>PaintType 2</code> + RGB <code>scn</code>", "warm", "padding:6px 8px"),
      fb("Uncolored · Teal", "Same cell, second color", "green", "padding:6px 8px"),
  ]) + """</div>
  <div class="s c">Bottom row: Type 2 Shading Pattern filling 42 pt display text (<code>Tr 2</code>) and stroking a 5-point star (<code>/Pattern CS /PGrad SCN</code>).</div>
</div>"""
