# Parts VII and VIII diagrams for How PDF Rendering Works (Chapters 16 to 21)
# plus the final Figure 0.1 (all 8 Parts complete).
# Executed by build4.py, which supplies D, CSS, step() and REND.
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


# ============================================================ Final Figure 0.1
D["e4a19c20-4b11"] = """<h1>Volume 2: eight parts from content stream to Quire pixels</h1>
<div class="box grey" style="margin-bottom:10px;padding:8px 12px">
  <span class="b">Volume 1 (pdf-core)</span> <span class="s">— parses file, decrypts streams, resolves resources, runs <code>Interpreter</code> → emits <code>Device</code> callbacks</span>
</div>
<div style="display:grid;grid-template-columns:1fr 1fr;gap:8px">""" + "".join([
    fb("Part I · From Objects to Pixels (Ch. 1–2)", "Device trait, page transforms, premultiplied Pixmap, pixel diffs", "acc"),
    fb("Part II · Geometry (Ch. 3–6)", "Bézier flattening, analytic scanline fill, stroking, clipping", "acc"),
    fb("Part III · Color (Ch. 7–8)", "CIE/Bradford, pure-Rust ICC via moxcms, BPC, Separation, overprint", "acc"),
    fb("Part IV · Images (Ch. 9–10)", "JPEG, JPEG 2000, JBIG2, CCITT codecs, resampling &amp; /Matte masks", "acc"),
    fb("Part V · Text (Ch. 11–13)", "TrueType/CFF/Type 1 via skrifa, glyph cache, Tr 0–7, Type 3 &amp; fallback", "acc"),
    fb("Part VI · Paint (Ch. 14–15)", "Shading Types 1–7 (axial, radial, Gouraud, Coons, tensor) &amp; tiling patterns", "acc"),
    fb("Part VII · Transparency (Ch. 16–17)", "All 16 blend modes, isolated &amp; knockout groups, alpha &amp; luminosity SMasks", "acc"),
    fb("Part VIII · Into Quire (Ch. 18–21)", "Annotations &amp; forms, tiles &amp; threads, SSIM reference suite, GPU look-ahead", "acc"),
]) + """</div>
<div class="s" style="margin-top:10px">All eight parts complete and verified: six pure-Rust permissive runtime crates, zero duplicate transitive dependencies, zero <code>unsafe</code> in <code>pdf-render</code>, Rust 1.88 minimum and WebAssembly ready.</div>"""


# ============================================================ Chapter 16
D["3a0d6e43-5fbc"] = """<h1>General PDF compositing: fast source-over vs. 16 blend modes</h1>
<div class="row" style="gap:8px;align-items:stretch">
  <div class="col" style="flex:1.05;gap:8px">""" + \
    fb("1. Premultiplied Backdrop + Source", "Backdrop stored as premultiplied <span class='mono'>(P_b = α_b·C_b, α_b)</span>; source has straight <span class='mono'>C_s</span>, opacity <span class='mono'>α_s = cov · ca · m</span>.", "grey") + \
    fb("Fast Path: Normal (or α_b = 0)", "Pure integer Porter-Duff <code>source-over</code>:<br><span class='mono'>P_r = α_s·C_s + (1 − α_s)·P_b</span><br><span class='mono'>α_r = α_s + (1 − α_s)·α_b</span>", "acc") + \
    fb("General Path: ISO 32000-2 §11.3.3", "Unpremultiply <span class='mono'>C_b = P_b / α_b</span>, evaluate <span class='mono'>B(C_b, C_s)</span>, then fold directly into premultiplied result (no divide by <span class='mono'>α_r</span>):<br><span class='mono'>P_r = (1−α_s)P_b + α_s[(1−α_b)C_s + α_b·B]</span>", "blue") + """
  </div>""" + RIGHT + """
  <div class="col" style="flex:0.98;gap:8px">""" + \
    fb("12 Separable Modes (Table 134)", "Applied independently to R, G, B:<br><code>Normal</code>, <code>Multiply</code>, <code>Screen</code>, <code>Overlay</code>, <code>Darken</code>, <code>Lighten</code>, <code>ColorDodge</code>, <code>ColorBurn</code>, <code>HardLight</code>, <code>SoftLight</code>, <code>Difference</code>, <code>Exclusion</code>.<br><span class='s'>PDF 2.0 edge fixes: ColorDodge(0,1)=0, ColorBurn(1,0)=1.</span>", "warm") + \
    fb("4 Non-Separable HSL Modes (Table 135)", "Coupled across all 3 channels:<br><code>Hue</code>, <code>Saturation</code>, <code>Color</code>, <code>Luminosity</code>.<br><span class='mono'>Lum = 0.30R + 0.59G + 0.11B</span><br><span class='mono'>Sat = max − min</span> → <code>SetSat</code> → <code>SetLum</code> → <code>ClipColor</code>.", "green") + """
  </div>
</div>"""


