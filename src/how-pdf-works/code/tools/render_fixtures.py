"""Build Volume 2 (How PDF Rendering Works) vector geometry test fixtures.

Pure Python (no third-party dependencies). Generates `geometry-paths.pdf`,
which exercises every Part I and Part II feature:
- Page 1 (540 x 440 pt): NonZero vs. Even-Odd stars & nested circles, cubic
  Bézier curves (c/v/y), Butt/Round/Square caps, Miter/Round/Bevel joins,
  miter-limit bevel fallback, dashed lines & curves with phase, 0-width
  hairlines, anisotropic CTM strokes, and nested q/Q clipping (W and W*).
- Page 2 (360 x 240 pt, /Rotate 90, /CropBox [20 20 340 220]): verifies page
  rotation and non-zero crop-box origin handling.
"""

import math
import pathlib
import sys

TOOLS = pathlib.Path(__file__).resolve().parent
FIXTURES = TOOLS.parent / "crates/pdf-core/tests/fixtures"


def _circle_ops(cx: float, cy: float, r: float, ccw: bool = True) -> str:
    k = 0.5522847498 * r
    if ccw:
        return (
            f"{cx + r:.3f} {cy:.3f} m "
            f"{cx + r:.3f} {cy + k:.3f} {cx + k:.3f} {cy + r:.3f} {cx:.3f} {cy + r:.3f} c "
            f"{cx - k:.3f} {cy + r:.3f} {cx - r:.3f} {cy + k:.3f} {cx - r:.3f} {cy:.3f} c "
            f"{cx - r:.3f} {cy - k:.3f} {cx - k:.3f} {cy - r:.3f} {cx:.3f} {cy - r:.3f} c "
            f"{cx + k:.3f} {cy - r:.3f} {cx + r:.3f} {cy - k:.3f} {cx + r:.3f} {cy:.3f} c h\n"
        )
    return (
        f"{cx + r:.3f} {cy:.3f} m "
        f"{cx + r:.3f} {cy - k:.3f} {cx + k:.3f} {cy - r:.3f} {cx:.3f} {cy - r:.3f} c "
        f"{cx - k:.3f} {cy - r:.3f} {cx - r:.3f} {cy - k:.3f} {cx - r:.3f} {cy:.3f} c "
        f"{cx - r:.3f} {cy + k:.3f} {cx - k:.3f} {cy + r:.3f} {cx:.3f} {cy + r:.3f} c "
        f"{cx + k:.3f} {cy + r:.3f} {cx + r:.3f} {cy + k:.3f} {cx + r:.3f} {cy:.3f} c h\n"
    )


def _star_ops(cx: float, cy: float, r: float) -> str:
    # 5-point self-intersecting star: connect every 2nd vertex (0 -> 2 -> 4 -> 1 -> 3 -> 0)
    verts = []
    for i in range(5):
        a = math.pi / 2.0 + i * 2.0 * math.pi / 5.0
        verts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    order = [0, 2, 4, 1, 3]
    out = f"{verts[order[0]][0]:.3f} {verts[order[0]][1]:.3f} m "
    for idx in order[1:]:
        out += f"{verts[idx][0]:.3f} {verts[idx][1]:.3f} l "
    return out + "h\n"


