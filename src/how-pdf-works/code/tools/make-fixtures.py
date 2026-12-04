#!/usr/bin/env python3
"""Rebuild the derived test files in crates/pdf-core/tests/fixtures.

Every derived file starts from simple-2.0.pdf (the PDF Association's
"Simple PDF 2.0 file.pdf", CC BY-SA 4.0). Run from the repository root:

    python3 tools/make-fixtures.py          # rebuild
    python3 tools/make-fixtures.py --check  # verify the committed files match
    python3 tools/make-fixtures.py --force  # also rebuild the encrypted files

objstm-2.0.pdf needs qpdf on the PATH (tested with qpdf 11.9.0).
The Part VI files (tools/part6_fixtures.py) need fontTools, Pillow and,
for the Chrome file, Playwright with Chrome. The Part VII files
(tools/part7_fixtures.py) need ReportLab, pyHanko and the openssl command.
"""
import pathlib, subprocess, sys, tempfile

DIR = pathlib.Path(__file__).resolve().parent.parent / "crates/pdf-core/tests/fixtures"
SIMPLE = (DIR / "simple-2.0.pdf").read_bytes()


def replace_once(data, old, new):
    assert data.count(old) == 1, old
    return data.replace(old, new)


def startxref():
    # startxref points at byte 4000, which is inside a stream, not at "xref".
    return replace_once(SIMPLE, b"startxref\r\n4851", b"startxref\r\n4000")


def shifted():
    # An "editor" inserts a 29-byte comment line before object 4 and fixes
    # startxref, but not the offsets in the table.
    line = b"% an editor added this line\r\n"
    assert len(line) == 29
    data = replace_once(SIMPLE, b"\r\n4 0 obj", b"\r\n" + line + b"4 0 obj")
    return replace_once(data, b"startxref\r\n4851", b"startxref\r\n4880")


def truncated():
    # Cut just after object 9's endobj, before the table and trailer.
    return SIMPLE[:4751]


def objstm():
    with tempfile.TemporaryDirectory() as tmp:
        out = pathlib.Path(tmp) / "o.pdf"
        subprocess.run(["qpdf", "--object-streams=generate", "--deterministic-id",
                        str(DIR / "simple-2.0.pdf"), str(out)], check=True)
        return out.read_bytes()


def objstm_startxref():
    # The same damage as damaged-startxref.pdf, in a file whose objects
    # mostly live in an object stream and whose trailer is an xref stream.
    import re
    data = objstm()
    out, n = re.subn(rb"startxref\n\d+", b"startxref\n3000", data, count=1)
    assert n == 1, "startxref not found in objstm()"
    return out


def objstm_truncated():
    # Cut just before the xref stream (object 11), so there is no trailer
    # of any kind and the catalog is inside an object stream.
    data = objstm()
    return data[:data.index(b"11 0 obj")]


# ---------------------------------------------------------------- filters.pdf
# One stream per filter, all holding the same PAYLOAD. The encoders below are
# written for this script; qpdf decodes every stream as a second opinion.

PAYLOAD = (b"How PDF Works: filters test. " * 40) + bytes(range(256)) * 4 + b"\x00" * 312  # 2,496 = 52 x 48 bytes


def big_payload():
    # 40,000 bytes from a 16-letter alphabet, pseudo-random (xorshift32
    # seeded with 1), so LZW fills its table and has to clear it.
    x, out = 1, bytearray()
    for _ in range(40000):
        x ^= (x << 13) & 0xFFFFFFFF
        x ^= x >> 17
        x ^= (x << 5) & 0xFFFFFFFF
        out.append(ord("a") + (x & 15))
    return bytes(out)


def enc_hex(data):
    h = data.hex().upper()
    return "\n".join(h[i:i + 64] for i in range(0, len(h), 64)).encode() + b">"


def enc_a85(data):
    import base64
    return base64.a85encode(data, wrapcol=64) + b"~>"


