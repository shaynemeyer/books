# Parts III and IV diagrams for How PDF Rendering Works (Chapters 7 to 10).
# Executed by build2.py, which supplies D, CSS, step() and REND.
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
    b = "border:1px solid #cfd3d9;border-radius:6px;" if border else ""
    cr = "image-rendering:pixelated;" if crisp else ""
    return f'<img style="width:{width}px;{b}{cr}display:block" src="data:image/png;base64,{base64.b64encode(buf.getvalue()).decode()}">'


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
    fb("Part V · Text (Ch. 11–13)", "TrueType/CFF/Type 1 outlines via skrifa, glyph cache, Type 3 &amp; fallback", "grey"),
    fb("Part VI · Paint (Ch. 14–15)", "Axial, radial &amp; mesh shadings (Types 1–7); colored/uncolored tiling patterns", "grey"),
    fb("Part VII · Transparency (Ch. 16–17)", "All 16 blend modes, isolated &amp; knockout groups, alpha &amp; luminosity SMasks", "grey"),
    fb("Part VIII · Into Quire (Ch. 18–21)", "Annotations &amp; forms, tiles &amp; threads, reference pixel-diff suite, GPU look-ahead", "grey"),
]) + """</div>
<div class="s" style="margin-top:10px">Teal cards are complete and verified in this release (five pure-Rust permissive crates, Rust 1.85 MSRV). Gray cards follow in Milestones 3–4.</div>"""


# ============================================================ Chapter 7
D["a3c19e42-7f10"] = """<h1>ColorContext: from PDF color spaces to display sRGB</h1>
<div class="row" style="gap:8px;align-items:stretch">
  <div class="col" style="flex:1.1;gap:7px">""" + \
    fb("Device spaces (§8.6.4)", "DeviceGray · DeviceRGB · DeviceCMYK<br>Remapped via /DefaultGray, /DefaultRGB, /DefaultCMYK (§8.6.5.6).", "grey") + \
    fb("CIE spaces (§8.6.5.2–.4)", "CalGray · CalRGB · Lab → CIE XYZ → Bradford CAT to D65 (skipped if AbsoluteColorimetric).", "blue") + \
    fb("ICCBased (§8.6.5.5)", "moxcms pure-Rust transforms cached by (profile hash, intent, BPC) + /Alternate fallback.", "acc") + \
    fb("Special spaces (§8.6.6)", "Indexed · Separation (/None, /All, spot) · DeviceN → evaluate tint/lookup into base space.", "warm") + """
  </div>""" + RIGHT + """
  <div class="col" style="flex:0.95;gap:8px;justify-content:center">""" + \
    fb("Rendering Intent + BPC", "<code>ri</code> / <code>/RI</code> / image <code>/Intent</code>.<br><code>/UseBlackPtComp</code> (/ON, /OFF, /Default) forced OFF for AbsoluteColorimetric (§8.6.5.9).", "green") + DOWN + \
    fb("Resolved Paint", "<b>Paint::None</b> (/Separation /None)<br><b>Paint::Solid(Rgba8)</b> (source-over)<br><b>Paint::CmykOverprint</b> (OPM=1)<br><b>Paint::SpotOverprint</b> (transmittance)", "acc") + """
  </div>
</div>"""


D["b4d28f53-8a21"] = f"""<h1>Calibrated CIE and ICC spaces rendered by pdf-render</h1>
<div class="row" style="gap:10px;align-items:flex-start;justify-content:space-between">
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">Gray · CalGray G=1 / 2.2</div>
    {img(f"{REND}/ci-p1-ours.png", crop=(50, 60, 286, 240), width=146)}
    <div class="s c">Linear G=1 brightens 0.5 to sRGB 188</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">CalRGB D50: Rel vs. Abs</div>
    {img(f"{REND}/ci-p1-ours.png", crop=(306, 60, 538, 240), width=146)}
    <div class="s c">Abs preserves warm D50 paper white</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">CIE L*a*b* (4 patches)</div>
    {img(f"{REND}/ci-p1-ours.png", crop=(558, 60, 786, 240), width=146)}
    <div class="s c">L*a*b* → XYZ → Bradford D65 → sRGB</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">ICCBased sRGB</div>
    {img(f"{REND}/ci-p1-ours.png", crop=(806, 60, 1034, 240), width=146)}
    <div class="s c">v2.4 matrix-shaper via moxcms</div>
  </div>
</div>"""


