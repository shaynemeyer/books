#!/usr/bin/env python3
"""Check pdf-core's conformance rule numbers against veraPDF (Chapter 26).

    python3 tools/check-rule-ids.py PATH/TO/veraPDF-validation-profiles

Runs `pdfx conform` with each profile on the Chapter 26 test files, collects
every rule number it reports, and looks each one up in the veraPDF profile
for the same part. Prints veraPDF's description beside ours, so the two can
be compared by eye, and fails if a number is missing from veraPDF."""
import re, subprocess, sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PDFX = ROOT / "target/release/pdfx"
FILES = [ROOT / "crates/pdf-core/tests/fixtures" / f for f in ("conform.pdf", "conform-broken.pdf")]
PROFILES = {"pdfa-2": "PDF_A/PDFA-2B.xml", "pdfa-4": "PDF_A/PDFA-4.xml", "pdfua-1": "PDF_UA/PDFUA-1.xml", "pdfua-2": "PDF_UA/PDFUA-2.xml"}

def vera(path):
    r = ET.parse(path).getroot()
    ns = r.tag.split("}")[0][1:]
    out = {}
    for rule in r.iter(f"{{{ns}}}rule"):
        i = rule.find(f"{{{ns}}}id").attrib
        out[f"{i['clause']}-{i['testNumber']}"] = rule.find(f"{{{ns}}}description").text.strip()
    return out

def main():
    base = Path(sys.argv[1])
    missing = 0
    for prof, xml in PROFILES.items():
        theirs = vera(base / xml)
        ours = {}
        for f in FILES:
            out = subprocess.run([str(PDFX), "conform", str(f), prof], capture_output=True, text=True).stdout
            for m in re.finditer(r"^  (?:ok  |FAIL) (\S+)\s+(.*)$", out, re.M):
                ours[m.group(1)] = m.group(2)
        print(f"== {prof}: {len(ours)} rules, veraPDF profile has {len(theirs)}")
        for rid, text in sorted(ours.items(), key=lambda kv: [int(x) if x.isdigit() else x for x in re.split(r"[.-]", kv[0])]):
            if rid in theirs:
                print(f"  {rid:<14} ours:    {text}\n  {'':<14} veraPDF: {theirs[rid][:150]}")
            else:
                print(f"  {rid:<14} MISSING from veraPDF")
                missing += 1
    sys.exit(1 if missing else 0)

if __name__ == "__main__":
    main()
