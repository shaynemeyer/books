"""Part VII fixtures (Chapters 21 to 23). Imported by make-fixtures.py.

annots-actions.pdf and form.pdf are written object by object.
form-reportlab.pdf is the same kind of form made by ReportLab's AcroForm
support. The signed files are made by pyHanko with throwaway keys made by
OpenSSL each time they are rebuilt; like the encrypted files they are
kept unless rebuilt with --force, because signing is not reproducible.
"""
import pathlib, subprocess, tempfile

from part6_fixtures import Pdf, _stream


def _ap(p, name, bbox, content, resources=b""):
    p.add(name, _stream(b"/Type /XObject /Subtype /Form /BBox [%s]" % bbox + (b" /Resources " + resources if resources else b""), content))
    return p.ref(name)


def annots_actions_pdf(write_pdf):
    p = Pdf()
    helv = b"<< /Font << /Helv << /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >> >> >>"
    p.add("catalog", b"<< /Type /Catalog /Pages " + p.ref("pages") + b" /OpenAction " + p.ref("open")
          + b" /AA << /WC " + p.ref("willclose") + b" >> /Names << /JavaScript << /Names [(init) " + p.ref("jsinit") + b"] >> >> >>")
    p.add("pages", b"<< /Type /Pages /Kids [" + p.ref("pg1") + b" " + p.ref("pg2") + b"] /Count 2 /MediaBox [0 0 612 792] >>")
    # OpenAction: JavaScript, then [GoTo page 2, Named], and the Named
    # action's /Next points back at the first: a loop.
    p.add("open", b"<< /Type /Action /S /JavaScript /JS (app.alert\\('Opened'\\);) /Next [" + p.ref("open2") + b" " + p.ref("open3") + b"] >>")
    p.add("open2", b"<< /Type /Action /S /GoTo /D [" + p.ref("pg2") + b" /Fit] >>")
    p.add("open3", b"<< /Type /Action /S /Named /N /FirstPage /Next " + p.ref("open") + b" >>")
    p.add("willclose", b"<< /S /JavaScript /JS " + p.ref("jsstream") + b" >>")
    p.add("jsstream", _stream(b"", b"// a script in a stream\nconsole.println('closing');\n"))
    p.add("jsinit", b"<< /S /JavaScript /JS (var started = true;) >>")
    annots = ["link_uri", "link_goto", "link_named", "link_js", "link_launch", "note", "popup", "reply", "freetext", "highlight", "square", "ink", "hidden", "noview"]
    p.add("pg1", b"<< /Type /Page /Parent " + p.ref("pages") + b" /Contents " + p.ref("c1") + b" /Resources " + helv
          + b" /Annots [" + b" ".join(p.ref(a) for a in annots) + b"] /AA << /O << /S /Named /N /NextPage >> >> >>")
    p.add("c1", _stream(b"", b"BT /Helv 12 Tf 72 720 Td (Annotations and actions) Tj 0 -40 Td (The highlighted words) Tj ET"))
    p.add("pg2", b"<< /Type /Page /Parent " + p.ref("pages") + b" /Contents " + p.ref("c2") + b" /Resources " + helv + b" >>")
    p.add("c2", _stream(b"", b"BT /Helv 12 Tf 72 720 Td (Page two) Tj ET"))
    link = lambda y, rest: b"<< /Type /Annot /Subtype /Link /Rect [72 %d 272 %d] /Border [0 0 1] /C [0 0 1] " % (y, y + 16) + rest + b" >>"
    p.add("link_uri", link(600, b"/A << /S /URI /URI (https://pdfa.org/) >>"))
    p.add("link_goto", link(580, b"/Dest [" + p.ref("pg2") + b" /XYZ 72 720 0]"))
    p.add("link_named", link(560, b"/A << /S /Named /N /NextPage >>"))
    p.add("link_js", link(540, b"/A << /S /JavaScript /JS (this.print\\({bUI: true}\\);) >>"))
    p.add("link_launch", link(520, b"/A << /S /Launch /F << /Type /Filespec /F (calc.exe) /UF (calc.exe) >> >>"))
    p.add("note", b"<< /Type /Annot /Subtype /Text /Rect [400 700 420 720] /Contents (Check this heading) /T (Ada) /NM (note-1) /M (D:20261202120000Z) /C [1 1 0] /F 4 /Name /Comment /Popup "
          + p.ref("popup") + b" >>")
    p.add("popup", b"<< /Type /Annot /Subtype /Popup /Rect [420 620 580 700] /Parent " + p.ref("note") + b" /Open false >>")
    p.add("reply", b"<< /Type /Annot /Subtype /Text /Rect [400 700 420 720] /Contents (Agreed) /T (Grace) /NM (note-2) /IRT " + p.ref("note") + b" /F 4 >>")
    p.add("freetext", b"<< /Type /Annot /Subtype /FreeText /Rect [300 460 500 490] /Contents (Reviewed) /DA (/Helv 14 Tf 1 0 0 rg) /F 4 /AP << /N "
          + _ap(p, "ap_free", b"0 0 100 15", b"1 0 0 RG 0.5 w 0.25 0.25 99.5 14.5 re S BT /Helv 7 Tf 1 0 0 rg 4 4 Td (Reviewed) Tj ET", helv) + b" >> >>")
    p.add("highlight", b"<< /Type /Annot /Subtype /Highlight /Rect [72 676 200 694] /QuadPoints [72 694 200 694 72 676 200 676] /C [1 1 0] /T (Ada) /Contents (Key phrase) /F 4 /AP << /N "
          + _ap(p, "ap_hl", b"72 676 200 694", b"/GS gs 1 1 0 rg 72 676 128 18 re f", b"<< /ExtGState << /GS << /ca 0.4 /BM /Multiply >> >> >>") + b" >> >>")
    p.add("square", b"<< /Type /Annot /Subtype /Square /Rect [300 380 400 440] /C [0 0.5 0] /BS << /W 2 >> /F 4 /AP << /N "
          + _ap(p, "ap_sq", b"0 0 100 60", b"0 0.5 0 RG 2 w 1 1 98 58 re S") + b" >> >>")
    p.add("ink", b"<< /Type /Annot /Subtype /Ink /Rect [72 380 272 440] /InkList [[80 390 120 430 160 395 200 432 260 400]] /C [0 0 1] /F 4 >>")
    p.add("hidden", b"<< /Type /Annot /Subtype /Square /Rect [72 300 172 340] /F 2 /AP << /N " + _ap(p, "ap_hidden", b"0 0 100 40", b"1 0 0 rg 0 0 100 40 re f") + b" >> >>")
    p.add("noview", b"<< /Type /Annot /Subtype /Stamp /Rect [200 300 300 340] /F 36 /Name /Draft /AP << /N " + _ap(p, "ap_stamp", b"0 0 100 40", b"BT /Helv 20 Tf 1 0 0 rg 5 12 Td (DRAFT) Tj ET", helv) + b" >> >>")
    return p.build(write_pdf)


