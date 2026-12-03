def flowbox(t, s="", cls=""):
    return f'<div class="box {cls}"><span class="b">{t}</span>' + (f'<br><span class="s">{s}</span>' if s else '') + '</div>'
ARROW = '<div class="c arrow">↓</div>'
RARROW = '<div class="arrow" style="align-self:center">→</div>'

# ------------------------------------------------------------- the chain
D["4e8b1f37-c2d9"] = """<h1>Decoding runs the /Filter array left to right</h1>
<div class="box grey mono" style="font-size:11.5px">&lt;&lt; /Filter [/ASCII85Decode /FlateDecode] /DecodeParms [null &lt;&lt; /Predictor 12 /Columns 4 &gt;&gt;] &gt;&gt;</div>
<div class="row" style="gap:6px;margin-top:12px;align-items:center">
 <div class="box c" style="flex:1"><span class="b">stream bytes</span><br><span class="s">as stored</span></div>""" + RARROW + """
 <div class="box acc c" style="flex:1"><span class="b">ASCII85</span><br><span class="s">parms: null</span></div>""" + RARROW + """
 <div class="box acc c" style="flex:1"><span class="b">Flate</span><br><span class="s">inflate</span></div>""" + RARROW + """
 <div class="box acc c" style="flex:1"><span class="b">predictor</span><br><span class="s">from Flate's parms</span></div>""" + RARROW + """
 <div class="box green c" style="flex:1"><span class="b">data</span></div>
</div>
<div class="col" style="gap:6px;margin-top:14px">
 <div class="box s"><span class="b">Encoding</span> applied the filters in the opposite order: predict, deflate, then ASCII85 last, so the ASCII85 step is the first to undo.</div>
 <div class="box s"><span class="b">/DecodeParms</span> lines up with <span class="mono">/Filter</span> entry by entry; <span class="mono">null</span> means that filter has no parameters. A predictor is a parameter of Flate or LZW, not a filter of its own.</div>
 <div class="box warm s"><span class="b">An image codec ends the chain.</span> If the last filter is DCT, JPX, JBIG2 or CCITT fax, <span class="mono">pdf-core</span> stops in front of it and hands the bytes on (Chapter 10).</div>
</div>"""

# ------------------------------------------------------------- sizes chart
rows = [("ASCIIHex", 5070, "grey"), ("ASCII85", 2853, "grey"), ("RunLength", 2209, "warm"), ("LZW", 1065, "acc"),
        ("Flate + PNG predictor", 685, "acc"), ("ASCII85 + Flate", 420, "acc"), ("Flate + TIFF predictor", 308, "green")]
mx = 5070
bars = "".join(
    f'<div class="row" style="align-items:center;gap:8px;margin-bottom:6px"><div class="s" style="width:150px;text-align:right">{n}</div>'
    f'<div class="box {c}" style="width:{max(4, int(420 * v / mx))}px;height:22px;padding:0"></div><div class="mono" style="font-size:11.5px">{v:,}</div></div>'
    for n, v, c in rows)
D["a3d07c52-9e1b"] = f"""<h1>The same 2,496 bytes, through each filter</h1>
<div class="row" style="align-items:center;gap:8px;margin-bottom:10px"><div class="s" style="width:150px;text-align:right">original</div>
<div style="width:{int(420*2496/mx)}px;height:22px;border:1.5px dashed #5a6270;border-radius:9px"></div><div class="mono" style="font-size:11.5px">2,496</div></div>
{bars}
<div class="s" style="margin-top:10px">Encoded sizes in bytes, from filters.pdf in the book's repository. The test data is repetitive text, then 0 to 255 four times, then zeros, so these numbers say little about real files: ASCII filters always grow data (ASCIIHex doubles it, plus line breaks), and the others depend on the data. qpdf decodes every stream to the same 2,496 bytes.</div>"""

