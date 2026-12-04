"""Render the Parts III and IV diagrams (plus updated Figure 0.1) for How PDF
Rendering Works to PNG (1344 px wide, 2x).

    python3 build2.py [OUTDIR] [REND] [--dark-only | --light-only]

REND holds the rendered PNGs embedded by part3_4_defs.py:
ci-p1-ours.png, ci-p1-noop.png, ci-p2-ours.png, ci-p2-pop-2.png,
gfx-p2-ours.png, ccitt-1.png, ccitt-0.png, jpx-1.png.
Emits both <id>.png (light) and <id>-dark.png (dark) unless filtered."""
from pathlib import Path

from common import LIGHT_CSS as CSS, parse_args, render_diagrams, step  # noqa: F401

REPO = Path(__file__).resolve().parents[4]
OUT, REND, MODES = parse_args(REPO / "how-pdf-rendering-works/img", "/tmp/v2-m2")

D = {}
exec(open(Path(__file__).resolve().parent / "part3_4_defs.py", encoding="utf-8").read())

render_diagrams(D, OUT, modes=MODES)