def form_pdf(write_pdf):
    p = Pdf()
    helv = b"/Helv << /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
    zadb = b"/ZaDb << /Type /Font /Subtype /Type1 /BaseFont /ZapfDingbats >>"
    fields = ["name", "email", "comments", "agree", "colour", "country", "toppings", "submit", "reset", "total", "sig"]
    p.add("catalog", b"<< /Type /Catalog /Pages " + p.ref("pages") + b" /AcroForm << /Fields [" + b" ".join(p.ref(f) for f in fields)
          + b"] /DA (/Helv 0 Tf 0 g) /DR << /Font << " + helv + b" " + zadb + b" >> >> /CO [" + p.ref("total") + b"] /SigFlags 1 >> >>")
    widgets = ["first", "last", "email", "comments", "agree", "red", "green", "blue", "country", "toppings", "submit", "reset", "total", "sig"]
    p.add("pages", b"<< /Type /Pages /Kids [" + p.ref("page") + b"] /Count 1 >>")
    p.add("page", b"<< /Type /Page /Parent " + p.ref("pages") + b" /MediaBox [0 0 612 792] /Contents " + p.ref("content")
          + b" /Resources << /Font << " + helv + b" >> >> /Annots [" + b" ".join(p.ref(w) for w in widgets) + b"] >>")
    labels = [(720, "First name"), (690, "Last name"), (660, "Email"), (630, "Comments"), (560, "I agree"), (530, "Colour"), (500, "Country"), (470, "Toppings"), (380, "Total"), (330, "Signature")]
    p.add("content", _stream(b"", b"".join(b"BT /Helv 10 Tf 72 %d Td (%s) Tj ET\n" % (y, t.encode()) for y, t in labels)))
    W = lambda rect, parent, extra=b"": b"<< /Type /Annot /Subtype /Widget /Rect [%s] /P " % rect + p.ref("page") + (b" /Parent " + p.ref(parent) if parent else b"") + b" /F 4 " + extra + b" >>"
    # A non-terminal field "name" with two text kids: name.first, name.last.
    p.add("name", b"<< /T (name) /FT /Tx /Kids [" + p.ref("first") + b" " + p.ref("last") + b"] >>")
    p.add("first", W(b"180 715 400 731", "name", b"/T (first) /V (Ada) /TU (Your first name)"))
    p.add("last", W(b"180 685 400 701", "name", b"/T (last) /V (Lovelace) /Ff 2"))
    # Fields merged with their single widget.
    p.add("email", W(b"180 655 400 671", None, b"/T (email) /FT /Tx /MaxLen 40 /V (ada@example.com)"))
    p.add("comments", W(b"180 580 400 645", None, b"/T (comments) /FT /Tx /Ff 4096 /V (Line one\\nLine two) /DA (/Helv 9 Tf 0 0 1 rg)"))
    p.add("agree", W(b"180 555 194 569", None, b"/T (agree) /FT /Btn /V /Yes /AS /Yes /MK << /CA (4) >> /AP << /N << /Yes " + p.ref("ap_check") + b" /Off " + p.ref("ap_off") + b" >> >>"))
    p.add("ap_check", _stream(b"/Type /XObject /Subtype /Form /BBox [0 0 14 14] /Resources << /Font << " + zadb + b" >> >>", b"BT /ZaDb 12 Tf 1 2 Td (4) Tj ET"))
    p.add("ap_off", _stream(b"/Type /XObject /Subtype /Form /BBox [0 0 14 14]", b""))
    # A radio group: the field owns three widgets; /V names the on one.
    p.add("colour", b"<< /T (colour) /FT /Btn /Ff 49152 /V /green /Kids [" + p.ref("red") + b" " + p.ref("green") + b" " + p.ref("blue") + b"] >>")
    for i, c in enumerate(["red", "green", "blue"]):
        state = b"/" + c.encode() if c == "green" else b"/Off"
        p.add(c, W(b"%d 525 %d 539" % (180 + 40 * i, 194 + 40 * i), "colour", b"/AS " + state + b" /AP << /N << /" + c.encode() + b" " + p.ref("ap_dot") + b" /Off " + p.ref("ap_off") + b" >> >>"))
    p.add("ap_dot", _stream(b"/Type /XObject /Subtype /Form /BBox [0 0 14 14]", b"0 g 7 7 m 11 7 l 11 11 7 11 7 11 c 3 11 3 7 3 7 c 3 3 7 3 7 3 c 11 3 11 7 11 7 c f"))
    p.add("country", W(b"180 495 400 511", None, b"/T (country) /FT /Ch /Ff 131072 /Opt [[(NZ) (New Zealand)] [(UK) (United Kingdom)] [(US) (United States)]] /V (UK)"))
    p.add("toppings", W(b"180 420 400 480", None, b"/T (toppings) /FT /Ch /Ff 2097152 /Opt [(Cheese) (Olives) (Basil)] /V [(Cheese) (Basil)] /I [0 2]"))
    p.add("submit", W(b"180 400 260 416", None, b"/T (submit) /FT /Btn /Ff 65536 /A << /S /SubmitForm /F << /FS /URL /F (https://example.com/submit) >> /Flags 4 >>"))
    p.add("reset", W(b"280 400 360 416", None, b"/T (reset) /FT /Btn /Ff 65536 /A << /S /ResetForm >>"))
    p.add("total", W(b"180 375 260 391", None, b"/T (total) /FT /Tx /Ff 1 /V (42) /AA << /C << /S /JavaScript /JS (event.value = 6 * 7;) >> /F << /S /JavaScript /JS (AFNumber_Format\\(0, 0, 0, 0, \"\", true\\);) >> >>"))
    p.add("sig", W(b"180 310 400 350", None, b"/T (sig) /FT /Sig"))
    return p.build(write_pdf)