D["c5e39a64-9b32"] = f"""<h1>Black Point Compensation: UseBlackPtComp /OFF vs. /ON</h1>
<div class="row" style="gap:14px;align-items:center">
  <div class="col" style="gap:6px;align-items:center">
    <div class="lbl">Raised-black ICC ramp (Y_bp = 0.04)</div>
    {img(f"{REND}/ci-p1-ours.png", crop=(50, 292, 286, 480), width=230)}
    <div class="row" style="gap:16px;font-size:11px;color:#4f5d5b">
      <span>Top: <b>/OFF</b> (sRGB 57 floor)</span>
      <span>Bottom: <b>/ON</b> (sRGB 0 black)</span>
    </div>
  </div>
  <div class="col" style="flex:1;gap:8px">
    {fb("ISO 18619 linear XYZ scaling", "With display black Y_dst = 0 and source black Y_bp:<br><span class='mono'>scale = 1 / (1 − Y_bp)<br>offset = 1 − scale<br>v' = clamp(v · scale + offset, 0, 1)</span>", "acc")}
    {fb("Why PDF 2.0 made it per-object", "Photographic images gain contrast and shadow separation with BPC ON, while sensitive brand solids can set <code>/UseBlackPtComp /OFF</code> inside an ExtGState (PDF20 AN001).", "warm")}
    {fb("AbsoluteColorimetric rule (§8.6.5.9)", "BPC is forced OFF whenever rendering intent is <code>AbsoluteColorimetric</code> so proofing preserves media black accurately.", "grey")}
  </div>
</div>"""


# ============================================================ Chapter 8
D["d6f4ab75-0c43"] = f"""<h1>Special spaces: Indexed, Separation (/None), and DeviceN</h1>
<div class="row" style="gap:12px;align-items:flex-start;justify-content:space-between">
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">Indexed over CalRGB</div>
    {img(f"{REND}/ci-p1-ours.png", crop=(306, 292, 534, 480), width=196)}
    <div class="s c">1-byte index → LUT → CalRGB Bradford transform</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">Separation + /None</div>
    {img(f"{REND}/ci-p1-ours.png", crop=(558, 292, 786, 480), width=196)}
    <div class="s c">Top: /QuireTeal ramp · Bottom: /None paints nothing</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">DeviceN [/Cyan /Magenta]</div>
    {img(f"{REND}/ci-p1-ours.png", crop=(806, 292, 1034, 480), width=196)}
    <div class="s c">Type 4 PostScript tint function <code>&#123; 0 0 &#125;</code> → CMYK</div>
  </div>
</div>"""


D["e7a5bc86-1d54"] = f"""<h1>Subtractive overprint preview (ISO 32000-2 §8.6.7)</h1>
<div class="row" style="gap:10px;align-items:flex-start;justify-content:space-between">
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">Knockout (/op false)</div>
    {img(f"{REND}/ci-p1-ours.png", crop=(48, 556, 360, 804), width=198)}
    <div class="s c">Yellow replaces Cyan completely → pure Yellow overlap</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">CMYK /op true /OPM 1</div>
    {img(f"{REND}/ci-p1-ours.png", crop=(364, 556, 676, 804), width=198)}
    <div class="s c">Zero channels preserve backdrop → <b>Green</b> overlap</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">Separation &amp; spot overprint</div>
    {img(f"{REND}/ci-p1-ours.png", crop=(696, 556, 1052, 804), width=198)}
    <div class="s c">Magenta + Yellow → <b>Red</b>; Gold + Teal → olive</div>
  </div>
</div>
<div class="box grey s" style="margin-top:10px">Passing <code>--no-overprint</code> to <code>pdfx render</code> sets <code>overprint_preview = false</code>, turning the middle green lens back into a standard knockout yellow circle.</div>"""


# ============================================================ Chapter 9
D["f8b6cd97-2e65"] = """<h1>Four pure-Rust image codecs and their PDF quirks</h1>
<div style="display:grid;grid-template-columns:1fr 1fr;gap:9px">""" + "".join([
    fb("DCTDecode · zune-jpeg (0.5)", "<b>Precedence (§7.4.8 Table 13):</b> Adobe APP14 overrides <code>/ColorTransform</code>; default is 1 for 3-comp, 0 for 4-comp. Keep 4-comp CMYK/YCCK raw so PDF <code>/Decode [1 0 …]</code> and ICC run after.", "acc"),
    fb("JPXDecode · hayro-jpeg2000 (0.3)", "<b>Container color space (§8.9.5.1):</b> PDF may omit <code>/ColorSpace</code>; inherit JP2's enumerated space or embedded ICC profile, and split any opacity channel into soft alpha.", "blue"),
    fb("CCITTFaxDecode · hayro-ccitt (0.3)", "<b>BlackIs1 polarity (§7.4.6 Table 11):</b> default <code>false</code> emits 1=white, 0=black (matching DeviceGray). Also tolerate real-world typo <code>/Blackls1</code> and truncated trailing rows.", "warm"),
    fb("JBIG2Decode · hayro-jbig2 (0.3)", "<b>Inverted polarity (§7.4.7):</b> JBIG2 bitmaps use 1=black, but PDF expects 0=black, 1=white. Resolve shared page-0 segments from <code>/DecodeParms /JBIG2Globals</code> before decoding.", "green"),
]) + """</div>
<div class="box grey s" style="margin-top:10px">Every codec runs after <code>pdf_core::filters::decode_partial</code> strips general filters (ASCIIHex, ASCII85, Flate, LZW) and checks <code>width × height ≤ 64,000,000</code> <b>before</b> allocating sample buffers.</div>"""


