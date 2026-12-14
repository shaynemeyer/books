"""The library page (index.html). Called by build.py."""
import hashlib
import html

from themes import card_vars, inline_vars, stack_html

SITE_TITLE = "Shayne Meyer's Online Books"
REPO = "https://github.com/shaynemeyer/books"

ICON = {
    "link": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.7 1.7"/><path d="M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7"/></svg>',
    "search": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="6.5"/><path d="m16 16 4.5 4.5"/></svg>',
    "diagram": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><rect x="3" y="3" width="7" height="6" rx="1.5"/><rect x="14" y="3" width="7" height="6" rx="1.5"/><rect x="8.5" y="15" width="7" height="6" rx="1.5"/><path d="M6.5 9v3h11V9M12 12v3"/></svg>',
    "code": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m8 7-5 5 5 5M16 7l5 5-5 5"/></svg>',
    "github": '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M12 2a10 10 0 0 0-3.2 19.5c.5.1.7-.2.7-.5v-1.7c-2.8.6-3.4-1.3-3.4-1.3-.5-1.2-1.1-1.5-1.1-1.5-.9-.6.1-.6.1-.6 1 .1 1.5 1 1.5 1 .9 1.5 2.4 1.1 2.9.8.1-.6.4-1.1.6-1.3-2.2-.3-4.6-1.1-4.6-5 0-1.1.4-2 1-2.7-.1-.3-.4-1.3.1-2.7 0 0 .8-.3 2.8 1a9.6 9.6 0 0 1 5 0c1.9-1.3 2.8-1 2.8-1 .5 1.4.2 2.4.1 2.7.6.7 1 1.6 1 2.7 0 3.9-2.3 4.7-4.6 5 .4.3.7.9.7 1.9V21c0 .3.2.6.7.5A10 10 0 0 0 12 2Z"/></svg>',
    "arrow": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14M13 6l6 6-6 6"/></svg>',
    "app": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="5" width="16" height="14" rx="2"/><path d="M4 9h16M8 13l2 2 4-4"/></svg>',
    "menu": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M4 7h16M4 12h16M4 17h16"/></svg>',
}

# Little books that drift up through the hero background (closed, bookmarked, open).
MINI_BOOKS = (
    '<svg width="28" height="28" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">'
    '<path d="M4 19.5V4.5A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v14H6.5A2.5 2.5 0 0 0 4 19.5Z" fill="currentColor" fill-opacity=".2" stroke="none"/>'
    '<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/>'
    '<path d="M8.5 7h7M8.5 10.5h4.5"/></svg>',
    '<svg width="28" height="28" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">'
    '<path d="M4 19.5V4.5A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v14H6.5A2.5 2.5 0 0 0 4 19.5Z" fill="currentColor" fill-opacity=".2" stroke="none"/>'
    '<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/>'
    '<path d="M13 2v7l2-1.5L17 9V2" fill="currentColor" fill-opacity=".35"/></svg>',
    '<svg width="28" height="28" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">'
    '<path d="M2 5.5A1.5 1.5 0 0 1 3.5 4h5A3.5 3.5 0 0 1 12 7.5 3.5 3.5 0 0 1 15.5 4h5A1.5 1.5 0 0 1 22 5.5V16a1.5 1.5 0 0 1-1.5 1.5h-6c-1.3 0-2.1.7-2.5 1.7-.4-1-1.2-1.7-2.5-1.7h-6A1.5 1.5 0 0 1 2 16V5.5Z" fill="currentColor" fill-opacity=".18"/>'
    '<path d="M12 7.5V19"/>'
    '<path d="M5.5 8.5h3M5.5 12h3M15.5 8.5h3M15.5 12h3" stroke-opacity=".75"/></svg>',
)


def _cover(meta, cls=""):
    """A book cover: the book's own architecture stack over its title, in the book's colors."""
    theme = meta.get("theme")
    words = "<br>".join(html.escape(w) for w in meta["title"].split(" ", 1))
    style = f' style="{inline_vars(theme)}"' if theme else ""
    art = stack_html(theme) if theme else ""
    return (f'<div class="cover3d {cls}" aria-hidden="true"><div class="c-front"{style}>{art}<b>{words}</b>'
            f'<i>{html.escape(meta["subtitle"])}</i><span>{html.escape(meta["author"])}</span></div>'
            f'<div class="c-pages"></div></div>')