def enc_rl(data):
    out, i = bytearray(), 0
    while i < len(data):
        run = 1
        while i + run < len(data) and run < 128 and data[i + run] == data[i]:
            run += 1
        if run >= 2:
            out += bytes([257 - run, data[i]])
            i += run
        else:
            j = i
            while j < len(data) and j - i < 128 and not (j + 1 < len(data) and data[j + 1] == data[j]):
                j += 1
            j = max(j, i + 1)
            out += bytes([j - i - 1]) + data[i:j]
            i = j
    return bytes(out + b"\x80")


def enc_lzw(data, early):
    # The decoder adds a table entry one code later than the encoder does,
    # so after the encoder has emitted k codes the decoder's table holds
    # nxt - 1 entries. The width must change when the decoder's does.
    table = {bytes([i]): i for i in range(256)}
    nxt, width, bits, nbits = 258, 9, 0, 0
    out = bytearray()

    def put(code):
        nonlocal bits, nbits
        bits = (bits << width) | code
        nbits += width
        while nbits >= 8:
            nbits -= 8
            out.append((bits >> nbits) & 0xFF)

    put(256)
    w = b""
    for b in data:
        wc = w + bytes([b])
        if wc in table:
            w = wc
            continue
        put(table[w])
        table[wc] = nxt
        nxt += 1
        if nxt - 1 + early >= (1 << width) and width < 12:
            width += 1
        if nxt >= 4094:
            put(256)
            table = {bytes([i]): i for i in range(256)}
            nxt, width = 258, 9
        w = bytes([b])
    if w:
        put(table[w])
        if nxt + early >= (1 << width) and width < 12:
            width += 1
    put(257)
    if nbits:
        out.append((bits << (8 - nbits)) & 0xFF)
    return bytes(out)


def enc_tiff(data, colors, columns):
    row = colors * columns
    out = bytearray(data)
    for r in range(0, len(data), row):
        for i in range(r + row - 1, r + colors - 1, -1):
            if i < len(data):
                out[i] = (data[i] - data[i - colors]) & 0xFF
    return bytes(out)


def enc_png(data, columns):
    out, prev = bytearray(), bytes(columns)
    for n, r in enumerate(range(0, len(data), columns)):
        row = data[r:r + columns].ljust(columns, b"\0")
        tag = n % 5
        enc = bytearray([tag])
        for i in range(columns):
            a = row[i - 1] if i else 0
            b = prev[i]
            c = prev[i - 1] if i else 0
            if tag == 0:
                pred = 0
            elif tag == 1:
                pred = a
            elif tag == 2:
                pred = b
            elif tag == 3:
                pred = (a + b) // 2
            else:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pred = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
            enc.append((row[i] - pred) & 0xFF)
        out += enc
        prev = row
    return bytes(out)


def filter_streams():
    import zlib
    z = lambda d: zlib.compress(d, 9)
    return [
        (b"/Filter /ASCIIHexDecode", enc_hex(PAYLOAD)),
        (b"/Filter /ASCII85Decode", enc_a85(PAYLOAD)),
        (b"/Filter /LZWDecode", enc_lzw(PAYLOAD, 1)),
        (b"/Filter /LZWDecode /DecodeParms << /EarlyChange 0 >>", enc_lzw(PAYLOAD, 0)),
        (b"/Filter /RunLengthDecode", enc_rl(PAYLOAD)),
        (b"/Filter /FlateDecode /DecodeParms << /Predictor 2 /Colors 3 /Columns 16 >>", z(enc_tiff(PAYLOAD, 3, 16))),
        (b"/Filter /FlateDecode /DecodeParms << /Predictor 15 /Columns 24 >>", z(enc_png(PAYLOAD, 24))),
        (b"/Filter [/ASCII85Decode /FlateDecode]", enc_a85(z(PAYLOAD))),
        (b"/Filter [/ASCIIHexDecode /LZWDecode] /DecodeParms [null << /EarlyChange 1 >>]", enc_hex(enc_lzw(PAYLOAD, 1))),
        # The last stream holds big_payload(), not PAYLOAD.
        (b"/Filter /LZWDecode", enc_lzw(big_payload(), 1)),
    ]