def form_reportlab_pdf():
    """ReportLab's own AcroForm output, for a second producer."""
    import io
    from reportlab.pdfgen import canvas
    buf = io.BytesIO()
    c = canvas.Canvas(buf, invariant=1)
    c.drawString(72, 720, "Name")
    c.acroForm.textfield(name="name", tooltip="Your name", x=150, y=710, width=200, height=20, value="Grace Hopper")
    c.drawString(72, 680, "Subscribe")
    c.acroForm.checkbox(name="subscribe", x=150, y=675, size=16, checked=True, buttonStyle="check")
    c.drawString(72, 640, "Size")
    for i, v in enumerate(["S", "M", "L"]):
        c.acroForm.radio(name="size", value=v, selected=(v == "M"), x=150 + 30 * i, y=635, size=16)
    c.drawString(72, 600, "Language")
    c.acroForm.choice(name="language", options=["Rust", "C", "Python"], value="Rust", x=150, y=590, width=120, height=20)
    c.showPage()
    c.save()
    return buf.getvalue()


# ------------------------------------------------------------- signatures

def _run(cmd, cwd):
    subprocess.run(cmd, cwd=cwd, check=True, capture_output=True)


def _keys(tmp):
    """A test CA, an RSA signer it certifies, and a self-signed P-256 key."""
    t = str(tmp)
    _run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", "ca.key", "-out", "ca.pem", "-days", "3650", "-subj", "/CN=How PDF Works Test CA"], t)
    _run(["openssl", "req", "-newkey", "rsa:2048", "-nodes", "-keyout", "rsa.key", "-out", "rsa.csr", "-subj", "/CN=Test Signer (RSA)"], t)
    _run(["openssl", "x509", "-req", "-in", "rsa.csr", "-CA", "ca.pem", "-CAkey", "ca.key", "-CAcreateserial", "-out", "rsa.pem", "-days", "3650"], t)
    _run(["openssl", "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256", "-nodes", "-keyout", "ec.key", "-out", "ec.pem", "-days", "3650", "-subj", "/CN=Test Signer (P-256)"], t)