def build_library(root, books, long_date, theme_head="", theme_button=""):
    lead_meta, lead = books[0]
    total = lambda k: sum(s[k] for _, s in books)
    slug = lead_meta["slug"]
    hero = lead_meta["showcase"]["hero"]

    cards = []
    for meta, st in books:
        cv = card_vars(meta.get("theme"))
        cards.append(f"""<article class="bookcard"{f' style="{cv}"' if cv else ""}>
<a class="bookcard-cover" href="{meta["slug"]}/" tabindex="-1">{_cover(meta)}</a>
<h3><a href="{meta["slug"]}/">{html.escape(meta["title"])}</a></h3>
<p class="bookcard-sub">{html.escape(meta["subtitle"])}</p>
<p class="bookcard-desc">{html.escape(meta["description"])}</p>
<p class="bookcard-facts">{st["chapters"]} chapters, {st["diagrams"]} diagrams, {st["sources"]} sources. Updated {long_date(meta["date"])}.</p>
<a class="btn primary" href="{meta["slug"]}/">Start reading {ICON["arrow"]}</a>
</article>""")

    # Floating little books in the hero, subtly tinted with the catalog's own book colors.
    palette = [m.get("theme", {}).get("link_dark", "#C9CCFF") for m, _ in books] or ["#C9CCFF"]
    slots = [
        # (variant, x%, delay_s, duration_s, scale, start_rot, drift_rot, drift_x)
        (0, 6, -3, 21, 1.0, -14, 14, 14),
        (2, 18, -12, 25, 0.9, 10, -12, -12),
        (1, 31, -7, 22, 1.15, -9, 12, 10),
        (0, 47, -18, 26, 0.88, 13, -15, -14),
        (2, 62, -5, 20, 1.05, -11, 13, 12),
        (1, 74, -15, 24, 0.92, 9, -11, -10),
        (0, 88, -1, 23, 1.1, -15, 16, -12),
        (2, 95, -11, 27, 0.85, 12, -14, 10),
    ]
    float_books = "".join(
        f'<span class="float-book" style="--x:{x}%;--d:{d}s;--t:{t}s;--s:{sc};--r:{r}deg;--dr:{dr}deg;--dx:{dx}px;--c:{palette[i % len(palette)]}">'
        f'{MINI_BOOKS[v]}</span>'
        for i, (v, x, d, t, sc, r, dr, dx) in enumerate(slots)
    )

    sample = ""
    app_excerpt = (f'<div class="excerpt">{lead["app_html"]}<p class="hint">Every chapter closes with a box like this, '
                   'so you know what to change in your own code.</p></div>') if lead.get("app_html") else ""
    if lead.get("diagram"):
        w, h = lead["diagram_size"]
        alt = html.escape(lead["diagram_caption"], quote=True)
        if lead.get("diagram_dark_size"):
            wd, hd = lead["diagram_dark_size"]
            fig_html = (f'<figure class="inside-fig has-dark"><div class="inside-frame">'
                        f'<img class="d-light" src="{slug}/img/{lead["diagram"]}.png" width="{w}" height="{h}" alt="{alt}" loading="lazy">'
                        f'<img class="d-dark" src="{slug}/img/{lead["diagram"]}-dark.png" width="{wd}" height="{hd}" alt="{alt}" loading="lazy">'
                        f'</div><figcaption>{lead["diagram_caption"]}</figcaption></figure>')
        else:
            fig_html = (f'<figure class="inside-fig"><div class="inside-frame">'
                        f'<img src="{slug}/img/{lead["diagram"]}.png" width="{w}" height="{h}" alt="{alt}" loading="lazy">'
                        f'</div><figcaption>{lead["diagram_caption"]}</figcaption></figure>')
        sample = f"""<section class="inside" id="inside"><div class="wrap">
<h2>See a page before you start</h2>
<p class="sub">These are real excerpts from {html.escape(lead_meta["title"])}, styled the way they appear in the book.</p>
<div class="inside-grid">
<div class="inside-text">
<div class="excerpt"><p class="excerpt-label">{html.escape(hero["excerpt_label"])}</p>{lead["sample_p"]}<p class="hint">Hover a number to see the source, or click it to open the reference.</p></div>
<div class="excerpt">{lead["dig_html"]}<p class="hint">{html.escape(hero["dig_hint"])}</p></div>
{app_excerpt}
</div>
{fig_html}
</div></div></section>"""

    css_v = hashlib.sha256((root / "assets" / "library.css").read_bytes()).hexdigest()[:8]

    page = f"""<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{SITE_TITLE}</title>
<meta name="description" content="Long-form technical books edited by Shayne Meyer, free to read online. Every claim cites its source.">
<meta property="og:title" content="{SITE_TITLE}">
<meta property="og:description" content="Long-form technical books, free to read online. Every claim cites its source.">
<link rel="icon" href="assets/favicon.svg" type="image/svg+xml">
<link rel="preload" href="assets/fonts/archivo.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="assets/library.css?v={css_v}">
{theme_head}
</head>
<body>
<nav><div class="wrap">
<a class="brand" href="#top"><img src="assets/favicon.svg" alt="">{SITE_TITLE}</a>
<div class="nav-tools">
<ul class="navlinks"><li><a href="#books">Books</a></li><li><a href="#how">How they're made</a></li><li><a href="#inside">Inside</a></li><li><a href="{REPO}">GitHub</a></li></ul>
{theme_button}
<details class="menu"><summary aria-label="Menu">{ICON["menu"]}</summary><ul><li><a href="#books">Books</a></li><li><a href="#how">How they're made</a></li><li><a href="#inside">Inside</a></li><li><a href="{REPO}">GitHub</a></li></ul></details>
</div>
</div></nav>

<header class="hero" id="top">
<div class="float-books" aria-hidden="true">{float_books}</div>
<div class="wrap">
<div class="hero-text">
<a class="pill" href="{slug}/"><b>New</b>{html.escape(lead_meta["title"])}, {lead["chapters"]} chapters</a>
<h1>Deep technical books you can check line by line</h1>
<p class="lead">Long-form guides to how systems work underneath. Every claim links to the source it came from, and every gap is marked so you know where to dig.</p>
<div class="cta"><a class="btn primary" href="{slug}/">Read {html.escape(lead_meta["title"])} {ICON["arrow"]}</a>
<a class="btn ghost" href="{REPO}">{ICON["github"]} View on GitHub</a></div>
</div>
<div class="hero-art">
<a class="hero-book" href="{slug}/" aria-label="Open {html.escape(lead_meta["title"])}">{_cover(lead_meta, "big")}</a>
<span class="chip chip-cite"><i>[{hero["cite_num"]}]</i> {html.escape(hero["cite_label"])}</span>
<span class="chip chip-dig">{ICON["search"]} Dig deeper: {html.escape(hero["dig_label"])}</span>
<span class="chip chip-fig">{ICON["diagram"]} {lead["diagrams"]} diagrams</span>
</div>
</div>
</header>

<section class="stats"><div class="wrap">
<div class="stat"><b>{len(books)}</b><span>{"book" if len(books) == 1 else "books"} so far</span></div>
<div class="stat"><b>{total("chapters")}</b><span>chapters</span></div>
<div class="stat"><b>{total("diagrams")}</b><span>diagrams</span></div>
<div class="stat"><b>{total("citations")}</b><span>linked citations</span></div>
</div></section>

<section id="books"><div class="wrap">
<h2>The books</h2>
<p class="sub">Free to read, no sign-up. Each one opens on a cover and a clickable map of its parts.</p>
<div class="shelf">{"".join(cards)}</div>
</div></section>

<section class="how" id="how"><div class="wrap">
<h2>How these books are made</h2>
<p class="sub">What you can expect from every book on this site.</p>
<div class="grid">
<div class="card"><div class="icon i1">{ICON["link"]}</div><h3>Every claim is cited</h3><p>Facts carry a numbered citation that links to the reference list. Nothing is filled in from memory.</p></div>
<div class="card"><div class="icon i2">{ICON["search"]}</div><h3>Gaps are marked</h3><p>Where public sources stop, an amber "Dig deeper" box says what is missing and where to look next.</p></div>
<div class="card"><div class="icon i5">{ICON["app"]}</div><h3>Every chapter ends with your app</h3><p>A green "What this means for your app" box turns each chapter into concrete steps for the software you write.</p></div>
<div class="card"><div class="icon i3">{ICON["diagram"]}</div><h3>Diagrams where they help</h3><p>Boot chains, call paths and memory layers are drawn, not just described.</p></div>
<div class="card"><div class="icon i4">{ICON["code"]}</div><h3>Open source</h3><p>Each book is built from plain files in a public repository. Spot a mistake? Open an issue.</p></div>
</div>
</div></section>

{sample}

<footer><div class="wrap">
<a class="brand" href="#top"><img src="assets/favicon.svg" alt="">{SITE_TITLE}</a>
<p>Written by Claude Opus 5.5 and Gemini 4 Neon, edited by Shayne Meyer. Built with a small Python script and hosted on GitHub Pages. Books are licensed under <a href="https://creativecommons.org/licenses/by/4.0/" rel="license">CC BY 4.0</a>, code under MIT.</p>
<ul><li><a href="{REPO}">Repository</a></li><li><a href="{REPO}/issues">Report a mistake</a></li><li><a href="#top">Back to top</a></li></ul>
</div></footer>
<script src="assets/theme.js"></script>
</body></html>
"""
    (root / "index.html").write_text(page)
