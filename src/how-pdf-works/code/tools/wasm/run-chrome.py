#!/usr/bin/env python3
"""Load index.html in Chrome through Playwright and extract a PDF's text.

    python3 tools/wasm/run-chrome.py pdf_wasm.wasm FILE.pdf [SCREENSHOT.png]

Serves this folder, the .wasm and the PDF on a local port, opens the page,
has it fetch the PDF and prints what the module returns."""
import http.server, json, shutil, sys, tempfile, threading
from pathlib import Path
from playwright.sync_api import sync_playwright

def main():
    wasm, pdf = Path(sys.argv[1]), Path(sys.argv[2])
    root = Path(tempfile.mkdtemp())
    for f in ("index.html", "pdf.mjs"):
        shutil.copy(Path(__file__).parent / f, root / f)
    shutil.copy(wasm, root / "pdf_wasm.wasm")
    shutil.copy(pdf, root / "input.pdf")
    class Quiet(http.server.SimpleHTTPRequestHandler):
        extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".mjs": "text/javascript", ".wasm": "application/wasm"}
        def log_message(self, *a):
            pass
    handler = lambda *a: Quiet(*a, directory=str(root))
    httpd = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=httpd.serve_forever, daemon=True).start()
    with sync_playwright() as p:
        b = p.chromium.launch()
        page = b.new_page(viewport={"width": 760, "height": 300}, device_scale_factor=2)
        page.goto(f"http://127.0.0.1:{httpd.server_port}/index.html")
        page.wait_for_function("window.show !== undefined")
        # The page fetches the PDF itself: passing megabytes through
        # evaluate() as a JSON array runs out of memory.
        r = page.evaluate("""async () => {
            const bytes = new Uint8Array(await (await fetch("input.pdf")).arrayBuffer());
            const r = await window.show(bytes);
            return [r.pages, r.text, r.ms];
        }""")
        if len(sys.argv) > 3:
            page.screenshot(path=sys.argv[3])
        sys.stdout.write(r[1])
        print(f"pages {r[0]}, {r[2]:.1f} ms in {b.version}", file=sys.stderr)
        b.close()
    httpd.shutdown()

if __name__ == "__main__":
    main()