def filters_pdf():
    objs = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [] /Count 0 >>"]
    for dict_extra, data in filter_streams():
        objs.append(b"<< /Length %d %s >>\nstream\n" % (len(data), dict_extra) + data + b"\nendstream")
    out = bytearray(b"%PDF-2.0\n%\xe2\xe3\xcf\xd3\n")
    offsets = []
    for n, body in enumerate(objs, 1):
        offsets.append(len(out))
        out += b"%d 0 obj\n" % n + body + b"\nendobj\n"
    xref = len(out)
    out += b"xref\n0 %d\n0000000000 65535 f\r\n" % (len(objs) + 1)
    for o in offsets:
        out += b"%010d 00000 n\r\n" % o
    out += b"trailer\n<< /Size %d /Root 1 0 R /ID [<00112233445566778899AABBCCDDEEFF> <00112233445566778899AABBCCDDEEFF>] >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, xref)
    data = bytes(out)
    # Second opinion: qpdf must decode every stream to PAYLOAD.
    with tempfile.TemporaryDirectory() as tmp:
        path = pathlib.Path(tmp) / "f.pdf"
        path.write_bytes(data)
        for n in range(3, len(objs) + 1):
            got = subprocess.run(["qpdf", f"--show-object={n}", "--filtered-stream-data", str(path)],
                                 check=True, capture_output=True).stdout
            want = big_payload() if n == len(objs) else PAYLOAD
            assert got == want, f"qpdf decodes object {n} differently"
    return data


# ---------------------------------------------------------------- images
# Chapter 10's codec files: a JPEG 2000 image and a CCITT Group 4 image,
# drawn by Pillow and wrapped by img2pdf (tested with Pillow 13.0.0 and
# img2pdf 0.6.3). Both are needed only to rebuild these two files.


def test_picture(mode):
    from PIL import Image, ImageDraw
    img = Image.new(mode, (64, 48), "white")
    d = ImageDraw.Draw(img)
    d.rectangle([4, 4, 59, 43], outline="black", width=3)
    d.line([4, 4, 59, 43], fill="black", width=3)
    if mode == "RGB":
        d.ellipse([20, 12, 44, 36], fill=(179, 38, 30))
    return img


def wrap_with_img2pdf(img, **save):
    import io
    import img2pdf
    buf = io.BytesIO()
    img.save(buf, **save)
    return img2pdf.convert(buf.getvalue(), nodate=True, engine=img2pdf.Engine.internal)


def jpx_pdf():
    return wrap_with_img2pdf(test_picture("RGB"), format="JPEG2000", irreversible=False)


def ccitt_pdf():
    return wrap_with_img2pdf(test_picture("1"), format="TIFF", compression="group4")


def ccitt_black_is_0_pdf():
    # The same fax data with /BlackIs1 false, so the picture comes out
    # inverted; qpdf rebuilds the cross-reference table after the edit.
    data = replace_once(ccitt_pdf(), b"/BlackIs1 true", b"/BlackIs1 false")
    with tempfile.TemporaryDirectory() as tmp:
        src, out = pathlib.Path(tmp) / "in.pdf", pathlib.Path(tmp) / "out.pdf"
        src.write_bytes(data)
        r = subprocess.run(["qpdf", "--static-id", str(src), str(out)], capture_output=True)
        assert r.returncode in (0, 3), "qpdf failed"
        return out.read_bytes()


# ---------------------------------------------------------------- encryption
# Chapter 11: the simple file encrypted by qpdf in each revision of the
# standard security handler. User password "user", owner password "owner".
# qpdf picks random salts and keys for revisions 5 and 6, so these files are
# not byte-for-byte reproducible; --check only confirms that qpdf still
# decrypts the committed copies with both passwords.

