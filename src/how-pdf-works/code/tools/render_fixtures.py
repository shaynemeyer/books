"""Build Volume 2 (How PDF Rendering Works) test fixtures.

Generates:
1. `geometry-paths.pdf` (Parts I–II):
   - Page 1 (540 x 440 pt): NonZero vs. Even-Odd stars & nested circles, cubic
     Bézier curves (c/v/y), Butt/Round/Square caps, Miter/Round/Bevel joins,
     miter-limit bevel fallback, dashed lines & curves with phase, 0-width
     hairlines, anisotropic CTM strokes, and nested q/Q clipping (W and W*).
   - Page 2 (360 x 240 pt, /Rotate 90, /CropBox [20 20 340 220]): verifies page
     rotation and non-zero crop-box origin handling.

2. `color-images.pdf` (Parts III–IV):
   - Page 1 (540 x 440 pt): DeviceGray vs. CalGray (Gamma 1.0 and 2.2), CalRGB
     D50 RelativeColorimetric vs. AbsoluteColorimetric, CIE Lab, ICCBased sRGB,
     Black Point Compensation (UseBlackPtComp /OFF vs. /ON on a raised-black ICC
     profile), Indexed over CalRGB, Separation spot ramp + /Separation /None,
     DeviceN duotone, and CMYK/Separation overprint (knockout vs. OPM=1 vs. spot).
   - Page 2 (540 x 440 pt): DCTDecode (JPEG), JPXDecode (JPEG 2000),
     CCITTFaxDecode (Group 4), JBIG2Decode (embedded MMR stream), /Interpolate
     false vs. true on a 5x5 pixel tile, rotated/sheared image under CTM, inline
     image, stencil /ImageMask, color-key /Mask, explicit /Mask stream, and
     /SMask without vs. with /Matte [1 1 1] un-matting.
"""

import io
import math
import pathlib
import struct
import sys
import zlib

TOOLS = pathlib.Path(__file__).resolve().parent
FIXTURES = TOOLS.parent / "crates/pdf-core/tests/fixtures"


def _circle_ops(cx: float, cy: float, r: float, ccw: bool = True) -> str:
    k = 0.5522847498 * r
    if ccw:
        return (
            f"{cx + r:.3f} {cy:.3f} m "
            f"{cx + r:.3f} {cy + k:.3f} {cx + k:.3f} {cy + r:.3f} {cx:.3f} {cy + r:.3f} c "
            f"{cx - k:.3f} {cy + r:.3f} {cx - r:.3f} {cy + k:.3f} {cx - r:.3f} {cy:.3f} c "
            f"{cx - r:.3f} {cy - k:.3f} {cx - k:.3f} {cy - r:.3f} {cx:.3f} {cy - r:.3f} c "
            f"{cx + k:.3f} {cy - r:.3f} {cx + r:.3f} {cy - k:.3f} {cx + r:.3f} {cy:.3f} c h\n"
        )
    return (
        f"{cx + r:.3f} {cy:.3f} m "
        f"{cx + r:.3f} {cy - k:.3f} {cx + k:.3f} {cy - r:.3f} {cx:.3f} {cy - r:.3f} c "
        f"{cx - k:.3f} {cy - r:.3f} {cx - r:.3f} {cy - k:.3f} {cx - r:.3f} {cy:.3f} c "
        f"{cx - r:.3f} {cy + k:.3f} {cx - k:.3f} {cy + r:.3f} {cx:.3f} {cy + r:.3f} c "
        f"{cx + k:.3f} {cy + r:.3f} {cx + r:.3f} {cy + k:.3f} {cx + r:.3f} {cy:.3f} c h\n"
    )


def _star_ops(cx: float, cy: float, r: float) -> str:
    # 5-point self-intersecting star: connect every 2nd vertex (0 -> 2 -> 4 -> 1 -> 3 -> 0)
    verts = []
    for i in range(5):
        a = math.pi / 2.0 + i * 2.0 * math.pi / 5.0
        verts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    order = [0, 2, 4, 1, 3]
    out = f"{verts[order[0]][0]:.3f} {verts[order[0]][1]:.3f} m "
    for idx in order[1:]:
        out += f"{verts[idx][0]:.3f} {verts[idx][1]:.3f} l "
    return out + "h\n"


def geometry_paths_pdf(write_pdf):
    # ---- Page 1: 540 x 440 pt comprehensive geometry test sheet
    s1 = []
    # Subtle warm frame border
    s1.append("q 0.88 0.87 0.84 RG 1 w 12 12 516 416 re S Q\n")

    # Row 1 (y ~ 310..410): Fills, winding rules, Bézier curves
    # 1a. NonZero star (solid center)
    s1.append("q 0.06 0.46 0.43 rg\n" + _star_ops(72, 365, 42) + "f Q\n")
    # 1b. Even-Odd star (hollow center)
    s1.append("q 0.70 0.15 0.12 rg\n" + _star_ops(174, 365, 42) + "f* Q\n")
    # 1c. Nested same-winding circles: NonZero (filled disc) vs Even-Odd (ring)
    s1.append("q 0.18 0.44 0.87 rg\n" + _circle_ops(276, 365, 40, True) + _circle_ops(276, 365, 20, True) + "f Q\n")
    s1.append("q 0.84 0.48 0.10 rg\n" + _circle_ops(376, 365, 40, True) + _circle_ops(376, 365, 20, True) + "f* Q\n")
    # 1d. Cubic Bézier S-ribbon (filled + dark stroked)
    s1.append(
        "q 0.25 0.62 0.44 rg 0.08 0.24 0.18 RG 2.2 w\n"
        "440 326 m 440 398 504 334 504 404 c 504 378 468 398 468 364 c 468 336 440 344 440 326 c h B Q\n"
    )

    # Row 2 (y ~ 180..290): Caps (Butt/Round/Square), Joins (Miter/Round/Bevel + MiterLimit)
    # 2a. Three caps with thin red vertical reference guides at x=44 and x=164
    s1.append("q 0.85 0.20 0.20 RG 1 w 44 190 m 44 282 l S 164 190 m 164 282 l S Q\n")
    for idx, (y, cap) in enumerate([(268, 0), (236, 1), (204, 2)]):
        s1.append(f"q 0.12 0.15 0.22 RG 14 w {cap} J 44 {y} m 164 {y} l S Q\n")

    # 2b. Four joins: Miter (10 M), Round, Bevel, and Miter-limit fallback (2 M)
    joins = [
        (210, 0, 10.0, "0.06 0.46 0.43"),
        (285, 1, 10.0, "0.18 0.44 0.87"),
        (360, 2, 10.0, "0.84 0.48 0.10"),
        (435, 0, 2.0, "0.70 0.15 0.12"),
    ]
    for bx, j, ml, rgb in joins:
        s1.append(f"q {rgb} RG 12 w {j} j {ml} M 0 J {bx} 198 m {bx + 34} 274 l {bx + 68} 198 l S Q\n")

    # Row 3 (y ~ 28..162): Dashes, hairlines, anisotropic CTM stroke, nested clipping
    # 3a. Solid hairline grid (0 w = 1 device px)
    s1.append("q 0.55 0.58 0.64 RG 0 w ")
    for gx in range(36, 157, 20):
        s1.append(f"{gx} 34 m {gx} 94 l S ")
    for gy in range(34, 95, 20):
        s1.append(f"36 {gy} m 156 {gy} l S ")
    s1.append("Q\n")
    # 3b. Dashed lines and phase-shifted dashed cubic curve
    s1.append("q 0.12 0.15 0.22 RG 4 w [12 6] 0 d 36 146 m 156 146 l S Q\n")
    s1.append("q 0.06 0.46 0.43 RG 4 w 1 J [10 8 2 8] 4 d 36 116 m 76 142 116 90 156 122 c S Q\n")

    # 3c. Anisotropic CTM stroke (horizontal 2x, vertical 0.5x -> elliptical round cap!)
    s1.append(
        "q 0.70 0.15 0.12 RG 1 0 0 1 258 96 cm 2.0 0 0 0.5 0 0 cm 12 w 1 J 1 j\n"
        "-30 -50 m 0 60 l 30 -50 l S Q\n"
    )

    # 3d. Nested clipping: outer circle clip -> 4 colorful bars -> inner diamond W* clip -> dark overlay -> restore -> unclipped accent bar
    s1.append("q\n")
    s1.append(_circle_ops(428, 96, 56, True) + "W n\n")
    s1.append("0.18 0.44 0.87 rg 365 112 130 38 re f\n")
    s1.append("0.06 0.46 0.43 rg 365 74 130 38 re f\n")
    s1.append("0.92 0.65 0.15 rg 365 36 130 38 re f\n")
    # Inner nested clip: diamond with hole (Even-Odd W*)
    s1.append("q\n")
    s1.append("428 140 m 472 96 l 428 52 l 384 96 l h ")
    s1.append("428 118 m 450 96 l 428 74 l 406 96 l h W* n\n")
    s1.append("0.11 0.13 0.19 rg 360 30 140 132 re f\n")
    s1.append("Q\n")
    s1.append("Q\n")
    # After restoring both clips, stroke the circle ring cleanly outside the clip
    s1.append("q 0.11 0.13 0.19 RG 2 w\n" + _circle_ops(428, 96, 56, True) + "S Q\n")
    # And draw a small red marker outside the clip to prove Q restored the clip stack
    s1.append("q 0.70 0.15 0.12 rg 492 40 16 112 re f Q\n")

    stream1 = "".join(s1).encode("ascii")

    # ---- Page 2: 360 x 240 pt rotated 90 deg CW with non-zero CropBox [20 20 340 220]
    s2 = (
        "q 0.96 0.94 0.89 rg 20 20 320 200 re f Q\n"
        # An asymmetric teal arrow pointing in PDF +Y (so after 90 CW rotation it points +X right!)
        "q 0.06 0.46 0.43 rg 160 50 m 200 50 l 200 145 l 230 145 l 180 198 l 130 145 l 160 145 l h f Q\n"
        # Red dot in PDF bottom-left corner of CropBox (becomes top-left after 90 CW)
        "q 0.70 0.15 0.12 rg 32 32 28 28 re f Q\n"
        # Blue triangle in PDF top-right corner of CropBox (becomes bottom-right after 90 CW)
        "q 0.18 0.44 0.87 rg 290 175 m 325 175 l 325 210 l h f Q\n"
    ).encode("ascii")

    objs = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R 5 0 R] /Count 2 /Resources << >> >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 540 440] /Contents 4 0 R >>",
        b"<< /Length %d >>\nstream\n%s\nendstream" % (len(stream1), stream1),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 360 240] /CropBox [20 20 340 220] /Rotate 90 /Contents 6 0 R >>",
        b"<< /Length %d >>\nstream\n%s\nendstream" % (len(s2), s2),
    ]
    return write_pdf(objs, root=1)


def _s15f16(v: float) -> int:
    return int(round(v * 65536.0))


def _build_icc_v2_rgb(desc: str, black_floor: float = 0.0) -> bytes:
    """Build a compact, deterministic ICC v2.4 RGB matrix-shaper profile.

    When `black_floor > 0`, the tone curve maps 0.0 -> `black_floor` in linear
    light so Black Point Compensation (`UseBlackPtComp /ON` vs `/OFF`) produces
    a clearly measurable shadow-tone difference.
    """
    def pad4(b: bytes) -> bytes:
        rem = len(b) % 4
        return b + (b"\x00" * (4 - rem) if rem else b"")

    def xyz_tag(x: float, y: float, z: float) -> bytes:
        return b"XYZ \x00\x00\x00\x00" + struct.pack(">iii", _s15f16(x), _s15f16(y), _s15f16(z))

    def desc_tag(text: str) -> bytes:
        raw = text.encode("ascii") + b"\x00"
        return b"desc\x00\x00\x00\x00" + struct.pack(">I", len(raw)) + raw + b"\x00" * 79

    def text_tag(text: str) -> bytes:
        return b"text\x00\x00\x00\x00" + text.encode("ascii") + b"\x00"

    entries = []
    for i in range(256):
        t = i / 255.0
        if black_floor > 0.0:
            lin = black_floor + (1.0 - black_floor) * (t ** 2.2)
        else:
            lin = t / 12.92 if t <= 0.04045 else ((t + 0.055) / 1.055) ** 2.4
        entries.append(max(0, min(65535, int(round(lin * 65535.0)))))
    trc = b"curv\x00\x00\x00\x00" + struct.pack(">I", 256) + struct.pack(">256H", *entries)

    # Standard D50-adapted sRGB primaries and D65 media white point.
    tags = [
        (b"desc", desc_tag(desc)),
        (b"cprt", text_tag("CC0")),
        (b"wtpt", xyz_tag(0.95047, 1.00000, 1.08883)),
        (b"rXYZ", xyz_tag(0.43607, 0.22249, 0.01392)),
        (b"gXYZ", xyz_tag(0.38515, 0.71687, 0.09708)),
        (b"bXYZ", xyz_tag(0.14307, 0.06061, 0.71410)),
        (b"rTRC", trc),
        (b"gTRC", trc),
        (b"bTRC", trc),
    ]
    if black_floor > 0.0:
        tags.append((b"bkpt", xyz_tag(0.96422 * black_floor, black_floor, 0.82521 * black_floor)))

    table_size = 4 + 12 * len(tags)
    offset = 128 + table_size
    table = bytearray(struct.pack(">I", len(tags)))
    body = bytearray()
    for sig, payload in tags:
        table += sig + struct.pack(">II", offset, len(payload))
        padded = pad4(payload)
        body += padded
        offset += len(padded)

    total_size = 128 + len(table) + len(body)
    hdr = bytearray(128)
    struct.pack_into(">I", hdr, 0, total_size)
    hdr[4:8] = b"    "
    struct.pack_into(">I", hdr, 8, 0x02400000)  # ICC v2.4
    hdr[12:16] = b"mntr"
    hdr[16:20] = b"RGB "
    hdr[20:24] = b"XYZ "
    struct.pack_into(">6H", hdr, 24, 2026, 1, 1, 0, 0, 0)
    hdr[36:40] = b"acsp"
    hdr[40:44] = b"APPL"
    struct.pack_into(">I", hdr, 64, 1)  # RelativeColorimetric
    struct.pack_into(">iii", hdr, 68, _s15f16(0.96422), _s15f16(1.0), _s15f16(0.82521))
    return bytes(hdr + table + body)


def _extract_tiff_strip(tiff_bytes: bytes) -> bytes:
    """Extract the single compressed image strip from a Pillow-written TIFF."""
    from PIL import Image

    im = Image.open(io.BytesIO(tiff_bytes))
    offs = im.tag_v2[273]
    counts = im.tag_v2[279]
    off = offs[0] if isinstance(offs, tuple) else int(offs)
    cnt = counts[0] if isinstance(counts, tuple) else int(counts)
    return tiff_bytes[off : off + cnt]


