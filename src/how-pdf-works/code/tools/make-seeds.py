#!/usr/bin/env python3
"""Build the fuzzers' seed inputs from the test files (Chapter 24).

Writes fuzz/seeds/<target>/ for the five targets in fuzz/fuzz_targets.
Needs pypdf (for content streams and signature contents)."""
import base64, hashlib, re, sys, zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FIX = ROOT / "crates/pdf-core/tests/fixtures"
OUT = ROOT / "fuzz/seeds"

def put(target, data):
    d = OUT / target
    d.mkdir(parents=True, exist_ok=True)
    (d / hashlib.sha1(data).hexdigest()[:16]).write_bytes(data)

def main():
    import pypdf
    pdfs = sorted(FIX.glob("*.pdf"))
    for p in pdfs:
        data = p.read_bytes()
        put("document", data)
        # Objects: the text between "obj" and "endobj", without stream data.
        for m in re.finditer(rb"\d+ \d+ obj(.*?)endobj", data, re.S):
            body = m.group(1).split(b"stream", 1)[0]
            if 0 < len(body) < 4096:
                put("objects", body)
        try:
            r = pypdf.PdfReader(p)
            if r.is_encrypted:
                continue
            for page in r.pages:
                c = page.get_contents()
                if c is not None:
                    put("content", c.get_data()[:8192])
            for f in (r.get_fields() or {}).values():
                v = f.get("/V")
                if v is not None and hasattr(v, "get_object") and "/Contents" in v.get_object():
                    put("cms", bytes(v.get_object()["/Contents"]).rstrip(b"\0"))
        except Exception as e:
            print(f"{p.name}: {e}", file=sys.stderr)
    # Filters: byte 0 picks the filters, byte 1 the predictor (see filters.rs).
    plain = b"How PDF Works " * 20
    for a, enc in [(0, plain.hex().encode() + b">"), (1, base64.a85encode(plain) + b"~>"),
                   (3, zlib.compress(plain)), (4, bytes([len(plain[:100]) - 1]) + plain[:100] + b"\x80")]:
        put("filters", bytes([a, 0]) + enc)
    # Flate with a PNG Up predictor: rows of 1 + 16 bytes.
    rows = b"".join(b"\x02" + bytes(range(i, i + 16)) for i in range(8))
    put("filters", bytes([3 | (0 << 4), 4 | (3 << 5)]) + zlib.compress(rows))
    for t in sorted(OUT.iterdir()):
        print(f"{t.name}: {len(list(t.iterdir()))} seeds")

if __name__ == "__main__":
    main()