ENCRYPTED = {
    "enc-r2-rc4-40.pdf": ["--allow-weak-crypto", "--encrypt", "--user-password=user", "--owner-password=owner", "--bits=40", "--"],
    "enc-r3-rc4-128.pdf": ["--allow-weak-crypto", "--encrypt", "--user-password=user", "--owner-password=owner", "--bits=128", "--use-aes=n", "--"],
    "enc-r4-aes-128.pdf": ["--encrypt", "--user-password=user", "--owner-password=owner", "--bits=128", "--use-aes=y", "--"],
    "enc-r4-aes-128-clear-metadata.pdf": ["--encrypt", "--user-password=user", "--owner-password=owner", "--bits=128", "--use-aes=y", "--cleartext-metadata", "--"],
    "enc-r5-aes-256.pdf": ["--allow-weak-crypto", "--encrypt", "--user-password=user", "--owner-password=owner", "--bits=256", "--force-R5", "--"],
    "enc-r6-aes-256.pdf": ["--encrypt", "--user-password=user", "--owner-password=owner", "--bits=256", "--"],
    "enc-r6-no-user-password.pdf": ["--encrypt", "--owner-password=owner", "--bits=256", "--"],
    "enc-r6-restricted.pdf": ["--encrypt", "--user-password=user", "--owner-password=owner", "--bits=256", "--print=none", "--modify=none", "--extract=n", "--"],
    "enc-r6-objstm.pdf": ["--object-streams=generate", "--encrypt", "--user-password=user", "--owner-password=owner", "--bits=256", "--"],
}


# These two start from the UTF-8 annotation example, which has strings.
ENCRYPTED["enc-r3-annotation.pdf"] = ENCRYPTED["enc-r3-rc4-128.pdf"]
ENCRYPTED["enc-r6-annotation.pdf"] = ENCRYPTED["enc-r6-aes-256.pdf"]


def encrypted(name):
    source = "utf8-annotation-2.0.pdf" if "annotation" in name else "simple-2.0.pdf"

    def make():
        with tempfile.TemporaryDirectory() as tmp:
            out = pathlib.Path(tmp) / "out.pdf"
            subprocess.run(["qpdf", "--static-id", "--static-aes-iv", str(DIR / source), str(out)] + ENCRYPTED[name],
                           check=True, capture_output=True)
            return out.read_bytes()
    return make


def check_encrypted(name):
    path = DIR / name
    for pw in (["--password=owner"] if "no-user" in name else ["--password=user", "--password=owner"]):
        r = subprocess.run(["qpdf", "--check", pw, str(path)], capture_output=True)
        if r.returncode != 0:
            return False
    return True


# ---------------------------------------------------------------- document level
# Chapters 12 to 16: a nine-page file written object by object, so that each
# feature is exactly where the tests expect it. qpdf --check must accept it.


def write_pdf(objects, root=1, info=None):
    """objects: list of bytes bodies for objects 1..n (a body ending in a
    stream must include it). Returns a complete file with a table."""
    import zlib  # noqa: F401  (kept for callers)
    out = bytearray(b"%PDF-2.0\n%\xe2\xe3\xcf\xd3\n")
    offsets = []
    for n, body in enumerate(objects, 1):
        offsets.append(len(out))
        out += b"%d 0 obj\n" % n + body + b"\nendobj\n"
    xref = len(out)
    out += b"xref\n0 %d\n0000000000 65535 f\r\n" % (len(objects) + 1)
    for o in offsets:
        out += b"%010d 00000 n\r\n" % o
    trailer = b"/Size %d /Root %d 0 R /ID [<00112233445566778899AABBCCDDEEFF> <00112233445566778899AABBCCDDEEFF>]" % (len(objects) + 1, root)
    if info:
        trailer += b" /Info %d 0 R" % info
    out += b"trailer\n<< " + trailer + b" >>\nstartxref\n%d\n%%%%EOF\n" % xref
    return bytes(out)


def stream(dict_body, data):
    return b"<< " + dict_body + b" /Length %d >>\nstream\n" % len(data) + data + b"\nendstream"


def utf16(text):
    return b"<FEFF" + text.encode("utf-16-be").hex().upper().encode() + b">"