def _make_sample_rgb_tile(size: int = 48):
    """Deterministic colorful 48x48 RGB test badge (gradient + geometric shapes)."""
    from PIL import Image, ImageDraw

    im = Image.new("RGB", (size, size), (255, 255, 255))
    px = im.load()
    for y in range(size):
        for x in range(size):
            r = int(28 + 205 * x / (size - 1))
            g = int(42 + 185 * (1.0 - y / (size - 1)))
            b = int(195 - 140 * x / (size - 1))
            px[x, y] = (r, g, b)
    d = ImageDraw.Draw(im)
    d.rectangle([3, 3, size - 4, size - 4], outline=(24, 30, 42), width=2)
    d.ellipse([11, 11, size - 12, size - 12], fill=(242, 238, 228), outline=(15, 118, 110), width=3)
    d.polygon([(size // 2, 16), (size - 17, size - 17), (17, size - 17)], fill=(180, 38, 30))
    return im


def _make_bilevel_icon(size: int = 48):
    """Deterministic crisp 1-bit technical grid + circle + diagonal mark."""
    from PIL import Image, ImageDraw

    im = Image.new("1", (size, size), 1)  # 1 = white
    d = ImageDraw.Draw(im)
    d.rectangle([2, 2, size - 3, size - 3], outline=0, width=3)
    d.line([4, 4, size - 5, size - 5], fill=0, width=3)
    d.line([size - 5, 4, 4, size - 5], fill=0, width=3)
    d.ellipse([12, 12, size - 13, size - 13], fill=1, outline=0, width=3)
    d.rectangle([20, 20, size - 21, size - 21], fill=0)
    return im


def _build_jbig2_mmr_embedded(img_1bit) -> bytes:
    """Wrap a 1-bit Pillow image into a valid embedded JBIG2 bitstream (ISO/IEC 14492 D.3).

    Uses a Page Information segment (type 48) and an Immediate Lossless Generic
    Region segment (type 39) with MMR=1 carrying CCITT Group 4 compressed data.
    """
    from PIL import ImageOps

    w, h = img_1bit.size
    # Pillow writes 1-bit TIFF with MinIsBlack (0=white-run, 1=black-run),
    # whereas JBIG2 MMR expects 0=white, 1=black. Invert so black lines stay black.
    inverted = ImageOps.invert(img_1bit.convert("L")).convert("1")
    buf = io.BytesIO()
    inverted.save(buf, format="TIFF", compression="group4")
    mmr = _extract_tiff_strip(buf.getvalue())

    # Segment 1: Page Information (type 48 = 0x30), page_assoc = 1, data_len = 19.
    page_data = struct.pack(">IIIIB H", w, h, 0, 0, 0x01, 0x0000)
    seg1 = struct.pack(">IBBBI", 1, 0x30, 0x00, 1, len(page_data)) + page_data

    # Segment 2: Immediate Lossless Generic Region (type 39 = 0x27), page_assoc = 1.
    # Region info (17 bytes) + generic region flags (1 byte: MMR=1 -> 0x01) + MMR data.
    reg_hdr = struct.pack(">IIIIBB", w, h, 0, 0, 0x00, 0x01)
    reg_data = reg_hdr + mmr
    seg2 = struct.pack(">IBBBI", 2, 0x27, 0x00, 1, len(reg_data)) + reg_data
    return seg1 + seg2


def color_images_pdf(write_pdf):
    """Build `color-images.pdf`: Page 1 exercises Part III color management and
    overprint; Page 2 exercises Part IV image codecs, resampling, CTM, and masks.
    """
    objs: list[bytes] = []

    def add_obj(body: bytes) -> int:
        objs.append(body)
        return len(objs)

    def add_stream(d_inner: str, data: bytes, flate: bool = False) -> int:
        if flate:
            comp = zlib.compress(data, level=9)
            filt = "/Filter /FlateDecode "
            payload = comp
        else:
            filt = ""
            payload = data
        hdr = f"<< {d_inner} {filt}/Length {len(payload)} >>\nstream\n".encode("ascii")
        return add_obj(hdr + payload + b"\nendstream")

    # Reserve 1 = Catalog, 2 = Pages, 3 = Page1, 4 = Page2
    objs.extend([b"", b"", b"", b""])

    # ---- Color space & ExtGState resources for Page 1
    icc_srgb_bytes = _build_icc_v2_rgb("Quire Minimal sRGB")
    icc_srgb_id = add_stream("/N 3 /Alternate /DeviceRGB", icc_srgb_bytes, flate=True)

    icc_raised_bytes = _build_icc_v2_rgb("Quire Raised Black", black_floor=0.04)
    icc_raised_id = add_stream("/N 3 /Alternate /DeviceRGB", icc_raised_bytes, flate=True)

    cs_cal_gray_1 = add_obj(b"[/CalGray << /WhitePoint [0.9505 1.0 1.089] /Gamma 1.0 >>]")
    cs_cal_gray_22 = add_obj(b"[/CalGray << /WhitePoint [0.9505 1.0 1.089] /Gamma 2.2 >>]")
    # Wide-gamut D50 CalRGB (matches standard D50 sRGB primaries)
    cs_cal_rgb = add_obj(
        b"[/CalRGB << /WhitePoint [0.9642 1.0 0.8249] /Gamma [2.2 2.2 2.2] "
        b"/Matrix [0.43607 0.22249 0.01392 0.38515 0.71687 0.09708 0.14307 0.06061 0.71410] >>]"
    )
    cs_lab = add_obj(b"[/Lab << /WhitePoint [0.9642 1.0 0.8249] /Range [-100 100 -100 100] >>]")
    cs_icc_srgb = add_obj(f"[/ICCBased {icc_srgb_id} 0 R]".encode("ascii"))
    cs_icc_raised = add_obj(f"[/ICCBased {icc_raised_id} 0 R]".encode("ascii"))

    # Indexed over CalRGB (4 swatches: teal, crimson, gold, navy)
    idx_lut = bytes([15, 118, 110, 180, 38, 30, 232, 168, 32, 28, 48, 92])
    idx_lut_hex = idx_lut.hex().upper()
    cs_indexed_cal = add_obj(f"[/Indexed {cs_cal_rgb} 0 R 3 <{idx_lut_hex}>]".encode("ascii"))

    # Separation spot ink (/QuireTeal) via Type 2 exponential tint transform into DeviceRGB
    fn_teal = add_obj(b"<< /FunctionType 2 /Domain [0 1] /C0 [1 1 1] /C1 [0.06 0.46 0.43] /N 1 >>")
    cs_sep_teal = add_obj(f"[/Separation /QuireTeal /DeviceRGB {fn_teal} 0 R]".encode("ascii"))

    fn_gold = add_obj(b"<< /FunctionType 2 /Domain [0 1] /C0 [1 1 1] /C1 [0.92 0.65 0.12] /N 1 >>")
    cs_sep_gold = add_obj(f"[/Separation /QuireGold /DeviceRGB {fn_gold} 0 R]".encode("ascii"))

    fn_none = add_obj(b"<< /FunctionType 2 /Domain [0 1] /C0 [1 1 1] /C1 [1 0 0] /N 1 >>")
    cs_sep_none = add_obj(f"[/Separation /None /DeviceRGB {fn_none} 0 R]".encode("ascii"))

    # Separation process inks for overprint testing
    fn_mag = add_obj(b"<< /FunctionType 2 /Domain [0 1] /C0 [0 0 0 0] /C1 [0 1 0 0] /N 1 >>")
    cs_sep_mag = add_obj(f"[/Separation /Magenta /DeviceCMYK {fn_mag} 0 R]".encode("ascii"))
    fn_yel = add_obj(b"<< /FunctionType 2 /Domain [0 1] /C0 [0 0 0 0] /C1 [0 0 1 0] /N 1 >>")
    cs_sep_yel = add_obj(f"[/Separation /Yellow /DeviceCMYK {fn_yel} 0 R]".encode("ascii"))

    # DeviceN [/Cyan /Magenta] -> DeviceCMYK via Type 4 PostScript calculator `{ 0 0 }`
    fn_devn = add_stream("/FunctionType 4 /Domain [0 1 0 1] /Range [0 1 0 1 0 1 0 1]", b"{ 0 0 }")
    cs_devn = add_obj(f"[/DeviceN [/Cyan /Magenta] /DeviceCMYK {fn_devn} 0 R]".encode("ascii"))

    # ExtGStates for BPC and Overprint
    gs_bpc_off = add_obj(b"<< /Type /ExtGState /RI /RelativeColorimetric /UseBlackPtComp /OFF >>")
    gs_bpc_on = add_obj(b"<< /Type /ExtGState /RI /RelativeColorimetric /UseBlackPtComp /ON >>")
    gs_op_ko = add_obj(b"<< /Type /ExtGState /op false /OP false /OPM 0 >>")
    gs_op_1 = add_obj(b"<< /Type /ExtGState /op true /OP true /OPM 1 >>")

    # ---- Page 1 content stream: 540 x 440 pt
    p1 = []
    p1.append("q 0.88 0.87 0.84 RG 1 w 12 12 516 416 re S Q\n")

    # Row 1 (y = 322..408): CIE & ICC color spaces
    # 1a. DeviceGray 0.5 vs CalGray Gamma=1.0 vs CalGray Gamma=2.2
    p1.append("q 0.5 g 28 324 36 82 re f /CG1 cs 0.5 sc 66 324 36 82 re f /CG22 cs 0.5 sc 104 324 36 82 re f Q\n")
    p1.append("q 0.2 0.2 0.2 RG 1 w 28 324 112 82 re S Q\n")

    # 1b. CalRGB D50: RelativeColorimetric (white adapts to D65) vs AbsoluteColorimetric (warm white)
    p1.append("q /CRGB cs /RelativeColorimetric ri 1 1 1 sc 156 365 54 41 re f 0.12 0.65 0.55 sc 156 324 54 41 re f ")
    p1.append("/AbsoluteColorimetric ri 1 1 1 sc 212 365 54 41 re f 0.12 0.65 0.55 sc 212 324 54 41 re f Q\n")
    p1.append("q 0.2 0.2 0.2 RG 1 w 156 324 110 82 re S Q\n")

    # 1c. CIE Lab 4-swatch grid
    lab_patches = [
        (282, 365, "50 0 0"),
        (337, 365, "55 65 45"),
        (282, 324, "65 -45 -10"),
        (337, 324, "85 5 75"),
    ]
    p1.append("q /LAB cs ")
    for lx, ly, lval in lab_patches:
        p1.append(f"{lval} sc {lx} {ly} 53 40 re f ")
    p1.append("Q q 0.2 0.2 0.2 RG 1 w 282 324 108 82 re S Q\n")

    # 1d. ICCBased sRGB 4-swatch strip
    p1.append("q /ICCSRGB cs ")
    for idx, (r, g, b) in enumerate([(0.06, 0.46, 0.43), (0.71, 0.15, 0.12), (0.18, 0.44, 0.87), (0.91, 0.65, 0.13)]):
        p1.append(f"{r} {g} {b} sc {406 + idx * 27} 324 27 82 re f ")
    p1.append("Q q 0.2 0.2 0.2 RG 1 w 406 324 108 82 re S Q\n")

    # Row 2 (y = 200..294): BPC ramp, Indexed/CalRGB, Separation + /None, DeviceN
    # 2a. BPC OFF (top strip) vs BPC ON (bottom strip) over 8 dark-to-mid steps in raised-black ICC profile
    p1.append("q /ICCRAISED cs /GSBpcOff gs ")
    for step in range(8):
        v = step * 0.08
        p1.append(f"{v:.3f} {v:.3f} {v:.3f} sc {28 + step * 14} 248 14 42 re f ")
    p1.append("/GSBpcOn gs ")
    for step in range(8):
        v = step * 0.08
        p1.append(f"{v:.3f} {v:.3f} {v:.3f} sc {28 + step * 14} 204 14 42 re f ")
    p1.append("Q q 0.2 0.2 0.2 RG 1 w 28 204 112 86 re S Q\n")

    # 2b. Indexed over CalRGB (4 swatches)
    p1.append("q /IDXCAL cs ")
    for i in range(4):
        p1.append(f"{i} sc {156 + i * 27} 204 27 86 re f ")
    p1.append("Q q 0.2 0.2 0.2 RG 1 w 156 204 108 86 re S Q\n")

    # 2c. Separation /QuireTeal ramp + /Separation /None invisible rectangle over warm background
    p1.append("q /SEPTEAL cs ")
    for i, tint in enumerate([0.25, 0.50, 0.75, 1.00]):
        p1.append(f"{tint:.2f} sc {282 + i * 27} 242 27 48 re f ")
    p1.append("0.94 0.91 0.85 rg 282 204 108 36 re f ")
    # Paint /Separation /None over the warm box: must remain completely invisible!
    p1.append("/SEPNONE cs 1.0 scn 292 210 88 24 re f Q\n")
    p1.append("q 0.2 0.2 0.2 RG 1 w 282 204 108 86 re S Q\n")

    # 2d. DeviceN [/Cyan /Magenta] duotone 2x2 grid
    p1.append("q /DEVN cs ")
    for cx_i, cv in enumerate([0.2, 0.9]):
        for my_i, mv in enumerate([0.2, 0.9]):
            p1.append(f"{cv} {mv} scn {406 + cx_i * 54} {204 + my_i * 43} 54 43 re f ")
    p1.append("Q q 0.2 0.2 0.2 RG 1 w 406 204 108 86 re S Q\n")

    # Row 3 (y = 32..172): Overprint preview!
    # 3a. Knockout (/op false /OPM 0): Cyan disc then Yellow disc -> overlap stays pure Yellow
    p1.append("q /GSOpKo gs 1 0 0 0 k\n" + _circle_ops(78, 102, 46) + "f 0 0 1 0 k\n" + _circle_ops(126, 102, 46) + "f Q\n")

    # 3b. CMYK Nonzero Overprint (/op true /OPM 1): Cyan disc then Yellow disc -> overlap turns GREEN!
    p1.append("q /GSOp1 gs 1 0 0 0 k\n" + _circle_ops(236, 102, 46) + "f 0 0 1 0 k\n" + _circle_ops(284, 102, 46) + "f Q\n")

    # 3c. Separation process + spot overprint (/op true): Magenta over Yellow -> RED, plus QuireGold over QuireTeal
    p1.append("q /GSOp1 gs /SEPYEL cs 1 scn\n" + _circle_ops(392, 122, 34) + "f /SEPMAG cs 1 scn\n" + _circle_ops(430, 122, 34) + "f ")
    p1.append("/SEPTEAL cs 1 scn\n" + _circle_ops(456, 74, 32) + "f /SEPGOLD cs 1 scn\n" + _circle_ops(490, 74, 32) + "f Q\n")

    p1_bytes = "".join(p1).encode("ascii")
    p1_stream_id = add_stream("", p1_bytes, flate=True)
    p1_res = (
        f"<< /ColorSpace << /CG1 {cs_cal_gray_1} 0 R /CG22 {cs_cal_gray_22} 0 R /CRGB {cs_cal_rgb} 0 R "
        f"/LAB {cs_lab} 0 R /ICCSRGB {cs_icc_srgb} 0 R /ICCRAISED {cs_icc_raised} 0 R "
        f"/IDXCAL {cs_indexed_cal} 0 R /SEPTEAL {cs_sep_teal} 0 R /SEPGOLD {cs_sep_gold} 0 R "
        f"/SEPNONE {cs_sep_none} 0 R /SEPMAG {cs_sep_mag} 0 R /SEPYEL {cs_sep_yel} 0 R /DEVN {cs_devn} 0 R >> "
        f"/ExtGState << /GSBpcOff {gs_bpc_off} 0 R /GSBpcOn {gs_bpc_on} 0 R "
        f"/GSOpKo {gs_op_ko} 0 R /GSOp1 {gs_op_1} 0 R >> >>"
    ).encode("ascii")

    # ---- Page 2 image XObjects: all 4 codecs, resampling, and all 4 mask types!
    badge = _make_sample_rgb_tile(48)
    bilevel = _make_bilevel_icon(48)

    # 1. JPEG (DCTDecode)
    jpg_buf = io.BytesIO()
    badge.save(jpg_buf, format="JPEG", quality=92, subsampling=0)
    im_jpeg = add_stream(
        "/Type /XObject /Subtype /Image /Width 48 /Height 48 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode",
        jpg_buf.getvalue(),
    )

    # 2. JPEG 2000 (JPXDecode, omitting /ColorSpace to test JP2 embedded color space!)
    jpx_buf = io.BytesIO()
    badge.save(jpx_buf, format="JPEG2000", irreversible=False)
    im_jpx = add_stream(
        "/Type /XObject /Subtype /Image /Width 48 /Height 48 /Filter /JPXDecode",
        jpx_buf.getvalue(),
    )

    # 3. CCITT Group 4 (CCITTFaxDecode, /K -1 /BlackIs1 false -> white=1, black=0)
    ccitt_buf = io.BytesIO()
    bilevel.save(ccitt_buf, format="TIFF", compression="group4")
    ccitt_raw = _extract_tiff_strip(ccitt_buf.getvalue())
    im_ccitt = add_stream(
        "/Type /XObject /Subtype /Image /Width 48 /Height 48 /ColorSpace /DeviceGray /BitsPerComponent 1 "
        "/Filter /CCITTFaxDecode /DecodeParms << /K -1 /Columns 48 /Rows 48 /BlackIs1 true >>",
        ccitt_raw,
    )

    # 4. JBIG2 (JBIG2Decode, embedded MMR bitstream)
    jbig2_raw = _build_jbig2_mmr_embedded(bilevel)
    im_jbig2 = add_stream(
        "/Type /XObject /Subtype /Image /Width 48 /Height 48 /ColorSpace /DeviceGray /BitsPerComponent 1 "
        "/Filter /JBIG2Decode",
        jbig2_raw,
    )

    # 5 & 6. 5x5 colorful pixel tile with /Interpolate false vs /Interpolate true
    tile5_colors = [
        (15, 118, 110), (242, 238, 228), (180, 38, 30), (242, 238, 228), (46, 112, 222),
        (242, 238, 228), (232, 168, 32), (242, 238, 228), (15, 118, 110), (242, 238, 228),
        (180, 38, 30), (242, 238, 228), (28, 36, 48), (242, 238, 228), (232, 168, 32),
        (242, 238, 228), (46, 112, 222), (242, 238, 228), (180, 38, 30), (242, 238, 228),
        (46, 112, 222), (242, 238, 228), (232, 168, 32), (242, 238, 228), (15, 118, 110),
    ]
    tile5_bytes = bytes(c for rgb in tile5_colors for c in rgb)
    im_tile_near = add_stream(
        "/Type /XObject /Subtype /Image /Width 5 /Height 5 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Interpolate false",
        tile5_bytes,
        flate=True,
    )
    im_tile_lin = add_stream(
        "/Type /XObject /Subtype /Image /Width 5 /Height 5 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Interpolate true",
        tile5_bytes,
        flate=True,
    )

    # 7. Stencil mask (/ImageMask true): 16x16 "Q" emblem (0 = paint, 1 = transparent)
    stencil_rows = [
        "1111000000001111",
        "1100000000000011",
        "1000111111110001",
        "1001111111111001",
        "0001111111111000",
        "0011111111111100",
        "0011111111111100",
        "0011111111111100",
        "0011111100111100",
        "0011111100011100",
        "0001111110001000",
        "1001111111000001",
        "1000111111100001",
        "1100000000000011",
        "1111000000000001",
        "1111111111110000",
    ]
    stencil_bytes = bytearray()
    for row in stencil_rows:
        stencil_bytes.append(int(row[:8], 2))
        stencil_bytes.append(int(row[8:], 2))
    im_stencil = add_stream(
        "/Type /XObject /Subtype /Image /Width 16 /Height 16 /ImageMask true /BitsPerComponent 1",
        bytes(stencil_bytes),
    )

    # 8. Color-key mask (/Mask [250 255 250 255 250 255]): 32x32 teal diamond on pure white background
    ck_bytes = bytearray()
    for y in range(32):
        for x in range(32):
            if abs(x - 15.5) + abs(y - 15.5) <= 13.0:
                ck_bytes.extend((15, 118, 110))
            else:
                ck_bytes.extend((255, 255, 255))
    im_colorkey = add_stream(
        "/Type /XObject /Subtype /Image /Width 32 /Height 32 /ColorSpace /DeviceRGB /BitsPerComponent 8 "
        "/Mask [250 255 250 255 250 255]",
        bytes(ck_bytes),
        flate=True,
    )

    # 9. Explicit mask stream (/Mask ref): 32x32 gradient masked by 16x16 circle mask
    ex_mask_bytes = bytearray()
    for y in range(16):
        b0 = b1 = 0
        for x in range(16):
            inside = (x - 7.5) ** 2 + (y - 7.5) ** 2 <= 6.8 ** 2
            # Explicit mask is a stencil: 0 = opaque, 1 = transparent
            bit = 0 if inside else 1
            if x < 8:
                b0 |= bit << (7 - x)
            else:
                b1 |= bit << (15 - x)
        ex_mask_bytes.extend((b0, b1))
    im_ex_mask = add_stream(
        "/Type /XObject /Subtype /Image /Width 16 /Height 16 /ImageMask true /BitsPerComponent 1",
        bytes(ex_mask_bytes),
    )
    ex_rgb = bytearray()
    for y in range(32):
        for x in range(32):
            ex_rgb.extend((int(30 + 215 * x / 31), int(180 - 110 * y / 31), int(210 - 150 * x / 31)))
    im_explicit = add_stream(
        f"/Type /XObject /Subtype /Image /Width 32 /Height 32 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Mask {im_ex_mask} 0 R",
        bytes(ex_rgb),
        flate=True,
    )

    # 10 & 11. /SMask WITHOUT /Matte vs. WITH /Matte [1 1 1] on a pre-blended-on-white crimson disc
    sz = 48
    smask_alpha = bytearray()
    preblended_rgb = bytearray()
    true_rgb = (180, 38, 30)
    for y in range(sz):
        for x in range(sz):
            dist = math.hypot(x - (sz - 1) / 2.0, y - (sz - 1) / 2.0)
            # Smooth feather from radius 13 (opaque) to 22 (transparent)
            a = max(0.0, min(1.0, (22.0 - dist) / 9.0))
            a_u8 = int(round(a * 255.0))
            a_q = a_u8 / 255.0
            smask_alpha.append(a_u8)
            # Pre-blend against white matte m = (1, 1, 1): c' = 1 + a * (c - 1)
            for ch in true_rgb:
                c_prime = 255.0 + a_q * (ch - 255.0)
                preblended_rgb.append(max(0, min(255, int(round(c_prime)))))

    smask_plain = add_stream(
        "/Type /XObject /Subtype /Image /Width 48 /Height 48 /ColorSpace /DeviceGray /BitsPerComponent 8",
        bytes(smask_alpha),
        flate=True,
    )
    smask_matte = add_stream(
        "/Type /XObject /Subtype /Image /Width 48 /Height 48 /ColorSpace /DeviceGray /BitsPerComponent 8 /Matte [1 1 1]",
        bytes(smask_alpha),
        flate=True,
    )
    im_smask_halo = add_stream(
        f"/Type /XObject /Subtype /Image /Width 48 /Height 48 /ColorSpace /DeviceRGB /BitsPerComponent 8 /SMask {smask_plain} 0 R",
        bytes(preblended_rgb),
        flate=True,
    )
    im_smask_clean = add_stream(
        f"/Type /XObject /Subtype /Image /Width 48 /Height 48 /ColorSpace /DeviceRGB /BitsPerComponent 8 /SMask {smask_matte} 0 R",
        bytes(preblended_rgb),
        flate=True,
    )

    # ---- Page 2 content stream: 540 x 440 pt
    p2 = []
    p2.append("q 0.88 0.87 0.84 RG 1 w 12 12 516 416 re S Q\n")

    # Row 1 (y = 312..408): All 4 codecs (96x96 pt each -> 2x at 72dpi, 4x at 144dpi)
    for x, name in [(28, "ImJpeg"), (154, "ImJpx"), (280, "ImCcitt"), (406, "ImJbig2")]:
        p2.append(f"q 96 0 0 96 {x} 312 cm /{name} Do Q\n")

    # Row 2 (y = 178..286): Nearest vs Bilinear, Rotated/Sheared CTM, Inline Image
    p2.append("q 84 0 0 84 28 190 cm /ImNear Do Q\n")
    p2.append("q 84 0 0 84 134 190 cm /ImLin Do Q\n")
    # Rotated & sheared JPEG badge (proves inverse CTM + analytic edge AA)
    p2.append("q 72 22 -24 70 282 184 cm /ImJpeg Do Q\n")
    # Inline image (4x2 8-bit RGB via ASCIIHexDecode)
    inline_hex = (
        "0F766E B4261E 2E70DE E8A820 "
        "E8A820 2E70DE B4261E 0F766E>"
    )
    p2.append(f"q 100 0 0 84 410 190 cm BI /W 4 /H 2 /CS /RGB /BPC 8 /F /AHx ID\n{inline_hex}\nEI Q\n")

    # Row 3 (y = 32..148): All 4 masking mechanisms over visible backgrounds!
    # Warm striped background under Stencil, Color-Key, and Explicit mask
    p2.append("q 0.94 0.91 0.85 rg 24 32 292 116 re f 0.84 0.79 0.70 rg ")
    for sx in range(28, 312, 16):
        p2.append(f"{sx} 32 8 116 re f ")
    p2.append("Q\n")
    # 3a. Stencil mask painted twice (teal + crimson)
    p2.append("q 0.06 0.46 0.43 rg 44 0 0 44 32 94 cm /ImStencil Do Q\n")
    p2.append("q 0.71 0.15 0.12 rg 44 0 0 44 62 42 cm /ImStencil Do Q\n")
    # 3b. Color-key mask
    p2.append("q 84 0 0 84 128 48 cm /ImColorKey Do Q\n")
    # 3c. Explicit 1-bit mask stream
    p2.append("q 84 0 0 84 224 48 cm /ImExplicit Do Q\n")
    # 3d. Dark navy backdrop for /SMask without /Matte (halo) vs with /Matte [1 1 1] (clean)
    p2.append("q 0.09 0.13 0.22 rg 328 32 188 116 re f Q\n")
    p2.append("q 84 0 0 84 336 48 cm /ImSmaskHalo Do Q\n")
    p2.append("q 84 0 0 84 426 48 cm /ImSmaskClean Do Q\n")

    p2_bytes = "".join(p2).encode("ascii")
    p2_stream_id = add_stream("", p2_bytes, flate=True)
    p2_res = (
        f"<< /XObject << /ImJpeg {im_jpeg} 0 R /ImJpx {im_jpx} 0 R /ImCcitt {im_ccitt} 0 R /ImJbig2 {im_jbig2} 0 R "
        f"/ImNear {im_tile_near} 0 R /ImLin {im_tile_lin} 0 R /ImStencil {im_stencil} 0 R "
        f"/ImColorKey {im_colorkey} 0 R /ImExplicit {im_explicit} 0 R "
        f"/ImSmaskHalo {im_smask_halo} 0 R /ImSmaskClean {im_smask_clean} 0 R >> >>"
    ).encode("ascii")

    objs[0] = b"<< /Type /Catalog /Pages 2 0 R >>"
    objs[1] = b"<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 /Resources << >> >>"
    objs[2] = b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 540 440] /Contents %d 0 R /Resources %s >>" % (
        p1_stream_id,
        p1_res,
    )
    objs[3] = b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 540 440] /Contents %d 0 R /Resources %s >>" % (
        p2_stream_id,
        p2_res,
    )
    return write_pdf(objs, root=1)