_BM_NAMES = [
    "Normal", "Multiply", "Screen", "Overlay",
    "Darken", "Lighten", "ColorDodge", "ColorBurn",
    "HardLight", "SoftLight", "Difference", "Exclusion",
    "Hue", "Saturation", "Color", "Luminosity",
]
_bm_cells = []
for _idx, _name in enumerate(_BM_NAMES):
    _col, _row = _idx % 8, _idx // 8
    _x0 = (22 + _col * 62) * 2
    _y_pdf = 348 - _row * 78
    _y0 = (440 - (_y_pdf + 66)) * 2
    _crop = (_x0, _y0, _x0 + 112, _y0 + 132)
    _bm_cells.append(
        f'<div class="col" style="gap:3px;align-items:center">'
        f'{img(f"{REND}/ta-p1-ours.png", crop=_crop, width=68)}'
        f'<div class="s c" style="font-size:10px;font-weight:600">{_name}</div></div>'
    )

D["4b1e7f54-6acd"] = f"""<h1>All 16 standard PDF blend modes rendered by pdf-render</h1>
<div style="display:grid;grid-template-columns:repeat(8,1fr);gap:8px 6px">{"".join(_bm_cells)}</div>
<div class="s" style="margin-top:8px">Each tile from <code>transparency-annots.pdf</code> page 1 composites a magenta disc and cyan bar (<code>ca = 0.90</code>) over a teal, amber and navy backdrop using the named <code>/BM</code> mode.</div>"""


D["5c2f8a65-7bde"] = """<h1>Transparency group XObject stack (ISO 32000-2 §11.6.6)</h1>
<div class="col" style="gap:7px">""" + \
    step(1, "Enter Form XObject (Interpreter::form + Device::begin_form)",
         "Concatenate <code>/Matrix</code>, clip to <code>/BBox</code>, detect <code>/Group &lt;&lt; /S /Transparency /I ... /K ... &gt;&gt;</code>. Capture outer <code>ca</code>, <code>BM</code>, <code>AIS</code>, and parent-space <code>/SMask</code> into a <code>GroupFrame</code> (capped at <code>MAX_GROUP_DEPTH = 16</code>).", "blue") + \
    step(2, "Reset inner transparency state (§11.6.6) &amp; allocate tight layer",
         "Reset inner <code>ca = CA = 1.0</code>, <code>BM = Normal</code>, <code>SMask = None</code>, <code>AIS = false</code> so outer transparency is applied once at exit. Allocate a tight <code>Pixmap</code> sized only to clipped <code>/BBox</code> and shift <code>page_matrix</code> &amp; <code>ClipMask</code> by <code>(−gx0, −gy0)</code>.", "acc") + \
    step(3, "Seed backdrop &amp; execute children",
         "Isolated (<code>/I true</code>): transparent canvas. Non-isolated (<code>/I false</code>): copy parent backdrop <code>(C_0, α_0)</code> and track separate per-pixel <code>α_g</code>. Knockout (<code>/K true</code>): track shape <code>f_g</code> and composite each child against initial backdrop <code>b = 0</code>.", "warm") + \
    step(4, "Exit group (end_form): backdrop removal &amp; parent composite",
         "Non-isolated removes initial backdrop via <code>C_g = C_n + (C_n − C_0)(α_0/α_g − α_0)</code>. Restore parent surface, then composite <code>(C_g, f_g, α_g)</code> onto parent using the outer <code>GroupFrame</code>'s blend mode, opacity, and soft mask.", "green") + """
</div>"""


