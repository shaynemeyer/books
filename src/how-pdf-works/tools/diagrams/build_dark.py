"""Render dark-mode PNG variants (<id>-dark.png) for color-sensitive and
embedded-render figures in How PDF Works (Volume 1, 1344 px wide at 2x).

    python3 build_dark.py [OUTDIR]

Pure conceptual diagrams in Volume 1 use the site's dark-mode CSS filter; this
script generates native dark-chrome PNGs for the 24 figures that contain
Poppler/Chrome renderings, color swatches, gradients, alpha masks or blend
mode strips so rendered pages and colors stay 100% pixel-accurate.
"""
import asyncio
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else REPO / "how-pdf-works/img"
OUT.mkdir(parents=True, exist_ok=True)

DARK_CSS = """
*{box-sizing:border-box;margin:0;padding:0}
body{font-family:Inter,'Inter Display',-apple-system,BlinkMacSystemFont,Arial,sans-serif;color:#E6E7EA;background:#181A1D;-webkit-font-smoothing:antialiased}
#d{width:672px;padding:22px 22px 24px;background:#181A1D}
h1{font-size:17px;font-weight:700;margin-bottom:16px;letter-spacing:-.01em;color:#EDEEF0}
.box{border:1.5px solid #363C46;border-radius:9px;padding:9px 12px;font-size:13px;background:#1F2227;line-height:1.35;color:#E6E7EA}
.acc{border-color:#5B9BF8;background:#17253B}
.grey{background:#22262C;border-color:#3A414C}
.warm{background:#322316;border-color:#E5985A}
.green{background:#142D20;border-color:#4CC38A}
.b{font-weight:650}
.s{font-size:11.5px;color:#A7ACB4}
.mono{font-family:'DejaVu Sans Mono',Menlo,monospace;font-size:12px}
.row{display:flex;gap:10px;align-items:stretch}
.col{display:flex;flex-direction:column;gap:10px}
.lbl{font-size:12px;color:#A7ACB4;font-weight:600;text-transform:none;letter-spacing:.01em}
.arrow{color:#9AA3AE;font-size:12px}
.c{text-align:center}
#d img{border-color:#3F4652!important;background:#fff}
#d th{color:#EDEEF0;border-bottom-color:#454C58!important}
#d td{color:#E6E7EA;border-bottom-color:#2C313A!important}
svg text{font-family:Inter,-apple-system,Arial,sans-serif}
"""


def step(n, title, body, cls=""):
    return (
        f'<div class="box {cls}" style="display:flex;gap:12px;align-items:flex-start">'
        f'<div style="flex:none;width:24px;height:24px;border-radius:50%;background:#5B9BF8;color:#0B1526;font-weight:700;font-size:12.5px;display:flex;align-items:center;justify-content:center">{n}</div>'
        f'<div><span class="b">{title}</span><br><span class="s">{body}</span></div></div>'
    )


TARGETS = [
    ("part6_defs.py", "/tmp/rend", [
        "f2a367cf-4cd2", "4d227eae-5d63", "3843ebe8-ec98", "bdc6cf87-a013",
        "3d287eac-bc73", "517d22e3-c637", "8392494a-4c26", "b41d13dc-1eff",
        "0a4e5bb9-dab8", "014e29ee-74df", "a35071c3-771c",
    ]),
    ("part7_defs.py", "/tmp/rend", [
        "9d7bbc22-3eb8", "69111bed-c01f",
    ]),
    ("part8_defs.py", "/tmp/rend8-fixed" if Path("/tmp/rend8-fixed").exists() else "/tmp/rend8", [
        "ebce7647-c6bf", "737109a0-c245", "68d881de-abf4", "c0e1b09e-df7a",
    ]),
    ("part9a_defs.py", "/tmp/rend9a", [
        "789071a3-c8d1", "0699ebd9-7611",
    ]),
    ("part9b_defs.py", "/tmp/rend9b", [
        "60766f2b-c3ed", "5d8c133a-e864", "943ca047-6b8b", "00a458c9-506c", "c286e06a-8d62",
    ]),
]


