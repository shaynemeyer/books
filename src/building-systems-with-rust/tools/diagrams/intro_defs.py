"""Introduction figure: the five Parts and the chapters each project spans."""

D = {}

ROW, GAP, TOP = 62, 10, 44
PARTS = [
    ("Part I: Foundations", 1, 11),
    ("Part II: Memory and the OS", 12, 19),
    ("Part III: Concurrency", 20, 24),
    ("Part IV: Interop and Platforms", 25, 27),
    ("Part V: Production Systems", 28, 34),
]
PROJECTS = [
    ("A", "textkit", 2, 11, "blue"),
    ("B", "kvstore", 12, 19, "blue"),
    ("C", "diskmap", 16, 22, "warm"),
    ("D", "etl", 21, 24, "warm"),
    ("E", "archive", 25, 26, "blue"),
    ("F", "MCP server", 23, 33, "acc"),
]


def edge_y(chapter, end=False):
    """Top (or bottom) of a chapter's slot, scaled within its Part's row."""
    for i, (_, first, last) in enumerate(PARTS):
        if first <= chapter <= last:
            slot = (chapter - first + end) / (last - first + 1)
            return TOP + i * (ROW + GAP) + slot * ROW


def part(i, title, first, last):
    y = TOP + i * (ROW + GAP)
    return (f'<rect x="1" y="{y}" width="626" height="{ROW}" rx="9" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>'
            f'<text x="14" y="{y + 27}" font-size="13" font-weight="650" fill="var(--svg-ink)">{title}</text>'
            f'<text x="14" y="{y + 45}" font-size="11.5" fill="var(--svg-muted)">Chapters {first}-{last}</text>')


def project(i, letter, name, first, last, cls):
    x, y = 258 + 66 * i, edge_y(first)
    return (f'<text x="{x}" y="14" text-anchor="middle" font-size="13" font-weight="650" fill="var(--svg-ink)">{letter}</text>'
            f'<text x="{x}" y="30" text-anchor="middle" font-size="11.5" fill="var(--svg-muted)">{name}</text>'
            f'<rect x="{x - 22}" y="{y:.1f}" width="44" height="{edge_y(last, True) - y:.1f}" rx="6" fill="var(--{cls}-bg)" stroke="var(--{cls}-border)" stroke-width="1.5"/>'
            f'<text x="{x}" y="{(y + edge_y(last, True)) / 2 + 4:.1f}" text-anchor="middle" font-size="11.5" font-weight="650" fill="var(--svg-ink)">{first}-{last}</text>')


HEIGHT = TOP + len(PARTS) * (ROW + GAP) - GAP + 2
D["2c7e9f10-5ab3"] = f"""<h1>Five Parts, six projects</h1>
<svg viewBox="0 0 628 {HEIGHT}" width="628" height="{HEIGHT}">
{"".join(part(i, *p) for i, p in enumerate(PARTS))}{"".join(project(i, *p) for i, p in enumerate(PROJECTS))}</svg>
<div class="s" style="margin-top:10px">Each bar runs from the chapter where a project starts to the one where it is finished. Blue projects are building blocks, gold ones are applications built with them, and the MCP server is the capstone.</div>"""