# ============================================================ Chapter 17
_grp_specs = [
    ("Iso · Non-Knockout", "/I true /K false", 24, "Siblings darken each other; blue stripes stay untouched."),
    ("Non-Iso · Non-Knockout", "/I false /K false", 150, "Siblings darken each other AND multiply into stripes."),
    ("Iso · Knockout", "/I true /K true", 276, "Top amber disc knocks out red &amp; teal beneath it."),
    ("Non-Iso · Knockout", "/I false /K true", 402, "Top disc knocks out siblings, multiplies only stripes."),
]
_grp_cards = []
for _title, _sub, _gx, _desc in _grp_specs:
    _x0 = _gx * 2
    _y0 = (440 - 234) * 2
    _grp_cards.append(
        f'<div class="col" style="gap:4px;align-items:center">'
        f'<div class="lbl c" style="font-size:11px">{_title}</div>'
        f'{img(f"{REND}/ta-p1-ours.png", crop=(_x0, _y0, _x0 + 224, _y0 + 172), width=142)}'
        f'<div class="mono" style="font-size:10px">{_sub}</div>'
        f'<div class="s c" style="font-size:10.5px">{_desc}</div></div>'
    )

D["6d3a9b76-8cef"] = f"""<h1>The 2 × 2 Isolation (/I) × Knockout (/K) matrix in pdf-render</h1>
<div style="display:grid;grid-template-columns:repeat(4,1fr);gap:8px">{"".join(_grp_cards)}</div>"""


D["7e4b0c87-9df0"] = """<h1>Why non-isolated groups require backdrop removal (§11.4.8)</h1>
<div class="row" style="gap:8px;align-items:stretch">
  <div class="col" style="flex:1;gap:6px">""" + \
    fb("1. Parent Backdrop (C_0, α_0)", "Opaque red <span class='mono'>C_0 = (1, 0, 0), α_0 = 1.0</span> copied into group canvas.", "warm") + DOWN + \
    fb("2. Paint 50% Blue with Multiply", "<span class='mono'>Multiply(red, blue) = (0, 0, 0)</span>.<br>Canvas holds <span class='mono'>C_n = (0.5, 0, 0)</span>, <span class='mono'>α_g = 0.5</span>.", "blue") + """
  </div>""" + RIGHT + """
  <div class="col" style="flex:1.12;gap:6px">""" + \
    fb("3. Remove Backdrop Before Exit", "<span class='mono'>C_g = C_n + (C_n − C_0)·(α_0/α_g − α_0)</span><br><span class='mono'>= (0.5,0,0) + (−0.5,0,0)·(1/0.5 − 1)</span><br><span class='mono'>= (0.0, 0.0, 0.0)</span> with <span class='mono'>α_g = 0.5</span>!", "acc") + DOWN + \
    fb("4. Composite onto Parent", "Source-over with <span class='mono'>(C_g = black, α_g = 0.5)</span> onto red gives <span class='mono'>(0.5, 0, 0)</span> — zero double-counting (and outer group <code>ca</code> scales cleanly!).", "green") + """
  </div>
</div>"""


