# Parts I and II diagrams for How PDF Rendering Works (Chapters 1 to 6).
# Executed by build1.py, which supplies D, CSS, step() and REND.
import base64
import io
from PIL import Image


def fb(t, s="", cls="", style=""):
    return f'<div class="box {cls}" style="{style}"><span class="b">{t}</span>' + (f'<br><span class="s">{s}</span>' if s else "") + "</div>"


DOWN = '<div class="c arrow">↓</div>'
RIGHT = '<div class="arrow" style="align-self:center">→</div>'


def img(path, crop=None, width=300, border=True):
    im = Image.open(path)
    if crop:
        im = im.crop(crop)
    buf = io.BytesIO()
    im.save(buf, "PNG")
    cls = "embed-img" if border else "embed-img no-border"
    return f'<img class="{cls}" style="width:{width}px" src="data:image/png;base64,{base64.b64encode(buf.getvalue()).decode()}">'


# ============================================================ Figure 0.1
D["e4a19c20-4b11"] = """<h1>Volume 2: eight parts from content stream to Quire pixels</h1>
<div class="box grey" style="margin-bottom:10px;padding:8px 12px">
  <span class="b">Volume 1 (pdf-core)</span> <span class="s">— parses file, decrypts streams, resolves resources, runs <code>Interpreter</code> → emits <code>Device</code> callbacks</span>
</div>
<div style="display:grid;grid-template-columns:1fr 1fr;gap:8px">""" + "".join([
    fb("Part I · From Objects to Pixels (Ch. 1–2)", "Device trait, page transforms, premultiplied Pixmap, pixel diffs — published", "acc"),
    fb("Part II · Geometry (Ch. 3–6)", "Bézier flattening, analytic scanline fill, stroking, clipping — published", "acc"),
    fb("Part III · Color (Ch. 7–8)", "CIE/Bradford, pure-Rust ICC via moxcms, BPC, Separation, overprint — published", "acc"),
    fb("Part IV · Images (Ch. 9–10)", "JPEG, JPEG 2000, JBIG2, CCITT codecs, resampling &amp; /Matte masks — published", "acc"),
    fb("Part V · Text (Ch. 11–13)", "TrueType/CFF/Type 1 outlines via skrifa, glyph cache, Type 3 &amp; fallback", "grey"),
    fb("Part VI · Paint (Ch. 14–15)", "Axial, radial &amp; mesh shadings (Types 1–7); colored/uncolored tiling patterns", "grey"),
    fb("Part VII · Transparency (Ch. 16–17)", "All 16 blend modes, isolated &amp; knockout groups, alpha &amp; luminosity SMasks", "grey"),
    fb("Part VIII · Into Quire (Ch. 18–21)", "Annotations &amp; forms, tiles &amp; threads, reference pixel-diff suite, GPU look-ahead", "grey"),
]) + """</div>
<div class="s" style="margin-top:10px">Teal cards are complete and verified in this release (five pure-Rust permissive crates, Rust 1.85 MSRV). Gray cards follow in Milestones 3–4.</div>"""


# ============================================================ Chapter 1
D["7f3c81d2-9a04"] = """<h1>One interpreter driving three rendering devices</h1>
<div class="row" style="align-items:center;gap:10px">
  <div class="col" style="flex:1;gap:8px">""" + \
    fb("pdf_core::Interpreter", "Walks operators, tracks q/Q, CTM, colors, line style &amp; Form XObjects.", "grey") + DOWN + \
    fb("interp::Device trait", "fill_path · stroke_path · clip_path · save · restore · show_glyph · draw_image", "warm mono") + """
  </div>""" + RIGHT + """
  <div class="col" style="flex:1.25;gap:8px">""" + \
    fb("RasterDevice → Pixmap / PNG", "Flattens curves, runs analytic scanline fill &amp; stroker, intersects ClipStack, blends RGBA8.", "acc") + \
    fb("SvgDevice → Debug .svg", "Writes clean &lt;path&gt; and &lt;clipPath&gt; XML in device space to isolate interpreter vs. rasterizer bugs.", "blue") + \
    fb("TestDevice → Vec&lt;DrawCall&gt;", "Records exact fill/stroke/clip counts and colors for fast, pixel-free unit tests.", "green") + """
  </div>
</div>"""


