#!/usr/bin/env python3
"""Build the books site.

For every folder in src/ that has a book.json and an export.html (the HTML
export of the Claude Doc), write <slug>/index.html. Diagrams live in
<slug>/img/<widget-id>.png. Then write the library page, index.html.

Usage: python3 tools/build.py      (run from the repo root; standard library only)
"""
import html, json, re, struct, sys
from datetime import date
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from library import build_library  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
strip = lambda s: re.sub(r"<[^>]+>", "", s)
ROMAN = re.compile(r"Part ([IVX]+): (.*)")
CHAPTER = re.compile(r"Chapter (\d+): (.*)")


def num_span(num, cls):
    if not num:
        return ""
    return f'<span class="{cls}">{num}</span>' if cls else f"<span>{num}</span>"


def png_size(path):
    w, h = struct.unpack(">II", path.read_bytes()[16:24])
    return w, h


def long_date(iso):
    d = date.fromisoformat(iso)
    return f"{d:%B} {d.day}, {d.year}"


def byline(meta):
    """Cover byline; names the model when book.json sets written_with."""
    if "written_with" in meta:
        return f'{meta["author"]}, editor<br>Written with {meta["written_with"]}'
    return meta["author"]


def colophon(meta):
    """Footer: how the book was made (if AI-written), credit and licence."""
    year, author, repo = meta["date"][:4], meta["author"], meta["repo"]
    licence = ('Text and diagrams licensed under <a href="https://creativecommons.org/licenses/by/4.0/" '
               f'rel="license">CC BY 4.0</a>. <a href="{repo}">Source on GitHub</a>.')
    if "written_with" not in meta:
        return f'<footer class="licence">© {year} {author}. {licence}</footer>'
    return (f'<footer class="licence"><p><b>How this book was made.</b> This book was written by '
            f'{meta["written_with"]}, an AI model, under the direction of {author}, who chose the topics '
            'and structure and edited the result. Claims link to their sources so you can check them. '
            f'If you find an error, please <a href="{repo}/issues">report it</a>.</p>'
            f'<p>Edited by {author}, {year}. {licence}</p></footer>')