D["8f5c1d98-0ea1"] = f"""<h1>Graphics-state soft masks (/SMask): Alpha, Luminosity, /BC and /TR</h1>
<div class="row" style="gap:8px;align-items:flex-start;justify-content:space-between;margin-bottom:10px">
  <div class="col" style="gap:4px;align-items:center;flex:1">
    <div class="lbl">/S /Alpha vignette</div>
    {img(f"{REND}/ta-p1-ours.png", crop=(48, 648, 348, 824), width=196)}
    <div class="s c">Group alpha α_g masks teal/crimson stripes</div>
  </div>
  <div class="col" style="gap:4px;align-items:center;flex:1">
    <div class="lbl">/S /Luminosity (/BC black)</div>
    {img(f"{REND}/ta-p1-ours.png", crop=(388, 648, 688, 824), width=196)}
    <div class="s c">Lum 0→1 fades warm paper into indigo</div>
  </div>
  <div class="col" style="gap:4px;align-items:center;flex:1">
    <div class="lbl">/S /Luminosity + /TR (1 − x)</div>
    {img(f"{REND}/ta-p1-ours.png", crop=(728, 648, 1028, 824), width=196)}
    <div class="s c">Transfer function inverts mask 1→0</div>
  </div>
</div>
<div class="box grey" style="padding:8px 10px">
  <div class="row" style="gap:10px;align-items:center">
    <div class="col" style="gap:4px;align-items:center;flex:1">
      <div class="lbl">Volume 1 graphics.pdf p3 — pdf-render</div>
      {img(f"{REND}/g3-ours.png", crop=(130, 770, 980, 1085), width=292)}
    </div>
    <div class="col" style="gap:4px;align-items:center;flex:1">
      <div class="lbl">Volume 1 graphics.pdf p3 — Poppler 26.12.0</div>
      {img(f"{REND}/g3-pop-3.png", crop=(130, 770, 980, 1085), width=292)}
    </div>
  </div>
  <div class="s c" style="margin-top:5px"><code>/GSsoft</code> Luminosity SMask (left) and <code>/FmGroup</code> Screen group (right): interior pixels match Poppler to 0–1/255 (full-page SSIM 0.9920).</div>
</div>"""


# ============================================================ Chapter 18
D["9a6d2e09-1fb2"] = """<h1>Annotation &amp; AcroForm widget rendering pipeline (ISO 32000-2 §12.5)</h1>
<div class="row" style="gap:8px;align-items:stretch">
  <div class="col" style="flex:1;gap:7px">""" + \
    fb("1. Filter by /F Flags (Table 165)", "<code>Hidden</code> (bit 2): never drawn.<br>Screen mode: skip <code>NoView</code> (bit 6).<br>Print mode (<code>--print</code>): require <code>Print</code> (bit 3).", "blue") + DOWN + \
    fb("2. Prefer /AP /N Appearance Stream", "If <code>/N</code> is a subdictionary, select state via <code>/AS</code> (e.g. <code>/Yes</code> vs. <code>/Off</code>). Map <code>/BBox × /Matrix → /Rect</code> via <code>appearance_matrix</code> and run <code>draw_form_at</code>.", "acc") + """
  </div>""" + RIGHT + """
  <div class="col" style="flex:0.95;gap:7px">""" + \
    fb("3. Appearance-Less Fallback", "When <code>/AP /N</code> is absent, synthesize:<br>• <code>Highlight</code>: <code>/QuadPoints</code> + <code>Multiply</code><br>• <code>Underline / StrikeOut / Line</code><br>• <code>Square / Circle</code> (<code>/C</code>, <code>/IC</code>, <code>/BS /W</code>)<br>• <code>FreeText / Widget</code> (<code>/MK</code>, checkmark, <code>/V</code>)", "warm") + DOWN + \
    fb("4. Composite Before Page Backdrop", "Drawn over page group before paper composite so <code>Multiply</code> highlights preserve crisp black text.", "green") + """
  </div>
</div>"""