def _subset_dejavu_ttf(chars: str) -> tuple[bytes, dict[str, int], dict[int, int]]:
    """Pure-Python TrueType subsetter for `DejaVuSans.ttf` (no fontTools needed).

    Keeps `.notdef` plus the requested Unicode characters (and any composite
    component glyphs), preserving valid `cmap` (3,1 format 4), `glyf`, `loca`,
    `hmtx`, `head`, `hhea`, `maxp`, `name`, and `post` (format 3.0) tables.
    Returns `(ttf_bytes, char_to_new_gid, new_gid_to_width_1000)`.
    """
    ttf_path = FIXTURES / "DejaVuSans.ttf"
    data = ttf_path.read_bytes()

    num_tables = struct.unpack_from(">H", data, 4)[0]
    tables: dict[bytes, bytes] = {}
    for i in range(num_tables):
        off = 12 + i * 16
        tag = data[off : off + 4]
        t_off, t_len = struct.unpack_from(">II", data, off + 8)
        tables[tag] = data[t_off : t_off + t_len]

    head = bytearray(tables[b"head"])
    upem = struct.unpack_from(">H", head, 18)[0]
    loca_fmt = struct.unpack_from(">h", head, 50)[0]
    hhea = bytearray(tables[b"hhea"])
    num_hmetrics = struct.unpack_from(">H", hhea, 34)[0]
    maxp = bytearray(tables[b"maxp"])
    num_glyphs = struct.unpack_from(">H", maxp, 4)[0]

    # Parse cmap (3, 1) format 4
    cmap = tables[b"cmap"]
    n_sub = struct.unpack_from(">H", cmap, 2)[0]
    sub_off = None
    for i in range(n_sub):
        pid, eid, soff = struct.unpack_from(">HHI", cmap, 4 + i * 8)
        if pid == 3 and eid == 1:
            sub_off = soff
            break
    assert sub_off is not None
    fmt = struct.unpack_from(">H", cmap, sub_off)[0]
    assert fmt == 4
    seg_x2 = struct.unpack_from(">H", cmap, sub_off + 6)[0]
    seg_cnt = seg_x2 // 2
    end_off = sub_off + 14
    start_off = end_off + seg_x2 + 2
    delta_off = start_off + seg_x2
    range_off = delta_off + seg_x2

    def lookup_gid(cp: int) -> int:
        for i in range(seg_cnt):
            end_c = struct.unpack_from(">H", cmap, end_off + 2 * i)[0]
            start_c = struct.unpack_from(">H", cmap, start_off + 2 * i)[0]
            if start_c <= cp <= end_c:
                delta = struct.unpack_from(">h", cmap, delta_off + 2 * i)[0]
                ro = struct.unpack_from(">H", cmap, range_off + 2 * i)[0]
                if ro == 0:
                    return (cp + delta) & 0xFFFF
                pos = range_off + 2 * i + ro + 2 * (cp - start_c)
                g = struct.unpack_from(">H", cmap, pos)[0]
                return 0 if g == 0 else (g + delta) & 0xFFFF
        return 0

    # Parse loca offsets
    loca = tables[b"loca"]
    if loca_fmt == 0:
        offsets = [struct.unpack_from(">H", loca, i * 2)[0] * 2 for i in range(num_glyphs + 1)]
    else:
        offsets = [struct.unpack_from(">I", loca, i * 4)[0] for i in range(num_glyphs + 1)]
    glyf = tables[b"glyf"]

    # Collect old GIDs + recursively follow composite glyph components
    old_gids: list[int] = [0]
    seen: set[int] = {0}
    char_old: dict[str, int] = {}
    for ch in chars:
        g = lookup_gid(ord(ch))
        char_old[ch] = g
        if g not in seen:
            seen.add(g)
            old_gids.append(g)

    idx = 0
    while idx < len(old_gids):
        og = old_gids[idx]
        idx += 1
        g0, g1 = offsets[og], offsets[og + 1]
        if g1 - g0 < 10:
            continue
        n_contours = struct.unpack_from(">h", glyf, g0)[0]
        if n_contours >= 0:
            continue
        p = g0 + 10
        while p + 4 <= g1:
            flags, comp_gid = struct.unpack_from(">HH", glyf, p)
            if comp_gid not in seen:
                seen.add(comp_gid)
                old_gids.append(comp_gid)
            p += 4
            p += 4 if (flags & 1) else 2
            if flags & 8:
                p += 2
            elif flags & 64:
                p += 4
            elif flags & 128:
                p += 8
            if not (flags & 32):
                break

    old_to_new = {og: ng for ng, og in enumerate(old_gids)}
    char_to_new = {ch: old_to_new[og] for ch, og in char_old.items()}

    # Build new glyf, loca (long format=1), and hmtx
    hmtx = tables[b"hmtx"]
    last_adv = struct.unpack_from(">H", hmtx, (num_hmetrics - 1) * 4)[0]
    new_glyf = bytearray()
    new_loca = bytearray()
    new_hmtx = bytearray()
    widths_1000: dict[int, int] = {}

    for ng, og in enumerate(old_gids):
        new_loca += struct.pack(">I", len(new_glyf))
        g0, g1 = offsets[og], offsets[og + 1]
        blob = bytearray(glyf[g0:g1])
        if len(blob) >= 10 and struct.unpack_from(">h", blob, 0)[0] < 0:
            p = 10
            while p + 4 <= len(blob):
                flags, comp_gid = struct.unpack_from(">HH", blob, p)
                struct.pack_into(">H", blob, p + 2, old_to_new[comp_gid])
                p += 4
                p += 4 if (flags & 1) else 2
                if flags & 8:
                    p += 2
                elif flags & 64:
                    p += 4
                elif flags & 128:
                    p += 8
                if not (flags & 32):
                    break
        new_glyf += blob
        while len(new_glyf) % 4 != 0:
            new_glyf.append(0)
        if og < num_hmetrics:
            adv, lsb = struct.unpack_from(">Hh", hmtx, og * 4)
        else:
            adv = last_adv
            lsb = struct.unpack_from(">h", hmtx, num_hmetrics * 4 + (og - num_hmetrics) * 2)[0]
        new_hmtx += struct.pack(">Hh", adv, lsb)
        widths_1000[ng] = int(round(adv * 1000.0 / upem))
    new_loca += struct.pack(">I", len(new_glyf))

    # Build minimal format 4 cmap (3, 1)
    pairs = sorted((ord(ch), ng) for ch, ng in char_to_new.items() if ord(ch) < 0xFFFF)
    segs: list[tuple[int, int, int]] = []
    for cp, ng in pairs:
        delta = (ng - cp) & 0xFFFF
        if segs and segs[-1][1] + 1 == cp and segs[-1][2] == delta:
            segs[-1] = (segs[-1][0], cp, delta)
        else:
            segs.append((cp, cp, delta))
    segs.append((0xFFFF, 0xFFFF, 1))
    sc = len(segs)
    sr = 2 * (1 << (sc.bit_length() - 1))
    es = (sr // 2).bit_length() - 1
    rshift = 2 * sc - sr
    fmt4 = bytearray(struct.pack(">HHHHHHH", 4, 16 + 8 * sc, 0, sc * 2, sr, es, rshift))
    for _, ec, _ in segs:
        fmt4 += struct.pack(">H", ec)
    fmt4 += struct.pack(">H", 0)
    for st, _, _ in segs:
        fmt4 += struct.pack(">H", st)
    for _, _, dl in segs:
        fmt4 += struct.pack(">H", dl)
    for _ in segs:
        fmt4 += struct.pack(">H", 0)
    new_cmap = struct.pack(">HH", 0, 1) + struct.pack(">HHI", 3, 1, 12) + bytes(fmt4)

    # Patch head, hhea, maxp; write format 3.0 post table (no glyph names needed)
    struct.pack_into(">I", head, 8, 0)  # checkSumAdjustment = 0
    struct.pack_into(">QQ", head, 20, 0, 0)  # deterministic timestamps
    struct.pack_into(">h", head, 50, 1)  # indexToLocFormat = long (32-bit)
    struct.pack_into(">H", hhea, 34, len(old_gids))
    struct.pack_into(">H", maxp, 4, len(old_gids))
    new_post = struct.pack(">IiiHIIII", 0x00030000, 0, -100, 50, 0, 0, 0, 0)

    out_tables = {
        b"cmap": new_cmap,
        b"glyf": bytes(new_glyf),
        b"head": bytes(head),
        b"hhea": bytes(hhea),
        b"hmtx": bytes(new_hmtx),
        b"loca": bytes(new_loca),
        b"maxp": bytes(maxp),
        b"post": new_post,
    }
    if b"OS/2" in tables:
        out_tables[b"OS/2"] = tables[b"OS/2"]
    if b"name" in tables:
        out_tables[b"name"] = tables[b"name"]

    tags = sorted(out_tables.keys())
    nt = len(tags)
    sr_t = (1 << (nt.bit_length() - 1)) * 16
    es_t = (sr_t // 16).bit_length() - 1
    rs_t = nt * 16 - sr_t
    sfnt = bytearray(struct.pack(">IHHHH", 0x00010000, nt, sr_t, es_t, rs_t))
    offset = 12 + nt * 16
    records = bytearray()
    body = bytearray()
    head_offset = 0
    for tag in tags:
        raw = out_tables[tag]
        pad = raw + b"\x00" * ((4 - len(raw) % 4) % 4)
        csum = sum(struct.unpack_from(f">{len(pad)//4}I", pad)) & 0xFFFFFFFF
        records += tag + struct.pack(">III", csum, offset, len(raw))
        if tag == b"head":
            head_offset = offset
        body += pad
        offset += len(pad)
    sfnt += records + body
    total_csum = sum(struct.unpack_from(f">{len(sfnt)//4}I", sfnt)) & 0xFFFFFFFF
    struct.pack_into(">I", sfnt, head_offset + 8, (0xB1B0AFBA - total_csum) & 0xFFFFFFFF)
    return bytes(sfnt), char_to_new, widths_1000


def _cff_int(v: int) -> bytes:
    if -107 <= v <= 107:
        return bytes([v + 139])
    if 108 <= v <= 1131:
        v -= 108
        return bytes([(v >> 8) + 247, v & 0xFF])
    if -1131 <= v <= -108:
        v = -v - 108
        return bytes([(v >> 8) + 251, v & 0xFF])
    return struct.pack(">Bh", 28, v)


def _cff_dict_int(v: int) -> bytes:
    if -107 <= v <= 107:
        return bytes([v + 139])
    if -32768 <= v <= 32767:
        return struct.pack(">Bh", 28, v)
    return struct.pack(">Bi", 29, v)


def _cff_index(items: list[bytes]) -> bytes:
    if not items:
        return b"\x00\x00"
    total = sum(len(x) for x in items) + 1
    off_size = 1 if total < 256 else 2
    fmt = ">B" if off_size == 1 else ">H"
    out = bytearray(struct.pack(">HB", len(items), off_size))
    cur = 1
    for x in items:
        out += struct.pack(fmt, cur)
        cur += len(x)
    out += struct.pack(fmt, cur)
    for x in items:
        out += x
    return bytes(out)


def _build_minimal_cff() -> bytes:
    """Build a compact valid standalone CFF 1.0 font (`/Subtype /Type1C`) with
    cubic Bézier outlines for `.notdef`, `C`, and `F` (1000 UPM).
    """
    # Type 2 charstrings:
    # .notdef: empty width-500 box
    cs_notdef = _cff_int(500) + bytes([14])
    # 'C': clean bold cubic Bézier crescent (clockwise outer arc, CCW inner arc)
    # Points in 1000-UPM space: start (590, 565), top (360, 710), left (70, 360),
    # bottom (360, 10), end (590, 155), then inner arc back up.
    def _cubic_rel(pts):
        # Convert absolute cubic segments [(x0,y0), (c1x,c1y,c2x,c2y,x3,y3), ...] to CFF rrcurveto
        cx, cy = pts[0]
        out = _cff_int(cx) + _cff_int(cy) + bytes([21])  # rmoveto
        for seg in pts[1:]:
            if len(seg) == 2:
                nx, ny = seg
                out += _cff_int(nx - cx) + _cff_int(ny - cy) + bytes([5])  # rlineto
                cx, cy = nx, ny
            else:
                x1, y1, x2, y2, x3, y3 = seg
                out += (
                    _cff_int(x1 - cx) + _cff_int(y1 - cy)
                    + _cff_int(x2 - x1) + _cff_int(y2 - y1)
                    + _cff_int(x3 - x2) + _cff_int(y3 - y2)
                    + bytes([8])  # rrcurveto
                )
                cx, cy = x3, y3
        return out

    cs_c = (
        _cff_int(660)
        + _cubic_rel([
            (590, 560),
            (535, 665, 455, 715, 355, 715),
            (170, 715, 65, 570, 65, 360),
            (65, 150, 170, 5, 355, 5),
            (455, 5, 535, 55, 590, 160),
            (485, 215),
            (445, 140, 405, 105, 345, 105),
            (235, 105, 185, 200, 185, 360),
            (185, 520, 235, 615, 345, 615),
            (405, 615, 445, 580, 485, 505),
        ])
        + bytes([14])
    )
    # 'F': crisp geometric F
    cs_f = (
        _cff_int(580)
        + _cff_int(80) + _cff_int(0) + bytes([21])
        + _cff_int(130) + _cff_int(0) + bytes([5])
        + _cff_int(0) + _cff_int(300) + bytes([5])
        + _cff_int(260) + _cff_int(0) + bytes([5])
        + _cff_int(0) + _cff_int(115) + bytes([5])
        + _cff_int(-260) + _cff_int(0) + bytes([5])
        + _cff_int(0) + _cff_int(180) + bytes([5])
        + _cff_int(310) + _cff_int(0) + bytes([5])
        + _cff_int(0) + _cff_int(115) + bytes([5])
        + _cff_int(-440) + _cff_int(0) + bytes([5])
        + bytes([14])
    )

    header = bytes([1, 0, 4, 1])
    name_idx = _cff_index([b"QuireCFF"])
    str_idx = _cff_index([])
    gsubr_idx = _cff_index([])
    cs_idx = _cff_index([cs_notdef, cs_c, cs_f])
    # Charset format 0: SIDs for 'C' (36) and 'F' (39) in CFF Standard Strings!
    charset = bytes([0]) + struct.pack(">HH", 36, 39)
    # Private DICT: defaultWidthX=0, nominalWidthX=0 (minimal valid private dict)
    private_dict = _cff_dict_int(0) + bytes([20]) + _cff_dict_int(0) + bytes([21])

    # Compute exact offsets with two-pass layout so Top DICT byte size stabilizes.
    charset_off = 0
    cs_off = 0
    priv_off = 0
    for _ in range(3):
        top_dict = (
            _cff_dict_int(0) + _cff_dict_int(0) + _cff_dict_int(700) + _cff_dict_int(720) + bytes([5])  # FontBBox
            + _cff_dict_int(charset_off) + bytes([15])  # charset
            + _cff_dict_int(cs_off) + bytes([17])  # CharStrings
            + _cff_dict_int(len(private_dict)) + _cff_dict_int(priv_off) + bytes([18])  # Private
        )
        top_idx = _cff_index([top_dict])
        prefix = header + name_idx + top_idx + str_idx + gsubr_idx
        charset_off = len(prefix)
        cs_off = charset_off + len(charset)
        priv_off = cs_off + len(cs_idx)
    return prefix + charset + cs_idx + private_dict


def _t1_encrypt(plain: bytes, key: int) -> bytes:
    out = bytearray(len(plain))
    r = key
    for i, b in enumerate(plain):
        c = (b ^ (r >> 8)) & 0xFF
        r = ((c + r) * 52845 + 22719) & 0xFFFF
        out[i] = c
    return bytes(out)


def _t1_cs_int(v: int) -> bytes:
    if -107 <= v <= 107:
        return bytes([v + 139])
    if 108 <= v <= 1131:
        v -= 108
        return bytes([(v >> 8) + 247, v & 0xFF])
    if -1131 <= v <= -108:
        v = -v - 108
        return bytes([(v >> 8) + 251, v & 0xFF])
    return struct.pack(">Bi", 255, v)


def _build_minimal_type1() -> tuple[bytes, int, int, int]:
    """Build a valid PostScript Type 1 (`FontFile`) program with `eexec`
    encryption and Type 1 charstrings for `.notdef`, `T`, and `one`.
    Returns `(stream_bytes, len1, len2, len3)`.
    """
    def enc_cs(raw: bytes) -> bytes:
        # Type 1 charstring encryption (seed 4330, lenIV=4 random prefix bytes)
        return _t1_encrypt(b"\x12\x34\x56\x78" + raw, 4330)

    # Type 1 charstrings: hsbw (13), rmoveto (21), rlineto (5), closepath (9), endchar (14)
    cs_notdef = enc_cs(_t1_cs_int(0) + _t1_cs_int(500) + bytes([13, 14]))
    # 'T'
    cs_t = enc_cs(
        _t1_cs_int(30) + _t1_cs_int(620) + bytes([13])
        + _t1_cs_int(30) + _t1_cs_int(600) + bytes([21])
        + _t1_cs_int(560) + _t1_cs_int(0) + bytes([5])
        + _t1_cs_int(0) + _t1_cs_int(115) + bytes([5])
        + _t1_cs_int(-560) + _t1_cs_int(0) + bytes([5])
        + bytes([9])
        + _t1_cs_int(215) + _t1_cs_int(-600) + bytes([21])
        + _t1_cs_int(130) + _t1_cs_int(0) + bytes([5])
        + _t1_cs_int(0) + _t1_cs_int(610) + bytes([5])
        + _t1_cs_int(-130) + _t1_cs_int(0) + bytes([5])
        + bytes([9, 14])
    )
    # 'one'
    cs_one = enc_cs(
        _t1_cs_int(60) + _t1_cs_int(560) + bytes([13])
        + _t1_cs_int(120) + _t1_cs_int(0) + bytes([21])
        + _t1_cs_int(320) + _t1_cs_int(0) + bytes([5])
        + _t1_cs_int(0) + _t1_cs_int(105) + bytes([5])
        + _t1_cs_int(-95) + _t1_cs_int(0) + bytes([5])
        + _t1_cs_int(0) + _t1_cs_int(605) + bytes([5])
        + _t1_cs_int(-110) + _t1_cs_int(0) + bytes([5])
        + _t1_cs_int(-125) + _t1_cs_int(-95) + bytes([5])
        + _t1_cs_int(45) + _t1_cs_int(-85) + bytes([5])
        + _t1_cs_int(60) + _t1_cs_int(45) + bytes([5])
        + _t1_cs_int(0) + _t1_cs_int(-475) + bytes([5])
        + _t1_cs_int(-95) + _t1_cs_int(0) + bytes([5])
        + bytes([9, 14])
    )

    part1 = (
        b"%!PS-AdobeFont-1.0: QuireType1 001.000\n"
        b"11 dict begin\n"
        b"/FontInfo 4 dict dup begin\n"
        b"/FullName (Quire Type 1) readonly def\n"
        b"end readonly def\n"
        b"/FontName /QuireType1 def\n"
        b"/Encoding StandardEncoding def\n"
        b"/PaintType 0 def\n"
        b"/FontType 1 def\n"
        b"/FontMatrix [0.001 0 0 0.001 0 0] readonly def\n"
        b"/FontBBox {0 0 650 720} readonly def\n"
        b"currentdict end\n"
        b"currentfile eexec\n"
    )

    priv_plain = (
        b"dup /Private 8 dict dup begin\n"
        b"/RD {string currentfile exch readstring pop} executeonly def\n"
        b"/ND {noaccess def} executeonly def\n"
        b"/NP {noaccess put} executeonly def\n"
        b"/BlueValues [] def\n"
        b"/MinFeature {16 16} def\n"
        b"/password 5839 def\n"
        b"2 index /CharStrings 3 dict dup begin\n"
        + b"/.notdef %d RD " % len(cs_notdef) + cs_notdef + b" ND\n"
        + b"/T %d RD " % len(cs_t) + cs_t + b" ND\n"
        + b"/one %d RD " % len(cs_one) + cs_one + b" ND\n"
        + b"end\nend\nreadonly put\nnoaccess put\ndup /FontName get exch definefont pop\nmark currentfile closefile\n"
    )
    part2 = _t1_encrypt(b"ABCD" + priv_plain, 55665)
    part3 = b"\n" + (b"0" * 64 + b"\n") * 8 + b"cleartomark\n"
    return part1 + part2 + part3, len(part1), len(part2), len(part3)


def text_render_pdf(write_pdf):
    """Build `text-render.pdf` (Part V: Chapters 11–13).

    - Page 1 (540 x 440 pt): embedded TrueType (`FontFile2`), bare CFF
      (`FontFile3 /Type1C`), PostScript Type 1 (`FontFile`), Type 0 with
      explicit binary `/CIDToGIDMap`, all 8 text rendering modes (`Tr 0..7`
      with multi-glyph `BT..ET` text clipping), subpixel/rotated/scaled text,
      and Type 3 `d0`/`d1` glyphs.
    - Page 2 (540 x 320 pt): all 5 unembedded Standard 14 families (Helvetica,
      Times-Roman, Courier, Symbol, ZapfDingbats), `/Differences`, and an
      unembedded custom font with `/Widths` metrics-matched scaling.
    """
    objs: list[bytes] = []

    def add_obj(body: bytes) -> int:
        objs.append(body)
        return len(objs)

    def add_stream(d_inner: str, data: bytes, flate: bool = False) -> int:
        if flate:
            payload = zlib.compress(data, level=9)
            filt = "/Filter /FlateDecode "
        else:
            payload = data
            filt = ""
        hdr = f"<< {d_inner} {filt}/Length {len(payload)} >>\nstream\n".encode("ascii")
        return add_obj(hdr + payload + b"\nendstream")

    # Reserve 1 = Catalog, 2 = Pages, 3 = Page1, 4 = Page2
    objs.extend([b"", b"", b"", b""])

    # 1. Embedded TrueType subset (DejaVu Sans) for simple TrueType + Type 0 CIDToGIDMap!
    charset = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 .,-+:/()%Ωαβ"
    ttf_bytes, char_gid, gid_w = _subset_dejavu_ttf(charset)
    ff_ttf = add_stream(f"/Length1 {len(ttf_bytes)}", ttf_bytes, flate=True)
    fd_ttf = add_obj(
        f"<< /Type /FontDescriptor /FontName /ABCDEF+DejaVuSans /Flags 32 "
        f"/FontBBox [-1021 -463 1793 1232] /ItalicAngle 0 /Ascent 928 /Descent -236 "
        f"/CapHeight 729 /StemV 80 /FontFile2 {ff_ttf} 0 R >>".encode("ascii")
    )
    # Simple TrueType font (WinAnsiEncoding, codes 32..122)
    tt_widths = " ".join(str(gid_w.get(char_gid.get(chr(c), 0), 500)) for c in range(32, 123))
    f_tt = add_obj(
        f"<< /Type /Font /Subtype /TrueType /BaseFont /ABCDEF+DejaVuSans "
        f"/FirstChar 32 /LastChar 122 /Widths [{tt_widths}] /Encoding /WinAnsiEncoding "
        f"/FontDescriptor {fd_ttf} 0 R >>".encode("ascii")
    )

    # 2. Type 0 composite font with explicit non-identity binary /CIDToGIDMap stream!
    # Map CID 1 -> 'Ω', CID 2 -> 'α', CID 3 -> 'β', CID 4 -> 'G', CID 5 -> 'I', CID 6 -> 'D'
    cid_chars = ["\x00", "Ω", "α", "β", "G", "I", "D"]
    cid2gid_bytes = b"".join(struct.pack(">H", char_gid.get(ch, 0)) for ch in cid_chars)
    cid2gid_stream = add_stream("", cid2gid_bytes)
    w_entries = " ".join(f"{cid} [{gid_w.get(char_gid.get(ch, 0), 600)}]" for cid, ch in enumerate(cid_chars) if cid > 0)
    cid_desc = add_obj(
        f"<< /Type /Font /Subtype /CIDFontType2 /BaseFont /ABCDEF+DejaVuSans "
        f"/CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> "
        f"/FontDescriptor {fd_ttf} 0 R /DW 600 /W [{w_entries}] /CIDToGIDMap {cid2gid_stream} 0 R >>".encode("ascii")
    )
    f_cid = add_obj(
        f"<< /Type /Font /Subtype /Type0 /BaseFont /ABCDEF+DejaVuSans /Encoding /Identity-H "
        f"/DescendantFonts [{cid_desc} 0 R] >>".encode("ascii")
    )

    # 3. Embedded bare CFF (/FontFile3 /Subtype /Type1C)
    cff_bytes = _build_minimal_cff()
    ff_cff = add_stream("/Subtype /Type1C", cff_bytes)
    fd_cff = add_obj(
        f"<< /Type /FontDescriptor /FontName /QuireCFF /Flags 32 /FontBBox [0 0 700 720] "
        f"/ItalicAngle 0 /Ascent 720 /Descent 0 /CapHeight 720 /StemV 90 /FontFile3 {ff_cff} 0 R >>".encode("ascii")
    )
    f_cff = add_obj(
        f"<< /Type /Font /Subtype /Type1 /BaseFont /QuireCFF /FirstChar 67 /LastChar 70 "
        f"/Widths [680 500 500 580] /Encoding /WinAnsiEncoding /FontDescriptor {fd_cff} 0 R >>".encode("ascii")
    )

    # 4. Embedded PostScript Type 1 (/FontFile with Length1/Length2/Length3)
    t1_bytes, l1, l2, l3 = _build_minimal_type1()
    ff_t1 = add_stream(f"/Length1 {l1} /Length2 {l2} /Length3 {l3}", t1_bytes)
    fd_t1 = add_obj(
        f"<< /Type /FontDescriptor /FontName /QuireType1 /Flags 32 /FontBBox [0 0 650 720] "
        f"/ItalicAngle 0 /Ascent 720 /Descent 0 /CapHeight 720 /StemV 90 /FontFile {ff_t1} 0 R >>".encode("ascii")
    )
    f_t1 = add_obj(
        (
            f"<< /Type /Font /Subtype /Type1 /BaseFont /QuireType1 /FirstChar 49 /LastChar 84 "
            f"/Widths [560 " + "500 " * 34 + f"620] /Encoding /WinAnsiEncoding /FontDescriptor {fd_t1} 0 R >>"
        ).encode("ascii")
    )

    # 5. Type 3 font: /d0badge (d0 colored two-tone emblem) and /d1mark (d1 uncolored diamond)
    cp_d0 = add_stream(
        "",
        b"900 0 d0 0.06 0.46 0.43 rg 40 40 760 760 re f 0.92 0.65 0.12 rg 220 220 400 400 re f",
    )
    cp_d1 = add_stream(
        "",
        b"900 0 0 0 840 840 d1 0 1 0 rg 420 40 m 800 420 l 420 800 l 40 420 l h f",
    )
    f_t3 = add_obj(
        f"<< /Type /Font /Subtype /Type3 /FontBBox [0 0 900 840] /FontMatrix [0.001 0 0 0.001 0 0] "
        f"/CharProcs << /d0badge {cp_d0} 0 R /d1mark {cp_d1} 0 R >> "
        f"/Encoding << /Type /Encoding /Differences [65 /d0badge /d1mark] >> "
        f"/FirstChar 65 /LastChar 66 /Widths [900 900] /Resources << >> >>".encode("ascii")
    )

    # Axial shading for Tr 4..7 text-clip fill demonstration
    sh_clip = add_obj(
        b"<< /ShadingType 2 /ColorSpace /DeviceRGB /Coords [28 0 512 0] /Extend [true true] "
        b"/Function << /FunctionType 3 /Domain [0 1] /Bounds [0.5] /Encode [0 1 0 1] /Functions ["
        b"<< /FunctionType 2 /Domain [0 1] /C0 [0.06 0.46 0.43] /C1 [0.92 0.65 0.12] /N 1 >> "
        b"<< /FunctionType 2 /Domain [0 1] /C0 [0.92 0.65 0.12] /C1 [0.71 0.15 0.12] /N 1 >> ] >> >>"
    )

    # ---- Page 1 content stream
    p1 = []
    p1.append("q 0.88 0.87 0.84 RG 1 w 12 12 516 416 re S Q\n")

    # Row 1 (y = 335..410): TrueType (glyf), Bare CFF (Type1C), Type 1 (FontFile), Type 0 CIDToGIDMap
    p1.append("q 0.08 0.15 0.16 rg BT /FTT 26 Tf 28 378 Td (TrueType) Tj ET Q\n")
    p1.append("q 0.06 0.46 0.43 rg BT /FCFF 36 Tf 178 374 Td (CFF) Tj ET Q\n")
    p1.append("q 0.71 0.15 0.12 rg BT /FT1 36 Tf 290 374 Td (T1) Tj ET Q\n")
    p1.append("q 0.18 0.44 0.87 rg BT /FCID 28 Tf 368 376 Td <000100020003000400050006> Tj ET Q\n")
    p1.append("q 0.35 0.40 0.42 rg BT /FTT 11 Tf 28 348 Td (glyf quadratic) Tj 150 0 Td (bare Type1C) Tj 112 0 Td (FontFile) Tj 78 0 Td (CIDToGIDMap) Tj ET Q\n")

    # Row 2 (y = 188..318): All 8 Text Rendering Modes (Tr 0..7)
    # Top sub-row: Tr 0 (Fill), Tr 1 (Stroke), Tr 2 (Fill+Stroke), Tr 3 (Invisible inside box)
    p1.append("q 0.06 0.46 0.43 rg 0.71 0.15 0.12 RG 1.8 w\n")
    p1.append("BT /FTT 34 Tf 0 Tr 28 272 Td (Tr0) Tj 1 Tr 120 0 Td (Tr1) Tj 2 Tr 120 0 Td (Tr2) Tj 3 Tr 120 0 Td (HID) Tj 0 Tr ET Q\n")
    p1.append("q 0.78 0.78 0.78 RG 1 w [4 3] 0 d 384 268 78 36 re S Q\n")

    # Bottom sub-row: Tr 4..7 multi-glyph text clip over vibrant horizontal gradient!
    for idx, (mode, label) in enumerate([(4, "Tr4"), (5, "Tr5"), (6, "Tr6"), (7, "Tr7")]):
        bx = 28 + idx * 124
        p1.append("q\n")
        p1.append(f"0.12 0.16 0.22 rg 0.08 0.12 0.18 RG 1.8 w BT /FTT 38 Tf {mode} Tr {bx} 206 Td ({label}) Tj ET\n")
        # Paint shading through the accumulated BT..ET glyph clip!
        p1.append("/ShClip sh\nQ\n")

    # Row 3 (y = 32..162): Subpixel/Scaled/Rotated text + Type 3 d0/d1 glyphs
    p1.append("q 0.12 0.15 0.20 rg BT /FTT 14 Tf 28 134 Td (Regular 14pt) Tj 75 Tz 0 -22 Td (Squeezed 75%) Tj 130 Tz 0 -22 Td (Wide 130%) Tj 100 Tz 0 -24 Td 2 Tc (Tracked +2) Tj 0 Tc 5 Ts ( Rise) Tj 0 Ts ET Q\n")
    # Rotated text (18 deg CCW via Tm)
    ang = math.radians(18.0)
    ca, sa = math.cos(ang), math.sin(ang)
    p1.append(f"q 0.06 0.46 0.43 rg BT /FTT 20 Tf {ca:.4f} {sa:.4f} {-sa:.4f} {ca:.4f} 224 72 Tm (Rotated Tm) Tj ET Q\n")
    # Type 3: A = d0 colored emblem; B = d1 uncolored diamond painted teal, then crimson!
    p1.append("q 0.06 0.46 0.43 rg BT /FT3 44 Tf 384 96 Td (AB) Tj ET ")
    p1.append("0.71 0.15 0.12 rg BT /FT3 44 Tf 468 96 Td (B) Tj ET Q\n")
    p1.append("q 0.35 0.40 0.42 rg BT /FTT 11 Tf 384 68 Td (Type 3: d0 + d1 teal/red) Tj ET Q\n")

    p1_stream = add_stream("", "".join(p1).encode("ascii"), flate=True)
    p1_res = (
        f"<< /Font << /FTT {f_tt} 0 R /FCID {f_cid} 0 R /FCFF {f_cff} 0 R /FT1 {f_t1} 0 R /FT3 {f_t3} 0 R >> "
        f"/Shading << /ShClip {sh_clip} 0 R >> >>"
    ).encode("ascii")

    # ---- Page 2: All 5 Standard 14 families + /Differences + custom unembedded font
    f_helv = add_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>")
    f_helvb = add_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>")
    f_helvo = add_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Oblique /Encoding /WinAnsiEncoding >>")
    f_times = add_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Times-Roman /Encoding /WinAnsiEncoding >>")
    f_timesb = add_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Times-Bold /Encoding /WinAnsiEncoding >>")
    f_timesi = add_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Times-Italic /Encoding /WinAnsiEncoding >>")
    f_cour = add_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>")
    f_courb = add_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier-Bold /Encoding /WinAnsiEncoding >>")
    f_sym = add_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Symbol >>")
    f_zapf = add_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /ZapfDingbats >>")
    f_diff = add_obj(
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Times-Roman /Encoding << /Type /Encoding "
        b"/BaseEncoding /WinAnsiEncoding /Differences [128 /Euro /fi /emdash /quotedblleft /quotedblright] >> >>"
    )

    p2 = []
    p2.append("q 0.88 0.87 0.84 RG 1 w 12 12 516 296 re S Q\n")
    p2.append("q 0.08 0.12 0.16 rg BT\n")
    p2.append("/FH 18 Tf 28 272 Td (Helvetica Regular) Tj /FHB 18 Tf 180 0 Td (Bold) Tj /FHO 18 Tf 70 0 Td (Oblique) Tj\n")
    p2.append("/FT 18 Tf -250 -36 Td (Times-Roman Regular) Tj /FTB 18 Tf 195 0 Td (Bold) Tj /FTI 18 Tf 65 0 Td (Italic) Tj\n")
    p2.append("/FC 16 Tf -260 -36 Td (Courier 0123456789) Tj /FCB 16 Tf 220 0 Td (Courier-Bold) Tj\n")
    p2.append("/FS 20 Tf -220 -40 Td (abgdepS\\245) Tj\n")
    p2.append("/FZ 20 Tf 180 0 Td (3456HIKL) Tj\n")
    p2.append("/FD 18 Tf -180 -42 Td (Differences: <80>99 <81>gure <82> <83>quote<84>) Tj\n".replace("<80>", "\\200").replace("<81>", "\\201").replace("<82>", "\\202").replace("<83>", "\\203").replace("<84>", "\\204"))
    p2.append("ET Q\n")
    # Also draw a baseline guide bar under Helvetica to test width accuracy visually
    p2.append("q 0.06 0.46 0.43 RG 1 w 28 267 m 490 267 l S Q\n")

    p2_stream = add_stream("", "".join(p2).encode("latin-1"), flate=True)
    p2_res = (
        f"<< /Font << /FH {f_helv} 0 R /FHB {f_helvb} 0 R /FHO {f_helvo} 0 R "
        f"/FT {f_times} 0 R /FTB {f_timesb} 0 R /FTI {f_timesi} 0 R "
        f"/FC {f_cour} 0 R /FCB {f_courb} 0 R /FS {f_sym} 0 R /FZ {f_zapf} 0 R /FD {f_diff} 0 R >> >>"
    ).encode("ascii")

    objs[0] = b"<< /Type /Catalog /Pages 2 0 R >>"
    objs[1] = b"<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>"
    objs[2] = b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 540 440] /Contents %d 0 R /Resources %s >>" % (p1_stream, p1_res)
    objs[3] = b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 540 320] /Contents %d 0 R /Resources %s >>" % (p2_stream, p2_res)
    return write_pdf(objs, root=1)


