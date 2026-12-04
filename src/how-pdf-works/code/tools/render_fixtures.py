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


if __name__ == "__main__":
    sys.path.insert(0, str(TOOLS))
    import importlib.util

    spec = importlib.util.spec_from_file_location("mf", TOOLS / "make-fixtures.py")
    mf = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mf)
    for fname, fn in [("geometry-paths.pdf", geometry_paths_pdf), ("color-images.pdf", color_images_pdf)]:
        data = fn(mf.write_pdf)
        out = FIXTURES / fname
        out.write_bytes(data)
        print(f"wrote {out} ({len(data)} bytes)")
