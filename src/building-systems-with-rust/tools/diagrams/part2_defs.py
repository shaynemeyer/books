"""Part II diagrams (Chapters 12 to 19), keyed by figure id."""
from part1_defs import CODE, DOWN, NO, band, box, layer, line_of, marker, question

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


# Chapter 12: the path of one allocation
D["298be9f9-0b03"] = """<h1>Where a request for heap memory goes</h1>
<div class="row lbl" style="margin-bottom:6px"><div style="flex:1">Layer</div><div style="width:150px;text-align:right">In this section</div></div>
<div class="col" style="gap:0">""" + DOWN.join([
    layer("Your code", "Needs room whose size is known only when the program runs", "blue", "Box::new, String::from,<br>Vec::push"),
    layer("Box, String, Vec", "Work out a layout: a size in bytes and an alignment", "grey", "1,000 u32s: 4,000 bytes,<br>aligned to 4"),
    layer("The global allocator", "One for the whole program, chosen with #[global_allocator], or the standard library's default", "acc", "Counting sits here,<br>and passes requests on"),
    layer("System", "malloc, realloc and free on Unix; HeapAlloc and its relatives on Windows", "warm"),
    layer("The operating system", "Asked for more memory when the allocator runs short", "grey"),
]) + """</div>
<div class="s" style="margin-top:10px">Giving memory back takes the same path: dropping the Box, String or Vec calls dealloc.</div>"""


# Chapter 12: allocator calls for 1,000 pushes, before and after with_capacity
def request(y, call, size, color):
    width = max(3, size / 4096 * 400)
    return (line_of(2, y + 15, call, 12.5, "ink", 400, CODE)
            + f'<rect x="120" y="{y + 2}" width="{width}" height="18" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.2"/>'
            + line_of(128 + width, y + 15, f"{size:,} bytes", 12))


GROWTH = [("alloc", 16)] + [("realloc", 16 * 2 ** i) for i in range(1, 9)]
D["d70b4379-e405"] = """<h1>Asking for room up front turns nine requests into one</h1>
<svg viewBox="0 0 628 372" width="628" height="372">""" + "".join(
    [line_of(2, 14, "Vec::new(), then 1,000 pushes of a u32: 1 allocation and 8 growths", 13, "ink", 650)]
    + [request(26 + 24 * i, call, size, "warm") for i, (call, size) in enumerate(GROWTH)]
    + [line_of(2, 260, "Room for 1,024 numbers at the end. Each growth may move the numbers so far.", 12),
       '<path d="M0 280 H628" stroke="var(--divider)" stroke-width="1"/>',
       line_of(2, 306, "Vec::with_capacity(1000), then 1,000 pushes: 1 allocation", 13, "ink", 650),
       request(318, "alloc", 4000, "green"),
       line_of(2, 366, "Exactly 4,000 bytes, as the Vec documentation guarantees. Bars are to scale.", 12)]) + "</svg>"


# Chapter 12: byte grids for layouts
CELL = 24


def grid(x, y, segments, cell=CELL):
    """Draws one row of bytes. Each segment is (label, bytes, color), with color None for padding."""
    parts, at = [], 0
    for label, size, color in segments:
        width = size * cell
        if color:
            parts.append(f'<rect x="{x + at * cell}" y="{y}" width="{width}" height="34" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>')
            parts.append(f'<text x="{x + at * cell + width / 2}" y="{y + 22}" text-anchor="middle" font-size="12" font-family="{CODE}" fill="var(--svg-ink)">{label}</text>')
        else:
            parts.append(f'<rect x="{x + at * cell}" y="{y}" width="{width}" height="34" fill="url(#pad)" stroke="var(--svg-stroke)" stroke-width="1" stroke-dasharray="3 3"/>')
        for i in range(1, size):
            parts.append(f'<line x1="{x + (at + i) * cell}" y1="{y + 28}" x2="{x + (at + i) * cell}" y2="{y + 34}" stroke="var(--svg-stroke)" stroke-width="0.8"/>')
        at += size
    return "".join(parts)


def ticks(x, y, offsets, cell=CELL, base=0):
    return "".join(line_of(x + o * cell - 4, y, str(base + o), 11) for o in offsets)


PAD = ('<defs><pattern id="pad" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">'
       '<rect width="6" height="6" fill="var(--grey-bg)"/><line x1="0" y1="0" x2="0" y2="6" stroke="var(--svg-stroke)" stroke-width="1.2"/></pattern></defs>')