# ------------------------------------------------------------- ASCII85
D["5c19e6a4-07fd"] = """<h1>ASCII85: four bytes become five characters</h1>
<div class="row" style="gap:6px">""" + "".join(f'<div class="box acc mono c" style="flex:1">{c}<br><span class="s">{h}</span></div>' for c, h in [("H", "48"), ("e", "65"), ("l", "6C"), ("l", "6C")]) + """</div>
<div class="c arrow" style="margin:6px 0">↓ read as one big-endian 32-bit number</div>
<div class="box grey mono c">1,214,606,444</div>
<div class="c arrow" style="margin:6px 0">↓ write in base 85: 23·85⁴ + 22·85³ + 66·85² + 52·85 + 49</div>
<div class="row" style="gap:6px">""" + "".join(f'<div class="box green mono c" style="flex:1">{d}<br><span class="s">+33 = {ch}</span></div>' for d, ch in [(23, "8"), (22, "7"), (66, "c"), (52, "U"), (49, "R")]) + """</div>
<div class="col" style="gap:6px;margin-top:12px">
 <div class="box s">Digits are written as characters <span class="mono">!</span> (33) to <span class="mono">u</span> (117). Four zero bytes may be written as the single character <span class="mono">z</span>, and <span class="mono">~&gt;</span> ends the data.</div>
 <div class="box s">A last group of n bytes (1 to 3) is written as n + 1 characters. Decoding pads it with <span class="mono">u</span>, the highest digit, and keeps n bytes: <span class="mono">87cURDZ~&gt;</span> is "Hello".</div>
</div>"""

# ------------------------------------------------------------- LZW
codes = [(256, "clear", ""), (45, "45", ""), (258, "45 45", "add 258 = 45 45"), (258, "45 45", "add 259 = 45 45 45"),
         (65, "65", "add 260 = 45 45 65"), (259, "45 45 45", "add 261 = 65 45"), (66, "66", "add 262 = 45 45 45 66"), (257, "EOD", "")]
cells = "".join(f'<div class="row" style="gap:6px;margin-bottom:4px"><div class="box mono c" style="flex:.7;padding:4px">{c}</div>'
                f'<div class="box acc mono c" style="flex:1.2;padding:4px;font-size:11px">{format(c, "09b")}</div>'
                f'<div class="box green mono c" style="flex:1;padding:4px">{o}</div><div class="s" style="flex:1.6;align-self:center">{a}</div></div>'
                for c, o, a in codes)
D["b7e2a915-3c60"] = f"""<h1>LZW: the example from the standard, decoded</h1>
<div class="row lbl" style="gap:6px;margin-bottom:4px"><div style="flex:.7">code</div><div style="flex:1.2">9 bits</div><div style="flex:1">output</div><div style="flex:1.6">table entry the decoder adds</div></div>
{cells}
<div class="box grey mono c" style="margin-top:8px;font-size:11.5px">80 0B 60 50 22 0C 0C 85 01</div>
<div class="s" style="margin-top:8px">The nine bytes above are the eight 9-bit codes, 72 bits, packed high bit first. Each new entry is the previous output plus the first byte of the current one, so the decoder rebuilds the encoder's table without it being stored. Codes grow to 10, 11 and 12 bits as the table fills; with EarlyChange 1, one code early.</div>"""

# ------------------------------------------------------------- RunLength + predictors
D["c4f81d06-6ab2"] = """<h1>RunLength and the TIFF predictor</h1>
<div class="lbl" style="margin-bottom:6px">RunLengthDecode: a length byte, then data</div>
<div class="row" style="gap:4px">
 <div class="box warm mono c" style="flex:.7">01</div><div class="box mono c" style="flex:.7">61</div><div class="box mono c" style="flex:.7">62</div>
 <div class="box warm mono c" style="flex:.7">FE</div><div class="box mono c" style="flex:.7">7A</div><div class="box grey mono c" style="flex:.7">80</div>
 <div class="arrow" style="align-self:center">→</div><div class="box green mono c" style="flex:2.4">a b z z z</div>
</div>
<div class="row s" style="gap:4px;margin-top:4px"><div style="flex:2.1">1: copy the next 2 bytes</div><div style="flex:1.4">254: repeat next byte 257−254 = 3 times</div><div style="flex:.7">128: end</div><div style="flex:2.6"></div></div>
<div class="lbl" style="margin:16px 0 6px">TIFF Predictor 2, one colour, 8 bits: each sample is stored as the difference from its left neighbour</div>
<div class="row" style="gap:4px;align-items:center">
 <div class="box acc mono c" style="flex:1">10</div><div class="box acc mono c" style="flex:1">+1</div><div class="box acc mono c" style="flex:1">+1</div><div class="box acc mono c" style="flex:1">−1 (FF)</div>
 <div class="arrow">→</div>
 <div class="box green mono c" style="flex:1">10</div><div class="box green mono c" style="flex:1">11</div><div class="box green mono c" style="flex:1">12</div><div class="box green mono c" style="flex:1">11</div>
</div>
<div class="s" style="margin-top:8px">With /Colors 3, "left neighbour" means the same colour component one pixel back: red from red, green from green. Sums wrap modulo 2<sup>BitsPerComponent</sup>. Smooth images become runs of small numbers, which Flate or LZW then compress well.</div>"""