def doc_features_pdf():
    import zlib
    # Object numbers, fixed so the tests can name them.
    CATALOG, ROOT, NODE_A, NODE_B, NODE_C, FONT, INFO = 1, 2, 3, 4, 5, 6, 7
    PAGE = {n: 7 + n for n in range(1, 10)}            # pages 1..9 are objects 8..16
    CONTENT = {n: 16 + n for n in range(1, 10)}        # contents are objects 17..25
    (OUTLINES, O_FRONT, O_PREFACE, O_CH1, O_APPX, O_APPX_A, O_WEB,
     DESTS_ROOT, DESTS_KID1, DESTS_KID2, LABELS, OCG_DRAFT, OCG_NOTES,
     EMBED_SPEC, EMBED_FILE, STRUCT_ROOT, SE_DOC, SE_H, SE_P, SE_FIG, PARENT_TREE, METADATA) = range(26, 48)
    o = {}
    o[CATALOG] = (b"<< /Type /Catalog /Pages 2 0 R /Outlines %d 0 R /PageLabels %d 0 R"
                  b" /Names << /Dests %d 0 R /EmbeddedFiles << /Names [(notes.txt) %d 0 R] >> >>"
                  b" /Dests << /appendix [%d 0 R /Fit] >>"
                  b" /OCProperties << /OCGs [%d 0 R %d 0 R] /D << /BaseState /OFF /ON [%d 0 R] /Locked [%d 0 R] /Order [%d 0 R %d 0 R] >> >>"
                  b" /StructTreeRoot %d 0 R /MarkInfo << /Marked true >> /Lang (en-US) /Metadata %d 0 R >>") % (
        OUTLINES, LABELS, DESTS_ROOT, EMBED_SPEC, PAGE[9], OCG_DRAFT, OCG_NOTES, OCG_NOTES, OCG_DRAFT, OCG_DRAFT, OCG_NOTES, STRUCT_ROOT, METADATA)
    # The tree: ROOT -> [NODE_A (pages 1-4), page 5, NODE_B -> [NODE_C (pages 6-7), page 8, page 9]]
    o[ROOT] = (b"<< /Type /Pages /Kids [%d 0 R %d 0 R %d 0 R] /Count 9"
               b" /MediaBox [0 0 612 792] /Resources << /Font << /F1 %d 0 R >> >> >>") % (NODE_A, PAGE[5], NODE_B, FONT)
    o[NODE_A] = b"<< /Type /Pages /Parent 2 0 R /Kids [%s] /Count 4 /MediaBox [0 0 595 842] /Rotate 90 >>" % b" ".join(b"%d 0 R" % PAGE[n] for n in range(1, 5))
    o[NODE_B] = b"<< /Type /Pages /Parent 2 0 R /Kids [%d 0 R %d 0 R %d 0 R] /Count 4 /CropBox [36 36 576 756] >>" % (NODE_C, PAGE[8], PAGE[9])
    o[NODE_C] = b"<< /Type /Pages /Parent %d 0 R /Kids [%d 0 R %d 0 R] /Count 2 >>" % (NODE_B, PAGE[6], PAGE[7])
    o[FONT] = b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"
    o[INFO] = (b"<< /Title (R\xe9sum\xe9 of a test file \x92) /Author " + utf16("Zoë – Author") +
               b" /CreationDate (D:20261202130700-08'00) /ModDate (D:20261202131500-08'00') /Producer (make-fixtures.py) >>")
    parent = {1: NODE_A, 2: NODE_A, 3: NODE_A, 4: NODE_A, 5: ROOT, 6: NODE_C, 7: NODE_C, 8: NODE_B, 9: NODE_B}
    for n in range(1, 10):
        extra = b""
        if n == 5:
            extra = b" /MediaBox [0 0 300 300] /CropBox [-50 -50 200 400]"   # crop box sticks out: clipped
        if n == 9:
            extra = b" /Rotate -90"
        if n == 1:
            extra = b" /StructParents 0"
        o[PAGE[n]] = b"<< /Type /Page /Parent %d 0 R /Contents %d 0 R%s >>" % (parent[n], CONTENT[n], extra)
        if n == 1:
            body = (b"/H1 << /MCID 0 >> BDC BT /F1 24 Tf 72 700 Td (Page 1) Tj ET EMC\n"
                    b"/P << /MCID 1 >> BDC BT /F1 12 Tf 72 660 Td (A paragraph.) Tj ET EMC\n"
                    b"/Figure << /MCID 2 >> BDC 72 500 100 100 re f EMC")
        else:
            body = b"BT /F1 24 Tf 72 700 Td (Page %d) Tj ET" % n
        o[CONTENT[n]] = stream(b"", body)
    # Outline: Front matter (open) > Preface; Chapter 1; Appendix (closed) > Appendix A; Web site.
    o[OUTLINES] = b"<< /Type /Outlines /First %d 0 R /Last %d 0 R /Count 5 >>" % (O_FRONT, O_WEB)
    o[O_FRONT] = b"<< /Title (Front matter) /Parent %d 0 R /Next %d 0 R /First %d 0 R /Last %d 0 R /Count 1 /Dest (chap1) >>" % (OUTLINES, O_CH1, O_PREFACE, O_PREFACE)
    o[O_PREFACE] = b"<< /Title (Pr\xe9face) /Parent %d 0 R /Dest [%d 0 R /XYZ null null 0] >>" % (O_FRONT, PAGE[2])
    o[O_CH1] = (b"<< /Title " + utf16("Chapter 1 – Start \U0001F308") +
                b" /Parent %d 0 R /Prev %d 0 R /Next %d 0 R /A << /S /GoTo /D (chap2) >> >>") % (OUTLINES, O_FRONT, O_APPX)
    o[O_APPX] = b"<< /Title (Appendix) /Parent %d 0 R /Prev %d 0 R /Next %d 0 R /First %d 0 R /Last %d 0 R /Count -1 /Dest /appendix >>" % (OUTLINES, O_CH1, O_WEB, O_APPX_A, O_APPX_A)
    o[O_APPX_A] = b"<< /Title (Appendix A) /Parent %d 0 R /Dest (chap3) >>" % O_APPX
    o[O_WEB] = b"<< /Title (Web site) /Parent %d 0 R /Prev %d 0 R /A << /S /URI /URI (https://pdfa.org/) >> >>" % (OUTLINES, O_APPX)
    # Named destinations: a name tree with two leaves.
    o[DESTS_ROOT] = b"<< /Kids [%d 0 R %d 0 R] >>" % (DESTS_KID1, DESTS_KID2)
    o[DESTS_KID1] = b"<< /Limits [(chap1) (chap2)] /Names [(chap1) [%d 0 R /Fit] (chap2) << /D [%d 0 R /XYZ 0 792 null] >>] >>" % (PAGE[1], PAGE[5])
    o[DESTS_KID2] = b"<< /Limits [(chap3) (chap3)] /Names [(chap3) [%d 0 R /FitH 500]] >>" % PAGE[8]
    # Page labels: i, ii, iii, iv, 1, 2, 3, A-8, A-9 (the example in ISO 32000, 12.4.2).
    o[LABELS] = b"<< /Nums [0 << /S /r >> 4 << /S /D >> 7 << /S /D /P (A-) /St 8 >>] >>"
    o[OCG_DRAFT] = b"<< /Type /OCG /Name (Draft watermark) >>"
    o[OCG_NOTES] = b"<< /Type /OCG /Name " + utf16("Notes – reviewer") + b" >>"
    note = b"Notes for the How PDF Works test file.\n" * 20
    o[EMBED_SPEC] = (b"<< /Type /Filespec /F (notes.txt) /UF " + utf16("notes – ü.txt") +
                     b" /Desc (Reviewer notes) /EF << /F %d 0 R /UF %d 0 R >> >>") % (EMBED_FILE, EMBED_FILE)
    o[EMBED_FILE] = stream(b"/Type /EmbeddedFile /Subtype /text#2Fplain /Filter /FlateDecode /Params << /Size %d /ModDate (D:20261201090000Z) >>" % len(note),
                           zlib.compress(note, 9))
    # Structure: Document > [Heading (role-mapped to H1), P, Figure with /Alt].
    o[STRUCT_ROOT] = b"<< /Type /StructTreeRoot /K %d 0 R /ParentTree %d 0 R /ParentTreeNextKey 1 /RoleMap << /Heading /H1 >> >>" % (SE_DOC, PARENT_TREE)
    o[SE_DOC] = b"<< /Type /StructElem /S /Document /P %d 0 R /K [%d 0 R %d 0 R %d 0 R] >>" % (STRUCT_ROOT, SE_H, SE_P, SE_FIG)
    o[SE_H] = b"<< /Type /StructElem /S /Heading /P %d 0 R /Pg %d 0 R /K 0 >>" % (SE_DOC, PAGE[1])
    o[SE_P] = b"<< /Type /StructElem /S /P /P %d 0 R /Pg %d 0 R /K [1] >>" % (SE_DOC, PAGE[1])
    o[SE_FIG] = b"<< /Type /StructElem /S /Figure /P %d 0 R /Pg %d 0 R /K << /Type /MCR /MCID 2 >> /Alt (A black square) >>" % (SE_DOC, PAGE[1])
    o[PARENT_TREE] = b"<< /Nums [0 [%d 0 R %d 0 R %d 0 R]] >>" % (SE_H, SE_P, SE_FIG)
    xmp = ("<?xpacket begin=\"﻿\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n"
           "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n"
           "<rdf:Description rdf:about=\"\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\""
           " xmlns:pdf=\"http://ns.adobe.com/pdf/1.3/\" xmp:CreateDate=\"2026-12-02T13:07:00-08:00\" xmp:ModifyDate=\"2026-12-02T13:15:00-08:00\""
           " pdf:Producer=\"make-fixtures.py\">\n"
           "<dc:title><rdf:Alt><rdf:li xml:lang=\"x-default\">Résumé of a test file ™</rdf:li></rdf:Alt></dc:title>\n"
           "<dc:creator><rdf:Seq><rdf:li>Zoë – Author</rdf:li></rdf:Seq></dc:creator>\n"
           "</rdf:Description></rdf:RDF></x:xmpmeta>\n<?xpacket end=\"r\"?>").encode("utf-8")
    o[METADATA] = stream(b"/Type /Metadata /Subtype /XML", xmp)
    data = write_pdf([o[n] for n in range(1, METADATA + 1)], info=INFO)
    with tempfile.TemporaryDirectory() as tmp:
        path = pathlib.Path(tmp) / "f.pdf"
        path.write_bytes(data)
        r = subprocess.run(["qpdf", "--check", str(path)], capture_output=True, text=True)
        assert r.returncode == 0, r.stdout + r.stderr
    return data