def _sign(src, tmp, key, cert, ca=None, subfilter="adbe.pkcs7.detached", certify=False):
    from pyhanko.sign import signers, fields
    from pyhanko.pdf_utils.incremental_writer import IncrementalPdfFileWriter
    import io
    from pyhanko_certvalidator.registry import SimpleCertificateStore
    from pyhanko.keys import load_cert_from_pemder
    sub = {"adbe.pkcs7.detached": fields.SigSeedSubFilter.ADOBE_PKCS7_DETACHED, "ETSI.CAdES.detached": fields.SigSeedSubFilter.PADES}[subfilter]
    other = SimpleCertificateStore.from_certs([load_cert_from_pemder(str(tmp / ca))]) if ca else None
    signer = signers.SimpleSigner.load(str(tmp / key), str(tmp / cert), ca_chain_files=(str(tmp / ca),) if ca else None)
    w = IncrementalPdfFileWriter(io.BytesIO(src))
    meta = signers.PdfSignatureMetadata(field_name="sig", subfilter=sub, reason="Testing How PDF Works", location="Lake Stevens",
                                        certify=certify, docmdp_permissions=fields.MDPPerm.NO_CHANGES if certify else fields.MDPPerm.FILL_FORMS)
    out = signers.sign_pdf(w, meta, signer=signer)
    return out.getvalue()


def signed_files(write_pdf):
    """All signed fixtures at once, sharing one set of keys."""
    form = form_pdf(write_pdf)
    with tempfile.TemporaryDirectory() as d:
        tmp = pathlib.Path(d)
        _keys(tmp)
        rsa = _sign(form, tmp, "rsa.key", "rsa.pem", ca="ca.pem")
        ec = _sign(form, tmp, "ec.key", "ec.pem", subfilter="ETSI.CAdES.detached")
        certified = _sign(form, tmp, "rsa.key", "rsa.pem", ca="ca.pem", certify=True)
        # An incremental update after signing: change the email field.
        from pyhanko.pdf_utils.incremental_writer import IncrementalPdfFileWriter
        from pyhanko.pdf_utils.generic import pdf_string
        import io
        w = IncrementalPdfFileWriter(io.BytesIO(rsa))
        fields_arr = w.root["/AcroForm"]["/Fields"]
        for ref in fields_arr:
            f = ref.get_object()
            if f.get("/T") == "email":
                f["/V"] = pdf_string("grace@example.com")
                w.mark_update(ref)
        buf = io.BytesIO()
        w.write(buf)
        updated = buf.getvalue()
        ca_pem = (tmp / "ca.pem").read_bytes()
    # Tampered: change one byte inside the signed range (a label on the page).
    i = rsa.index(b"(First name)")
    tampered = rsa[:i] + b"(Frist name)" + rsa[i + len(b"(First name)"):]
    return {"signed-rsa.pdf": rsa, "signed-ec.pdf": ec, "signed-certified.pdf": certified, "signed-then-updated.pdf": updated,
            "signed-tampered.pdf": tampered, "signing-ca.pem": ca_pem}
