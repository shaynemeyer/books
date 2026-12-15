"""Part II diagrams (Chapters 12 to 19), keyed by figure id."""
from part1_defs import CODE, DOWN, band, box, line_of, marker

D = {}


# Chapter 12: concept map
D["6d358631-b484"] = "<h1>Chapter 12 at a glance: where values live, and how they're laid out</h1>" + DOWN.join([
    band("Where values live (12.1 and 12.2)",
         box("The stack", "One frame for each call that's running, given back when the call returns", "blue"),
         box("The heap", "Any size, for as long as the program needs it, through the global allocator", "blue")),
    band("How a value is arranged (12.3 and 12.4)",
         box("Alignment and padding", "Where each field may start, and the gaps that follow", "acc"),
         box("repr attributes", "Ask for a layout you can rely on, such as C's", "acc")),
    band("Types without a fixed size (12.5)",
         box("Sized and unsized types", "Slices, str and dyn Trait, and the wide pointers that reach them", "warm")),
    band("Check it (12.6)",
         box("Measure, then change", "size_of and align_of, and the cost of a field order", "grey")),
    band("Put it together (12.7)",
         box("Project B starts", "The bytes of one key-value record on disk", "green")),
])


# Chapter 12: call frames during two calls
FRAMES = [("main", "line", "…ac0", 0), ("report", "label", "…a00", 1), ("count_words", "words", "…968", 2)]
TOP, HEIGHTS = 66, [60, 52, 52]


def frame_rects(x, active, depth):
    parts, y = [], TOP
    for i, (name, local, at, _) in enumerate(FRAMES):
        h = HEIGHTS[i]
        if i <= depth:
            color = "acc" if i == active else "blue"
            parts.append(f'<rect x="{x}" y="{y}" width="176" height="{h}" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
                         + line_of(x + 10, y + 20, name, 12.5, "ink", 650, CODE)
                         + line_of(x + 10, y + 40, f"{local} at {at}", 12, "muted", 400, CODE))
        else:
            parts.append(f'<rect x="{x}" y="{y}" width="176" height="{h}" fill="none" stroke="var(--svg-stroke)" stroke-width="1.2" stroke-dasharray="4 3"/>'
                         + line_of(x + 10, y + 30, "free, not cleared", 12))
        y += h
    return "".join(parts)


def snapshot(x, title, active, depth, note):
    return line_of(x, 50, title, 12.5, "ink", 650) + frame_rects(x, active, depth) + line_of(x, 252, note, 11.5)


D["edb5529e-6ab2"] = """<h1>Each call gets a frame below its caller's, and gives it back</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + marker("down12") + "".join([
    line_of(2, 14, "Dev build on Apple silicon. Addresses end in the digits shown.", 12),
    snapshot(44, "In the first count_words", 2, 2, "Three frames"),
    snapshot(244, "Back in main", 0, 0, "report has returned"),
    snapshot(444, "In the second count_words", 2, 2, "The same places again"),
    '<path d="M16 70 V226" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#down12)"/>',
    '<text x="12" y="150" transform="rotate(-90 12 150)" text-anchor="middle" font-size="11" fill="var(--svg-muted)">lower addresses</text>',
    line_of(2, 274, "Each frame holds the function's locals. On Arm, it also holds the return address"),
    line_of(2, 292, "and the address of the caller's frame, which together form a frame record."),
]) + "</svg>"


# Chapter 12: three thread stacks and their guard pages
MIB = 26


def stack_bar(x, title, size_note, mib, used, overflow=False):
    h, guard = mib * MIB, 8
    fill_h = min(used * MIB, h)
    parts = [line_of(x, 50, title, 12.5, "ink", 650), line_of(x, 66, size_note, 11.5),
             f'<rect x="{x}" y="80" width="150" height="{h}" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
             f'<rect x="{x}" y="80" width="150" height="{fill_h}" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
             f'<rect x="{x}" y="{80 + h}" width="150" height="{guard}" fill="var(--svg-red)"/>',
             line_of(x + 158, 88 + h, "guard", 11)]
    if overflow:
        parts.append(f'<rect x="{x}" y="{80 + h}" width="150" height="{guard}" fill="none" stroke="var(--svg-ink)" stroke-width="2"/>')
        parts.append(line_of(x, 110 + h, "2,000 calls reach the guard:", 11.5, "ink", 650))
        parts.append(line_of(x, 126 + h, "message, then abort", 11.5, "ink", 650))
    else:
        parts.append(line_of(x + 8, 80 + fill_h / 2 + 4, "2,000 calls", 11.5, "ink", 650))
    return "".join(parts)


D["822af358-a3d3"] = """<h1>Every thread has its own stack, with a guard page at the end</h1>
<svg viewBox="0 0 628 306" width="628" height="306">""" + "".join([
    line_of(2, 14, "Stacks to scale, guard pages enlarged. 2,000 calls of descend need about 2.2 MiB.", 12),
    stack_bar(2, "main thread", "8,176 KiB, set by macOS", 8176 / 1024, 2.17),
    stack_bar(214, "thread::spawn", "2 MiB, Rust's default", 2, 2.17, overflow=True),
    stack_bar(426, "Builder::stack_size", "4 MiB, as asked for", 4, 2.17),
]) + "</svg>"
