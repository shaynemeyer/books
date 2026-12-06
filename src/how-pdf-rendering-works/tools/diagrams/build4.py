"""Render the Parts VII and VIII diagrams (plus final Figure 0.1) for How PDF
Rendering Works to PNG (1344 px wide, 2x).

    python3 build4.py [OUTDIR] [REND] [--dark-only | --light-only]

REND holds the rendered PNGs embedded by part7_8_defs.py:
ta-p1-ours.png, ta-p1-pop-1.png, ta-p1-cairo-1.png,
ta-p2-screen.png, ta-p2-print.png, g3-ours.png, g3-pop-3.png.
Emits both <id>.png (light) and <id>-dark.png (dark) unless filtered."""
from pathlib import Path

from common import LIGHT_CSS as CSS, parse_args, render_diagrams, step  # noqa: F401

REPO = Path(__file__).resolve().parents[4]
OUT, REND, MODES = parse_args(REPO / "how-pdf-rendering-works/img", "/tmp/v2-m4")

D = {}
exec(open(Path(__file__).resolve().parent / "part7_8_defs.py", encoding="utf-8").read())

render_diagrams(D, OUT, modes=MODES)