D["09c7de08-3f76"] = f"""<h1>All four codecs decoded by pdf-render (color-images.pdf page 2)</h1>
<div class="row" style="gap:10px;align-items:flex-start;justify-content:space-between">
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">DCTDecode (JPEG)</div>
    {img(f"{REND}/ci-p2-ours.png", crop=(50, 56, 254, 264), width=148)}
    <div class="s c">48×48 RGB via zune-jpeg</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">JPXDecode (JP2)</div>
    {img(f"{REND}/ci-p2-ours.png", crop=(302, 56, 506, 264), width=148)}
    <div class="s c">No /ColorSpace; JP2 sRGB</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">CCITTFaxDecode (G4)</div>
    {img(f"{REND}/ci-p2-ours.png", crop=(554, 56, 758, 264), width=148)}
    <div class="s c">/K −1, /BlackIs1 true</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">JBIG2Decode (MMR)</div>
    {img(f"{REND}/ci-p2-ours.png", crop=(806, 56, 1010, 264), width=148)}
    <div class="s c">0-pixel diff vs. CCITT</div>
  </div>
</div>
<div class="row" style="gap:14px;align-items:center;margin-top:12px;padding-top:10px;border-top:1px solid #e1e4e8">
  <div class="col" style="gap:4px;align-items:center">
    <div class="lbl">image-ccitt.pdf</div>
    {img(f"{REND}/ccitt-1.png", width=108, crisp=True)}
  </div>
  <div class="col" style="gap:4px;align-items:center">
    <div class="lbl">BlackIs1 false</div>
    {img(f"{REND}/ccitt-0.png", width=108, crisp=True)}
  </div>
  <div class="col" style="gap:4px;align-items:center">
    <div class="lbl">image-jpx.pdf</div>
    {img(f"{REND}/jpx-1.png", width=108, crisp=True)}
  </div>
  <div class="box acc s" style="flex:1">At 1:1 DPI (96 DPI = 64×48 px), both Volume 1's <code>image-ccitt.pdf</code> and <code>image-jpx.pdf</code> match their original Pillow ground-truth pixels with <b>0 differing bytes out of 9,216</b>, and <code>BlackIs1 false</code> is the exact bitwise inverse.</div>
</div>"""


# ============================================================ Chapter 10
D["1ad8ef19-4087"] = f"""<h1>Unit-square CTM mapping, /Interpolate, and Poppler's texel shift</h1>
<div class="row" style="gap:10px;align-items:flex-start;justify-content:space-between">
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">/Interpolate false</div>
    {img(f"{REND}/ci-p2-ours.png", crop=(50, 326, 230, 506), width=148)}
    <div class="s c">Sharp nearest-neighbor cells</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">/Interpolate true (ours)</div>
    {img(f"{REND}/ci-p2-ours.png", crop=(262, 326, 442, 506), width=148)}
    <div class="s c">Centered bilinear (sx − 0.5)</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">Poppler Splash bilinear</div>
    {img(f"{REND}/ci-p2-pop-2.png", crop=(262, 326, 442, 506), width=148)}
    <div class="s c">Note 0.5-texel top-left shift</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">Rotated &amp; sheared CTM</div>
    {img(f"{REND}/ci-p2-ours.png", crop=(500, 310, 726, 530), width=148)}
    <div class="s c">Inverse CTM + analytic edge AA</div>
  </div>
</div>"""


D["2be9f02a-5198"] = f"""<h1>Four PDF masking modes and /SMask /Matte un-matting</h1>
<div class="row" style="gap:12px;align-items:flex-start">
  <div class="col" style="gap:5px;align-items:center;flex:1.45">
    <div class="lbl">Stencil · Color-key · Explicit mask</div>
    {img(f"{REND}/ci-p2-ours.png", crop=(48, 584, 632, 816), width=352)}
    <div class="s c">Striped backdrop shows cleanly through transparent stencil, color-key and explicit mask pixels</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">/SMask without vs. with /Matte [1 1 1]</div>
    {img(f"{REND}/ci-p2-ours.png", crop=(656, 584, 1032, 816), width=254)}
    <div class="s c">Left: pre-blended white halo · Right: <code>c = m + (c' − m) / α</code></div>
  </div>
</div>"""


D["3cfa013b-62a9"] = f"""<h1>Milestone 2 verification: color-images.pdf and graphics.pdf page 2</h1>
<div class="row" style="gap:10px;align-items:flex-start;justify-content:space-between">
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">color-images.pdf p1 (ours)</div>
    {img(f"{REND}/ci-p1-ours.png", width=204)}
    <div class="s c">CIE, ICC, BPC, Spot &amp; Overprint</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">color-images.pdf p2 (ours)</div>
    {img(f"{REND}/ci-p2-ours.png", width=204)}
    <div class="s c">14/14 images (4 codecs + 4 masks)</div>
  </div>
  <div class="col" style="gap:5px;align-items:center;flex:1">
    <div class="lbl">graphics.pdf p2 (13/13 images)</div>
    {img(f"{REND}/gfx-p2-ours.png", crop=(110, 110, 1020, 440), width=204)}
    <div class="s c">12 of 13 images: 0.000 RMSE vs. Poppler</div>
  </div>
</div>"""
