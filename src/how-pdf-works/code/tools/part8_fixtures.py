"""Part VIII fixtures (Chapter 26). Imported by make-fixtures.py.

conform.pdf is written to meet every PDF/A-4 and PDF/UA-2 rule that
pdf-core's conformance module checks: PDF 2.0 header and binary comment,
/ID, no Info dictionary, XMP with dc:title and both identification
schemas, an sRGB output intent, an embedded subset of DejaVu Sans with a
ToUnicode CMap, a structure tree (Document, H1, P, Figure with /Alt, Link),
every piece of content tagged or marked as an artifact, /Lang,
/DisplayDocTitle and /Tabs /S.

conform-broken.pdf is the same page with deliberate faults, one or more
per rule, so the tests can list exactly which rules must fail. Neither file
has been checked with veraPDF, which could not be run where these were
made; see Chapter 26.
"""
from part6_fixtures import Pdf, _dejavu_subset, _stream


def _icc():
    from PIL import ImageCms
    icc = bytearray(ImageCms.ImageCmsProfile(ImageCms.createProfile("sRGB")).tobytes())
    icc[24:36] = bytes([0x07, 0xEA, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0])
    icc[84:100] = bytes(16)
    return bytes(icc)


def _xmp(title, pdfa, pdfua):
    """An XMP packet. pdfa and pdfua are dicts of identification fields."""
    desc = []
    if title:
        desc.append('  <rdf:Description rdf:about="" xmlns:dc="http://purl.org/dc/elements/1.1/">\n'
                    f'   <dc:title><rdf:Alt><rdf:li xml:lang="x-default">{title}</rdf:li></rdf:Alt></dc:title>\n  </rdf:Description>')
    if pdfa:
        fields = "".join(f"\n   <pdfaid:{k}>{v}</pdfaid:{k}>" for k, v in pdfa.items())
        desc.append(f'  <rdf:Description rdf:about="" xmlns:pdfaid="http://www.aiim.org/pdfa/ns/id/">{fields}\n  </rdf:Description>')
    if pdfua:
        fields = "".join(f"\n   <pdfuaid:{k}>{v}</pdfuaid:{k}>" for k, v in pdfua.items())
        desc.append(f'  <rdf:Description rdf:about="" xmlns:pdfuaid="http://www.aiim.org/pdfua/ns/id/">{fields}\n  </rdf:Description>')
    body = "\n".join(desc)
    return ('<?xpacket begin="﻿" id="W5M0MpCehiHzreSzNTczkc9d"?>\n'
            '<x:xmpmeta xmlns:x="adobe:ns:meta/">\n <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">\n'
            f'{body}\n </rdf:RDF>\n</x:xmpmeta>\n<?xpacket end="w"?>').encode("utf-8")