D["0b7e3f1a-20c3"] = f"""<h1>Annotations &amp; form widgets: screen mode vs. print mode</h1>
<div class="row" style="gap:10px;align-items:flex-start;margin-bottom:8px">
  <div class="col" style="gap:4px;align-items:center;flex:1">
    <div class="lbl">Screen mode (default · 9 annotations drawn)</div>
    {img(f"{REND}/ta-p2-screen.png", width=308)}
    <div class="s c"><code>Hidden</code> (/F 2) and <code>NoView</code> (/F 36) suppressed.</div>
  </div>
  <div class="col" style="gap:4px;align-items:center;flex:1">
    <div class="lbl">Print mode (<code>--print</code> · 10 annotations drawn)</div>
    {img(f"{REND}/ta-p2-print.png", width=308)}
    <div class="s c">Yellow <b>PRINT ONLY</b> stamp appears at bottom-right; <code>Hidden</code> stays hidden.</div>
  </div>
</div>
<div class="s">Shows <code>/AP /N</code> Highlight (Multiply), fallback <code>/QuadPoints</code> Highlight, Square + FreeText, rotated Stamp (<code>/Matrix</code>), Checkbox <code>/AS /Yes</code> vs. <code>/Off</code>, fallback Circle, and fallback Widget text field.</div>"""


# ============================================================ Chapter 19
D["1c8f4a2b-31d4"] = """<h1>Viewport tiling, Arc&lt;[u8]&gt; worker threads &amp; progressive rendering</h1>
<div class="row" style="gap:8px;align-items:stretch">
  <div class="col" style="flex:1.05;gap:8px">""" + \
    fb("Shared Read-Only PDF Bytes", "<span class='mono'>Arc&lt;[u8]&gt;</span> wrapped in <code>MemSource</code> — zero byte copy across threads.", "grey") + DOWN + \
    fb("std::thread::scope Worker Pool", "Each worker opens its own lightweight <code>Document</code> (keeping <code>pdf-core</code>'s fast single-threaded <code>Rc/RefCell</code> caches lock-free!) and pulls <code>TileRect</code> jobs from an <code>AtomicUsize</code> queue.", "acc") + """
  </div>""" + RIGHT + """
  <div class="col" style="flex:0.98;gap:8px">""" + \
    fb("Viewport Tile Shift (render_page_region)", "Concatenate <code>Matrix::translate(−x0, −y0)</code> onto <code>page_matrix</code> and allocate only <code>tile_w × tile_h</code> pixels — bit-for-bit identical to cropping a full render!", "blue") + DOWN + \
    fb("Progressive + Cancellable Loop", "1) Emit 36 DPI preview (&lt; 2 ms) for instant paint.<br>2) Stream 512 × 512 tiles checking <code>&amp;AtomicBool</code> before each tile so zoom/scroll cancels stale work.", "warm") + """
  </div>
</div>"""