D["c29b4e17-3d52"] = """<h1>From PDF user space (Y-up) to device pixels (Y-down)</h1>
<div class="row" style="gap:10px;align-items:stretch">
  <div class="box grey" style="flex:1">
    <div class="b" style="margin-bottom:6px">PDF default user space</div>
    <svg viewBox="0 0 180 120" width="100%" height="110">
      <rect x="24" y="14" width="132" height="86" fill="var(--svg-page)" stroke="var(--svg-stroke)" stroke-dasharray="4 3"/>
      <rect x="38" y="24" width="104" height="66" fill="var(--svg-teal-bg)" stroke="var(--svg-teal)" stroke-width="1.8"/>
      <text x="90" y="54" text-anchor="middle" font-size="11" font-weight="600" fill="var(--svg-teal)">/CropBox</text>
      <text x="90" y="68" text-anchor="middle" font-size="9.5" fill="var(--svg-muted)">[x0, y0, x1, y1]</text>
      <circle cx="38" cy="90" r="3.5" fill="var(--svg-red)"/>
      <text x="42" y="104" font-size="9.5" fill="var(--svg-red)">(x0, y0) bottom-left</text>
      <path d="M16 96 L16 20 M16 20 L12 27 M16 20 L20 27" stroke="var(--svg-ink)" stroke-width="1.5" fill="none"/>
      <text x="6" y="15" font-size="9.5" font-weight="700" fill="var(--svg-ink)">+Y</text>
      <path d="M24 112 L154 112 M154 112 L147 108 M154 112 L147 116" stroke="var(--svg-ink)" stroke-width="1.5" fill="none"/>
      <text x="158" y="115" font-size="9.5" font-weight="700" fill="var(--svg-ink)">+X</text>
    </svg>
  </div>""" + RIGHT + """
  <div class="box acc" style="flex:1.25">
    <div class="b" style="margin-bottom:6px">page_transform(crop_box, rotate, dpi)</div>
    <div class="mono" style="font-size:11px;line-height:1.55">
      scale = dpi / 72.0<br>
      <b>0°</b>: &nbsp; [ s, &nbsp;0, &nbsp;0, -s, -x0·s, &nbsp;y1·s]<br>
      <b>90°</b>: [ 0, &nbsp;s, &nbsp;s, &nbsp;0, -y0·s, -x0·s]<br>
      <b>180°</b>:[-s, &nbsp;0, &nbsp;0, &nbsp;s, &nbsp;x1·s, -y0·s]<br>
      <b>270°</b>:[ 0, -s, -s, &nbsp;0, &nbsp;y1·s, &nbsp;x1·s]
    </div>
    <div class="s" style="margin-top:6px">90° and 270° swap width &amp; height; RasterDevice applies <code>gs.ctm.then(&amp;page_matrix)</code>.</div>
  </div>
</div>"""


D["51d8a0f3-6e29"] = f"""<h1>Page 2 (/CropBox [20 20 340 220], /Rotate 90 at 144 DPI)</h1>
<div class="row" style="gap:14px;align-items:flex-start;justify-content:center">
  <div class="col" style="gap:6px;align-items:center">
    <div class="lbl">pdf-render (400 × 640 px)</div>
    {img(f"{REND}/ours-2.png", width=185)}
  </div>
  <div class="col" style="gap:6px;align-items:center">
    <div class="lbl">Poppler pdftoppm (400 × 640 px)</div>
    {img(f"{REND}/pop-2.png", width=185)}
  </div>
  <div class="col" style="flex:1;gap:8px;margin-top:22px">
    {fb("Rotation verified", "An upward PDF +Y arrow rotates 90° clockwise to point right (+X).", "acc")}
    {fb("Crop origin verified", "Red square at PDF (32, 32) lands cleanly at top-left (24, 24) px.", "green")}
    {fb("Pixel accuracy", "RMSE = 0.997 / 255 across all 256,000 pixels (only 0.21% differ &gt; 10 on diagonal edges).", "warm")}
  </div>
</div>"""