def doc_damaged_pdf():
    # A page tree that lists a node twice and gives a wrong /Count, and an
    # outline whose /Next points back to its first item.
    o = [
        b"<< /Type /Catalog /Pages 2 0 R /Outlines 6 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R 4 0 R 3 0 R 2 0 R] /Count 7 /MediaBox [0 0 200 200] >>",
        b"<< /Type /Page /Parent 2 0 R >>",
        b"<< /Type /Page /Parent 2 0 R /Rotate 45 >>",
        b"<< >>",
        b"<< /Type /Outlines /First 7 0 R /Count 2 >>",
        b"<< /Title (One) /Parent 6 0 R /Next 8 0 R >>",
        b"<< /Title (Two) /Parent 6 0 R /Next 7 0 R >>",
    ]
    return write_pdf(o)


def chrome_tagged_pdf():
    # Headless Chrome, through Playwright, writes tagged PDF with an outline.
    from playwright.sync_api import sync_playwright
    html = """<!doctype html><html lang="en"><head><title>Tagged test</title></head><body>
<h1>How PDF Works</h1><p>A tagged PDF made by Chrome for Chapter 15.</p>
<h2>A list</h2><ul><li>First item</li><li>Second item</li></ul>
<h2>A table</h2><table><tr><th>Filter</th><th>Bytes</th></tr><tr><td>Flate</td><td>308</td></tr></table>
<h2>A figure</h2><img alt="A red square" width="40" height="40" src="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='40' height='40'%3E%3Crect width='40' height='40' fill='%23b3261e'/%3E%3C/svg%3E">
<p>A <a href="https://pdfa.org/">link to the PDF Association</a>.</p>
<h2 style="break-before:page">Second page</h2><p>More text.</p></body></html>"""
    with sync_playwright() as p:
        b = p.chromium.launch(args=["--no-sandbox"])
        page = b.new_page()
        page.set_content(html)
        data = page.pdf(tagged=True, outline=True, format="A4")
        b.close()
    return data