def adapt_dark_html(wid, body):
    """Adjust inline light-mode chrome/SVG fills while keeping color swatches and renders untouched."""
    body = body.replace("border:1px solid #cfd3d9", "border:1px solid #4B5360")
    if wid == "3843ebe8-ec98":
        # Darken the 4 packed 2-bit sample label chips; keep the 4 RGBW color swatches exact.
        for light, dark in [
            ("#fde2e0", "#4A2322"),
            ("#e2f3e6", "#1A3A27"),
            ("#e2ebfb", "#1C3050"),
            ("#eeeeee", "#2E333C"),
        ]:
            body = body.replace(f"background:{light}", f"background:{dark};color:#E6E7EA")
    elif wid == "8392494a-4c26":
        # Darken schematic triangle/patch fills (types 4-7); keep gradient types 1-3 exact.
        body = body.replace('fill="#e9f1fd"', 'fill="#192B45"')
        body = body.replace('fill="#e8f6ee"', 'fill="#152E22"')
        body = body.replace('fill="#fdf1e7"', 'fill="#332315"')
    elif wid == "b41d13dc-1eff":
        # Darken schematic axes and SVG labels; keep axial gradient & radial colors exact.
        body = body.replace('stroke="#1d2330"', 'stroke="#C8CDD5"')
        body = body.replace('<circle cx="50" cy="100" r="3"/>', '<circle cx="50" cy="100" r="3" fill="#E6E7EA"/>')
        body = body.replace('<circle cx="250" cy="100" r="3"/>', '<circle cx="250" cy="100" r="3" fill="#E6E7EA"/>')
        body = body.replace('<circle cx="150" cy="60" r="3"/>', '<circle cx="150" cy="60" r="3" fill="#E6E7EA"/>')
        body = body.replace('<text x="38" y="117" font-size="10">', '<text x="38" y="117" font-size="10" fill="#E6E7EA">')
        body = body.replace('<text x="230" y="117" font-size="10">', '<text x="230" y="117" font-size="10" fill="#E6E7EA">')
        body = body.replace('<text x="155" y="20" font-size="10">', '<text x="155" y="20" font-size="10" fill="#E6E7EA">')
        body = body.replace('fill="#5a6270"', 'fill="#A7ACB4"')
        body = body.replace('fill="#2f6fde"', 'fill="#60A5FA"')
        body = body.replace('stroke="#2e7d32"', 'stroke="#4CC38A"')
        body = body.replace('fill="#2e7d32" opacity=".15"', 'fill="#4CC38A" opacity=".20"')
    elif wid == "0a4e5bb9-dab8":
        # Frame dark ends of blend strips subtly against the dark canvas.
        body = body.replace('rx="4" fill="url(#b', 'rx="4" stroke="#3A414C" stroke-width="0.8" fill="url(#b')
        body = body.replace('rx="3" fill="url(#bk)"/>', 'rx="3" stroke="#3A414C" stroke-width="0.8" fill="url(#bk)"/>')
    return body


def collect_diagrams():
    selected = {}
    for defs_file, rend_dir, wids in TARGETS:
        ns = {"D": {}, "CSS": DARK_CSS, "step": step, "REND": rend_dir}
        src = (HERE / defs_file).read_text(encoding="utf-8")
        # If i22011b-40.png was extracted at 2x (596x312), skip the original 1x crop (0, 0, 497, 260).
        if defs_file == "part8_defs.py":
            p = Path(rend_dir) / "i22011b-40.png"
            if p.exists() and Image.open(p).size == (596, 312):
                src = src.replace('img(f"{REND}/i22011b-40.png", (0, 0, 497, 260), 300)', 'img(f"{REND}/i22011b-40.png", None, 300)')
        exec(compile(src, str(HERE / defs_file), "exec"), ns)
        for wid in wids:
            if wid not in ns["D"]:
                raise KeyError(f"{wid} not found in {defs_file}")
            selected[wid] = adapt_dark_html(wid, ns["D"][wid])
    return selected


def render_with_chrome(diagrams):
    chrome = shutil.which("google-chrome") or "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
    with tempfile.TemporaryDirectory() as tmp:
        profile = Path(tmp) / "chrome-profile"
        for wid, body in diagrams.items():
            html_path = Path(tmp) / f"{wid}-dark.html"
            raw_png = Path(tmp) / f"{wid}-dark-raw.png"
            doc = (
                f"<html><head><meta charset='utf-8'><style>{DARK_CSS}</style></head>"
                f"<body><div id='d'>{body}</div>"
                f"<div style='width:672px;height:4px;background:#ff00ff'></div></body></html>"
            )
            html_path.write_text(doc, encoding="utf-8")
            subprocess.run(
                [
                    chrome,
                    "--headless=new",
                    "--disable-gpu",
                    "--no-sandbox",
                    f"--user-data-dir={profile}",
                    "--hide-scrollbars",
                    "--force-device-scale-factor=2",
                    "--window-size=672,1800",
                    f"--screenshot={raw_png}",
                    f"file://{html_path}",
                ],
                check=True,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            im = Image.open(raw_png).convert("RGB")
            px = im.load()
            crop_h = im.height
            for y in range(im.height):
                r, g, b = px[10, y]
                if r > 240 and g < 20 and b > 240:
                    crop_h = y
                    break
            im.crop((0, 0, 1344, crop_h)).save(OUT / f"{wid}-dark.png")
            print(f"rendered {wid}-dark ({1344}x{crop_h})", flush=True)


async def render_with_playwright(diagrams):
    from playwright.async_api import async_playwright

    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"])
        pg = await b.new_page(device_scale_factor=2, viewport={"width": 720, "height": 1200})
        for wid, body in diagrams.items():
            await pg.set_content(f"<html><head><style>{DARK_CSS}</style></head><body><div id='d'>{body}</div></body></html>")
            await pg.wait_for_timeout(120)
            await (await pg.query_selector("#d")).screenshot(path=str(OUT / f"{wid}-dark.png"))
            print(f"rendered {wid}-dark", flush=True)
        await b.close()


def main():
    diagrams = collect_diagrams()
    try:
        import playwright  # noqa: F401

        asyncio.run(render_with_playwright(diagrams))
    except ImportError:
        render_with_chrome(diagrams)


if __name__ == "__main__":
    main()