# ------------------------------------------------------------- codec hand-off
def crow(name, filt, sig, out, cls="green"):
    return (f'<div class="row" style="gap:6px"><div class="box b" style="flex:1;padding:7px">{name}</div><div class="box mono" style="flex:1.2;padding:7px;font-size:11.5px">{filt}</div>'
            f'<div class="box mono" style="flex:1.5;padding:7px;font-size:11px">{sig}</div><div class="box {cls} s" style="flex:1.6;padding:7px">{out}</div></div>')
D["d2a96c31-8f47"] = """<h1>Image codecs: identify, check, hand off</h1>
<div class="row lbl" style="gap:6px;margin-bottom:4px"><div style="flex:1">codec</div><div style="flex:1.2">filter</div><div style="flex:1.5">first bytes</div><div style="flex:1.6">pdfx images writes</div></div>
<div class="col" style="gap:6px">""" + \
 crow("JPEG", "/DCTDecode", "FF D8 FF", ".jpg, the stream as it is") + \
 crow("JPEG 2000", "/JPXDecode", "00 00 00 0C 6A 50 20 20 0D 0A 87 0A, or FF 4F FF 51", ".jp2 or .j2k, as it is") + \
 crow("JBIG2", "/JBIG2Decode", "no signature: the file header is left out", "the raw segments; shared ones are in /JBIG2Globals", "warm") + \
 crow("CCITT fax", "/CCITTFaxDecode", "no signature", ".tif: a TIFF header built from /DecodeParms") + \
 crow("none", "general filters only", "samples", ".ppm or .pgm for 8-bit RGB or grey") + \
"""</div>
<div class="s" style="margin-top:10px">JPEG and JPEG 2000 data are complete files, so the codec can be checked against the dictionary: <span class="mono">pdf-core</span> reads the JPEG frame header and warns if its size or component count disagrees with /Width, /Height or /ColorSpace. Every export except JBIG2, which has no test file here, was compared with Poppler's pdfimages.</div>"""

# ------------------------------------------------------------- JPEG markers
mk = [("FF D8", "SOI", "start of image", "grey"), ("FF E1", "APP1", "Exif, 24 bytes", ""), ("FF EC", "APP12", "Ducky, 17 bytes", ""),
      ("FF EE", "APP14", "Adobe, 14 bytes: transform 1", "warm"), ("FF DB", "DQT", "quantisation tables", ""),
      ("FF C0", "SOF0", "baseline: 8-bit, 72 × 72, 3 components", "acc"), ("FF C4", "DHT", "Huffman tables", ""), ("FF DA", "SOS", "start of scan: compressed data follows", "grey")]
D["e6b3f028-51ca"] = """<h1>Walking the markers of a DCTDecode stream</h1>
<div class="col" style="gap:4px">""" + "".join(
    f'<div class="row" style="gap:6px"><div class="box mono c {c}" style="flex:.8;padding:6px">{m}</div><div class="box b c {c}" style="flex:.7;padding:6px">{n}</div><div class="box s {c}" style="flex:3;padding:6px">{d}</div></div>'
    for m, n, d, c in mk) + """</div>
<div class="s" style="margin-top:10px">Object 6 of PDF 2.0 image with BPC.pdf, 1,466 bytes. Each marker after SOI is followed by a two-byte length, so a reader can skip from one to the next until it reaches a start-of-frame (SOF) marker. The APP14 transform byte tells a JPEG decoder how the colours were coded, and it overrides the PDF's /ColorTransform.</div>"""