def _u16_map(v: float, lo: float, hi: float) -> int:
    t = max(0.0, min(1.0, (v - lo) / (hi - lo)))
    return int(round(t * 65535.0))


def _u8_c(v: float) -> int:
    return max(0, min(255, int(round(v * 255.0))))


def paint_shadings_pdf(write_pdf):
    """Build `paint-shadings.pdf` (Part VI: Chapters 14–15).

    - Page 1 (540 x 440 pt): all 7 PDF shading types:
      Type 1 (Function-based wave), Type 2 (Axial multi-stop), Type 3 (Radial
      eccentric cone with /Background inside PatternType 2), Type 4 (Free-form
      Gouraud triangle strip with flags 0/1/2), Type 5 (Lattice 3x3 Gouraud),
      Type 6 (Coons 2-patch curved mesh), Type 7 (Tensor-product 16-pt pinched patch).
    - Page 2 (540 x 320 pt): Colored tiling pattern (`PaintType 1`), rotated
      colored tiling pattern proving parent-space anchoring under `cm`, uncolored
      tiling pattern (`PaintType 2`) in two colors, and shading pattern filling
      a stroked star and large display text.
    """
    objs: list[bytes] = []

    def add_obj(body: bytes) -> int:
        objs.append(body)
        return len(objs)

    def add_stream(d_inner: str, data: bytes, flate: bool = False) -> int:
        if flate:
            payload = zlib.compress(data, level=9)
            filt = "/Filter /FlateDecode "
        else:
            payload = data
            filt = ""
        hdr = f"<< {d_inner} {filt}/Length {len(payload)} >>\nstream\n".encode("ascii")
        return add_obj(hdr + payload + b"\nendstream")

    # Reserve 1 = Catalog, 2 = Pages, 3 = Page1, 4 = Page2
    objs.extend([b"", b"", b"", b""])

    # ---- Page 1: All 7 Shading Types
    # Type 1: Function-based 2D PostScript calculator wave mapped to [28..178, 308..412]
    fn_wave = add_stream(
        "/FunctionType 4 /Domain [0 1 0 1] /Range [0 1 0 1 0 1]",
        b"{ 2 copy 360 mul sin 0.5 mul 0.5 add exch 360 mul cos 0.5 mul 0.5 add 3 1 roll add 0.5 mul }",
    )
    sh_t1 = add_obj(
        f"<< /ShadingType 1 /ColorSpace /DeviceRGB /Domain [0 1 0 1] "
        f"/Matrix [150 0 0 104 28 308] /BBox [28 308 178 412] /Function {fn_wave} 0 R >>".encode("ascii")
    )

    # Type 2: Axial diagonal multi-stop stitching function with Extend [false true]
    sh_t2 = add_obj(
        b"<< /ShadingType 2 /ColorSpace /DeviceRGB /Coords [215 320 335 400] /Extend [false true] "
        b"/Function << /FunctionType 3 /Domain [0 1] /Bounds [0.5] /Encode [0 1 0 1] /Functions ["
        b"<< /FunctionType 2 /Domain [0 1] /C0 [0.06 0.46 0.43] /C1 [0.95 0.78 0.22] /N 1 >> "
        b"<< /FunctionType 2 /Domain [0 1] /C0 [0.95 0.78 0.22] /C1 [0.71 0.15 0.12] /N 1 >> ] >> >>"
    )

    # Type 3: Radial eccentric cone with /Background inside a Type 2 Shading Pattern
    sh_t3 = add_obj(
        b"<< /ShadingType 3 /ColorSpace /DeviceRGB /Coords [422 374 6 438 356 54] "
        b"/Extend [true false] /Background [0.10 0.16 0.24] "
        b"/Function << /FunctionType 2 /Domain [0 1] /C0 [1 0.98 0.85] /C1 [0.08 0.50 0.46] /N 1.2 >> >>"
    )
    pat_t3 = add_obj(f"<< /Type /Pattern /PatternType 2 /Shading {sh_t3} 0 R >>".encode("ascii"))

    # Type 4: Free-form Gouraud triangle mesh (flags 0, 1, 2 -> 4-triangle faceted diamond/gem)
    def t4_v(flag: int, x: float, y: float, rgb: tuple[float, float, float]) -> bytes:
        return struct.pack(">BHHBBB", flag, _u16_map(x, 0, 540), _u16_map(y, 0, 440), _u8_c(rgb[0]), _u8_c(rgb[1]), _u8_c(rgb[2]))

    t4_data = b"".join([
        # Start triangle 1 (f=0): center, top, right
        t4_v(0, 138, 224, (1.0, 0.96, 0.75)),
        t4_v(0, 138, 286, (0.06, 0.46, 0.43)),
        t4_v(0, 232, 232, (0.18, 0.44, 0.87)),
        # Flag 2 -> (va=center, vc=right, vd=bottom)
        t4_v(2, 138, 166, (0.71, 0.15, 0.12)),
        # Flag 2 -> (va=center, vc=bottom, vd=left)
        t4_v(2, 42, 232, (0.92, 0.65, 0.12)),
        # Flag 2 -> (va=center, vc=left, vd=top)
        t4_v(2, 138, 286, (0.06, 0.46, 0.43)),
    ])
    sh_t4 = add_stream(
        "/ShadingType 4 /ColorSpace /DeviceRGB /BitsPerCoordinate 16 /BitsPerComponent 8 /BitsPerFlag 8 "
        "/Decode [0 540 0 440 0 1 0 1 0 1]",
        t4_data,
    )

    # Type 5: Lattice-form 3x3 Gouraud triangle mesh (VerticesPerRow = 3)
    t5_rows = [
        [(286, 282, (0.71, 0.15, 0.12)), (396, 290, (0.95, 0.72, 0.15)), (508, 280, (0.06, 0.46, 0.43))],
        [(296, 226, (0.90, 0.45, 0.25)), (396, 232, (0.98, 0.98, 0.94)), (498, 222, (0.18, 0.56, 0.78))],
        [(284, 168, (0.18, 0.24, 0.58)), (396, 174, (0.10, 0.52, 0.46)), (510, 166, (0.12, 0.14, 0.28))],
    ]
    t5_data = b"".join(
        struct.pack(">HHBBB", _u16_map(x, 0, 540), _u16_map(y, 0, 440), _u8_c(c[0]), _u8_c(c[1]), _u8_c(c[2]))
        for row in t5_rows
        for x, y, c in row
    )
    sh_t5 = add_stream(
        "/ShadingType 5 /ColorSpace /DeviceRGB /BitsPerCoordinate 16 /BitsPerComponent 8 "
        "/VerticesPerRow 3 /Decode [0 540 0 440 0 1 0 1 0 1]",
        t5_data,
    )

    # Type 6: Coons patch mesh (2 connected curved patches: flag 0 + flag 2 sharing right edge)
    def enc_pts(pts):
        return b"".join(struct.pack(">HH", _u16_map(x, 0, 540), _u16_map(y, 0, 440)) for x, y in pts)

    def enc_cols(cols):
        return b"".join(struct.pack(">BBB", _u8_c(r), _u8_c(g), _u8_c(b)) for r, g, b in cols)

    coons_p1 = [
        # Left edge (0..3): (36,36) -> (36,136) bowed left
        (36, 36), (22, 70), (22, 102), (36, 136),
        # Top edge (4..6): -> (146, 140) wavy up
        (72, 156), (110, 122), (146, 140),
        # Right edge (7..9): -> (146, 40) curved
        (158, 106), (134, 74), (146, 40),
        # Bottom edge (10..11): -> (36, 36) wavy down
        (110, 22), (72, 54),
    ]
    coons_c1 = [(0.06, 0.46, 0.43), (0.18, 0.44, 0.87), (0.95, 0.78, 0.22), (0.71, 0.15, 0.12)]
    # Patch 2 with flag=2 shares points (6, 7, 8, 9) and colors (c2, c3)! Provide 8 new points (4..11) + 2 new colors.
    coons_p2_extra = [
        (182, 22), (218, 56), (254, 38),
        (268, 72), (268, 104), (254, 138),
        (218, 156), (182, 122),
    ]
    coons_c2_extra = [(0.12, 0.18, 0.36), (0.06, 0.62, 0.44)]
    t6_data = (
        bytes([0]) + enc_pts(coons_p1) + enc_cols(coons_c1)
        + bytes([2]) + enc_pts(coons_p2_extra) + enc_cols(coons_c2_extra)
    )
    sh_t6 = add_stream(
        "/ShadingType 6 /ColorSpace /DeviceRGB /BitsPerCoordinate 16 /BitsPerComponent 8 /BitsPerFlag 8 "
        "/Decode [0 540 0 440 0 1 0 1 0 1]",
        t6_data,
    )

    # Type 7: Tensor-product patch mesh (16 control points: curved diamond with pinched interior)
    t7_pts = [
        # Boundary 0..11
        (292, 38), (282, 70), (282, 106), (292, 138),
        (356, 152), (440, 124), (506, 138),
        (518, 106), (518, 70), (506, 38),
        (440, 24), (356, 52),
        # 4 internal points (13..16): p11, p12, p22, p21 pulled strongly toward upper-right!
        (420, 110), (435, 132), (465, 118), (450, 96),
    ]
    t7_cols = [(0.12, 0.16, 0.34), (0.71, 0.15, 0.12), (0.98, 0.88, 0.28), (0.06, 0.46, 0.43)]
    t7_data = bytes([0]) + enc_pts(t7_pts) + enc_cols(t7_cols)
    sh_t7 = add_stream(
        "/ShadingType 7 /ColorSpace /DeviceRGB /BitsPerCoordinate 16 /BitsPerComponent 8 /BitsPerFlag 8 "
        "/Decode [0 540 0 440 0 1 0 1 0 1]",
        t7_data,
    )

    p1 = []
    p1.append("q 0.88 0.87 0.84 RG 1 w 12 12 516 416 re S Q\n")
    # Row 1: Type 1, Type 2, Type 3 (via Shading Pattern with /Background)
    p1.append("q 28 308 150 104 re W n /ShT1 sh Q q 0.2 0.2 0.2 RG 1 w 28 308 150 104 re S Q\n")
    p1.append("q 195 308 150 104 re W n /ShT2 sh Q q 0.2 0.2 0.2 RG 1 w 195 308 150 104 re S Q\n")
    p1.append("q /Pattern cs /PatT3 scn 362 308 150 104 re f Q q 0.2 0.2 0.2 RG 1 w 362 308 150 104 re S Q\n")
    # Row 2: Type 4 free-form mesh + Type 5 lattice mesh
    p1.append("q /ShT4 sh Q\n")
    p1.append("q /ShT5 sh Q\n")
    # Row 3: Type 6 Coons 2-patch mesh + Type 7 Tensor-product patch
    p1.append("q /ShT6 sh Q\n")
    p1.append("q /ShT7 sh Q\n")

    p1_stream = add_stream("", "".join(p1).encode("ascii"), flate=True)
    p1_res = (
        f"<< /Shading << /ShT1 {sh_t1} 0 R /ShT2 {sh_t2} 0 R /ShT4 {sh_t4} 0 R "
        f"/ShT5 {sh_t5} 0 R /ShT6 {sh_t6} 0 R /ShT7 {sh_t7} 0 R >> "
        f"/Pattern << /PatT3 {pat_t3} 0 R >> >>"
    ).encode("ascii")

    # ---- Page 2: Tiling Patterns (Colored, Rotated Colored, Uncolored) + Pattern-Filled Text!
    # Colored tiling pattern (PaintType 1, 20x20 teal diamond + gold corner dots)
    pat_col = add_stream(
        "/Type /Pattern /PatternType 1 /PaintType 1 /TilingType 1 /BBox [0 0 20 20] /XStep 20 /YStep 20 /Resources << >>",
        b"0.96 0.94 0.89 rg 0 0 20 20 re f 0.06 0.46 0.43 rg 10 2 m 18 10 l 10 18 l 2 10 l h f 0.92 0.65 0.12 rg 0 0 4 4 re f",
    )
    # Rotated colored tiling pattern (30 deg rotation in /Matrix!)
    ca, sa = math.cos(math.radians(30.0)), math.sin(math.radians(30.0))
    pat_rot = add_stream(
        f"/Type /Pattern /PatternType 1 /PaintType 1 /TilingType 1 /BBox [0 0 18 18] /XStep 18 /YStep 18 "
        f"/Matrix [{ca:.5f} {sa:.5f} {-sa:.5f} {ca:.5f} 0 0] /Resources << >>",
        b"0.94 0.95 0.98 rg 0 0 18 18 re f 0.18 0.44 0.87 rg 0 0 18 7 re f 0.71 0.15 0.12 rg 0 11 7 7 re f",
    )
    # Uncolored tiling pattern (PaintType 2: diagonal hatch bars)
    pat_uncol = add_stream(
        "/Type /Pattern /PatternType 1 /PaintType 2 /TilingType 1 /BBox [0 0 14 14] /XStep 14 /YStep 14 /Resources << >>",
        b"0 0 m 6 0 l 14 8 l 14 14 l h f 0 8 m 6 14 l 0 14 l h f",
    )
    # Shading pattern for gradient-filled text & stroked star
    sh_txt = add_obj(
        b"<< /ShadingType 2 /ColorSpace /DeviceRGB /Coords [28 0 512 0] /Extend [true true] "
        b"/Function << /FunctionType 3 /Domain [0 1] /Bounds [0.5] /Encode [0 1 0 1] /Functions ["
        b"<< /FunctionType 2 /Domain [0 1] /C0 [0.06 0.46 0.43] /C1 [0.18 0.44 0.87] /N 1 >> "
        b"<< /FunctionType 2 /Domain [0 1] /C0 [0.18 0.44 0.87] /C1 [0.71 0.15 0.12] /N 1 >> ] >> >>"
    )
    pat_grad = add_obj(f"<< /Type /Pattern /PatternType 2 /Shading {sh_txt} 0 R >>".encode("ascii"))

    # Embedded TrueType subset for Page 2 gradient-filled display text
    ttf2, cg2, gw2 = _subset_dejavu_ttf("PATTERN SHADING ")
    ff_ttf2 = add_stream(f"/Length1 {len(ttf2)}", ttf2, flate=True)
    fd_ttf2 = add_obj(
        f"<< /Type /FontDescriptor /FontName /PATFNT+DejaVuSans /Flags 32 /FontBBox [-1021 -463 1793 1232] "
        f"/ItalicAngle 0 /Ascent 928 /Descent -236 /CapHeight 729 /StemV 80 /FontFile2 {ff_ttf2} 0 R >>".encode("ascii")
    )
    w2 = " ".join(str(gw2.get(cg2.get(chr(c), 0), 500)) for c in range(32, 91))
    f_disp = add_obj(
        f"<< /Type /Font /Subtype /TrueType /BaseFont /PATFNT+DejaVuSans "
        f"/FirstChar 32 /LastChar 90 /Widths [{w2}] /Encoding /WinAnsiEncoding /FontDescriptor {fd_ttf2} 0 R >>".encode("ascii")
    )

    p2 = []
    p2.append("q 0.88 0.87 0.84 RG 1 w 12 12 516 296 re S Q\n")
    # Row 1 (y = 148..288): Colored tiling, Rotated tiling (under translated cm!), Uncolored tiling x2
    p2.append("q /Pattern cs /PCol scn 28 158 112 126 re f Q q 0.2 0.2 0.2 RG 1 w 28 158 112 126 re S Q\n")
    p2.append("q 1 0 0 1 154 158 cm /Pattern cs /PRot scn 0 0 112 126 re f Q q 0.2 0.2 0.2 RG 1 w 154 158 112 126 re S Q\n")
    p2.append("q /CSPat cs 0.71 0.15 0.12 /PUncol scn 280 158 112 126 re f Q q 0.2 0.2 0.2 RG 1 w 280 158 112 126 re S Q\n")
    p2.append("q /CSPat cs 0.06 0.46 0.43 /PUncol scn 404 158 108 126 re f Q q 0.2 0.2 0.2 RG 1 w 404 158 108 126 re S Q\n")
    # Row 2 (y = 32..132): Pattern-filled display text + pattern-stroked star!
    p2.append("q /Pattern cs /PGrad scn 0.10 0.14 0.18 RG 1.2 w BT /FDisp 42 Tf 2 Tr 28 66 Td (PATTERN) Tj ET Q\n")
    p2.append("q /Pattern CS /PGrad SCN 8 w 1 j " + _star_ops(454, 82, 46) + "S Q\n")

    p2_stream = add_stream("", "".join(p2).encode("ascii"), flate=True)
    p2_res = (
        f"<< /ColorSpace << /CSPat [/Pattern /DeviceRGB] >> "
        f"/Pattern << /PCol {pat_col} 0 R /PRot {pat_rot} 0 R /PUncol {pat_uncol} 0 R /PGrad {pat_grad} 0 R >> "
        f"/Font << /FDisp {f_disp} 0 R >> >>"
    ).encode("ascii")

    objs[0] = b"<< /Type /Catalog /Pages 2 0 R >>"
    objs[1] = b"<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>"
    objs[2] = b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 540 440] /Contents %d 0 R /Resources %s >>" % (p1_stream, p1_res)
    objs[3] = b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 540 320] /Contents %d 0 R /Resources %s >>" % (p2_stream, p2_res)
    return write_pdf(objs, root=1)