def _bar_svg():
    # Real measured release-mode Apple Silicon timings from bench_tiling_and_parallel_scaling
    # Left panel: Latency comparison at 288 DPI (full 73.3 ms, tile 4.22 ms, preview 1.57 ms)
    # Right panel: Parallel speedup curves (1, 2, 4, 8 threads) for tiled 288 DPI & 16-page batch
    return """<svg viewBox="0 0 628 212" width="628" height="212" xmlns="http://www.w3.org/2000/svg">
  <!-- Left panel: Latency bars -->
  <rect x="0" y="0" width="298" height="212" rx="8" fill="var(--svg-panel)" stroke="var(--svg-panel-border)" stroke-width="1.2"/>
  <text x="14" y="22" font-size="12" font-weight="700" fill="var(--svg-ink)">288 DPI (2160×1760) latency &amp; RAM</text>

  <text x="14" y="54" font-size="11" font-weight="600" fill="var(--svg-ink)">Full page (14.5 MB)</text>
  <rect x="14" y="60" width="218" height="20" rx="4" fill="var(--svg-blue)"/>
  <text x="238" y="74" font-size="11" font-weight="700" fill="var(--svg-ink)">73.3 ms</text>

  <text x="14" y="106" font-size="11" font-weight="600" fill="var(--svg-ink)">512×512 tile (1.0 MB)</text>
  <rect x="14" y="112" width="16" height="20" rx="4" fill="var(--svg-teal)"/>
  <text x="36" y="126" font-size="11" font-weight="700" fill="var(--svg-ink)">4.22 ms (17× faster)</text>

  <text x="14" y="158" font-size="11" font-weight="600" fill="var(--svg-ink)">36 DPI preview (0.2 MB)</text>
  <rect x="14" y="164" width="7" height="20" rx="3" fill="var(--svg-warm)"/>
  <text x="27" y="178" font-size="11" font-weight="700" fill="var(--svg-ink)">1.57 ms (46× faster)</text>

  <!-- Right panel: Multi-core scaling -->
  <rect x="312" y="0" width="316" height="212" rx="8" fill="var(--svg-panel)" stroke="var(--svg-panel-border)" stroke-width="1.2"/>
  <text x="326" y="22" font-size="12" font-weight="700" fill="var(--svg-ink)">Multi-core scaling (1 → 8 threads)</text>

  <!-- Axes -->
  <line x1="354" y1="176" x2="606" y2="176" stroke="var(--svg-stroke)" stroke-width="1.2"/>
  <line x1="354" y1="40" x2="354" y2="176" stroke="var(--svg-stroke)" stroke-width="1.2"/>

  <!-- Y gridlines: 1x, 2x, 4x, 6x (scale: y = 176 - (s/6)*130) -->
  <line x1="354" y1="133" x2="606" y2="133" stroke="var(--grid-line)" stroke-dasharray="3,3"/>
  <line x1="354" y1="89" x2="606" y2="89" stroke="var(--grid-line)" stroke-dasharray="3,3"/>
  <line x1="354" y1="46" x2="606" y2="46" stroke="var(--grid-line)" stroke-dasharray="3,3"/>
  <text x="348" y="179" font-size="10" text-anchor="end" fill="var(--svg-muted)">0×</text>
  <text x="348" y="136" font-size="10" text-anchor="end" fill="var(--svg-muted)">2×</text>
  <text x="348" y="92" font-size="10" text-anchor="end" fill="var(--svg-muted)">4×</text>
  <text x="348" y="49" font-size="10" text-anchor="end" fill="var(--svg-muted)">6×</text>

  <!-- X labels: 1, 2, 4, 8 threads at x=374, 444, 514, 584 -->
  <text x="374" y="191" font-size="10.5" text-anchor="middle" fill="var(--svg-muted)">1T</text>
  <text x="444" y="191" font-size="10.5" text-anchor="middle" fill="var(--svg-muted)">2T</text>
  <text x="514" y="191" font-size="10.5" text-anchor="middle" fill="var(--svg-muted)">4T</text>
  <text x="584" y="191" font-size="10.5" text-anchor="middle" fill="var(--svg-muted)">8T</text>

  <!-- Multi-page 16p @ 144 DPI: 1.00x (154), 2.02x (132), 3.44x (101), 5.70x (52) -->
  <polyline points="374,154 444,132 514,101 584,52" fill="none" stroke="var(--svg-teal)" stroke-width="2.5"/>
  <circle cx="374" cy="154" r="3.5" fill="var(--svg-teal)"/>
  <circle cx="444" cy="132" r="3.5" fill="var(--svg-teal)"/>
  <circle cx="514" cy="101" r="3.5" fill="var(--svg-teal)"/>
  <circle cx="584" cy="52" r="4" fill="var(--svg-teal)"/>
  <text x="580" y="43" font-size="10.5" font-weight="700" text-anchor="end" fill="var(--svg-teal)">5.70× (16p: 170→30 ms)</text>

  <!-- Single-page tiled 512 @ 288 DPI: 1.00x (154), 1.78x (137), 3.10x (109), 3.78x (94) -->
  <polyline points="374,154 444,137 514,109 584,94" fill="none" stroke="var(--svg-blue)" stroke-width="2.5"/>
  <circle cx="374" cy="154" r="3.5" fill="var(--svg-blue)"/>
  <circle cx="444" cy="137" r="3.5" fill="var(--svg-blue)"/>
  <circle cx="514" cy="109" r="3.5" fill="var(--svg-blue)"/>
  <circle cx="584" cy="94" r="4" fill="var(--svg-blue)"/>
  <text x="602" y="132" font-size="10.5" font-weight="700" text-anchor="end" fill="var(--svg-blue)">3.78× (tiled: 75→20 ms)</text>
</svg>"""