def _conform(write_pdf, broken):
    title = "PDF/A-4 and PDF/UA-2 test file"
    words = ["Conformance", "A blue square, tagged as a figure.", "Visit the PDF Association", "Untagged Helvetica"]
    font_bytes, gids, widths = _dejavu_subset("".join(sorted(set("".join(words[:3])))))
    hexs = lambda s: b"<" + b"".join(gids[c].to_bytes(2, "big") for c in s).hex().upper().encode() + b">"
    p = Pdf()

    catalog = (b"<< /Type /Catalog /Pages " + p.ref("pages") + b" /Metadata " + p.ref("xmp") + b" /StructTreeRoot " + p.ref("str")
               + b" /MarkInfo << /Marked true >> /OutputIntents [" + p.ref("oi") + b"]")
    if broken:
        catalog += b" /ViewerPreferences << /DisplayDocTitle false >> /AcroForm << /Fields [] /NeedAppearances true >>"
    else:
        catalog += b" /Lang (en-US) /ViewerPreferences << /DisplayDocTitle true >>"
    p.add("catalog", catalog + b" >>")
    p.add("pages", b"<< /Type /Pages /Kids [" + p.ref("page") + b"] /Count 1 >>")
    xobjects = b" /XObject << /Im1 " + p.ref("img") + b" >>" if broken else b""
    fonts = b"/F1 " + p.ref("f1") + (b" /F2 " + p.ref("f2") if broken else b"")
    p.add("page", b"<< /Type /Page /Parent " + p.ref("pages") + b" /MediaBox [0 0 595 842] /Contents " + p.ref("content")
          + b" /Resources << /Font << " + fonts + b" >>" + xobjects + b" >> /Annots [" + p.ref("link") + b"] /StructParents 0"
          + (b"" if broken else b" /Tabs /S") + b" >>")

    content = (b"/Artifact << /Type /Pagination >> BDC q 0.9 0.9 0.9 rg 0 802 595 40 re f Q EMC\n"
               b"/H1 << /MCID 0 >> BDC BT /F1 24 Tf 72 740 Td " + hexs(words[0]) + b" Tj ET EMC\n"
               b"/P << /MCID 1 >> BDC BT /F1 12 Tf 72 700 Td " + hexs(words[1]) + b" Tj ET EMC\n"
               b"/Figure << /MCID 2 >> BDC q 0 0 1 rg 72 540 120 120 re f Q EMC\n"
               b"/Link << /MCID 3 >> BDC BT /F1 12 Tf 72 500 Td " + hexs(words[2]) + b" Tj ET EMC\n")
    if broken:
        # Untagged text in a font that is not embedded, and an image that
        # asks to be interpolated.
        content += b"BT /F2 12 Tf 72 460 Td (" + words[3].encode() + b") Tj ET\nq 20 0 0 20 300 540 cm /Im1 Do Q\n"
    p.add("content", _stream(b"", content, compress=True))

    w = b" ".join(b"%d [%d]" % (g, widths[g]) for g in sorted(set(gids.values())))
    p.add("f1", b"<< /Type /Font /Subtype /Type0 /BaseFont /ABCDEF+DejaVuSans /Encoding /Identity-H /DescendantFonts [" + p.ref("cid") + b"] /ToUnicode " + p.ref("tu") + b" >>")
    p.add("cid", b"<< /Type /Font /Subtype /CIDFontType2 /BaseFont /ABCDEF+DejaVuSans /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor "
          + p.ref("fd") + b" /DW 1000 /W [" + w + b"] /CIDToGIDMap /Identity >>")
    p.add("fd", b"<< /Type /FontDescriptor /FontName /ABCDEF+DejaVuSans /Flags 32 /FontBBox [-1021 -463 1793 1232] /ItalicAngle 0 /Ascent 928 /Descent -236 /CapHeight 729 /StemV 80 /FontFile2 " + p.ref("ff") + b" >>")
    p.add("ff", _stream(b"/Length1 %d" % len(font_bytes), font_bytes, compress=True))
    bf = b"\n".join(b"<%04X> <%s>" % (g, c.encode("utf-16-be").hex().upper().encode()) for c, g in sorted(gids.items(), key=lambda kv: kv[1]))
    p.add("tu", _stream(b"", b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n/CMapName /F1-UCS def /CMapType 2 def\n1 begincodespacerange <0000> <FFFF> endcodespacerange\n"
                        + b"%d beginbfchar\n" % len(gids) + bf + b"\nendbfchar\nendcmap CMapName currentdict /CMap defineresource pop end end"))
    if broken:
        p.add("f2", b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>")
        p.add("img", _stream(b"/Type /XObject /Subtype /Image /Width 2 /Height 2 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Interpolate true",
                             bytes([255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 0])))

    # The link: in a Link structure element in the good file, nowhere in
    # the broken one, where it also has no flags and launches a program.
    if broken:
        p.add("link", b"<< /Type /Annot /Subtype /Link /Rect [72 495 260 512] /Border [0 0 0] /A << /S /Launch /F (calc.exe) >> >>")
    else:
        p.add("link", b"<< /Type /Annot /Subtype /Link /Rect [72 495 260 512] /Border [0 0 0] /F 4 /StructParent 1 /Contents (Link to pdfa.org)"
              b" /A << /S /URI /URI (https://pdfa.org/) >> >>")

    # Structure: Document > H1, P, Figure, Link.
    kids = ["se_h1", "se_p", "se_fig", "se_link"]
    p.add("str", b"<< /Type /StructTreeRoot /K " + p.ref("se_doc") + b" /ParentTree " + p.ref("ptree") + b" /ParentTreeNextKey 2 >>")
    p.add("se_doc", b"<< /Type /StructElem /S /Document /P " + p.ref("str") + b" /K [" + b" ".join(p.ref(k) for k in kids) + b"] >>")
    se = lambda s, mcid, extra=b"": b"<< /Type /StructElem /S /" + s + b" /P " + p.ref("se_doc") + b" /Pg " + p.ref("page") + b" /K " + mcid + extra + b" >>"
    p.add("se_h1", se(b"H1", b"0"))
    p.add("se_p", se(b"P", b"1"))
    p.add("se_fig", se(b"Figure", b"2", b"" if broken else b" /Alt (A blue square)"))
    p.add("se_link", se(b"Link", b"[3 << /Type /OBJR /Obj " + p.ref("link") + b" >>]"))
    p.add("ptree", b"<< /Nums [0 [" + b" ".join(p.ref(k) for k in kids) + b"] 1 " + p.ref("se_link") + b"] >>")

    if broken:
        xmp = _xmp(None, {"part": 4, "conformance": "B"}, {"part": 2})
    else:
        xmp = _xmp(title, {"part": 4, "rev": 2020}, {"part": 2, "rev": 2024})
    p.add("xmp", _stream(b"/Type /Metadata /Subtype /XML", xmp))
    p.add("oi", b"<< /Type /OutputIntent /S /GTS_PDFA1 /OutputConditionIdentifier (sRGB IEC61966-2.1) /Info (sRGB) /DestOutputProfile " + p.ref("icc") + b" >>")
    p.add("icc", _stream(b"/N 3", _icc(), compress=True))
    if broken:
        p.add("info", b"<< /Title (" + title.encode() + b") /Producer (part8_fixtures.py) >>")
        data = write_pdf(p.bodies, root=p.names["catalog"], info=p.names["info"])
        # No /ID: blank it out (the trailer comes after the table, so no
        # offset moves).
        start = data.rindex(b" /ID [")
        end = data.index(b"]", start) + 1
        return data[:start] + b" " * (end - start) + data[end:]
    return p.build(write_pdf)


def conform_pdf(write_pdf):
    return _conform(write_pdf, broken=False)


def conform_broken_pdf(write_pdf):
    return _conform(write_pdf, broken=True)
