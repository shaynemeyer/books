"""Render the Introduction diagram for Building Systems with Rust (light and dark PNGs).

    uv run --no-project --with pillow build0.py [OUTDIR] [--dark-only | --light-only]
"""
from pathlib import Path

from common import parse_args, render_diagrams
from intro_defs import D

REPO = Path(__file__).resolve().parents[4]
OUT, _, MODES = parse_args(REPO / "building-systems-with-rust/img", "")

render_diagrams(D, OUT, modes=MODES)