def build_book(meta, body, out):
    stats = {}

    body = body.replace("es_new_descendants_client(<em>:</em>:)", "es_new_descendants_client(_:_:)")
    # The cover replaces the doc title and byline.
    body = re.sub(r'^\s*<h1 id="[^"]*">.*?</h1>\s*<p><time.*?</p>', "", body, count=1, flags=re.S)

    # Diagrams.
    missing = []
    def fig(m):
        wid, cap = m.group(1), m.group(2)
        img = out / "img" / f"{wid}.png"
        if not img.exists():
            missing.append(wid)
            return m.group(0)
        w, h = png_size(img)
        alt = html.escape(strip(cap), quote=True)
        return (f'<figure class="diagram"><img src="img/{wid}.png" width="{w}" height="{h}" alt="{alt}" decoding="async">'
                f"<figcaption>{cap}</figcaption></figure>")
    body, stats["diagrams"] = re.subn(r'<figure data-embed="node/([0-9a-f-]+)"><figcaption>(.*?)</figcaption></figure>', fig, body)
    if missing:
        sys.exit(f"{meta['slug']}: no image in img/ for diagrams {missing}")

    body = re.sub(r"<blockquote>(\s*<p><strong>Dig deeper)", r'<blockquote class="dig">\1', body)
    body = re.sub(r"<blockquote>(\s*<p><strong>What this means for your app)", r'<blockquote class="app">\1', body)
    body = body.replace("<table>", '<div class="table-wrap"><table>').replace("</table>", "</table></div>")

    # References get anchors; [n] citations in the text link to them.
    ri = body.find('id="references"')
    head, refs = (body[:ri], body[ri:]) if ri >= 0 else (body, "")
    reftext = {}
    def olfix(m):
        start = int(m.group(1) or 1)
        out_items = []
        for k, item in enumerate(re.findall(r"<li>(.*?)</li>", m.group(2), flags=re.S)):
            n = start + k
            reftext[n] = html.unescape(strip(item)).strip()
            out_items.append(f'<li id="ref-{n}" value="{n}">{item}</li>')
        return f'<ol class="refs" start="{start}">' + "".join(out_items) + "</ol>"
    refs = re.sub(r'<ol(?: start="(\d+)")?>(.*?)</ol>', olfix, refs, flags=re.S)
    def cite(text):
        def one(m):
            n = int(m.group(1))
            if n not in reftext:
                return m.group(0)
            t = html.escape(reftext[n][:180], quote=True)
            return f'[<a class="cite" href="#ref-{n}" title="{t}">{n}</a>]'
        return re.sub(r"\[(\d{1,3})\]", one, text)
    pieces = re.split(r"(<pre>.*?</pre>|<code>.*?</code>|<[^>]+>)", head, flags=re.S)
    head = "".join(p if p.startswith("<") else cite(p) for p in pieces)
    stats["citations"] = head.count('class="cite"')
    stats["sources"] = len(reftext)
    body = head + refs

    # Parts (h1) and chapters (h2).
    front, parts = [], []
    for m in re.finditer(r'<h1 id="([^"]+)">(.*?)</h1>|<h2 id="([^"]+)">(.*?)</h2>', body):
        if m.group(1):
            t = strip(m.group(2)); pm = ROMAN.match(t)
            parts.append({"id": m.group(1), "num": pm.group(1) if pm else "", "name": pm.group(2) if pm else t, "chapters": []})
        else:
            t = strip(m.group(4)); cm = CHAPTER.match(t)
            ch = {"id": m.group(3), "num": cm.group(1) if cm else "", "title": cm.group(2) if cm else t}
            (parts[-1]["chapters"] if parts else front).append(ch)
    stats["chapters"] = sum(1 for p in parts for c in p["chapters"] if c["num"])

    def part_header(m):
        p = next(x for x in parts if x["id"] == m.group(1))
        chs = "".join(f'<li><a href="#{c["id"]}">{num_span(c["num"], "")}{c["title"]}</a></li>' for c in p["chapters"])
        label = f'Part {p["num"]}' if p["num"] else "Back matter"
        return (f'<section class="part-open" id="{p["id"]}"><div class="part-num" aria-hidden="true">{p["num"] or "+"}</div>'
                f'<div class="part-body"><p class="part-label">{label}</p><h1>{p["name"]}</h1>'
                f'<ol class="part-chapters">{chs}</ol></div></section>')
    body = re.sub(r'<h1 id="([^"]+)">.*?</h1>', part_header, body)

    def chapter(m):
        t = strip(m.group(2)); cm = CHAPTER.match(t)
        if cm:
            return (f'<h2 id="{m.group(1)}" class="chapter"><span class="ch-num">Chapter {cm.group(1)}</span>'
                    f'<span class="ch-title">{cm.group(2)}</span></h2>')
        return f'<h2 id="{m.group(1)}" class="chapter"><span class="ch-title">{t}</span></h2>'
    body = re.sub(r'<h2 id="([^"]+)">(.*?)</h2>', chapter, body)

    # Sidebar.
    toc = [f'<li class="t-front"><a href="#{c["id"]}">{c["title"]}</a></li>' for c in front]
    for p in parts:
        toc.append(f'<li class="t-part"><a href="#{p["id"]}"><span class="t-num">{p["num"] or "+"}</span>{p["name"]}</a><ol>')
        toc += [f'<li><a href="#{c["id"]}">{num_span(c["num"], "t-ch")}{c["title"]}</a></li>' for c in p["chapters"]]
        toc.append("</ol></li>")
    toc_html = (f'<nav id="toc" aria-label="Contents"><a class="toc-home" href="../">All books</a>'
                f'<a class="toc-book" href="#top">{meta["title"]}</a><ol>' + "".join(toc) + "</ol></nav>")

    # Cover: the parts in reading order, each band sized by chapter count.
    bands = []
    for i, p in enumerate(x for x in parts if x["num"]):
        nums = [int(c["num"]) for c in p["chapters"] if c["num"]]
        rng = f"Chapter {nums[0]}" if len(nums) == 1 else f"Chapters {nums[0]}–{nums[-1]}"
        bands.append(f'<a class="band" href="#{p["id"]}" style="--n:{len(p["chapters"])};--i:{i}">'
                     f'<span class="b-num">{p["num"]}</span><span class="b-name">{p["name"]}</span><span class="b-rng">{rng}</span></a>')
    title_html = "<br>".join(html.escape(w) for w in meta["title"].split(" ", 1))
    cover = f"""<header class="cover" id="top">
<div class="cover-text">
<p class="cover-kicker">{meta["kicker"]}</p>
<h1 class="cover-title">{title_html}</h1>
<p class="cover-sub">{meta["subtitle"]}</p>
<p class="cover-meta">{byline(meta)}<br><time datetime="{meta["date"]}">{long_date(meta["date"])}</time></p>
<p class="cover-facts">{stats["chapters"]} chapters, {stats["diagrams"]} diagrams and {stats["sources"]} cited sources. Every claim links to the source it came from.</p>
</div>
<div class="stack" aria-label="The parts of the book">{"".join(bands)}</div>
</header>"""

    page = f"""<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{html.escape(meta["full_title"])}</title>
<meta name="description" content="{html.escape(meta["description"], quote=True)}">
<link rel="icon" href="../assets/favicon.svg">
<link rel="preload" href="../assets/fonts/source-serif-4.woff2" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="../assets/fonts/archivo.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="../assets/book.css">
</head>
<body><div id="progress"></div>
{cover}
<button id="menu" aria-expanded="false" aria-controls="toc">Contents</button>
<div class="layout">{toc_html}<main>
{body}
{colophon(meta)}
</main></div>
<button id="totop">Back to top</button>
<script src="../assets/book.js"></script>
</body></html>
"""
    (out / "index.html").write_text(page)

    # Material for the library page, taken from the finished book.
    slug = meta["slug"]
    show = meta.get("showcase", {})
    stats["parts"] = [{"id": p["id"], "num": p["num"], "name": p["name"],
                       "chapters": [c["num"] for c in p["chapters"] if c["num"]]} for p in parts if p["num"]]
    digs = re.findall(r'<blockquote class="dig">.*?</blockquote>', body, flags=re.S)
    want = show.get("callout_contains", "")
    stats["dig_html"] = next((d for d in digs if want and want in d), digs[0] if digs else "")
    m = re.search(r'<h2 id="%s"[^>]*>.*?</h2>\s*(<p>.*?</p>)' % re.escape(show.get("paragraph_after", "")), body, flags=re.S)
    stats["sample_p"] = m.group(1) if m else ""
    stats["sample_from"] = show.get("paragraph_after", "")
    for k in ("dig_html", "sample_p"):
        stats[k] = stats[k].replace('href="#', f'href="{slug}/#')
    stats["diagram"] = show.get("diagram")
    if stats["diagram"]:
        w, h = png_size(out / "img" / f'{stats["diagram"]}.png')
        stats["diagram_size"] = (w, h)
        cap = re.search(r'<img src="img/%s\.png"[^>]*><figcaption>(.*?)</figcaption>' % re.escape(stats["diagram"]), body)
        stats["diagram_caption"] = cap.group(1) if cap else ""
    return stats




def main():
    books = []
    for src in sorted((ROOT / "src").iterdir()):
        if not (src / "book.json").exists():
            continue
        meta = json.loads((src / "book.json").read_text())
        out = ROOT / meta["slug"]
        out.mkdir(exist_ok=True)
        stats = build_book(meta, (src / "export.html").read_text(), out)
        books.append((meta, stats))
        print(f"{meta['slug']}: {stats['chapters']} chapters, {stats['diagrams']} diagrams, {stats['citations']} citations")
    books.sort(key=lambda b: (b[0]["date"], b[0].get("sequence", 0)), reverse=True)
    build_library(ROOT, books, long_date)
    print(f"index.html: {len(books)} book(s)")


if __name__ == "__main__":
    main()
