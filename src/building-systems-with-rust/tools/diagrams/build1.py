"""Render the Part I diagrams for Building Systems with Rust (light and dark PNGs).

    uv run --no-project --with pillow build1.py [OUTDIR] [--dark-only | --light-only]
"""
from pathlib import Path

from common import parse_args, render_diagrams
from part1_defs import D

REPO = Path(__file__).resolve().parents[4]
OUT, _, MODES = parse_args(REPO / "building-systems-with-rust/img", "")

render_diagrams(D, OUT, modes=MODES)
