"""Part VI fixtures (Chapters 17 to 20), written by hand so that every
operator, font and image is known. Imported by make-fixtures.py.

text-fonts.pdf embeds a subset of DejaVu Sans (Bitstream Vera licence, see
DejaVu's LICENSE) made with fontTools; graphics.pdf embeds an sRGB ICC
profile made by Pillow's ImageCms.
"""
import zlib

DEJAVU = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"


def _stream(d, data, compress=False):
    if compress:
        data = zlib.compress(data, 9)
        d += b" /Filter /FlateDecode"
    return b"<< " + d + b" /Length %d >>\nstream\n" % len(data) + data + b"\nendstream"


class Pdf:
    """Objects by name, numbered in the order they are added."""

    def __init__(self):
        self.names, self.bodies = {}, []

    def ref(self, name):
        if name not in self.names:
            self.names[name] = len(self.names) + 1
            self.bodies.append(None)
        return b"%d 0 R" % self.names[name]

    def add(self, name, body):
        self.ref(name)
        self.bodies[self.names[name] - 1] = body

    def build(self, write_pdf):
        assert all(b is not None for b in self.bodies), [n for n, i in self.names.items() if self.bodies[i - 1] is None]
        return write_pdf(self.bodies, root=self.names["catalog"])


def _dejavu_subset(text):
    """Subset DejaVu Sans to `text`, keeping glyph IDs, so CID = GID."""
    import io
    from fontTools.ttLib import TTFont
    from fontTools import subset

    font = TTFont(DEJAVU)
    cmap = font.getBestCmap()
    order = font.getGlyphOrder()
    gids = {ch: order.index(cmap[ord(ch)]) for ch in text}
    upem = font["head"].unitsPerEm
    widths = {g: round(font["hmtx"][order[g]][0] * 1000 / upem) for g in gids.values()}
    opts = subset.Options()
    opts.retain_gids = True
    opts.notdef_outline = True
    opts.name_IDs = ["*"]
    opts.drop_tables += ["GSUB", "GPOS", "GDEF"]
    sub = subset.Subsetter(opts)
    sub.populate(unicodes=[ord(c) for c in text])
    sub.subset(font)
    # Fixed timestamps keep the fixture byte-for-byte reproducible.
    font.recalcTimestamp = False
    font["head"].created = font["head"].modified = 0
    buf = io.BytesIO()
    font.save(buf)
    return buf.getvalue(), gids, widths


TEXT_CONTENT = b"""BT
/F1 12 Tf 72 720 Td (Hello, World!) Tj
0 -20 Td [(W) 120 (orld) -250 (kerned)] TJ
0 -20 Td 10 Tw (a b) Tj 0 Tw
0 -20 Td 50 Tz (squeezed) Tj 100 Tz
0 -20 Td 14 TL (line one) Tj T* (line two) Tj (line three) '
2 1 (spaced out) " 5 Ts ( up) Tj 0 Ts
0 -40 Td 3 Tr (invisible text) Tj 0 Tr
ET
BT /F2 12 Tf 72 520 Td <01020304> Tj ET
BT /F3 24 Tf 72 480 Td (AB) Tj ET
BT /F4 14 Tf 72 440 Td <F4> Tj ET
BT /F5 14 Tf 72 410 Td <F5> Tj ET
/Fm1 Do
"""