# ------------------------------------------------------------- TIFF wrapper
D["f15c7a94-2d03"] = """<h1>Wrapping CCITT data in a TIFF file</h1>
<div class="row" style="gap:12px">
<div class="col" style="flex:1;gap:0">
 <div class="box grey mono" style="border-radius:9px 9px 0 0">II * 00 · first IFD at 8</div>
 <div class="box acc" style="border-radius:0;border-top:0"><span class="b">IFD: 8 entries</span><br><span class="s mono">ImageWidth 64 · ImageLength 48 · BitsPerSample 1 · Compression 4 · Photometric · StripOffsets · RowsPerStrip · StripByteCounts</span></div>
 <div class="box green" style="border-radius:0 0 9px 9px;border-top:0;height:60px"><span class="b">the stream's 81 bytes, unchanged</span></div>
</div>
<div class="col" style="flex:1;gap:6px">
 <div class="box s"><span class="b">/K</span> picks the compression: negative is Group 4 (TIFF 4); 0 or positive is Group 3 (TIFF 3, with T4Options bit 0 set for 2-D).</div>
 <div class="box s"><span class="b">/Columns</span> and <span class="b">/Rows</span> give the size; Rows 0 means "use /Height".</div>
 <div class="box warm s"><span class="b">/BlackIs1</span> picks the TIFF photometric value: false → WhiteIsZero (0), true → BlackIsZero (1).</div>
</div></div>
<div class="s" style="margin-top:10px">TIFF treats WhiteIsZero as the normal reading of fax data and BlackIsZero as reversed. Both mappings were checked against pdfimages with a file of each kind.</div>"""

# ------------------------------------------------------------- what is encrypted
D["0a7d4c18-e3b5"] = """<h1>What an encrypted PDF encrypts</h1>
<div class="row" style="gap:12px">
<div class="col" style="flex:1;gap:6px">
 <div class="lbl">Encrypted</div>
 <div class="box green s"><span class="b">Strings</span> in any object, e.g. an annotation's /Contents</div>
 <div class="box green s"><span class="b">Stream data</span>, before filters are undone</div>
 <div class="box green s"><span class="b">Object streams</span>, as streams: the objects inside are not encrypted again</div>
</div>
<div class="col" style="flex:1;gap:6px">
 <div class="lbl">Not encrypted</div>
 <div class="box grey s">Names, numbers, booleans, the file structure: so <span class="mono">pdf-core</span> can parse and index the file before any password</div>
 <div class="box grey s">The trailer's /ID and the encryption dictionary itself</div>
 <div class="box grey s">Cross-reference streams</div>
 <div class="box warm s">The XMP metadata stream, when /EncryptMetadata is false</div>
 <div class="box warm s">A signature's /Contents (Chapter 23)</div>
</div></div>
<div class="s" style="margin-top:10px">This is why Parts II and III work unchanged on encrypted files: the lexer, parser and cross-reference code never meet an encrypted byte they need to understand.</div>"""

# ------------------------------------------------------------- R2-R4
D["1b6e9d27-f408"] = """<h1>Revisions 2 to 4: from password to object key</h1>
<div class="row" style="gap:6px;align-items:center">
 <div class="box c" style="flex:1"><span class="b">password</span><br><span class="s">padded to 32 bytes with a fixed string</span></div>""" + RARROW + """
 <div class="box acc c" style="flex:1.4"><span class="b">MD5</span> of padded password + /O + /P (4 bytes, low first) + first /ID string</div>""" + RARROW + """
 <div class="box acc c" style="flex:1"><span class="b">R ≥ 3:</span> MD5 50 more times; keep n bytes</div>""" + RARROW + """
 <div class="box green c" style="flex:.8"><span class="b">file key</span><br><span class="s">5 to 16 bytes</span></div>
</div>
<div class="c arrow" style="margin:8px 0">↓ for each object</div>
<div class="row" style="gap:6px;align-items:center">
 <div class="box green c" style="flex:1">file key + object number (3 bytes) + generation (2 bytes) <span class="s">+ <span class="mono">sAlT</span> for AES</span></div>""" + RARROW + """
 <div class="box acc c" style="flex:.6">MD5</div>""" + RARROW + """
 <div class="box green c" style="flex:1"><span class="b">object key</span><br><span class="s">first n + 5 bytes, at most 16; RC4 or AES-128</span></div>
</div>
<div class="col" style="gap:6px;margin-top:12px">
 <div class="box s"><span class="b">Checking the password:</span> encrypt a known value with the file key and compare it with /U. An owner password works differently: it decrypts /O to recover the user password, which then goes through the steps above.</div>
 <div class="box warm s"><span class="b">Deprecated in PDF 2.0.</span> qpdf calls RC4 encryption insecure and writes it only with --allow-weak-crypto. And because the key comes from the password, changing the password means re-encrypting every object.</div>
</div>"""

