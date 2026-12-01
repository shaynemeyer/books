"""Per-book look and feel, read from the "theme" block in each book.json.

A theme sets the cover colours, the display typeface, the link colour and the
architecture stack drawn on the book's library cover. Colour pairs were chosen
to pass WCAG AA (4.5:1 for text). Books without a theme keep the default indigo.
"""
import html

# Dark-mode page colours shared by every themed book; only the accent changes.
DARK = {"--paper": "#111315", "--page": "#181A1D", "--ink": "#E6E7EA", "--graphite": "#A7ACB4",
        "--rule": "#2B2F35", "--hover": "#23262B", "--code-bg": "#22252A", "--code-ink": "#E2E4E8",
        "--zebra": "#1C1F23", "--muted-num": "#7F858E", "--heading": "#EDEEF0"}
FONTS = {
    "Fraunces": '"Fraunces",Georgia,serif',
    "Roboto Flex": '"Roboto Flex","Roboto",Arial,sans-serif',
    "Bricolage Grotesque": '"Bricolage Grotesque","Helvetica Neue",Arial,sans-serif',
    "JetBrains Mono": '"JetBrains Mono",Menlo,monospace',
    # Apple's own typeface is shown on Apple devices; other systems get their UI font.
    "system": '-apple-system,BlinkMacSystemFont,system-ui,"Segoe UI","Helvetica Neue",Arial,sans-serif',
}


def _mix(a, b, t):
    """Blend colour a into colour b; t is the share of a."""
    ca = [int(a[i:i + 2], 16) for i in (1, 3, 5)]
    cb = [int(b[i:i + 2], 16) for i in (1, 3, 5)]
    return "#" + "".join("%02X" % round(x * t + y * (1 - t)) for x, y in zip(ca, cb))


def _decl(d):
    return ";".join(f"{k}:{v}" for k, v in d.items())


def cover_vars(theme):
    """The --cv-* custom properties and type settings for a cover."""
    c, t = theme["cover"], theme["type"]
    return {
        "--cv-bg": c["bg"], "--cv-title": c["title"], "--cv-text": c["text"], "--cv-muted": c["muted"],
        "--cv-accent": c["accent"], "--cv-line": c["line"], "--cv-grid": c["grid"],
        "--cv-band": c["band"], "--cv-band-hover": c["band_hover"], "--cv-band-ink": c["band_ink"],
        "--cv-band-muted": c["band_muted"], "--cv-light": c["light"], "--cv-light-ink": c["light_ink"],
        "--cv-radius": theme["radius"], "--display": FONTS[t["font"]], "--d-weight": t["weight"],
        "--d-stretch": t["stretch"], "--h-stretch": t["heading_stretch"], "--d-track": t["tracking"],
        "--t-scale": str(t.get("cover_scale", 1)),
        "--ct-scale": str(t.get("page_scale", 1)),
    }


def book_style(theme):
    """A <style> block for a book page: cover colours, type, links, and dark mode."""
    if not theme:
        return ""
    link, link_dark, deep = theme["link"], theme["link_dark"], theme["deep"]
    light = dict(cover_vars(theme), **{"--indigo": link, "--indigo-deep": deep,
                                       "--indigo-tint": _mix(link, "#FFFFFF", .07),
                                       "--sel": _mix(link, "#FFFFFF", .25)})
    dark = dict(DARK, **{"--indigo": link_dark, "--indigo-tint": _mix(link_dark, DARK["--page"], .16),
                         "--sel": _mix(link_dark, DARK["--page"], .35)})
    return (f"<style>:root{{{_decl(light)}}}"
            f":root[data-theme=dark]{{{_decl(dark)}}}"
            f"@media (prefers-color-scheme:dark){{:root:not([data-theme=light]){{{_decl(dark)}}}}}</style>")


def stack_html(theme):
    """The architecture stack for the library cover: light rows are user space, filled rows the kernel."""
    rows = []
    for row in theme["stack"]:
        cls = "k" if row.get("kernel") else "u"
        cells = "".join(f"<span>{html.escape(c)}</span>" for c in row["cells"])
        rows.append(f'<div class="s-row {cls}">{cells}</div>')
    return '<div class="s-stack">' + "".join(rows) + "</div>"


def inline_vars(theme):
    return html.escape(_decl(cover_vars(theme)), quote=True) if theme else ""


def card_vars(theme):
    """Colours for a book's card on the library page: its links, buttons and cover backdrop."""
    if not theme:
        return ""
    d = {"--cv-band": theme["cover"]["band"], "--bk-link": theme["link"],
         "--bk-link-dark": theme["link_dark"], "--bk-deep": theme["deep"]}
    return html.escape(_decl(d), quote=True)

