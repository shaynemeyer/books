"""Render the Parts V and VI diagrams (plus updated Figure 0.1) for How PDF
Rendering Works to PNG (1344 px wide, 2x).

    python3 build3.py [OUTDIR] [REND] [--dark-only | --light-only]

REND holds the rendered PNGs embedded by part5_6_defs.py:
tr-p1-ours.png, tr-p1-auto.png, tr-p2-ours.png, tr-pop-2.png,
ps-p1-ours.png, ps-pop-1.png, ps-p2-ours.png, text-fonts-ours.png.
Emits both <id>.png (light) and <id>-dark.png (dark) unless filtered."""
from pathlib import Path

from common import LIGHT_CSS as CSS, parse_args, render_diagrams, step  # noqa: F401

REPO = Path(__file__).resolve().parents[4]
OUT, REND, MODES = parse_args(REPO / "how-pdf-rendering-works/img", "/tmp/v2-m3")

D = {}
exec(open(Path(__file__).resolve().parent / "part5_6_defs.py", encoding="utf-8").read())

render_diagrams(D, OUT, modes=MODES)
