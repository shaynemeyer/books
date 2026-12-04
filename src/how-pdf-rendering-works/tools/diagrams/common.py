"""Shared light + dark diagram renderer for How PDF Rendering Works (1344 px wide, 2x).

Usage from buildN.py:
    from common import LIGHT_CSS, DARK_CSS, step, render_diagrams
    render_diagrams(D, OUT, modes=modes)
"""
import asyncio
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from PIL import Image

BASE_CSS = """
*{box-sizing:border-box;margin:0;padding:0}
body{font-family:Inter,'Inter Display',-apple-system,BlinkMacSystemFont,Arial,sans-serif;color:var(--ink);background:var(--bg);-webkit-font-smoothing:antialiased}
#d{width:672px;padding:22px 22px 24px;background:var(--bg)}
h1{font-size:17px;font-weight:700;margin-bottom:14px;letter-spacing:-.01em;color:var(--ink)}
.box{border:1.5px solid var(--box-border);border-radius:9px;padding:9px 12px;font-size:13px;background:var(--box-bg);line-height:1.35;color:var(--ink)}
.acc{border-color:var(--acc-border);background:var(--acc-bg)}
.blue{border-color:var(--blue-border);background:var(--blue-bg)}
.grey{background:var(--grey-bg);border-color:var(--grey-border)}
.warm{background:var(--warm-bg);border-color:var(--warm-border)}
.green{background:var(--green-bg);border-color:var(--green-border)}
.b{font-weight:650}
.s{font-size:11.5px;color:var(--muted)}
.mono{font-family:'DejaVu Sans Mono',Menlo,monospace;font-size:11.5px}
.row{display:flex;gap:10px;align-items:stretch}
.col{display:flex;flex-direction:column;gap:10px}
.lbl{font-size:12px;color:var(--muted);font-weight:600;letter-spacing:.01em}
.arrow{color:var(--arrow);font-size:13px;font-weight:700}
.c{text-align:center}
.step-badge{flex:none;width:24px;height:24px;border-radius:50%;background:var(--step-bg);color:var(--step-ink);font-weight:700;font-size:12.5px;display:flex;align-items:center;justify-content:center}
.embed-img{border:1px solid var(--img-border);border-radius:6px;display:block;background:#fff}
.embed-img.no-border{border:0}
.embed-img.crisp{image-rendering:pixelated}
.sep-top{border-top:1px solid var(--divider)}
svg text{font-family:Inter,-apple-system,Arial,sans-serif}
"""

LIGHT_VARS = """
:root{
  --bg:#fff;--ink:#142624;--muted:#4f5d5b;--arrow:#3a4a48;--divider:#e1e4e8;
  --box-bg:#fff;--box-border:#c9cdd4;
  --acc-bg:#e6f6f4;--acc-border:#0f766e;
  --blue-bg:#e9f1fd;--blue-border:#2f6fde;
  --grey-bg:#eef0f2;--grey-border:#cfd3d9;
  --warm-bg:#fdf1e7;--warm-border:#e3a06b;
  --green-bg:#e8f6ee;--green-border:#4fa476;
  --step-bg:#0f766e;--step-ink:#fff;
  --img-border:#cfd3d9;
  --svg-panel:#fafcfb;--svg-panel-border:#d5dcda;--svg-page:#fff;--svg-stroke:#8a9694;
  --svg-ink:#142624;--svg-muted:#4f5d5b;--svg-ctrl:#687775;--svg-poly:#9aa8a6;
  --svg-teal:#0f766e;--svg-teal-bg:#e6f6f4;--svg-red:#b3261e;--svg-blue:#2f6fde;
  --svg-warm:#e3a06b;--svg-warm-ink:#b36522;
  --grid-empty:#ffffff;--grid-fill:#0f766e;--grid-line:#d5dcda;
  --grid-text-lo:#142624;--grid-text-hi:#ffffff;
}
"""