# ------------------------------------------------------------- R6
D["2c8f05b3-a6d1"] = """<h1>Revision 6: a random key, wrapped twice</h1>
<div class="row" style="gap:6px">""" + "".join(f'<div class="box {c} c" style="flex:{w};padding:6px"><span class="b mono">{t}</span><br><span class="s">{s}</span></div>' for t, s, c, w in [
    ("hash", "32 bytes", "acc", 2), ("validation salt", "8", "warm", 1), ("key salt", "8", "green", 1)]) + """</div>
<div class="s c" style="margin:4px 0 12px">/U and /O are each 48 bytes laid out like this</div>
<div class="col" style="gap:6px">""" + \
 step(1, "Hash the password with the validation salt", "Algorithm 2.B: SHA-256, then at least 64 rounds of AES-128 and SHA-256/384/512. For /O, /U's 48 bytes are mixed in too.") + \
 step(2, "Compare with the first 32 bytes of /O, then /U", "a match says which password it is; no match means a wrong password") + \
 step(3, "Hash again with the key salt", "the result is a 32-byte key-encryption key") + \
 step(4, "Decrypt /OE or /UE with it", "AES-256, CBC, zero IV, no padding: the 32-byte file key") + \
 step(5, "Check /Perms", "decrypt with the file key; bytes 9 to 11 must read 'adb' and bytes 0 to 3 must equal /P") + \
"""</div>
<div class="s" style="margin-top:10px">Every string and stream is then AES-256 with the file key itself: no per-object key. Revision 5, an Adobe extension now deprecated, used a single SHA-256 in place of Algorithm 2.B.</div>"""

# ------------------------------------------------------------- results table
def erow(f, r, m, k, cls="green"):
    return (f'<div class="row" style="gap:6px"><div class="box mono" style="flex:1.7;padding:6px;font-size:11px">{f}</div><div class="box c" style="flex:.4;padding:6px">{r}</div>'
            f'<div class="box s" style="flex:.9;padding:6px">{m}</div><div class="box mono {cls}" style="flex:2;padding:6px;font-size:10.5px">{k}</div></div>')
D["3e1a7b60-c95f"] = """<h1>Eight encrypted files, one key each</h1>
<div class="row lbl" style="gap:6px;margin-bottom:4px"><div style="flex:1.7">file</div><div style="flex:.4">R</div><div style="flex:.9">cipher</div><div style="flex:2">file key (same from pdf-core and qpdf)</div></div>
<div class="col" style="gap:4px">""" + \
 erow("enc-r2-rc4-40", "2", "RC4, 40-bit", "9133d030cd") + \
 erow("enc-r3-rc4-128", "3", "RC4, 128-bit", "b23abcf43f87fb2d6dea523b2270aa7b") + \
 erow("enc-r4-aes-128", "4", "AES-128", "b23abcf43f87fb2d6dea523b2270aa7b") + \
 erow("enc-r4-…-clear-metadata", "4", "AES-128", "04fbe0d9a9f13d58eb74b9a96c86aab6") + \
 erow("enc-r5-aes-256", "5", "AES-256", "45baa260…89fbf2") + \
 erow("enc-r6-aes-256", "6", "AES-256", "609a5f85…4cb1c7") + \
 erow("enc-r6-objstm", "6", "AES-256", "742e9b20…dfa7eb2") + \
 erow("enc-r6-restricted", "6", "AES-256", "540c34ea…48f0a9") + \
"""</div>
<div class="s" style="margin-top:10px">Each file opens with the user password "user" and the owner password "owner", and gives the key that qpdf --show-encryption-key prints. The R3 and R4 keys match because both files share /O, /P and /ID, and nothing else feeds Algorithm 2. Clear metadata adds four FF bytes, so the key changes.</div>"""