# ============================================================ Chapter 2
D["9a4f2c81-1b73"] = """<h1>Premultiplied RGBA8 and Porter-Duff source-over</h1>
<div class="row" style="gap:8px;align-items:stretch">""" + \
    fb("Source color + coverage", "Straight RGB (255, 0, 0)<br>gs.fill_alpha = 0.50 (128)<br>edge cov = 255 → <b>sa = 128</b>", "warm", "flex:1") + RIGHT + \
    fb("Premultiply source", "sr = (255 × 128 + 127) / 255 = <b>128</b><br>sg = 0 · sb = 0 · sa = 128<br>One multiply-add per channel.", "acc", "flex:1.15") + RIGHT + \
    fb("Blend over white dst", "inv = 255 − 128 = 127<br>out = src_pm + dst_pm · inv / 255<br><b>(255, 127, 127, 255)</b>", "green", "flex:1.15") + """
</div>
<div class="box grey s" style="margin-top:10px">PNG files require <i>straight</i> (unpremultiplied) samples, so <code>Pixmap::to_pixels</code> divides RGB by alpha once at export time—while opaque pixels (<code>a == 255</code>) pass through untouched with zero rounding drift.</div>"""


def _aa_grid():
    # 10x10 visual grid comparing binary point-sampling vs analytic area coverage on a diagonal edge y = 0.65x + 1.4
    cells_bin = []
    cells_aa = []
    for y in range(8):
        for x in range(10):
            # line from (0, 6.8) to (10, 1.2): y_line(x) = 6.8 - 0.56*x
            y_mid = 6.8 - 0.56 * (x + 0.5)
            inside_center = (y + 0.5) >= y_mid
            fill_b = "var(--grid-fill)" if inside_center else "var(--grid-empty)"
            cells_bin.append(f'<rect x="{x*24}" y="{y*24}" width="24" height="24" fill="{fill_b}" stroke="var(--grid-line)" stroke-width="0.8"/>')
            # Compute analytic coverage via 16x16 sub-grid approximation for diagram clarity
            hits = 0
            for sy in range(16):
                for sx in range(16):
                    px = x + (sx + 0.5) / 16.0
                    py = y + (sy + 0.5) / 16.0
                    if py >= 6.8 - 0.56 * px:
                        hits += 1
            cov = hits / 256.0
            txt = ""
            if 0.02 < cov < 0.98:
                tc = "var(--grid-text-hi)" if cov > 0.55 else "var(--grid-text-lo)"
                txt = f'<text x="{x*24+12}" y="{y*24+15}" text-anchor="middle" font-size="8.5" fill="{tc}">{round(cov*255)}</text>'
            fill_overlay = f'<rect x="{x*24}" y="{y*24}" width="24" height="24" fill="var(--grid-fill)" fill-opacity="{cov:.4f}"/>' if cov > 0 else ""
            cells_aa.append(f'<rect x="{x*24}" y="{y*24}" width="24" height="24" fill="var(--grid-empty)"/>{fill_overlay}<rect x="{x*24}" y="{y*24}" width="24" height="24" fill="none" stroke="var(--grid-line)" stroke-width="0.8"/>{txt}')
    line = '<line x1="0" y1="163.2" x2="240" y2="28.8" stroke="var(--svg-red)" stroke-width="2" stroke-dasharray="4 3"/>'
    svg_l = f'<svg viewBox="0 0 240 192" width="250" height="200">{"".join(cells_bin)}{line}</svg>'
    svg_r = f'<svg viewBox="0 0 240 192" width="250" height="200">{"".join(cells_aa)}{line}</svg>'
    return svg_l, svg_r