def text_fonts_pdf(write_pdf):
    greek = "Ωμέγα αβ"  # "Omega" in Greek, a space, alpha beta
    latin = "ABC"
    font_bytes, gids, widths = _dejavu_subset(greek + latin)
    p = Pdf()
    f4_codes = b"".join(gids[c].to_bytes(2, "big") for c in greek)
    # F5's own CMap: one-byte codes 00-7F, two-byte codes 8000-FFFF.
    f5_codes = b"ABC" + b"\x80\x01"
    content = TEXT_CONTENT.replace(b"<F4>", b"<" + f4_codes.hex().upper().encode() + b">")
    content = content.replace(b"<F5>", b"<" + f5_codes.hex().upper().encode() + b">")

    p.add("catalog", b"<< /Type /Catalog /Pages " + p.ref("pages") + b" >>")
    p.add("pages", b"<< /Type /Pages /Kids [" + p.ref("page") + b"] /Count 1 >>")
    p.add("page", b"<< /Type /Page /Parent " + p.ref("pages") + b" /MediaBox [0 0 612 792] /Contents " + p.ref("content")
          + b" /Resources << /Font << /F1 " + p.ref("f1") + b" /F2 " + p.ref("f2") + b" /F3 " + p.ref("f3")
          + b" /F4 " + p.ref("f4") + b" /F5 " + p.ref("f5") + b" >> /XObject << /Fm1 " + p.ref("fm1") + b" >> >> >>")
    p.add("content", _stream(b"", content))
    # F1: a standard 14 font, no widths, WinAnsiEncoding.
    p.add("f1", b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>")
    # F2: Differences with ligature, AGL, uniXXXX and suffix names.
    p.add("f2", b"<< /Type /Font /Subtype /Type1 /BaseFont /Times-Roman /FirstChar 1 /LastChar 4 /Widths [556 444 500 722] /FontDescriptor "
          + p.ref("fd2") + b" /Encoding << /Type /Encoding /BaseEncoding /WinAnsiEncoding /Differences [1 /f_i /quotedblleft /uni20AC /A.swash] >> >>")
    p.add("fd2", b"<< /Type /FontDescriptor /FontName /Times-Roman /Flags 34 /FontBBox [-168 -218 1000 898] /ItalicAngle 0 /Ascent 683 /Descent -217 /CapHeight 662 /StemV 84 >>")
    # F3: a Type 3 font: a black square (d1, uncoloured) and a red triangle (d0).
    p.add("f3", b"<< /Type /Font /Subtype /Type3 /FontBBox [0 0 1000 1000] /FontMatrix [0.001 0 0 0.001 0 0] /CharProcs << /uni25A0 "
          + p.ref("sq") + b" /uni25B2 " + p.ref("tri") + b" >> /Encoding << /Type /Encoding /Differences [65 /uni25A0 /uni25B2] >> /FirstChar 65 /LastChar 66 /Widths [1100 1100] /Resources << >> >>")
    p.add("sq", _stream(b"", b"1000 0 0 0 1000 1000 d1 1 0 0 rg 0 0 1000 1000 re f"))
    p.add("tri", _stream(b"", b"1000 0 d0 1 0 0 rg 0 0 m 1000 0 l 500 1000 l f"))
    # F4: Type 0, Identity-H, embedded TrueType subset, ToUnicode.
    w = b" ".join(b"%d [%d]" % (g, widths[g]) for g in sorted(set(gids[c] for c in greek)))
    p.add("f4", b"<< /Type /Font /Subtype /Type0 /BaseFont /ABCDEF+DejaVuSans /Encoding /Identity-H /DescendantFonts [" + p.ref("cid4") + b"] /ToUnicode " + p.ref("tu4") + b" >>")
    p.add("cid4", b"<< /Type /Font /Subtype /CIDFontType2 /BaseFont /ABCDEF+DejaVuSans /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor "
          + p.ref("fd4") + b" /DW 1000 /W [" + w + b"] /CIDToGIDMap /Identity >>")
    p.add("fd4", b"<< /Type /FontDescriptor /FontName /ABCDEF+DejaVuSans /Flags 32 /FontBBox [-1021 -463 1793 1232] /ItalicAngle 0 /Ascent 928 /Descent -236 /CapHeight 729 /StemV 80 /FontFile2 " + p.ref("ff") + b" >>")
    p.add("ff", _stream(b"/Length1 %d" % len(font_bytes), font_bytes, compress=True))
    bf = b"\n".join(b"<%04X> <%s>" % (gids[c], c.encode("utf-16-be").hex().upper().encode()) for c in dict.fromkeys(greek))
    p.add("tu4", _stream(b"", b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n/CMapName /F4-UCS def /CMapType 2 def\n1 begincodespacerange <0000> <FFFF> endcodespacerange\n"
                         + b"%d beginbfchar\n" % len(dict.fromkeys(greek)) + bf + b"\nendbfchar\nendcmap CMapName currentdict /CMap defineresource pop end end"))
    # F5: Type 0 with its own embedded CMap of mixed code lengths.
    cidchars = b"\n".join(b"<%02X> %d" % (ord(c), gids[c]) for c in latin)
    p.add("f5", b"<< /Type /Font /Subtype /Type0 /BaseFont /ABCDEF+DejaVuSans /Encoding " + p.ref("cm5") + b" /DescendantFonts [" + p.ref("cid5") + b"] /ToUnicode " + p.ref("tu5") + b" >>")
    p.add("cm5", _stream(b"/Type /CMap /CMapName /Mixed-H /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >>",
                         b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n/CMapName /Mixed-H def\n2 begincodespacerange <00> <7F> <8000> <FFFF> endcodespacerange\n"
                         + b"4 begincidchar\n" + cidchars + b"\n<8001> %d\nendcidchar\nendcmap CMapName currentdict /CMap defineresource pop end end" % gids["Ω"]))
    p.add("cid5", b"<< /Type /Font /Subtype /CIDFontType2 /BaseFont /ABCDEF+DejaVuSans /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor "
          + p.ref("fd4") + b" /DW 700 /CIDToGIDMap /Identity >>")
    p.add("tu5", _stream(b"", b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n/CMapName /F5-UCS def /CMapType 2 def\n2 begincodespacerange <00> <7F> <8000> <FFFF> endcodespacerange\n"
                         b"1 beginbfrange <41> <43> <0041> endbfrange\n1 beginbfchar <8001> <03A9> endbfchar\nendcmap CMapName currentdict /CMap defineresource pop end end"))
    # Text inside a form XObject, scaled by its /Matrix.
    p.add("fm1", _stream(b"/Type /XObject /Subtype /Form /BBox [0 0 300 50] /Matrix [2 0 0 2 72 300] /Resources << /Font << /F1 " + p.ref("f1") + b" >> >>",
                         b"BT /F1 10 Tf 0 10 Td (In a form) Tj ET"))
    return p.build(write_pdf)


GRAPHICS_PAGE = b"""q 2 w 1 0 0 RG 0 0 1 rg 72 640 100 100 re B Q
q /CSI cs 1 sc 200 690 50 50 re f Q
q /CSSep cs 0.5 sc 260 690 50 50 re f Q
q /CSN cs 0.2 0.7 sc 320 690 50 50 re f Q
q /CSLab cs 50 20 -30 sc 380 690 50 50 re f Q
q /CSICC cs 0 0.5 1 sc 440 690 50 50 re f Q
q 72 500 200 100 re W n 0 0.5 0 rg 50 480 300 150 re f Q
q /GSalpha gs 1 0 0 rg 300 500 100 100 re f Q
q [6 3] 0 d 4 w 0 0 0 RG 72 420 m 120 470 170 470 220 420 c 260 380 300 400 v 320 380 340 420 y h S Q
/OC /L1 BDC 0 1 0 rg 72 330 50 50 re f EMC
/OC /L2 BDC 1 1 0 rg 140 330 50 50 re f EMC
q 50 0 0 50 210 330 cm /ImHidden Do Q
/Fm1 Do
"""

IMAGE_PAGE = b"""q 80 0 0 20 72 700 cm /Im1 Do Q
q 80 0 0 20 172 700 cm /Im2 Do Q
q 40 0 0 20 272 700 cm /Im3 Do Q
q 40 0 0 20 332 700 cm /Im4 Do Q
q 40 0 0 20 392 700 cm /Im5 Do Q
q 40 0 0 20 452 700 cm /Im6 Do Q
q 1 0 0 rg 80 0 0 20 72 650 cm /Im7 Do Q
q 40 0 0 20 172 650 cm /Im8 Do Q
q 40 0 0 20 232 650 cm /Im9 Do Q
q 40 0 0 20 292 650 cm /Im10 Do Q
q 20 0 0 20 352 650 cm /Im11 Do Q
q 40 0 0 20 72 600 cm BI /W 2 /H 1 /CS /RGB /BPC 8 ID \xff\x80\x00\x00\x80\xff EI Q
q 40 0 0 20 132 600 cm BI /W 2 /H 1 /CS /G /BPC 8 /F /AHx ID 00FF> EI Q
"""

PAINT_PAGE = b"""q 72 640 200 100 re W n /ShAx sh Q
q /Pattern cs /PRad scn 300 640 150 100 re f Q
q /Pattern cs /PTile scn 72 500 100 100 re f Q
q /CSPat cs 1 0 0 /PUncol scn 200 500 100 100 re f Q
q 320 500 100 100 re W n /ShFn sh Q
q /ShMesh sh Q
q /GSsoft gs 0 0 1 rg 72 300 150 100 re f Q
/FmGroup Do
"""


def _image(d, data, compress=True):
    return _stream(b"/Type /XObject /Subtype /Image " + d, data, compress)


def graphics_pdf(write_pdf):
    from PIL import ImageCms
    icc = bytearray(ImageCms.ImageCmsProfile(ImageCms.createProfile("sRGB")).tobytes())
    # Fix the creation date (header bytes 24-35) and clear the profile ID
    # (bytes 84-99; all zero means "not computed") so the file is reproducible.
    icc[24:36] = bytes([0x07, 0xEA, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0])
    icc[84:100] = bytes(16)
    icc = bytes(icc)
    p = Pdf()
    p.add("catalog", b"<< /Type /Catalog /Pages " + p.ref("pages") + b" /OCProperties << /OCGs [" + p.ref("l1") + b" " + p.ref("l2")
          + b"] /D << /Order [" + p.ref("l1") + b" " + p.ref("l2") + b"] /OFF [" + p.ref("l1") + b"] >> >> >>")
    p.add("pages", b"<< /Type /Pages /Kids [" + p.ref("pg1") + b" " + p.ref("pg2") + b" " + p.ref("pg3") + b"] /Count 3 /MediaBox [0 0 612 792] >>")
    p.add("l1", b"<< /Type /OCG /Name (Hidden layer) >>")
    p.add("l2", b"<< /Type /OCG /Name (Visible layer) >>")

    # ---- page 1: paths, colour spaces, clipping, alpha, layers, forms
    p.add("pg1", b"<< /Type /Page /Parent " + p.ref("pages") + b" /Contents " + p.ref("c1") + b" /Resources << /ColorSpace << /CSI "
          + p.ref("csI") + b" /CSSep " + p.ref("csSep") + b" /CSN " + p.ref("csN") + b" /CSLab [/Lab << /WhitePoint [0.9505 1 1.089] >>] /CSICC [/ICCBased "
          + p.ref("icc") + b"] >> /ExtGState << /GSalpha << /Type /ExtGState /ca 0.5 /CA 0.5 /BM /Multiply >> >> /Properties << /L1 " + p.ref("l1") + b" /L2 "
          + p.ref("l2") + b" >> /XObject << /ImHidden " + p.ref("imHidden") + b" /Fm1 " + p.ref("fm1") + b" >> >> >>")
    p.add("c1", _stream(b"", GRAPHICS_PAGE))
    p.add("csI", b"[/Indexed /DeviceRGB 1 <FF8000 0080FF>]")
    # Separation: tint 0..1 to CMYK (0, t, t, 0) with a Type 2 function.
    p.add("csSep", b"[/Separation /Spot /DeviceCMYK << /FunctionType 2 /Domain [0 1] /C0 [0 0 0 0] /C1 [0 1 1 0] /N 1 >>]")
    # DeviceN: two inks to RGB with a PostScript calculator function.
    p.add("csN", b"[/DeviceN [/Cyan /Magenta] /DeviceRGB " + p.ref("fnN") + b"]")
    p.add("fnN", _stream(b"/FunctionType 4 /Domain [0 1 0 1] /Range [0 1 0 1 0 1]", b"{ 1 exch sub exch 1 exch sub exch 1 }"))
    p.add("icc", _stream(b"/N 3 /Alternate /DeviceRGB", icc, compress=True))
    p.add("imHidden", _image(b"/Width 1 /Height 1 /ColorSpace /DeviceGray /BitsPerComponent 8 /OC " + p.ref("l1"), b"\x00"))
    # Fm1 draws Fm2, which draws Fm1 again: the recursion guard stops it.
    p.add("fm1", _stream(b"/Type /XObject /Subtype /Form /BBox [0 0 100 100] /Matrix [1 0 0 1 400 300] /Resources << /XObject << /Fm2 " + p.ref("fm2") + b" >> >>",
                         b"0.5 g 0 0 100 100 re f /Fm2 Do"))
    p.add("fm2", _stream(b"/Type /XObject /Subtype /Form /BBox [0 0 100 100] /Matrix [0.5 0 0 0.5 25 25] /Resources << /XObject << /Fm1 " + p.ref("fm1") + b" >> >>",
                         b"1 0 0 rg 0 0 100 100 re f /Fm1 Do"))

    # ---- page 2: images
    ims = {
        "Im1": (b"/Width 8 /Height 2 /ColorSpace /DeviceGray /BitsPerComponent 1", bytes([0b10101010, 0b11110000])),
        "Im2": (b"/Width 4 /Height 1 /ColorSpace [/Indexed /DeviceRGB 3 <FF0000 00FF00 0000FF FFFFFF>] /BitsPerComponent 2", bytes([0b00011011])),
        "Im3": (b"/Width 2 /Height 1 /ColorSpace /DeviceGray /BitsPerComponent 4", bytes([0x0F])),
        "Im4": (b"/Width 2 /Height 1 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Decode [1 0 1 0 1 0]", bytes([255, 0, 0, 0, 255, 0])),
        "Im5": (b"/Width 2 /Height 1 /ColorSpace /DeviceGray /BitsPerComponent 16", bytes([0x00, 0x00, 0x80, 0x00])),
        "Im6": (b"/Width 2 /Height 1 /ColorSpace /DeviceCMYK /BitsPerComponent 8", bytes([0, 0, 0, 255, 255, 0, 0, 0])),
        "Im7": (b"/Width 8 /Height 1 /ImageMask true", bytes([0b11110000])),
        "Im8": (b"/Width 2 /Height 1 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Mask [0 0 0 0 255 255]", bytes([0, 0, 255, 0, 255, 0])),
        "Im9": (b"/Width 2 /Height 1 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Mask " + p.ref("mask9"), bytes([255, 0, 0, 0, 0, 255])),
        "Im10": (b"/Width 2 /Height 1 /ColorSpace /DeviceRGB /BitsPerComponent 8 /SMask " + p.ref("smask10"), bytes([255, 0, 0, 0, 0, 255])),
        "Im11": (b"/Width 1 /Height 1 /ColorSpace [/Lab << /WhitePoint [0.9642 1 0.8249] /Range [-128 127 -128 127] >>] /BitsPerComponent 8 /Decode [0 100 -128 127 -128 127]", bytes([255, 128, 128])),
    }
    names = b" ".join(b"/" + k.encode() + b" " + p.ref(k) for k in ims)
    p.add("pg2", b"<< /Type /Page /Parent " + p.ref("pages") + b" /Contents " + p.ref("c2") + b" /Resources << /XObject << " + names + b" >> >> >>")
    p.add("c2", _stream(b"", IMAGE_PAGE))
    for k, (d, data) in ims.items():
        p.add(k, _image(d, data))
    p.add("mask9", _image(b"/Width 2 /Height 1 /ImageMask true", bytes([0b10000000])))
    p.add("smask10", _image(b"/Width 2 /Height 1 /ColorSpace /DeviceGray /BitsPerComponent 8", bytes([0x00, 0x80])))

    # ---- page 3: shadings, patterns, soft mask, transparency group
    grid = bytes([255, 0, 0, 0, 0, 255, 0, 255, 0, 255, 255, 0])  # 2x2 samples, RGB
    p.add("pg3", b"<< /Type /Page /Parent " + p.ref("pages") + b" /Contents " + p.ref("c3") + b" /Resources << /Shading << /ShAx " + p.ref("shAx")
          + b" /ShFn " + p.ref("shFn") + b" /ShMesh " + p.ref("shMesh") + b" >> /Pattern << /PRad " + p.ref("pRad") + b" /PTile " + p.ref("pTile")
          + b" /PUncol " + p.ref("pUncol") + b" >> /ColorSpace << /CSPat [/Pattern /DeviceRGB] >> /ExtGState << /GSsoft << /Type /ExtGState /SMask << /Type /Mask /S /Luminosity /G "
          + p.ref("maskGroup") + b" >> >> >> /XObject << /FmGroup " + p.ref("fmGroup") + b" >> >> >>")
    p.add("c3", _stream(b"", PAINT_PAGE))
    # Axial: red to blue across the clip, with a stitching function.
    p.add("shAx", b"<< /ShadingType 2 /ColorSpace /DeviceRGB /Coords [72 0 272 0] /Extend [true true] /Function << /FunctionType 3 /Domain [0 1] /Bounds [0.5] /Encode [0 1 0 1] /Functions ["
          b"<< /FunctionType 2 /Domain [0 1] /C0 [1 0 0] /C1 [1 1 0] /N 1 >> << /FunctionType 2 /Domain [0 1] /C0 [1 1 0] /C1 [0 0 1] /N 1 >>] >> >>")
    p.add("pRad", b"<< /Type /Pattern /PatternType 2 /Shading << /ShadingType 3 /ColorSpace /DeviceRGB /Coords [375 690 0 375 690 60] /Extend [false true] /Function << /FunctionType 2 /Domain [0 1] /C0 [1 1 1] /C1 [0 0.4 0] /N 1 >> >> >>")
    p.add("shFn", b"<< /ShadingType 1 /ColorSpace /DeviceRGB /Domain [0 1 0 1] /Matrix [100 0 0 100 320 500] /Function " + p.ref("fnSampled") + b" >>")
    p.add("fnSampled", _stream(b"/FunctionType 0 /Domain [0 1 0 1] /Range [0 1 0 1 0 1] /Size [2 2] /BitsPerSample 8", grid))
    # One Gouraud triangle: flag, x, y, r, g, b as bytes; Decode maps 0-255.
    tri = bytes([0, 72, 150, 255, 0, 0, 0, 200, 150, 0, 255, 0, 0, 136, 250, 0, 0, 255])
    p.add("shMesh", _stream(b"/ShadingType 4 /ColorSpace /DeviceRGB /BitsPerCoordinate 8 /BitsPerComponent 8 /BitsPerFlag 8 /Decode [0 255 0 255 0 1 0 1 0 1]", tri))
    p.add("pTile", _stream(b"/Type /Pattern /PatternType 1 /PaintType 1 /TilingType 1 /BBox [0 0 20 20] /XStep 20 /YStep 20 /Resources << >>",
                           b"0 0 1 rg 0 0 10 10 re f 1 0.5 0 rg 10 10 10 10 re f"))
    p.add("pUncol", _stream(b"/Type /Pattern /PatternType 1 /PaintType 2 /TilingType 1 /BBox [0 0 20 20] /XStep 20 /YStep 20 /Resources << >>",
                            b"4 4 12 12 re f"))
    p.add("maskGroup", _stream(b"/Type /XObject /Subtype /Form /BBox [72 300 222 400] /Group << /S /Transparency /CS /DeviceGray >> /Resources << /Shading << /S " + p.ref("shMask") + b" >> >>",
                               b"/S sh"))
    p.add("shMask", b"<< /ShadingType 2 /ColorSpace /DeviceGray /Coords [72 0 222 0] /Function << /FunctionType 2 /Domain [0 1] /C0 [1] /C1 [0] /N 1 >> >>")
    p.add("fmGroup", _stream(b"/Type /XObject /Subtype /Form /BBox [300 250 500 450] /Group << /S /Transparency /CS /DeviceRGB /I true /K false >> /Resources << /ExtGState << /G1 << /ca 0.6 /BM /Screen >> >> >>",
                             b"1 0 0 rg 300 300 120 120 re f /G1 gs 0 0 1 rg 360 260 120 120 re f"))
    return p.build(write_pdf)


def chrome_graphics_pdf():
    """Chrome's output for CSS gradients, opacity, blend modes and text in
    several scripts: what real PDFs from a browser look like."""
    from playwright.sync_api import sync_playwright
    html = """<!doctype html><html lang="en"><head><style>
body{font-family:'DejaVu Sans',sans-serif;margin:40px}
.box{width:220px;height:80px;margin:10px 0}
.lin{background:linear-gradient(90deg,#b3261e,#1e5bb3)}
.rad{background:radial-gradient(circle,#ffffff,#2e7d32)}
.op{background:#1e5bb3;opacity:.5}
.blend{background:#f2b705;mix-blend-mode:multiply;margin-top:-50px;margin-left:60px}
.serif{font-family:'DejaVu Serif',serif}
</style></head><body>
<h1>Paint and text</h1>
<div class="box lin"></div><div class="box rad"></div><div class="box op"></div>
<div class="box" style="background:#1e5bb3"></div><div class="box blend"></div>
<p>Plain text in a sans serif face.</p>
<p class="serif">Text in a serif face: café, naïve, “quoted”.</p>
<p>Greek: Ωμέγα. Chinese: 中文.</p>
</body></html>"""
    with sync_playwright() as pw:
        b = pw.chromium.launch(executable_path="/usr/bin/google-chrome", args=["--no-sandbox"])
        page = b.new_page()
        page.set_content(html)
        data = page.pdf(format="A4", print_background=True)
        b.close()
    return data
