#!/usr/bin/env python3
"""Differential test (Chapter 24): page counts from pdfx, qpdf and pdfinfo.

    python3 tools/differential.py LIST_OF_PDFS.txt OUT.json

Each file goes through `pdfx sweep` (release build), `qpdf --show-npages`
and `pdfinfo`, each with a 30-second timeout. The JSON has one record per
file; the summary printed at the end groups files by how the three agree.
"""
import json, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

PDFX = Path(__file__).resolve().parent.parent / "target/release/pdfx"

def run(cmd):
    try:
        p = subprocess.run(cmd, capture_output=True, timeout=30)
        return p.returncode, p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace")
    except subprocess.TimeoutExpired:
        return "timeout", "", ""

def one(path):
    r = {"file": path}
    code, out, err = run([str(PDFX), "sweep", path])
    m = re.search(r"pages\s+(\d+)", out)
    r["pdfx"] = int(m.group(1)) if out.startswith("ok") and m else None
    r["pdfx_status"] = "timeout" if code == "timeout" else out.split()[0] if out else f"crash {code}"
    r["pdfx_repaired"] = "repaired" in out
    r["pdfx_ms"] = float(out.split()[1]) if out.startswith(("ok", "no-open")) else None
    code, out, err = run(["qpdf", "--show-npages", path])
    r["qpdf"] = int(out.strip()) if code in (0, 3) and out.strip().isdigit() else None
    r["qpdf_status"] = code
    code, out, err = run(["pdfinfo", path])
    m = re.search(r"^Pages:\s+(\d+)", out, re.M)
    r["pdfinfo"] = int(m.group(1)) if code == 0 and m else None
    return r

def main():
    files = [l.strip() for l in open(sys.argv[1]) if l.strip()]
    with ThreadPoolExecutor(4) as ex:
        rows = list(ex.map(one, files))
    json.dump(rows, open(sys.argv[2], "w"), indent=1)
    groups = {}
    for r in rows:
        a, b, c = r["pdfx"], r["qpdf"], r["pdfinfo"]
        if r["pdfx_status"] not in ("ok", "no-open"):
            k = f"pdfx {r['pdfx_status']}"
        elif a is not None and a == b == c:
            k = "all three agree"
        elif a is None and b is None and c is None:
            k = "none opens"
        elif a is None:
            k = "pdfx does not open, another does"
        elif b is None and c is None:
            k = "only pdfx opens"
        elif a == b or a == c:
            k = "pdfx agrees with one of the others"
        else:
            k = "pdfx disagrees with both"
        groups.setdefault(k, []).append(r)
    for k, v in sorted(groups.items(), key=lambda kv: -len(kv[1])):
        print(f"{len(v):5}  {k}")

if __name__ == "__main__":
    main()