DARK_VARS = """
:root{
  --bg:#181A1D;--ink:#E6E7EA;--muted:#A7ACB4;--arrow:#9AA3AE;--divider:#2E333B;
  --box-bg:#1F2227;--box-border:#363C46;
  --acc-bg:#132C2A;--acc-border:#2DD4BF;
  --blue-bg:#17253B;--blue-border:#5B9BF8;
  --grey-bg:#22262C;--grey-border:#3A414C;
  --warm-bg:#322316;--warm-border:#E5985A;
  --green-bg:#142D20;--green-border:#4CC38A;
  --step-bg:#14B8A6;--step-ink:#081B19;
  --img-border:#3F4652;
  --svg-panel:#1F2227;--svg-panel-border:#343A44;--svg-page:#252930;--svg-stroke:#6E7784;
  --svg-ink:#E6E7EA;--svg-muted:#A7ACB4;--svg-ctrl:#9AA3AE;--svg-poly:#6E7784;
  --svg-teal:#2DD4BF;--svg-teal-bg:#132C2A;--svg-red:#F87171;--svg-blue:#60A5FA;
  --svg-warm:#E5985A;--svg-warm-ink:#FBBF77;
  --grid-empty:#1F2329;--grid-fill:#14B8A6;--grid-line:#343A44;
  --grid-text-lo:#D4D8DF;--grid-text-hi:#081E1C;
}
"""

LIGHT_CSS = LIGHT_VARS + BASE_CSS
DARK_CSS = DARK_VARS + BASE_CSS


def step(n, title, body, cls=""):
    return (
        f'<div class="box {cls}" style="display:flex;gap:10px;align-items:flex-start">'
        f'<div class="step-badge">{n}</div>'
        f'<div><span class="b">{title}</span><br><span class="s">{body}</span></div></div>'
    )


def parse_args(default_out, default_rend, argv=None):
    args = list(sys.argv[1:] if argv is None else argv)
    modes = ["light", "dark"]
    if "--dark-only" in args:
        modes = ["dark"]
        args.remove("--dark-only")
    elif "--light-only" in args:
        modes = ["light"]
        args.remove("--light-only")
    out = Path(args[0]) if len(args) > 0 else Path(default_out)
    rend = args[1] if len(args) > 1 else default_rend
    return out, rend, modes


def _render_with_chrome(diagrams, out, modes):
    chrome = shutil.which("google-chrome") or "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
    with tempfile.TemporaryDirectory() as tmp:
        profile = Path(tmp) / "chrome-profile"
        for mode in modes:
            css = DARK_CSS if mode == "dark" else LIGHT_CSS
            suffix = "-dark" if mode == "dark" else ""
            for wid, body in diagrams.items():
                html_path = Path(tmp) / f"{wid}{suffix}.html"
                raw_png = Path(tmp) / f"{wid}{suffix}-raw.png"
                doc = (
                    f"<html><head><meta charset='utf-8'><style>{css}</style></head>"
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
                im.crop((0, 0, 1344, crop_h)).save(out / f"{wid}{suffix}.png")
                print(f"rendered {wid}{suffix} ({1344}x{crop_h})", flush=True)


async def _render_with_playwright(diagrams, out, modes):
    from playwright.async_api import async_playwright

    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"])
        pg = await b.new_page(device_scale_factor=2, viewport={"width": 720, "height": 1200})
        for mode in modes:
            css = DARK_CSS if mode == "dark" else LIGHT_CSS
            suffix = "-dark" if mode == "dark" else ""
            for wid, body in diagrams.items():
                await pg.set_content(f"<html><head><style>{css}</style></head><body><div id='d'>{body}</div></body></html>")
                await pg.wait_for_timeout(120)
                await (await pg.query_selector("#d")).screenshot(path=str(out / f"{wid}{suffix}.png"))
                print(f"rendered {wid}{suffix}", flush=True)
        await b.close()


def render_diagrams(diagrams, out, modes=("light", "dark")):
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    try:
        import playwright  # noqa: F401

        asyncio.run(_render_with_playwright(diagrams, out, modes))
    except ImportError:
        _render_with_chrome(diagrams, out, modes)