_SVG_BIN, _SVG_AA = _aa_grid()
D["3e7d60a5-8c14"] = f"""<h1>Binary point sampling vs. analytic cell coverage</h1>
<div class="row" style="gap:16px;justify-content:center">
  <div class="col" style="gap:6px;align-items:center">
    <div class="lbl">Point sampling (0 or 255 — aliased)</div>
    {_SVG_BIN}
  </div>
  <div class="col" style="gap:6px;align-items:center">
    <div class="lbl">Analytic cell area (0–255 alpha — smooth)</div>
    {_SVG_AA}
  </div>
</div>
<div class="s" style="margin-top:8px">The red dashed line is the exact geometric boundary. Numbers inside edge cells show the 8-bit coverage value (0–255) computed from the fraction of each unit pixel square lying inside the polygon.</div>"""


D["b82c5f19-4a60"] = f"""<h1>6x-amplified pixel diff: pdf-render vs. Poppler (page 1)</h1>
<div class="row" style="gap:12px;align-items:flex-start">
  <div style="flex:none">{img(f"{REND}/diff-1.png", width=385)}</div>
  <div class="col" style="flex:1;gap:8px">
    {fb("Zero interior error", "Every filled region is pure white: NonZero, Even-Odd, curves, caps, joins and clips match.", "green")}
    {fb("Faint 1px red edges", "Our 256-level analytic coverage vs. Poppler Splash's 4×4 (16-level) supersampling.", "blue")}
    {fb("Red hairline grid (bottom left)", "0-width strokes on integer pixel boundaries split 50/50 analytically; Poppler snaps to 1 pixel (Ch. 5).", "warm")}
    {fb("Overall score", "RMSE = 3.667 / 255 · 99.01% of pixels within ±10.", "acc")}
  </div>
</div>"""


# ============================================================ Chapter 3
D["6d1a94e8-2f37"] = """<h1>From PDF path operators to flattened device-space subpaths</h1>
<div class="row" style="gap:8px;align-items:stretch">""" + \
    fb("7 PDF operators", "<code>m</code> move · <code>l</code> line<br><code>c</code>, <code>v</code>, <code>y</code> cubics<br><code>h</code> close · <code>re</code> rect", "grey", "flex:1") + RIGHT + \
    fb("pdf_core::interp::Path", "Normalizes <code>v</code>, <code>y</code>, <code>re</code> into 4 primitives: MoveTo, LineTo, CurveTo, Close.", "blue", "flex:1.15") + RIGHT + \
    fb("geom::flatten_path", "Transforms points by CTM, subdivides cubics to &lt;= 0.15 px, preserves <code>closed</code> per subpath.", "acc", "flex:1.2") + """
</div>
<div class="s" style="margin-top:8px">Guards: non-finite (NaN/Inf) coordinates are dropped, recursion stops at depth 14, and total flattened segments cap at 500,000 per path.</div>"""


