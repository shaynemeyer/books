"""Render the Part VIII diagrams for How PDF Works to PNG (1344 px wide, 2x).

    python3 build8.py OUTDIR [REND]

REND (default /tmp/rend8) holds the renderings that part8_defs.py embeds:
conform-1.png and broken-1.png (pdftoppm -r 110 -png of the two Chapter 26
fixtures), i22011b-40.png (pdftoppm -r 60 -f 40 -l 40 of pdf.js's
issue22011.pdf) and wasm-chrome.png (tools/wasm/run-chrome.py's screenshot).
Unlike build2.py to build7.py, it finds its defs file next to itself and
uses Playwright's own Chromium."""
import asyncio, sys
from pathlib import Path
from playwright.async_api import async_playwright

OUT = Path(sys.argv[1] if len(sys.argv) > 1 else "/home/claude/diagrams/out")
OUT.mkdir(parents=True, exist_ok=True)
REND = sys.argv[2] if len(sys.argv) > 2 else "/tmp/rend8"

CSS = """
*{box-sizing:border-box;margin:0;padding:0}
body{font-family:Inter,'Inter Display',Arial,sans-serif;color:#1d2330;background:#fff;-webkit-font-smoothing:antialiased}
#d{width:672px;padding:22px 22px 24px;background:#fff}
h1{font-size:17px;font-weight:700;margin-bottom:16px;letter-spacing:-.01em}
.box{border:1.5px solid #c9cdd4;border-radius:9px;padding:9px 12px;font-size:13px;background:#fff;line-height:1.35}
.acc{border-color:#2f6fde;background:#e9f1fd}
.grey{background:#eef0f2;border-color:#cfd3d9}
.warm{background:#fdf1e7;border-color:#e3a06b}
.green{background:#e8f6ee;border-color:#4fa476}
.b{font-weight:650}
.s{font-size:11.5px;color:#5a6270}
.mono{font-family:'DejaVu Sans Mono',monospace;font-size:12px}
.row{display:flex;gap:10px;align-items:stretch}
.col{display:flex;flex-direction:column;gap:10px}
.lbl{font-size:12px;color:#5a6270;font-weight:600;text-transform:none;letter-spacing:.01em}
.arrow{color:#3a4250;font-size:12px}
.c{text-align:center}
svg text{font-family:Inter,Arial,sans-serif}
"""

D = {}
def step(n, title, body, cls=""):
    return (f'<div class="box {cls}" style="display:flex;gap:12px;align-items:flex-start">'
            f'<div style="flex:none;width:24px;height:24px;border-radius:50%;background:#2f6fde;color:#fff;font-weight:700;font-size:12.5px;display:flex;align-items:center;justify-content:center">{n}</div>'
            f'<div><span class="b">{title}</span><br><span class="s">{body}</span></div></div>')

exec(open(Path(__file__).resolve().parent / 'part8_defs.py').read())
import os
async def main():
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"])
        pg = await b.new_page(device_scale_factor=2, viewport={"width": 720, "height": 900})
        for wid, body in D.items():
            await pg.set_content(f"<html><head><style>{CSS}</style></head><body><div id='d'>{body}</div></body></html>")
            await pg.wait_for_timeout(120)
            await (await pg.query_selector("#d")).screenshot(path=str(OUT / f"{wid}.png"))
            print(wid)
        await b.close()

asyncio.run(main())