D["2d9a5b3c-42e5"] = f"""<h1>Measured release-mode tiling &amp; multi-core performance</h1>
{_bar_svg()}
<div class="s" style="margin-top:6px">Measured in <code>--release</code> on Apple Silicon via <code>bench_tiling_and_parallel_scaling</code> (<code>transparency-annots.pdf</code>: 16 blend modes, 4 transparency groups, 3 soft masks). Zero locks between workers.</div>"""


# ============================================================ Chapter 20
_SWEEP_ROWS = [
    ("graphics.pdf p1", 0.9996, 1.71, "acc"),
    ("geometry-paths.pdf p2", 0.9993, 1.00, "acc"),
    ("text-fonts.pdf p1", 0.9992, 2.93, "acc"),
    ("graphics.pdf p2", 0.9970, 5.11, "acc"),
    ("text-render.pdf p1", 0.9936, 6.30, "acc"),
    ("geometry-paths.pdf p1", 0.9926, 3.67, "acc"),
    ("chrome-graphics.pdf p1", 0.9925, 8.76, "acc"),
    ("graphics.pdf p3", 0.9920, 8.31, "acc"),
    ("transparency-annots.pdf p1", 0.9894, 6.04, "acc"),
    ("paint-shadings.pdf p1", 0.9824, 8.95, "acc"),
    ("text-render.pdf p2", 0.9816, 15.81, "blue"),
    ("transparency-annots.pdf p2", 0.9797, 11.40, "blue"),
    ("color-images.pdf p1*", 0.9790, 24.50, "blue"),
    ("annots-actions.pdf p1", 0.9768, 14.74, "blue"),
    ("color-images.pdf p2", 0.9657, 13.03, "blue"),
    ("form.pdf p1†", 0.9310, 37.27, "warm"),
    ("paint-shadings.pdf p2‡", 0.8919, 25.84, "warm"),
]

_sweep_bars = []
for _i, (_lbl, _ssim, _rmse, _cls) in enumerate(_SWEEP_ROWS):
    _pct = max(4.0, min(100.0, (_ssim - 0.85) / 0.15 * 100.0))
    _bar_col = "var(--svg-teal)" if _cls == "acc" else ("var(--svg-blue)" if _cls == "blue" else "var(--svg-warm)")
    _sweep_bars.append(
        f'<div style="display:grid;grid-template-columns:168px 1fr 118px;gap:8px;align-items:center;font-size:11px;line-height:1.25">'
        f'<div class="mono" style="font-size:10.5px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">{_lbl}</div>'
        f'<div style="height:10px;border-radius:3px;background:var(--grey-bg);overflow:hidden">'
        f'<div style="height:100%;width:{_pct:.1f}%;background:{_bar_col};border-radius:3px"></div></div>'
        f'<div class="mono" style="font-size:10.5px;text-align:right"><b>{_ssim:.4f}</b> · { _rmse:4.1f}</div></div>'
    )