D["f05e3b72-7c91"] = """<h1>Adaptive de Casteljau subdivision on a cubic Bézier</h1>
<div class="row" style="gap:12px;align-items:center">
  <svg viewBox="0 0 340 170" width="340" height="170" style="flex:none;border:1px solid var(--svg-panel-border);border-radius:8px;background:var(--svg-panel)">
    <!-- Control polygon -->
    <polyline points="28,142 74,24 256,22 312,138" fill="none" stroke="var(--svg-poly)" stroke-width="1.4" stroke-dasharray="4 3"/>
    <!-- Chord -->
    <line x1="28" y1="142" x2="312" y2="138" stroke="var(--svg-warm)" stroke-width="1.6" stroke-dasharray="5 3"/>
    <!-- True cubic -->
    <path d="M28 142 C74 24 256 22 312 138" fill="none" stroke="var(--svg-teal)" stroke-width="2.6"/>
    <!-- First subdivision midpoints -->
    <polyline points="51,83 165,23 284,80" fill="none" stroke="var(--svg-blue)" stroke-width="1.4"/>
    <line x1="108" y1="53" x2="224.5" y2="51.5" stroke="var(--svg-red)" stroke-width="1.5"/>
    <!-- Points -->
    <circle cx="28" cy="142" r="4" fill="var(--svg-ink)"/><text x="16" y="158" font-size="10.5" font-weight="600" fill="var(--svg-ink)">P0</text>
    <circle cx="74" cy="24" r="4" fill="var(--svg-ctrl)"/><text x="64" y="16" font-size="10.5" fill="var(--svg-muted)">P1</text>
    <circle cx="256" cy="22" r="4" fill="var(--svg-ctrl)"/><text x="252" y="15" font-size="10.5" fill="var(--svg-muted)">P2</text>
    <circle cx="312" cy="138" r="4" fill="var(--svg-ink)"/><text x="304" y="156" font-size="10.5" font-weight="600" fill="var(--svg-ink)">P3</text>
    <circle cx="166.25" cy="52.25" r="4.5" fill="var(--svg-red)"/><text x="166" y="76" text-anchor="middle" font-size="10.5" font-weight="700" fill="var(--svg-red)">mid = B(0.5)</text>
    <text x="170" y="155" text-anchor="middle" font-size="10" fill="var(--svg-warm-ink)">linear chord L(t)</text>
  </svg>
  <div class="col" style="flex:1;gap:8px">""" + \
    fb("Exact deviation bound", "u = 3·P1 − 2·P0 − P3<br>v = 3·P2 − P0 − 2·P3<br>Flat when <code>max(|u|², |v|²) ≤ 16·tol²</code>.", "acc") + \
    fb("Zero divisions", "Never divides by <code>|P3 − P0|</code>, so closed loops (P0 = P3) and cusps subdivide safely.", "green") + \
    fb("Fast convergence", "Each split quarters the error; a 100 px quarter-circle needs only 16 chords at tol = 0.15 px.", "grey") + """
  </div>
</div>"""


# ============================================================ Chapter 4
D["28c94d16-5a83"] = f"""<h1>NonZero winding (f) vs. Even-Odd parity (f*)</h1>
<div class="col" style="gap:10px">
  {img(f"{REND}/ours-1.png", crop=(45, 50, 860, 245), width=628)}
  <div class="row" style="gap:8px">
    {fb("NonZero star (f)", "Center pentagon has winding +2 ≠ 0 → filled solid teal.", "acc", "flex:1")}
    {fb("Even-Odd star (f*)", "Center pentagon has 2 crossings (even) → stays hollow.", "warm", "flex:1")}
    {fb("Same-winding discs", "NonZero sums +1 + 1 = +2 (solid blue); Even-Odd punches an orange ring.", "blue", "flex:1.2")}
  </div>
</div>"""