RULES = [("min_length", 8, "blue"), ("max_length", 8, "blue"), ("skip", 1, "acc"), ("", 7, None)]
D["fb18e288-b35d"] = """<h1>Two Rules in an array: the padding keeps the second one aligned</h1>
<svg viewBox="0 0 628 196" width="628" height="196">""" + PAD + "".join([
    line_of(2, 14, "[Rules; 2] on a 64-bit computer: 48 bytes, one cell per byte", 12.5, "ink", 650),
    line_of(2, 54, "rules[0]", 12, "muted", 650, CODE), grid(84, 32, RULES, 21), ticks(84, 82, [0, 8, 16, 24], 21),
    line_of(2, 124, "rules[1]", 12, "muted", 650, CODE), grid(84, 102, RULES, 21), ticks(84, 152, [0, 8, 16, 24], 21, 24),
    line_of(2, 184, "17 bytes of fields, and 7 of padding, so that rules[1] starts at 24, a multiple of 8.", 12),
]) + "</svg>"

D["9669ee46-5647"] = """<h1>The same three fields: in the order written, and in the compiler's order</h1>
<svg viewBox="0 0 628 330" width="628" height="330">""" + PAD + "".join([
    line_of(2, 14, "#[repr(C)]: kept in the order written, 24 bytes", 12.5, "ink", 650),
    grid(2, 26, [("d", 1, "acc"), ("", 7, None), ("timestamp", 8, "blue"), ("key_len", 2, "green"), ("", 6, None)]),
    ticks(2, 76, [0, 8, 16, 24]),
    line_of(2, 116, "struct Header: the compiler's order, 16 bytes", 12.5, "ink", 650),
    grid(2, 128, [("timestamp", 8, "blue"), ("key_len", 2, "green"), ("d", 1, "acc"), ("", 5, None)]),
    ticks(2, 178, [0, 8, 10, 11, 16]),
    line_of(2, 218, "(bool, u64, u16): the same types in a tuple, 16 bytes", 12.5, "ink", 650),
    grid(2, 230, [(".1", 8, "blue"), (".0", 1, "acc"), ("", 1, None), (".2", 2, "green"), ("", 4, None)]),
    ticks(2, 280, [0, 8, 10, 12, 16]),
    line_of(2, 318, "d is deleted, and key_len is key_length. Hatched bytes are padding. Measured with offset_of!.", 12),
]) + "</svg>"


# Chapter 12: three repr attributes as byte grids
def boundaries(x, y, every, count, cell):
    return "".join(f'<line x1="{x + i * every * cell}" y1="{y - 4}" x2="{x + i * every * cell}" y2="{y + 38}" stroke="var(--svg-red)" stroke-width="1.5" stroke-dasharray="2 2"/>'
                   for i in range(1, count))


D["2e7dbdbb-b81e"] = """<h1>Three repr attributes, three layouts</h1>
<svg viewBox="0 0 628 348" width="628" height="348">""" + PAD + "".join([
    line_of(2, 14, "#[repr(C)], largest fields first: 16 bytes, no gaps between fields", 12.5, "ink", 650),
    grid(2, 26, [("timestamp", 8, "blue"), ("key_len", 2, "green"), ("d", 1, "acc"), ("", 5, None)], 24),
    ticks(2, 76, [0, 8, 10, 11, 16], 24),
    line_of(2, 116, "#[repr(C, packed)], order of 12.3: 11 bytes, alignment 1", 12.5, "ink", 650),
    grid(2, 128, [("d", 1, "acc"), ("timestamp", 8, "blue"), ("key_len", 2, "green")], 24),
    boundaries(2, 128, 8, 2, 24),
    ticks(2, 178, [0, 1, 9, 11], 24),
    line_of(240, 194, "timestamp crosses an 8-byte boundary (red)", 11.5),
    line_of(2, 232, "#[repr(align(64))] struct Slot { hits: u64 }: 64 bytes", 12.5, "ink", 650),
    grid(2, 244, [("hits", 8, "blue"), ("", 56, None)], 9),
    ticks(2, 294, [0, 8, 64], 9),
    line_of(2, 334, "d is deleted, and key_len is key_length. Hatched bytes are padding. Measured with offset_of!.", 12),
]) + "</svg>"


# Chapter 12: choosing a representation
D["03b36c10-1077"] = "<h1>Which repr? Four questions</h1>" + NO.join([
    question("Do C code or the operating system read the type's bytes?", "Order and padding have to match theirs. A file format is better written field by field (12.7)", "#[repr(C)], largest fields first", "acc"),
    question("Is it an enum without data, stored as a number?", "A record kind, a command code, a status", "#[repr(u8)], with TryFrom to read it back", "acc"),
    question("Is it a wrapper that must pass as the value inside?", "Including across a call into C", "#[repr(transparent)]", "acc"),
    question("Should each value have a block of memory to itself?", "Such as counters used by different threads", "#[repr(align(64))]", "acc"),
]) + NO + box("Leave it alone", "The Rust representation, which can choose a smaller order. Reach for packed almost never: write the bytes yourself (12.7)", "green")