FILES = {
    "damaged-startxref.pdf": startxref,
    "damaged-shifted.pdf": shifted,
    "damaged-truncated.pdf": truncated,
    "objstm-2.0.pdf": objstm,
    "damaged-objstm-startxref.pdf": objstm_startxref,
    "damaged-objstm-truncated.pdf": objstm_truncated,
    "filters.pdf": filters_pdf,
    "image-jpx.pdf": jpx_pdf,
    "image-ccitt.pdf": ccitt_pdf,
    "image-ccitt-black-is-0.pdf": ccitt_black_is_0_pdf,
    "doc-features.pdf": doc_features_pdf,
    "doc-damaged.pdf": doc_damaged_pdf,
}

for _name in ENCRYPTED:
    FILES[_name] = encrypted(_name)

import part6_fixtures as p6  # noqa: E402

FILES["text-fonts.pdf"] = lambda: p6.text_fonts_pdf(write_pdf)
FILES["graphics.pdf"] = lambda: p6.graphics_pdf(write_pdf)

import part7_fixtures as p7  # noqa: E402

FILES["annots-actions.pdf"] = lambda: p7.annots_actions_pdf(write_pdf)
FILES["form.pdf"] = lambda: p7.form_pdf(write_pdf)
FILES["form-reportlab.pdf"] = p7.form_reportlab_pdf