D["3e0b6c4d-53f6"] = f"""<h1>17-page SSIM &amp; RMSE regression sweep vs. Poppler pdftoppm (144 DPI)</h1>
<div class="box" style="padding:10px 12px;display:flex;flex-direction:column;gap:4px">
  <div style="display:grid;grid-template-columns:168px 1fr 118px;gap:8px;font-size:10.5px;font-weight:700;color:var(--muted);padding-bottom:4px;border-bottom:1px solid var(--divider)">
    <div>Fixture &amp; Page</div><div>SSIM (0.85 → 1.00)</div><div style="text-align:right">SSIM · RMSE</div>
  </div>
  {"".join(_sweep_bars)}
</div>
<div class="s" style="margin-top:6px">15 of 17 pages exceed SSIM 0.965. Notes: *Poppler defaults to overprint off; †appearance-less AcroForm widgets synthesized independently; ‡30° rotated tiling phase differs slightly in Splash.</div>"""


D["4f1c7d5e-6407"] = f"""<h1>When reference renderers disagree: /I false and /K true groups</h1>
<div class="row" style="gap:10px;align-items:flex-start">
  <div class="col" style="gap:4px;align-items:center;flex:1">
    <div class="lbl">pdf-render (§11.4.8)</div>
    {img(f"{REND}/ta-p1-ours.png", crop=(296, 410, 1030, 586), width=196)}
    <div class="s c"><b>NIsoNK</b> multiplies stripes; <b>IsoK</b> &amp; <b>NIsoK</b> knock out siblings.</div>
  </div>
  <div class="col" style="gap:4px;align-items:center;flex:1">
    <div class="lbl">Poppler Splash (pdftoppm)</div>
    {img(f"{REND}/ta-p1-pop-1.png", crop=(296, 410, 1030, 586), width=196)}
    <div class="s c">Handles <b>NIsoNK</b>; ignores <code>/K true</code> (blends siblings in IsoK/NIsoK).</div>
  </div>
  <div class="col" style="gap:4px;align-items:center;flex:1">
    <div class="lbl">Poppler Cairo (pdftocairo)</div>
    {img(f"{REND}/ta-p1-cairo-1.png", crop=(296, 410, 1030, 586), width=196)}
    <div class="s c">Ignores both <code>/I false</code> and <code>/K true</code> (all three look identical).</div>
  </div>
</div>
<div class="s" style="margin-top:7px">Crops show NIsoNK (left), IsoK (middle), and NIsoK (right) from <code>transparency-annots.pdf</code> p1. Reference renderers catch regressions fast, but exact ISO 32000-2 formula tests remain the ground truth.</div>"""


# ============================================================ Chapter 21
D["5a2d8e6f-7518"] = """<h1>Hybrid CPU-tile + GPU-compositor architecture for Quire</h1>
<div class="row" style="gap:10px;align-items:stretch">
  <div class="col" style="flex:1.05;gap:8px">""" + \
    fb("CPU Worker Pool (pdf-render)", "• 100% deterministic ISO 32000-2 rasterizer<br>• Exact Coons/tensor meshes, ICC BPC, overprint, non-isolated &amp; knockout groups, /SMask<br>• 512 × 512 tiles in ~4 ms on background threads<br>• Zero GPU driver quirks; compiles cleanly to WASM", "acc") + """
  </div>""" + RIGHT + """
  <div class="col" style="flex:0.98;gap:8px">""" + \
    fb("GPU Compositor (wgpu / Metal / Skia)", "• Uploads completed CPU tile textures to GPU atlas<br>• 120 Hz smooth pan, pinch-zoom &amp; page shadows<br>• Instant vector overlays: live text selection, ink drawing, search highlights &amp; widget cursors<br>• Optional compute-shader (Vello) fast path for simple vector pages", "blue") + """
  </div>
</div>
<div class="box green" style="margin-top:9px;padding:8px 12px">
  <span class="b">Why hybrid wins for a PDF viewer:</span> <span class="s">PDF's worst-case state machine (non-isolated knockout groups, PostScript calculator functions, JBIG2, CMYK overprint) stays clean and spec-exact on CPU cores, while every interactive frame stays locked at 120 fps on the GPU.</span>
</div>"""
