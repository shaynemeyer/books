"""Render the Parts III and IV diagrams (plus updated Figure 0.1) for How PDF
Rendering Works to PNG (1344 px wide, 2x).

    python3 build2.py [OUTDIR] [REND]

REND holds the rendered PNGs embedded by part3_4_defs.py:
ci-p1-ours.png, ci-p1-noop.png, ci-p2-ours.png, ci-p2-pop-2.png,
gfx-p2-ours.png, ccitt-1.png, ccitt-0.png, jpx-1.png.
Uses Playwright if installed, otherwise falls back to headless Google Chrome."""
import asyncio
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from PIL import Image

REPO = Path(__file__).resolve().parents[4]
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else REPO / "how-pdf-rendering-works/img"
OUT.mkdir(parents=True, exist_ok=True)
REND = sys.argv[2] if len(sys.argv) > 2 else "/tmp/v2-m2"

CSS = """
*{box-sizing:border-box;margin:0;padding:0}
body{font-family:Inter,'Inter Display',-apple-system,BlinkMacSystemFont,Arial,sans-serif;color:#142624;background:#fff;-webkit-font-smoothing:antialiased}
#d{width:672px;padding:22px 22px 24px;background:#fff}
h1{font-size:17px;font-weight:700;margin-bottom:14px;letter-spacing:-.01em}
.box{border:1.5px solid #c9cdd4;border-radius:9px;padding:9px 12px;font-size:13px;background:#fff;line-height:1.35}
.acc{border-color:#0f766e;background:#e6f6f4}
.blue{border-color:#2f6fde;background:#e9f1fd}
.grey{background:#eef0f2;border-color:#cfd3d9}
.warm{background:#fdf1e7;border-color:#e3a06b}
.green{background:#e8f6ee;border-color:#4fa476}
.b{font-weight:650}
.s{font-size:11.5px;color:#4f5d5b}
.mono{font-family:'DejaVu Sans Mono',Menlo,monospace;font-size:11.5px}
.row{display:flex;gap:10px;align-items:stretch}
.col{display:flex;flex-direction:column;gap:10px}
.lbl{font-size:12px;color:#4f5d5b;font-weight:600;letter-spacing:.01em}
.arrow{color:#3a4a48;font-size:13px;font-weight:700}
.c{text-align:center}
svg text{font-family:Inter,-apple-system,Arial,sans-serif}
"""

D = {}


def step(n, title, body, cls=""):
    return (
        f'<div class="box {cls}" style="display:flex;gap:10px;align-items:flex-start">'
        f'<div style="flex:none;width:24px;height:24px;border-radius:50%;background:#0f766e;color:#fff;font-weight:700;font-size:12.5px;display:flex;align-items:center;justify-content:center">{n}</div>'
        f'<div><span class="b">{title}</span><br><span class="s">{body}</span></div></div>'
    )


exec(open(Path(__file__).resolve().parent / "part3_4_defs.py", encoding="utf-8").read())


def render_with_chrome():
    chrome = shutil.which("google-chrome") or "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
    with tempfile.TemporaryDirectory() as tmp:
        for wid, body in D.items():
            html_path = Path(tmp) / f"{wid}.html"
            raw_png = Path(tmp) / f"{wid}-raw.png"
            html = (
                f"<html><head><meta charset='utf-8'><style>{CSS}</style></head>"
                f"<body><div id='d'>{body}</div>"
                f"<div style='width:672px;height:4px;background:#ff00ff'></div></body></html>"
            )
            html_path.write_text(html, encoding="utf-8")
            subprocess.run(
                [
                    chrome,
                    "--headless=new",
                    "--disable-gpu",
                    "--no-sandbox",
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
            im.crop((0, 0, 1344, crop_h)).save(OUT / f"{wid}.png")
            print(f"rendered {wid} ({1344}x{crop_h})", flush=True)


async def render_with_playwright():
    from playwright.async_api import async_playwright

    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"])
        pg = await b.new_page(device_scale_factor=2, viewport={"width": 720, "height": 1200})
        for wid, body in D.items():
            await pg.set_content(f"<html><head><style>{CSS}</style></head><body><div id='d'>{body}</div></body></html>")
            await pg.wait_for_timeout(120)
            await (await pg.query_selector("#d")).screenshot(path=str(OUT / f"{wid}.png"))
            print(f"rendered {wid}", flush=True)
        await b.close()


try:
    import playwright  # noqa: F401

    asyncio.run(render_with_playwright())
except ImportError:
    render_with_chrome()
