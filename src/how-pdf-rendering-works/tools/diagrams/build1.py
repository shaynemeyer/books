"""Render the Parts I and II diagrams for How PDF Rendering Works to PNG (1344 px wide, 2x).

    python3 build1.py [OUTDIR] [REND] [--dark-only | --light-only]

REND (default /tmp/v2-check) holds the rendered PNGs embedded by part1_2_defs.py:
ours-1.png, pop-1.png, diff-1.png, ours-2.png, pop-2.png, graphics-ours.png, graphics-pop-1.png.
Emits both <id>.png (light) and <id>-dark.png (dark) unless filtered."""
from pathlib import Path

from common import LIGHT_CSS as CSS, parse_args, render_diagrams, step  # noqa: F401

REPO = Path(__file__).resolve().parents[4]
OUT, REND, MODES = parse_args(REPO / "how-pdf-rendering-works/img", "/tmp/v2-check")

D = {}
exec(open(Path(__file__).resolve().parent / "part1_2_defs.py", encoding="utf-8").read())

render_diagrams(D, OUT, modes=MODES)