import part8_fixtures as p8  # noqa: E402

FILES["conform.pdf"] = lambda: p8.conform_pdf(write_pdf)
FILES["conform-broken.pdf"] = lambda: p8.conform_broken_pdf(write_pdf)

import render_fixtures as rf  # noqa: E402

FILES["geometry-paths.pdf"] = lambda: rf.geometry_paths_pdf(write_pdf)
FILES["color-images.pdf"] = lambda: rf.color_images_pdf(write_pdf)

# Signing uses fresh keys and the current time, so the signed files are
# made together, once, and kept like the encrypted ones.
_SIGNED = {}


def _signed(name):
    if not _SIGNED:
        _SIGNED.update(p7.signed_files(write_pdf))
    return _SIGNED[name]


SIGNED = ["signed-rsa.pdf", "signed-ec.pdf", "signed-certified.pdf", "signed-then-updated.pdf", "signed-tampered.pdf", "signing-ca.pem"]
for _name in SIGNED:
    FILES[_name] = (lambda n=_name: _signed(n))

# Chrome's output changes from version to version, so like the encrypted
# files it is kept unless rebuilt with --force.
KEPT = set(ENCRYPTED) | set(SIGNED) | {"chrome-tagged.pdf", "chrome-graphics.pdf"}
FILES["chrome-tagged.pdf"] = chrome_tagged_pdf
FILES["chrome-graphics.pdf"] = p6.chrome_graphics_pdf

if __name__ == "__main__":
    check = "--check" in sys.argv
    force = "--force" in sys.argv
    ok = True
    for name, make in FILES.items():
        path = DIR / name
        if name in KEPT and path.exists():
            if check:
                if name in ENCRYPTED:
                    same = check_encrypted(name)
                    print(f"{'ok  ' if same else 'FAIL'} {name} (qpdf decrypts it)")
                    ok &= same
                else:
                    print(f"kept {name}")
                continue
            if not force:
                # Rebuilding would change their keys or bytes; the tests know the old ones.
                print(f"keep {name} (use --force to rebuild)")
                continue
        try:
            data = make()
        except ImportError as e:
            print(f"skip {name}: {e}")
            continue
        if check:
            same = path.exists() and path.read_bytes() == data
            print(f"{'ok  ' if same else 'DIFF'} {name}")
            ok &= same
        else:
            path.write_bytes(data)
            print(f"wrote {name} ({len(data)} bytes)")
    sys.exit(0 if ok else 1)