def transparency_annots_pdf(write_pdf):
    """Build `transparency-annots.pdf` (Parts VII & VIII):
    - Page 1 (540 x 440 pt): all 16 PDF blend modes, 2x2 Isolated/Knockout
      group matrix, and /SMask /Alpha + /SMask /Luminosity (with /BC and /TR).
    - Page 2 (540 x 320 pt): page content + annotations and AcroForm widgets
      (/AP /N streams, /AS state selection, Hidden/NoView flags, and
      appearance-less fallback rendering).
    """
    objs: list[bytes] = [b"", b"", b"", b""]  # 1=Catalog, 2=Pages, 3=Page1, 4=Page2

    def add_obj(body: bytes) -> int:
        objs.append(body)
        return len(objs)

    def add_stream(dict_body: str, data: bytes, flate: bool = False) -> int:
        raw = zlib.compress(data) if flate else data
        filt = " /Filter /FlateDecode" if flate else ""
        prefix = f"{dict_body} " if dict_body else ""
        body = f"<< {prefix}/Length {len(raw)}{filt} >>\nstream\n".encode("ascii") + raw + b"\nendstream"
        return add_obj(body)

    # ---------------- Page 1: Transparency showcase (540 x 440 pt)
    blend_modes = [
        "Normal", "Multiply", "Screen", "Overlay",
        "Darken", "Lighten", "ColorDodge", "ColorBurn",
        "HardLight", "SoftLight", "Difference", "Exclusion",
        "Hue", "Saturation", "Color", "Luminosity",
    ]
    gs_entries = []
    for idx, bm in enumerate(blend_modes):
        gs_ref = add_obj(f"<< /Type /ExtGState /BM /{bm} /ca 0.90 >>".encode("ascii"))
        gs_entries.append(f"/B{idx} {gs_ref} 0 R")

    gs_mul = add_obj(b"<< /Type /ExtGState /BM /Multiply /ca 0.85 >>")
    gs_a75 = add_obj(b"<< /Type /ExtGState /BM /Normal /ca 0.75 >>")
    gs_entries.append(f"/GMul {gs_mul} 0 R")
    gs_entries.append(f"/GA75 {gs_a75} 0 R")

    # Four transparency groups for the 2x2 Isolated / Knockout matrix
    # Each group draws 3 overlapping circles in a 112 x 86 pt box at local (0..112, 0..86).
    def make_group_form(isolated: bool, knockout: bool, use_mul: bool) -> int:
        i_str = "true" if isolated else "false"
        k_str = "true" if knockout else "false"
        gs_name = "/GMul" if use_mul else "/GA75"
        content = (
            f"q {gs_name} gs "
            f"0.86 0.24 0.22 rg " + _circle_ops(40, 50, 24) + "f "
            f"0.14 0.56 0.50 rg " + _circle_ops(72, 50, 24) + "f "
            f"0.88 0.62 0.14 rg " + _circle_ops(56, 30, 24) + "f Q\n"
        ).encode("ascii")
        res = f"<< /ExtGState << /GMul {gs_mul} 0 R /GA75 {gs_a75} 0 R >> >>"
        return add_stream(
            f"/Type /XObject /Subtype /Form /BBox [0 0 112 86] "
            f"/Group << /S /Transparency /CS /DeviceRGB /I {i_str} /K {k_str} >> "
            f"/Resources {res}",
            content,
        )

    fm_iso_nk = make_group_form(True, False, True)
    fm_niso_nk = make_group_form(False, False, True)
    fm_iso_k = make_group_form(True, True, False)
    fm_niso_k = make_group_form(False, True, True)

    # Soft mask 1: /S /Alpha concentric rings vignette (150 x 88 pt at x=24, y=28)
    gs_a25 = add_obj(b"<< /Type /ExtGState /ca 0.25 >>")
    gs_a55 = add_obj(b"<< /Type /ExtGState /ca 0.55 >>")
    gs_a95 = add_obj(b"<< /Type /ExtGState /ca 0.95 >>")
    sm_alpha_g = add_stream(
        f"/Type /XObject /Subtype /Form /BBox [24 28 174 116] "
        f"/Group << /S /Transparency /CS /DeviceRGB /I true /K false >> "
        f"/Resources << /ExtGState << /A1 {gs_a25} 0 R /A2 {gs_a55} 0 R /A3 {gs_a95} 0 R >> >>",
        (
            "q /A1 gs 0 0 0 rg " + _circle_ops(99, 72, 42) + "f Q\n"
            "q /A2 gs 0 0 0 rg " + _circle_ops(99, 72, 30) + "f Q\n"
            "q /A3 gs 0 0 0 rg " + _circle_ops(99, 72, 18) + "f Q\n"
        ).encode("ascii"),
    )
    sm_alpha = add_obj(f"<< /Type /Mask /S /Alpha /G {sm_alpha_g} 0 R >>".encode("ascii"))
    gs_sm_alpha = add_obj(f"<< /Type /ExtGState /SMask {sm_alpha} 0 R >>".encode("ascii"))
    gs_entries.append(f"/SMAlpha {gs_sm_alpha} 0 R")

    # Soft mask 2: /S /Luminosity axial gradient with /BC [0 0 0] (x=194..344, y=28..116)
    sh_lum1 = add_obj(
        b"<< /ShadingType 2 /ColorSpace /DeviceRGB /Coords [194 28 344 28] /Extend [true true] "
        b"/Function << /FunctionType 2 /Domain [0 1] /C0 [0 0 0] /C1 [1 1 1] /N 1 >> >>"
    )
    sm_lum1_g = add_stream(
        f"/Type /XObject /Subtype /Form /BBox [194 28 344 116] "
        f"/Group << /S /Transparency /CS /DeviceRGB /I true /K false >> "
        f"/Resources << /Shading << /Sh1 {sh_lum1} 0 R >> >>",
        b"q 194 28 150 88 re W n /Sh1 sh Q\n",
    )
    sm_lum1 = add_obj(f"<< /Type /Mask /S /Luminosity /G {sm_lum1_g} 0 R /BC [0 0 0] >>".encode("ascii"))
    gs_sm_lum1 = add_obj(f"<< /Type /ExtGState /SMask {sm_lum1} 0 R >>".encode("ascii"))
    gs_entries.append(f"/SMLum {gs_sm_lum1} 0 R")

    # Soft mask 3: /S /Luminosity with /TR inversion (1 - x) and /BC [0 0 0] (x=364..514, y=28..116)
    sh_lum2 = add_obj(
        b"<< /ShadingType 2 /ColorSpace /DeviceRGB /Coords [364 28 514 28] /Extend [true true] "
        b"/Function << /FunctionType 2 /Domain [0 1] /C0 [0 0 0] /C1 [1 1 1] /N 1 >> >>"
    )
    sm_lum2_g = add_stream(
        f"/Type /XObject /Subtype /Form /BBox [364 28 514 116] "
        f"/Group << /S /Transparency /CS /DeviceRGB /I true /K false >> "
        f"/Resources << /Shading << /Sh2 {sh_lum2} 0 R >> >>",
        b"q 364 28 150 88 re W n /Sh2 sh Q\n",
    )
    tr_invert = add_obj(b"<< /FunctionType 2 /Domain [0 1] /Range [0 1] /C0 [1] /C1 [0] /N 1 >>")
    sm_lum2 = add_obj(
        f"<< /Type /Mask /S /Luminosity /G {sm_lum2_g} 0 R /BC [0 0 0] /TR {tr_invert} 0 R >>".encode("ascii")
    )
    gs_sm_lum2 = add_obj(f"<< /Type /ExtGState /SMask {sm_lum2} 0 R >>".encode("ascii"))
    gs_entries.append(f"/SMLumInv {gs_sm_lum2} 0 R")

    p1 = []
    p1.append("q 0.88 0.87 0.84 RG 1 w 10 10 520 420 re S Q\n")

    # Row 1 & 2 (y = 266..418): 16 blend mode swatches in an 8x2 grid
    for idx in range(16):
        col = idx % 8
        row = idx // 8
        tx = 22 + col * 62
        ty = 348 - row * 78
        # Rich two-tone backdrop (teal left + warm amber right + subtle diagonal bar)
        p1.append(f"q {tx} {ty} 56 66 re W n ")
        p1.append(f"0.10 0.50 0.56 rg {tx} {ty} 28 66 re f ")
        p1.append(f"0.90 0.64 0.18 rg {tx + 28} {ty} 28 66 re f ")
        p1.append(f"0.18 0.24 0.42 rg {tx} {ty} 56 22 re f ")
        # Blended overlapping magenta-coral disc + bright cyan bar
        p1.append(f"/B{idx} gs 0.82 0.20 0.48 rg " + _circle_ops(tx + 28, ty + 35, 20) + "f ")
        p1.append(f"0.22 0.78 0.88 rg {tx + 14} {ty + 10} 28 16 re f Q\n")
        p1.append(f"q 0.72 0.74 0.78 RG 0.6 w {tx} {ty} 56 66 re S Q\n")

    # Row 3 (y = 148..244): 4 transparency group panels (Isolated/Non-Isolated x Non-Knockout/Knockout)
    group_specs = [
        (24, "/FmIsoNK"),
        (150, "/FmNIsoNK"),
        (276, "/FmIsoK"),
        (402, "/FmNIsoK"),
    ]
    for gx, fm_name in group_specs:
        gy = 148
        # Striped blue-cream backdrop so Non-Isolated vs Isolated is unmistakable
        p1.append(f"q {gx} {gy} 112 86 re W n ")
        p1.append(f"0.93 0.95 0.98 rg {gx} {gy} 112 86 re f ")
        for sx in range(0, 112, 16):
            p1.append(f"0.24 0.44 0.74 rg {gx + sx} {gy} 8 86 re f ")
        p1.append(f"1 0 0 1 {gx} {gy} cm {fm_name} Do Q\n")
        p1.append(f"q 0.35 0.38 0.44 RG 0.8 w {gx} {gy} 112 86 re S Q\n")

    # Row 4 (y = 28..116): 3 Soft Mask panels
    # 4a: /SMask /Alpha over teal/crimson stripes
    p1.append("q 0.94 0.93 0.90 rg 24 28 150 88 re f Q\n")
    p1.append("q /SMAlpha gs ")
    for sy in range(28, 116, 11):
        rgb = "0.06 0.46 0.43" if ((sy - 28) // 11) % 2 == 0 else "0.72 0.16 0.14"
        p1.append(f"{rgb} rg 24 {sy} 150 11 re f ")
    p1.append("Q q 0.35 0.38 0.44 RG 0.8 w 24 28 150 88 re S Q\n")

    # 4b: /SMask /Luminosity (0->1) masking vivid indigo over warm paper
    p1.append("q 0.96 0.92 0.84 rg 194 28 150 88 re f Q\n")
    p1.append("q /SMLum gs 0.14 0.32 0.78 rg 194 28 150 88 re f Q\n")
    p1.append("q 0.35 0.38 0.44 RG 0.8 w 194 28 150 88 re S Q\n")

    # 4c: /SMask /Luminosity + /TR invert (1->0) masking deep teal over warm paper
    p1.append("q 0.96 0.92 0.84 rg 364 28 150 88 re f Q\n")
    p1.append("q /SMLumInv gs 0.06 0.48 0.42 rg 364 28 150 88 re f Q\n")
    p1.append("q 0.35 0.38 0.44 RG 0.8 w 364 28 150 88 re S Q\n")

    p1_stream = add_stream("", "".join(p1).encode("ascii"), flate=True)
    p1_res = (
        f"<< /ExtGState << {' '.join(gs_entries)} >> "
        f"/XObject << /FmIsoNK {fm_iso_nk} 0 R /FmNIsoNK {fm_niso_nk} 0 R "
        f"/FmIsoK {fm_iso_k} 0 R /FmNIsoK {fm_niso_k} 0 R >> >>"
    ).encode("ascii")

    # ---------------- Page 2: Annotations & Form Widgets (540 x 320 pt)
    charset = (
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"
        " :.,-()/?!+'&_="
    )
    ttf, cg, gw = _subset_dejavu_ttf(charset)
    ff_ttf = add_stream(f"/Length1 {len(ttf)}", ttf, flate=True)
    fd_ttf = add_obj(
        f"<< /Type /FontDescriptor /FontName /ANNFNT+DejaVuSans /Flags 32 "
        f"/FontBBox [-1021 -463 1793 1232] /ItalicAngle 0 /Ascent 928 /Descent -236 "
        f"/CapHeight 729 /StemV 80 /FontFile2 {ff_ttf} 0 R >>".encode("ascii")
    )
    widths_p2 = " ".join(str(gw.get(cg.get(chr(c), 0), 500)) for c in range(32, 127))
    f_body = add_obj(
        f"<< /Type /Font /Subtype /TrueType /BaseFont /ANNFNT+DejaVuSans "
        f"/FirstChar 32 /LastChar 126 /Widths [{widths_p2}] /Encoding /WinAnsiEncoding "
        f"/FontDescriptor {fd_ttf} 0 R >>".encode("ascii")
    )

    p2 = []
    p2.append("q 0.88 0.87 0.84 RG 1 w 12 12 516 296 re S Q\n")
    p2.append("q 0.10 0.14 0.18 rg BT /F1 18 Tf 28 274 Td (Document Review & Form Widgets) Tj ET Q\n")
    p2.append("q 0.15 0.18 0.22 rg BT /F1 12 Tf 28 232 Td (Clause 1: Highlight with AP Multiply stream) Tj ET Q\n")
    p2.append("q 0.15 0.18 0.22 rg BT /F1 12 Tf 28 196 Td (Clause 2: Fallback Highlight without AP stream) Tj ET Q\n")
    p2.append("q 0.15 0.18 0.22 rg BT /F1 12 Tf 28 148 Td (Accept terms:) Tj 126 0 Td (Decline:) Tj ET Q\n")
    p2.append("q 0.15 0.18 0.22 rg BT /F1 12 Tf 28 96 Td (Reviewer:) Tj ET Q\n")
    p2.append("q 0.15 0.18 0.22 rg BT /F1 11 Tf 28 46 Td (Print-only badge sits at right when print_mode=true) Tj ET Q\n")

    p2_stream = add_stream("", "".join(p2).encode("ascii"), flate=True)
    p2_res = f"<< /Font << /F1 {f_body} 0 R >> >>".encode("ascii")

    # 1. Highlight with /AP /N using Multiply blend
    gs_hl = add_obj(b"<< /Type /ExtGState /BM /Multiply /ca 1.0 >>")
    ap_hl = add_stream(
        f"/Type /XObject /Subtype /Form /BBox [0 0 265 18] "
        f"/Resources << /ExtGState << /G1 {gs_hl} 0 R >> >>",
        b"q /G1 gs 1.0 0.94 0.30 rg 0 0 265 18 re f Q\n",
    )
    a_hl = add_obj(
        f"<< /Type /Annot /Subtype /Highlight /Rect [26 226 291 244] /F 4 "
        f"/QuadPoints [26 244 291 244 26 226 291 226] "
        f"/C [1 0.94 0.3] /AP << /N {ap_hl} 0 R >> >>".encode("ascii")
    )

    # 2. Fallback Highlight WITHOUT /AP (tests /QuadPoints + Multiply fallback)
    a_hl_fb = add_obj(
        b"<< /Type /Annot /Subtype /Highlight /Rect [26 190 310 208] /F 4 "
        b"/C [0.55 0.95 0.72] /QuadPoints [26 208 310 208 26 190 310 190] >>"
    )

    # 3. Square callout with /AP /N
    ap_sq = add_stream(
        "/Type /XObject /Subtype /Form /BBox [0 0 160 54] /Resources << >>",
        b"q 0.99 0.95 0.94 rg 0.72 0.16 0.14 RG 2 w 1 1 158 52 re B Q\n",
    )
    a_sq = add_obj(
        f"<< /Type /Annot /Subtype /Square /Rect [346 210 506 264] /F 4 "
        f"/AP << /N {ap_sq} 0 R >> >>".encode("ascii")
    )

    # 4. FreeText annotation with /AP /N
    ap_ft = add_stream(
        f"/Type /XObject /Subtype /Form /BBox [0 0 144 36] /Resources << /Font << /F1 {f_body} 0 R >> >>",
        b"q 0.96 0.98 1.0 rg 0.18 0.44 0.87 RG 1.2 w 1 1 142 34 re B "
        b"0.10 0.20 0.42 rg BT /F1 10 Tf 8 14 Td (FreeText Note OK) Tj ET Q\n",
    )
    a_ft = add_obj(
        f"<< /Type /Annot /Subtype /FreeText /Rect [354 218 498 254] /F 4 "
        f"/Contents (FreeText Note OK) /AP << /N {ap_ft} 0 R >> >>".encode("ascii")
    )

    # 5. Rotated Stamp annotation with /AP /N + /Matrix rotation!
    ap_stamp = add_stream(
        f"/Type /XObject /Subtype /Form /BBox [0 0 110 34] "
        f"/Matrix [0.9659 0.2588 -0.2588 0.9659 0 0] "
        f"/Resources << /Font << /F1 {f_body} 0 R >> >>",
        b"q 0.06 0.46 0.43 RG 2.2 w 2 2 106 30 re S "
        b"0.06 0.46 0.43 rg BT /F1 14 Tf 14 12 Td (APPROVED) Tj ET Q\n",
    )
    a_stamp = add_obj(
        f"<< /Type /Annot /Subtype /Stamp /Rect [364 128 496 184] /F 4 "
        f"/AP << /N {ap_stamp} 0 R >> >>".encode("ascii")
    )

    # 6 & 7. AcroForm Checkbox Widgets with /AP /N << /Yes ... /Off ... >> and /AS
    ap_yes = add_stream(
        "/Type /XObject /Subtype /Form /BBox [0 0 16 16] /Resources << >>",
        b"q 0.94 0.98 0.97 rg 0.06 0.46 0.43 RG 1.2 w 1 1 14 14 re B "
        b"2 w 3 8 m 6.5 4 l 13 12 l S Q\n",
    )
    ap_off = add_stream(
        "/Type /XObject /Subtype /Form /BBox [0 0 16 16] /Resources << >>",
        b"q 1 1 1 rg 0.45 0.48 0.54 RG 1.2 w 1 1 14 14 re B Q\n",
    )
    a_cb_yes = add_obj(
        f"<< /Type /Annot /Subtype /Widget /FT /Btn /T (Agree) /Rect [114 144 130 160] /F 4 "
        f"/AS /Yes /V /Yes /AP << /N << /Yes {ap_yes} 0 R /Off {ap_off} 0 R >> >> >>".encode("ascii")
    )
    a_cb_off = add_obj(
        f"<< /Type /Annot /Subtype /Widget /FT /Btn /T (Decline) /Rect [212 144 228 160] /F 4 "
        f"/AS /Off /V /Off /AP << /N << /Yes {ap_yes} 0 R /Off {ap_off} 0 R >> >> >>".encode("ascii")
    )

    # 8. Appearance-less fallback Widget text field
    a_tx_fb = add_obj(
        b"<< /Type /Annot /Subtype /Widget /FT /Tx /T (Reviewer) /Rect [94 88 260 110] /F 4 "
        b"/DA (/F1 10 Tf 0 g) /V (Shayne M.) /MK << /BG [0.95 0.97 1.0] /BC [0.18 0.44 0.87] >> >>"
    )

    # 9. Appearance-less fallback Circle annotation
    a_circ_fb = add_obj(
        b"<< /Type /Annot /Subtype /Circle /Rect [276 80 340 120] /F 4 "
        b"/C [0.18 0.44 0.87] /IC [0.86 0.93 1.0] /BS << /W 2 >> >>"
    )

    # 10. Hidden annotation (/F 2 = Hidden): bright red box that must NEVER appear
    ap_hidden = add_stream(
        "/Type /XObject /Subtype /Form /BBox [0 0 80 30] /Resources << >>",
        b"1 0 0 rg 0 0 80 30 re f\n",
    )
    a_hidden = add_obj(
        f"<< /Type /Annot /Subtype /Square /Rect [240 136 320 166] /F 2 "
        f"/AP << /N {ap_hidden} 0 R >> >>".encode("ascii")
    )

    # 11. NoView + Print annotation (/F 36 = bit 3 Print (4) + bit 6 NoView (32))
    ap_noview = add_stream(
        f"/Type /XObject /Subtype /Form /BBox [0 0 110 26] /Resources << /Font << /F1 {f_body} 0 R >> >>",
        b"q 0.98 0.90 0.25 rg 0.65 0.42 0.04 RG 1.4 w 1 1 108 24 re B "
        b"0.25 0.16 0.02 rg BT /F1 10 Tf 12 9 Td (PRINT ONLY) Tj ET Q\n",
    )
    a_noview = add_obj(
        f"<< /Type /Annot /Subtype /Stamp /Rect [396 36 506 62] /F 36 "
        f"/AP << /N {ap_noview} 0 R >> >>".encode("ascii")
    )

    annots_list = (
        f"[{a_hl} 0 R {a_hl_fb} 0 R {a_sq} 0 R {a_ft} 0 R {a_stamp} 0 R "
        f"{a_cb_yes} 0 R {a_cb_off} 0 R {a_tx_fb} 0 R {a_circ_fb} 0 R "
        f"{a_hidden} 0 R {a_noview} 0 R]"
    )

    objs[0] = (
        f"<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [{a_cb_yes} 0 R {a_cb_off} 0 R {a_tx_fb} 0 R] "
        f"/DR << /Font << /F1 {f_body} 0 R >> >> >> >>"
    ).encode("ascii")
    objs[1] = b"<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>"
    objs[2] = b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 540 440] /Contents %d 0 R /Resources %s >>" % (p1_stream, p1_res)
    objs[3] = (
        f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 540 320] /Contents {p2_stream} 0 R "
        f"/Resources {p2_res.decode('ascii')} /Annots {annots_list} >>"
    ).encode("ascii")
    return write_pdf(objs, root=1)


if __name__ == "__main__":
    sys.path.insert(0, str(TOOLS))
    import importlib.util

    spec = importlib.util.spec_from_file_location("mf", TOOLS / "make-fixtures.py")
    mf = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mf)
    for fname, fn in [
        ("geometry-paths.pdf", geometry_paths_pdf),
        ("color-images.pdf", color_images_pdf),
        ("text-render.pdf", text_render_pdf),
        ("paint-shadings.pdf", paint_shadings_pdf),
        ("transparency-annots.pdf", transparency_annots_pdf),
    ]:
        data = fn(mf.write_pdf)
        out = FIXTURES / fname
        out.write_bytes(data)
        print(f"wrote {out} ({len(data)} bytes)")