def geometry_paths_pdf(write_pdf):
    # ---- Page 1: 540 x 440 pt comprehensive geometry test sheet
    s1 = []
    # Subtle warm frame border
    s1.append("q 0.88 0.87 0.84 RG 1 w 12 12 516 416 re S Q\n")

    # Row 1 (y ~ 310..410): Fills, winding rules, Bézier curves
    # 1a. NonZero star (solid center)
    s1.append("q 0.06 0.46 0.43 rg\n" + _star_ops(72, 365, 42) + "f Q\n")
    # 1b. Even-Odd star (hollow center)
    s1.append("q 0.70 0.15 0.12 rg\n" + _star_ops(174, 365, 42) + "f* Q\n")
    # 1c. Nested same-winding circles: NonZero (filled disc) vs Even-Odd (ring)
    s1.append("q 0.18 0.44 0.87 rg\n" + _circle_ops(276, 365, 40, True) + _circle_ops(276, 365, 20, True) + "f Q\n")
    s1.append("q 0.84 0.48 0.10 rg\n" + _circle_ops(376, 365, 40, True) + _circle_ops(376, 365, 20, True) + "f* Q\n")
    # 1d. Cubic Bézier S-ribbon (filled + dark stroked)
    s1.append(
        "q 0.25 0.62 0.44 rg 0.08 0.24 0.18 RG 2.2 w\n"
        "440 326 m 440 398 504 334 504 404 c 504 378 468 398 468 364 c 468 336 440 344 440 326 c h B Q\n"
    )

    # Row 2 (y ~ 180..290): Caps (Butt/Round/Square), Joins (Miter/Round/Bevel + MiterLimit)
    # 2a. Three caps with thin red vertical reference guides at x=44 and x=164
    s1.append("q 0.85 0.20 0.20 RG 1 w 44 190 m 44 282 l S 164 190 m 164 282 l S Q\n")
    for idx, (y, cap) in enumerate([(268, 0), (236, 1), (204, 2)]):
        s1.append(f"q 0.12 0.15 0.22 RG 14 w {cap} J 44 {y} m 164 {y} l S Q\n")

    # 2b. Four joins: Miter (10 M), Round, Bevel, and Miter-limit fallback (2 M)
    joins = [
        (210, 0, 10.0, "0.06 0.46 0.43"),
        (285, 1, 10.0, "0.18 0.44 0.87"),
        (360, 2, 10.0, "0.84 0.48 0.10"),
        (435, 0, 2.0, "0.70 0.15 0.12"),
    ]
    for bx, j, ml, rgb in joins:
        s1.append(f"q {rgb} RG 12 w {j} j {ml} M 0 J {bx} 198 m {bx + 34} 274 l {bx + 68} 198 l S Q\n")

    # Row 3 (y ~ 28..162): Dashes, hairlines, anisotropic CTM stroke, nested clipping
    # 3a. Solid hairline grid (0 w = 1 device px)
    s1.append("q 0.55 0.58 0.64 RG 0 w ")
    for gx in range(36, 157, 20):
        s1.append(f"{gx} 34 m {gx} 94 l S ")
    for gy in range(34, 95, 20):
        s1.append(f"36 {gy} m 156 {gy} l S ")
    s1.append("Q\n")
    # 3b. Dashed lines and phase-shifted dashed cubic curve
    s1.append("q 0.12 0.15 0.22 RG 4 w [12 6] 0 d 36 146 m 156 146 l S Q\n")
    s1.append("q 0.06 0.46 0.43 RG 4 w 1 J [10 8 2 8] 4 d 36 116 m 76 142 116 90 156 122 c S Q\n")

    # 3c. Anisotropic CTM stroke (horizontal 2x, vertical 0.5x -> elliptical round cap!)
    s1.append(
        "q 0.70 0.15 0.12 RG 1 0 0 1 258 96 cm 2.0 0 0 0.5 0 0 cm 12 w 1 J 1 j\n"
        "-30 -50 m 0 60 l 30 -50 l S Q\n"
    )

    # 3d. Nested clipping: outer circle clip -> 4 colorful bars -> inner diamond W* clip -> dark overlay -> restore -> unclipped accent bar
    s1.append("q\n")
    s1.append(_circle_ops(428, 96, 56, True) + "W n\n")
    s1.append("0.18 0.44 0.87 rg 365 112 130 38 re f\n")
    s1.append("0.06 0.46 0.43 rg 365 74 130 38 re f\n")
    s1.append("0.92 0.65 0.15 rg 365 36 130 38 re f\n")
    # Inner nested clip: diamond with hole (Even-Odd W*)
    s1.append("q\n")
    s1.append("428 140 m 472 96 l 428 52 l 384 96 l h ")
    s1.append("428 118 m 450 96 l 428 74 l 406 96 l h W* n\n")
    s1.append("0.11 0.13 0.19 rg 360 30 140 132 re f\n")
    s1.append("Q\n")
    s1.append("Q\n")
    # After restoring both clips, stroke the circle ring cleanly outside the clip
    s1.append("q 0.11 0.13 0.19 RG 2 w\n" + _circle_ops(428, 96, 56, True) + "S Q\n")
    # And draw a small red marker outside the clip to prove Q restored the clip stack
    s1.append("q 0.70 0.15 0.12 rg 492 40 16 112 re f Q\n")

    stream1 = "".join(s1).encode("ascii")

    # ---- Page 2: 360 x 240 pt rotated 90 deg CW with non-zero CropBox [20 20 340 220]
    s2 = (
        "q 0.96 0.94 0.89 rg 20 20 320 200 re f Q\n"
        # An asymmetric teal arrow pointing in PDF +Y (so after 90 CW rotation it points +X right!)
        "q 0.06 0.46 0.43 rg 160 50 m 200 50 l 200 145 l 230 145 l 180 198 l 130 145 l 160 145 l h f Q\n"
        # Red dot in PDF bottom-left corner of CropBox (becomes top-left after 90 CW)
        "q 0.70 0.15 0.12 rg 32 32 28 28 re f Q\n"
        # Blue triangle in PDF top-right corner of CropBox (becomes bottom-right after 90 CW)
        "q 0.18 0.44 0.87 rg 290 175 m 325 175 l 325 210 l h f Q\n"
    ).encode("ascii")

    objs = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R 5 0 R] /Count 2 /Resources << >> >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 540 440] /Contents 4 0 R >>",
        b"<< /Length %d >>\nstream\n%s\nendstream" % (len(stream1), stream1),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 360 240] /CropBox [20 20 340 220] /Rotate 90 /Contents 6 0 R >>",
        b"<< /Length %d >>\nstream\n%s\nendstream" % (len(s2), s2),
    ]
    return write_pdf(objs, root=1)


if __name__ == "__main__":
    sys.path.insert(0, str(TOOLS))
    import importlib.util

    spec = importlib.util.spec_from_file_location("mf", TOOLS / "make-fixtures.py")
    mf = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mf)
    data = geometry_paths_pdf(mf.write_pdf)
    out = FIXTURES / "geometry-paths.pdf"
    out.write_bytes(data)
    print(f"wrote {out} ({len(data)} bytes)")