D["d74b1e90-3f25"] = """<h1>Analytic scanline coverage via a single prefix-sum array</h1>
<div class="box grey" style="margin-bottom:8px;padding:8px 12px">
  <span class="b">Example:</span> rectangle <code>[1.25, 4.75] × [2.0, 3.0]</code> (height <code>dy = 1.0</code>). Left edge (<code>dir = +1</code>, <code>xm = 0.25</code>) and right edge (<code>dir = −1</code>, <code>xm = 0.75</code>).
</div>
<div style="display:grid;grid-template-columns:130px repeat(6, 1fr);gap:4px;font-size:11.5px;text-align:center">
  <div class="box grey b" style="padding:5px">Pixel column x</div>
  <div class="box grey mono" style="padding:5px">x = 0</div>
  <div class="box grey mono" style="padding:5px">x = 1</div>
  <div class="box grey mono" style="padding:5px">x = 2</div>
  <div class="box grey mono" style="padding:5px">x = 3</div>
  <div class="box grey mono" style="padding:5px">x = 4</div>
  <div class="box grey mono" style="padding:5px">x = 5</div>

  <div class="box b" style="padding:5px">Left edge (+1)</div>
  <div class="box mono" style="padding:5px">0</div>
  <div class="box acc mono" style="padding:5px">+0.75</div>
  <div class="box acc mono" style="padding:5px">+0.25</div>
  <div class="box mono" style="padding:5px">0</div>
  <div class="box mono" style="padding:5px">0</div>
  <div class="box mono" style="padding:5px">0</div>

  <div class="box b" style="padding:5px">Right edge (−1)</div>
  <div class="box mono" style="padding:5px">0</div>
  <div class="box mono" style="padding:5px">0</div>
  <div class="box mono" style="padding:5px">0</div>
  <div class="box mono" style="padding:5px">0</div>
  <div class="box warm mono" style="padding:5px">−0.25</div>
  <div class="box warm mono" style="padding:5px">−0.75</div>

  <div class="box b" style="padding:5px">Prefix sum w</div>
  <div class="box mono" style="padding:5px">0.00</div>
  <div class="box green mono b" style="padding:5px">0.75</div>
  <div class="box green mono b" style="padding:5px">1.00</div>
  <div class="box green mono b" style="padding:5px">1.00</div>
  <div class="box green mono b" style="padding:5px">0.75</div>
  <div class="box mono" style="padding:5px">0.00</div>
</div>
<div class="s" style="margin-top:8px">Every edge adds <code>dir·(1−xm)·dy</code> to column <code>x</code> and <code>dir·xm·dy</code> to column <code>x+1</code>. The exact same formula handles sub-pixel slivers inside a single cell with zero special cases.</div>"""


# ============================================================ Chapter 5
D["4b8e2a63-9d18"] = """<h1>Five-stage PDF stroking pipeline (stroke.rs)</h1>
<div class="row" style="gap:6px;align-items:stretch">""" + \
    step(1, "Flatten", "User-space curves with tol / max_scale(CTM).", "grey") + \
    step(2, "Dash", "Split polylines by [on off] + phase in user space.", "blue") + \
    step(3, "Expand", "Offset ±w/2 rails + joins + caps in user space.", "acc") + """
</div>
<div class="row" style="gap:6px;align-items:stretch;margin-top:8px">""" + \
    step(4, "Transform CTM", "Map closed outline polygons to device pixels (anisotropic stretch comes for free!).", "warm") + \
    step(5, "NonZero fill", "Feed closed outline to Chapter 4's analytic scanline rasterizer.", "green") + """
</div>
<div class="s" style="margin-top:8px">Special case: when <code>line_width == 0.0</code> (hairline), steps 3 and 4 swap—dashed centerlines map to device space first, then expand by ±0.5 device pixels.</div>"""


D["a93f7c41-6b52"] = f"""<h1>Line caps, joins and miter-limit fallback (pdf-render output)</h1>
<div class="col" style="gap:10px">
  {img(f"{REND}/ours-1.png", crop=(45, 290, 1035, 510), width=628)}
  <div class="row" style="gap:8px">
    {fb("Caps (left, top to bottom)", "<b>0 J Butt</b> stops at red guide · <b>1 J Round</b> adds radius w/2 semicircle · <b>2 J Square</b> projects w/2 past guide.", "grey", "flex:1.15")}
    {fb("Joins (right, left to right)", "<b>0 j Miter (10 M)</b> sharp apex · <b>1 j Round</b> arc · <b>2 j Bevel</b> flat · <b>0 j Miter (2 M)</b> hits limit and bevels.", "acc", "flex:1.25")}
  </div>
</div>"""


D["1c6d82f4-8e09"] = f"""<h1>Anisotropic CTM stroking and 0-width device hairlines</h1>
<div class="row" style="gap:12px;align-items:flex-start">
  <div class="col" style="flex:1;gap:6px;align-items:center">
    <div class="lbl">Anisotropic CTM [2 0 0 0.5 0 0] + 12 w 1 J</div>
    {img(f"{REND}/ours-1.png", crop=(345, 585, 690, 770), width=298)}
    <div class="s">Expanding in user space before applying the CTM stretches the round cap horizontally into an ellipse and thins the top apex—matching Poppler.</div>
  </div>
  <div class="col" style="flex:1;gap:6px;align-items:center">
    <div class="lbl">0 w hairline grid (1 device px, pdf-render)</div>
    {img(f"{REND}/ours-1.png", crop=(55, 680, 330, 825), width=280)}
    <div class="s">At 144 DPI, integer PDF coords land on exact pixel edges: analytic coverage paints two adjacent pixels at 50%, whereas Poppler snaps hairlines to one 100% pixel.</div>
  </div>
</div>"""


# ============================================================ Chapter 6
D["8e2b59a7-4c36"] = """<h1>Deferred clipping (W / W*) and copy-on-write ClipStack</h1>
<div class="row" style="gap:10px;align-items:stretch">
  <div class="col" style="flex:1;gap:6px">""" + \
    fb("1. Path + W / W*", "Sets <code>pending_clip</code>; does <b>not</b> clip yet.", "grey") + DOWN + \
    fb("2. Painting op (n, f, S…)", "Paints with <i>old</i> clip first, then calls <code>clip_path</code> and clears path.", "warm") + DOWN + \
    fb("3. ClipMask::intersect", "Rasterizes incoming path inside old tight bounds and multiplies alpha <code>a·b/255</code>.", "acc") + """
  </div>
  <div class="col" style="flex:1.15;gap:8px">
    <div class="box blue">
      <div class="b" style="margin-bottom:4px">ClipStack across q / Q</div>
      <div class="mono" style="font-size:11px;line-height:1.55">
        initial → Rc(Unclipped)<br>
        q       → stack.push(Rc::clone)  // O(1)!<br>
        W n     → Rc(Mask(circle))<br>
        &nbsp;&nbsp;q     → stack.push(Rc::clone)<br>
        &nbsp;&nbsp;W* n  → Rc(Mask(circle ∩ diamond))<br>
        &nbsp;&nbsp;Q     → restores Rc(Mask(circle))<br>
        Q       → restores Rc(Unclipped)
      </div>
    </div>""" + \
    fb("Form XObject /BBox free", "<code>Interpreter::form</code> calls <code>save → clip_path(/BBox) → run → restore</code> automatically.", "green") + """
  </div>
</div>"""


D["54a7d1e3-2b80"] = f"""<h1>Milestone 1 showcase: pdf-render (left) vs. Poppler (right)</h1>
<div class="col" style="gap:10px">
  <div class="row" style="gap:10px;justify-content:center">
    <div class="col" style="gap:4px;align-items:center">
      <div class="lbl">geometry-paths.pdf — pdf-render</div>
      {img(f"{REND}/ours-1.png", width=304)}
    </div>
    <div class="col" style="gap:4px;align-items:center">
      <div class="lbl">geometry-paths.pdf — Poppler (RMSE 3.67)</div>
      {img(f"{REND}/pop-1.png", width=304)}
    </div>
  </div>
  <div class="row" style="gap:10px;justify-content:center">
    <div class="col" style="gap:4px;align-items:center">
      <div class="lbl">graphics.pdf page 1 — pdf-render</div>
      {img(f"{REND}/graphics-ours.png", crop=(90, 60, 790, 770), width=304)}
    </div>
    <div class="col" style="gap:4px;align-items:center">
      <div class="lbl">graphics.pdf page 1 — Poppler</div>
      {img(f"{REND}/graphics-pop-1.png", crop=(90, 60, 790, 770), width=304)}
    </div>
  </div>
</div>"""
