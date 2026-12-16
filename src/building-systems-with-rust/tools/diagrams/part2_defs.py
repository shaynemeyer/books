"""Part II diagrams (Chapters 12 to 19), keyed by figure id."""
import csv
from pathlib import Path

from part1_defs import CODE, DOWN, NO, band, box, checks, later, layer, line_of, marker, question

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


# Chapter 12: thin pointers vs wide pointers
def word(x, y, w, h, top, sub, color):
    return (f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="4" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
            + f'<text x="{x + w / 2}" y="{y + 18}" text-anchor="middle" font-size="12" font-weight="650" font-family="{CODE}" fill="var(--svg-ink)">{top}</text>'
            + f'<text x="{x + w / 2}" y="{y + 33}" text-anchor="middle" font-size="11" fill="var(--svg-muted)">{sub}</text>')


D["c679997d-e70a"] = """<h1>Thin pointers carry an address; wide pointers carry metadata too</h1>
<svg viewBox="0 0 628 372" width="628" height="372">""" + marker("ptr12") + "".join([
    line_of(2, 14, "On a 64-bit computer: thin pointers take 8 bytes; wide pointers take 16.", 12),
    # Row 1: thin pointer
    line_of(2, 46, "Thin pointer: &amp;[u8; 4] or Box&lt;u64&gt; (8 bytes)", 12.5, "ink", 650),
    word(2, 56, 112, 42, "ptr", "8 bytes", "blue"),
    '<path d="M114 77 H296" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ptr12)"/>',
    f'<rect x="304" y="56" width="212" height="42" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(316, 74, "[114, 117, 115, 116]", 12, "ink", 650, CODE),
    line_of(316, 90, "length 4 is part of the type", 11),
    # Divider
    '<path d="M0 116 H628" stroke="var(--divider)" stroke-width="1"/>',
    # Row 2: slice wide pointer
    line_of(2, 140, "Slice wide pointer: &amp;[u8], &amp;str or Box&lt;[u8]&gt; (16 bytes)", 12.5, "ink", 650),
    word(2, 150, 112, 42, "ptr", "8 bytes", "blue"),
    word(118, 150, 112, 42, "len: 4", "8 bytes", "acc"),
    '<path d="M58 192 V204 H270 V171 H296" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ptr12)"/>',
    f'<rect x="304" y="150" width="256" height="42" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(316, 168, "[114, 117, 115, 116]", 12, "ink", 650, CODE),
    line_of(316, 184, "length 4 is carried in the pointer", 11),
    # Divider
    '<path d="M0 220 H628" stroke="var(--divider)" stroke-width="1"/>',
    # Row 3: trait-object wide pointer
    line_of(2, 244, "Trait-object wide pointer: &amp;dyn Display or Box&lt;dyn Display&gt; (16 bytes)", 12.5, "ink", 650),
    word(2, 256, 112, 42, "data ptr", "8 bytes", "blue"),
    word(118, 256, 112, 42, "vtable ptr", "8 bytes", "warm"),
    '<path d="M58 298 V312 H270 V274 H296" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ptr12)"/>',
    '<path d="M230 277 H252 V318 H296" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ptr12)"/>',
    f'<rect x="304" y="256" width="176" height="36" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(316, 278, "42_u16  (2 bytes)", 12, "ink", 650, CODE),
    f'<rect x="304" y="300" width="320" height="36" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(316, 322, "vtable: size 2 · align 2 · drop · fmt", 11.5, "ink", 650, CODE),
    # Footer
    line_of(2, 362, "Pointers to a custom DST such as &amp;Record&lt;[u8]&gt; carry the metadata of its last field.", 11.5),
]) + "</svg>"


# Chapter 12: Vec vs Box<[u8]> and Rc<String> vs Rc<str>
D["00927ab7-a796"] = """<h1>Fixed-length heap values drop spare capacity or an extra hop</h1>
<svg viewBox="0 0 628 364" width="628" height="364">""" + PAD + marker("own12") + "".join([
    line_of(2, 14, "Owned bytes: Vec&lt;u8&gt; (24 bytes on stack) vs Box&lt;[u8]&gt; (16 bytes on stack)", 12.5, "ink", 650),
    # Vec<u8>
    line_of(2, 40, "Vec&lt;u8&gt;", 12, "muted", 650, CODE),
    word(78, 24, 70, 38, "ptr", "8 B", "blue"),
    word(150, 24, 70, 38, "len: 4", "8 B", "acc"),
    word(222, 24, 70, 38, "cap: 8", "8 B", "warm"),
    '<path d="M113 62 V72 H334 V43 H356" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#own12)"/>',
    grid(364, 26, [("4 bytes", 4, "blue"), ("", 4, None)], 26),
    line_of(364, 76, "heap: 4 used, 4 spare", 11),
    # Box<[u8]>
    line_of(2, 114, "Box&lt;[u8]&gt;", 12, "muted", 650, CODE),
    word(78, 98, 70, 38, "ptr", "8 B", "blue"),
    word(150, 98, 70, 38, "len: 4", "8 B", "acc"),
    '<path d="M113 136 V146 H334 V117 H356" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#own12)"/>',
    grid(364, 100, [("4 bytes", 4, "green")], 26),
    line_of(364, 150, "heap: 4 bytes, exact fit", 11),
    # Divider
    '<path d="M0 172 H628" stroke="var(--divider)" stroke-width="1"/>',
    # Rc<String> vs Rc<str>
    line_of(2, 196, "Shared text: Rc&lt;String&gt; (2 heap allocations) vs Rc&lt;str&gt; (1 heap allocation)", 12.5, "ink", 650),
    # Rc<String>
    line_of(2, 224, "Rc&lt;String&gt;", 11.5, "muted", 650, CODE),
    word(86, 208, 70, 38, "ptr", "8 B", "blue"),
    '<path d="M156 227 H184" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#own12)"/>',
    f'<rect x="192" y="208" width="234" height="38" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(202, 224, "counts (16 B) + String (24 B)", 11.5, "ink", 650, CODE),
    line_of(202, 239, "heap allocation 1 (40 bytes)", 10.5),
    '<path d="M426 227 H454" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#own12)"/>',
    f'<rect x="462" y="208" width="154" height="38" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(474, 224, "\"hello\" (5 B)", 11.5, "ink", 650, CODE),
    line_of(474, 239, "heap allocation 2", 10.5),
    # Rc<str>
    line_of(2, 292, "Rc&lt;str&gt;", 11.5, "muted", 650, CODE),
    word(86, 276, 70, 38, "ptr", "8 B", "blue"),
    word(158, 276, 70, 38, "len: 5", "8 B", "acc"),
    '<path d="M121 314 V324 H254 V295 H276" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#own12)"/>',
    f'<rect x="284" y="276" width="268" height="38" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(296, 292, "counts (16 B) + \"hello\" (5 B)", 11.5, "ink", 650, CODE),
    line_of(296, 307, "one heap allocation (24 bytes with padding)", 10.5),
    # Footer
    line_of(2, 352, "String (24 B) and Box&lt;str&gt; (16 B) follow the same split as Vec&lt;u8&gt; and Box&lt;[u8]&gt;.", 11.5),
]) + "</svg>"


# Chapter 12: before and after shrinking an index entry
D["ed28f52f-aa02"] = """<h1>Shrinking an index entry from 64 bytes to 32</h1>
<svg viewBox="0 0 628 242" width="628" height="242">""" + PAD + "".join([
    line_of(2, 14, "EntryBefore: 64 bytes (alignment 8), 7 bytes of padding", 12.5, "ink", 650),
    grid(2, 26, [("file_id", 16, "warm"), ("key (String)", 24, "blue"), ("offset", 8, "acc"), ("length", 8, "green"), ("", 1, "acc"), ("", 7, None)], 9),
    ticks(2, 76, [0, 16, 40, 48, 56, 64], 9),
    line_of(2, 118, "EntryAfter: 32 bytes (alignment 8), 1 byte of padding — half the size", 12.5, "ink", 650),
    grid(2, 130, [("key (Box&lt;str&gt;)", 16, "blue"), ("offset", 8, "acc"), ("len", 4, "green"), ("", 2, "warm"), ("", 1, "acc"), ("", 1, None)], 9),
    ticks(2, 180, [0, 16, 24, 28, 32], 9),
    line_of(2, 212, "Three changes: String to Box&lt;str&gt; (-8 B), usize to u32 (-4 B), Option&lt;u64&gt; to Option&lt;NonZero&lt;u16&gt;&gt; (-14 B),", 11.5),
    line_of(2, 230, "plus 6 fewer bytes of padding. Narrow 1- and 2-byte cells at the right are file_id (gold) and deleted (rust).", 11.5),
]) + "</svg>"


# Chapter 12: scan timings from layout_scan.csv
def scan_rows():
    path = Path(__file__).resolve().parent / "layout_scan.csv"
    with path.open() as f:
        return [(int(r["entries"]), float(r["before_us"]), float(r["after_us"])) for r in csv.DictReader(f)]


def scan_bars():
    rows = scan_rows()
    max_us = max(b for _, b, _ in rows)
    parts = [
        line_of(2, 14, "Median of 21 release runs summing live byte lengths (microseconds; shorter is faster)", 12),
        f'<rect x="2" y="28" width="12" height="12" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.2"/>',
        line_of(20, 38, "EntryBefore (64 bytes)", 11.5, "ink", 650),
        f'<rect x="180" y="28" width="12" height="12" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.2"/>',
        line_of(198, 38, "EntryAfter (32 bytes)", 11.5, "ink", 650),
    ]
    for i, (entries, before, after) in enumerate(rows):
        y = 62 + i * 62
        bw = before / max_us * 370
        aw = after / max_us * 370
        ratio = before / after
        parts.append(line_of(2, y + 15, f"{entries:,}", 12, "ink", 650, CODE))
        parts.append(line_of(2, y + 31, f"{ratio:.2f}x faster", 11, "muted", 400))
        parts.append(f'<rect x="108" y="{y}" width="{bw:.1f}" height="18" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.2"/>')
        parts.append(line_of(116 + bw, y + 13, f"{before:,.1f} us", 11.5))
        parts.append(f'<rect x="108" y="{y + 22}" width="{aw:.1f}" height="18" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.2"/>')
        parts.append(line_of(116 + aw, y + 35, f"{after:,.1f} us", 11.5))
    parts.append(line_of(2, 326, "Apple M4 Pro, macOS 27.2, Rust 1.100.0 (cargo run --release --example layout_scan). Bars are to scale.", 11.5))
    return "".join(parts)


D["a4caf215-19ce"] = """<h1>Halving entry size cuts scan time nearly in half</h1>
<svg viewBox="0 0 628 338" width="628" height="338">""" + scan_bars() + "</svg>"


# Chapter 12: Project B on-disk record layout
D["7beda115-ee75"] = """<h1>One kvstore record on disk: 24-byte header plus key and value</h1>
<svg viewBox="0 0 628 242" width="628" height="242">""" + PAD + "".join([
    line_of(2, 14, "Fixed 24-byte header (little-endian, written field by field — no compiler padding)", 12.5, "ink", 650),
    grid(2, 26, [("crc32", 4, "warm"), ("timestamp", 8, "blue"), ("key_len", 4, "green"), ("val_len", 4, "green"), ("k", 1, "acc"), ("0,0,0", 3, "grey")], 24),
    ticks(2, 76, [0, 4, 12, 16, 20, 21, 24], 24),
    line_of(2, 118, "Full record in the log file", 12.5, "ink", 650),
    f'<rect x="2" y="130" width="240" height="40" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(122, 148, "Header (24 bytes)", 12, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    line_of(122, 163, "bytes 0..24", 11).replace("<text ", '<text text-anchor="middle" '),
    f'<rect x="242" y="130" width="160" height="40" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(322, 148, "key", 12, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    line_of(322, 163, "key_len bytes", 11).replace("<text ", '<text text-anchor="middle" '),
    f'<rect x="402" y="130" width="220" height="40" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(512, 148, "value", 12, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    line_of(512, 163, "val_len bytes (0 for Delete)", 11).replace("<text ", '<text text-anchor="middle" '),
    line_of(2, 202, "k is kind (1 = Put, 2 = Delete). Bytes 21..24 are reserved and checked to be zero.", 11.5),
    line_of(2, 220, "crc32 stays 0 in Chapter 12; Chapter 18 computes and verifies the checksum.", 11.5),
]) + "</svg>"


# Chapter 12: Project B after Chapter 12
D["92c28cfa-7e8d"] = (
    "<h1>Project B after Chapter 12: kvstore defines its record layout</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Tests</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">The code they check</div></div>'
    + checks(
        box("Unit tests &amp; doc test", "Check byte offsets, round-trips, back-to-back logs and malformed records", "acc"),
        box("src/record.rs", "<b>Header</b>, <b>RecordKind</b>, <b>Record</b>, <b>LayoutError</b>, <b>encode_record</b> and <b>decode_record</b>", "acc"),
    )
    + '<div class="row" style="margin:5px 0"><div style="flex:1"></div><div class="arrow" style="visibility:hidden">→</div><div class="c arrow" style="flex:1">↑ re-exports</div></div>'
    + checks(
        '<div class="box" style="flex:1;visibility:hidden"></div>',
        box("src/lib.rs", "Crate root for <b>kvstore</b> (zero dependencies)", "acc"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="lbl" style="margin:16px 0 5px">Still to come</div>'
    + '<div class="row" style="margin-bottom:8px">'
    + later("Header view", "Chapter 13") + later("Read buffers", "Chapter 14") + later("File guards", "Chapter 15") + later("Sync &amp; signals", "Chapter 16")
    + '</div><div class="row">'
    + later("Log, WAL &amp; mmap", "Chapter 17") + later("Checksums &amp; compaction", "Chapter 18") + later("TCP server", "Chapter 19")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added. Dashed boxes are planned.</div>'
)


# Chapter 13: concept map
D["32cdba0b-60df"] = "<h1>Chapter 13 at a glance: raw pointers, unsafe Rust and safe wrappers</h1>" + DOWN.join([
    band("Why and where (13.1)",
         box("When unsafe is necessary", "A small list of unchecked operations; borrow checking stays on", "blue")),
    band("The tools (13.2 and 13.3)",
         box("Raw pointers", "*const T, *mut T, &amp;raw, NonNull, byte_add and read_unaligned", "acc"),
         box("Functions and blocks", "unsafe fn creates an obligation; unsafe {} discharges it", "acc")),
    band("The rules (13.4 and 13.5)",
         box("Soundness and UB", "Aliasing, alignment, validity and what safe code must never trigger", "warm"),
         box("Provenance", "Address plus spatial, temporal and mutability permissions", "warm")),
    band("The architecture (13.6)",
         box("Module invariants", "Private fields, PhantomData lifetimes and panic-safe boundaries", "grey")),
    band("Put it together (13.7)",
         box("Project B grows", "BufferView reads kvstore headers and records through raw pointers", "green")),
])


# Chapter 13: what stays checked vs what shifts to you inside unsafe
D["8331197f-341a"] = """<h1>What stays checked inside unsafe {} vs what shifts to you</h1>
<div class="row" style="align-items:stretch">
  <div class="box green" style="flex:1">
    <div class="b" style="margin-bottom:6px">Still checked by rustc (never turned off)</div>
    <div class="s">• Type checking and trait bounds<br>• Borrow checking on every &amp;T and &amp;mut T<br>• Lifetimes, move semantics and Drop<br>• Slice bounds checks on ordinary indexing<br>• Integer overflow checks in dev builds</div>
  </div>
  <div class="box acc" style="flex:1">
    <div class="b" style="margin-bottom:6px">Unlocked by unsafe (you prove safety)</div>
    <div class="s">• Dereferencing *const T and *mut T<br>• Calling unsafe fn or target_feature fn<br>• Implementing an unsafe trait<br>• Reading a union field or mutable static<br>• Declaring unsafe extern or #[unsafe(...)]</div>
  </div>
</div>
<div class="s" style="margin-top:10px">An unsafe block does not disable the compiler's safety checks — it only opens a narrow gate for operations rustc cannot verify statically.</div>"""


# Chapter 13: typed add vs byte_add and unaligned read
D["fa9c7479-44e8"] = """<h1>Typed add steps by size_of::&lt;T&gt;(); byte_add steps by 1 byte</h1>
<svg viewBox="0 0 628 290" width="628" height="290">""" + marker("p13") + "".join([
    line_of(2, 14, "Array of four u32 values (16 bytes total): base has type *const u32", 12.5, "ink", 650),
    grid(2, 26, [("10", 4, "blue"), ("20", 4, "blue"), ("30", 4, "green"), ("40", 4, "blue")], 36),
    ticks(2, 76, [0, 4, 8, 12, 16], 36),
    '<path d="M2 94 H284" fill="none" stroke="var(--acc-border)" stroke-width="2" marker-end="url(#p13)"/>',
    line_of(8, 110, "base.add(2)  →  +2 × 4 = +8 bytes (aligned u32)", 12, "ink", 650, CODE),
    '<path d="M2 126 H284" fill="none" stroke="var(--blue-border)" stroke-width="2" marker-end="url(#p13)"/>',
    line_of(8, 142, "base.byte_add(8)  →  +8 bytes (same address)", 12, "muted", 400, CODE),
    '<path d="M0 158 H628" stroke="var(--divider)" stroke-width="1"/>',
    line_of(2, 180, "Reading a little-endian u64 at offset 3: crosses the 8-byte boundary (red)", 12.5, "ink", 650),
    grid(2, 192, [("pad", 3, "grey"), ("u64 bytes (0..8)", 8, "acc"), ("rest", 5, "grey")], 36),
    boundaries(2, 192, 8, 2, 36),
    ticks(2, 242, [0, 3, 8, 11, 16], 36),
    line_of(2, 268, "ptr::read_unaligned(buf.as_ptr().byte_add(3).cast::&lt;u64&gt;()) reads all 8 bytes safely.", 11.5),
    line_of(2, 284, "ptr::read or &amp;*ptr at offset 3 would be immediate undefined behavior (misaligned).", 11.5),
]) + "</svg>"


# Chapter 13: two sides of unsafe (obligation vs discharge)
D["63f3e526-fd81"] = """<h1>The two sides of unsafe: creating an obligation vs discharging it</h1>
<div class="row" style="align-items:stretch">
  <div class="box warm" style="flex:1">
    <div class="b">Creates a proof obligation</div>
    <div class="s" style="margin-top:4px"><span class="mono">unsafe fn</span> — callers must uphold preconditions<br><span class="mono">unsafe trait</span> — implementers must uphold invariants<br><span class="mono">unsafe static</span> — callers must prevent races</div>
    <div class="box grey" style="margin-top:8px"><div class="b mono">/// # Safety</div><div class="s">Documents what callers or implementers must guarantee (checked by Clippy's missing_safety_doc)</div></div>
  </div>
  <div class="arrow" style="align-self:center">→</div>
  <div class="box green" style="flex:1">
    <div class="b">Discharges a proof obligation</div>
    <div class="s" style="margin-top:4px"><span class="mono">unsafe { ... }</span> — asserts block preconditions hold<br><span class="mono">unsafe impl</span> — asserts type satisfies trait contract<br><span class="mono">unsafe extern</span> / <span class="mono">#[unsafe(...)]</span> — asserts ABI/symbol rules</div>
    <div class="box grey" style="margin-top:8px"><div class="b mono">// SAFETY: ...</div><div class="s">Explains why every precondition holds right here (checked by Clippy's undocumented_unsafe_blocks)</div></div>
  </div>
</div>
<div class="s" style="margin-top:10px">In Rust 2024, an <span class="mono">unsafe fn</span> body is safe by default (<span class="mono">unsafe_op_in_unsafe_fn</span>): unsafe operations inside it still need their own <span class="mono">unsafe {}</span> block and <span class="mono">// SAFETY:</span> comment.</div>"""


# Chapter 13: allowed vs undefined behavior pairs
def ub_row(ok_code, ok_why, bad_code, bad_why):
    return (
        '<div class="row" style="margin-bottom:6px;align-items:stretch">'
        f'<div class="box green" style="flex:1"><div class="b mono">{ok_code}</div><div class="s">{ok_why}</div></div>'
        f'<div class="box acc" style="flex:1"><div class="b mono">{bad_code}</div><div class="s">{bad_why}</div></div>'
        '</div>'
    )


D["40f8f1d8-7484"] = (
    "<h1>Allowed vs undefined behavior: five pairs to keep apart</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Allowed (defined behavior)</div>'
    '<div class="lbl" style="flex:1">Undefined behavior (immediate UB)</div></div>'
    + ub_row("let p = ptr::null::&lt;u32&gt;();", "Creating or comparing a null raw pointer is safe",
             "unsafe { *ptr::null::&lt;u32&gt;() }", "Dereferencing null or any dangling pointer")
    + ub_row("&amp;raw const packed.timestamp", "Raw borrow never creates an intermediate reference",
             "&amp;packed.timestamp as *const u64", "Creates a misaligned reference before the cast")
    + ub_row("let a: *mut u32 = ...; let b = a;", "Multiple raw pointers may alias the same address",
             "let r1 = &amp;mut *a; let r2 = &amp;mut *b;", "Two live &amp;mut references to overlapping bytes")
    + ub_row("RecordKind::try_from(byte)", "Rejects unknown bytes with Err(InvalidKind)",
             "transmute::&lt;u8, RecordKind&gt;(9)", "Produces an invalid enum discriminant")
    + ub_row("ptr.wrapping_add(1000)", "Pure address arithmetic; safe until dereferenced",
             "unsafe { ptr.add(1000) }", "In-bounds offset leaves the live allocation")
    + '<div class="s" style="margin-top:6px">Undefined behavior has no fallback: the compiler assumes it never happens and optimizes the whole program accordingly.</div>'
)


# Chapter 13: pointer = address + provenance
D["c83eada4-48b4"] = """<h1>A pointer is an address plus provenance</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + marker("prov13") + "".join([
    line_of(2, 14, "Semantically, every pointer carries two things: where it points, and what it may touch.", 12),
    word(2, 28, 174, 48, "address: usize", "e.g. 0x16d2a4008", "blue"),
    word(186, 28, 440, 48, "provenance (compile-time permission, 0 runtime bytes)", "Spatial: allocation range · Temporal: lifetime · Mutability: R or R/W", "acc"),
    '<path d="M0 94 H628" stroke="var(--divider)" stroke-width="1"/>',
    # Strict provenance path
    line_of(2, 118, "Strict Provenance (preferred): keep a live pointer and update its address", 12.5, "ink", 650),
    word(2, 130, 142, 42, "base: *const u32", "address + prov A", "green"),
    '<path d="M144 151 H196" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#prov13)"/>',
    word(204, 130, 206, 42, "base.map_addr(|a| a | tag)", "sets low 2 tag bits", "blue"),
    '<path d="M410 151 H462" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#prov13)"/>',
    word(470, 130, 156, 42, "tagged: *const u32", "new addr + prov A", "green"),
    line_of(2, 190, "Masking the tag back off with map_addr(|a| a &amp; !0b11) restores a valid pointer with prov A intact.", 11.5),
    '<path d="M0 208 H628" stroke="var(--divider)" stroke-width="1"/>',
    # Exposed provenance path
    line_of(2, 232, "Exposed Provenance (escape hatch when an integer round-trip is unavoidable)", 12.5, "ink", 650),
    word(2, 244, 178, 42, "expose_provenance()", "exposes prov A", "warm"),
    '<path d="M180 265 H214" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#prov13)"/>',
    word(222, 244, 146, 42, "addr: usize", "bare integer (no prov)", "grey"),
    '<path d="M368 265 H402" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#prov13)"/>',
    word(410, 244, 216, 42, "with_exposed_provenance", "recovers exposed prov", "warm"),
    line_of(2, 308, "ptr::without_provenance(addr) makes a sentinel pointer with no provenance — never dereferenceable.", 11.5),
]) + "</svg>"


# Chapter 13: module boundary as the safety fortress
D["10e9e841-3f52"] = """<h1>The module boundary is what keeps unsafe code sound</h1>
<div class="row" style="align-items:stretch">
  <div class="box blue" style="width:180px">
    <div class="b">Safe callers</div>
    <div class="s" style="margin-top:6px">Call only public methods:<br><span class="mono">from_slice</span><br><span class="mono">remaining</span><br><span class="mono">read_u32_le</span><br><span class="mono">read_bytes</span><br><br>Cannot touch private fields or outlive the borrow.</div>
  </div>
  <div class="arrow" style="align-self:center">→</div>
  <div class="box green" style="flex:1">
    <div class="b">Private module boundary (ByteCursor&lt;'a&gt;)</div>
    <div class="box grey" style="margin-top:8px">
      <div class="b">Private fields + type invariants</div>
      <div class="s"><span class="mono">ptr: NonNull&lt;u8&gt;</span> · <span class="mono">len: usize</span> (≤ isize::MAX)<br><span class="mono">_marker: PhantomData&lt;&amp;'a [u8]&gt;</span> ties lifetime to the buffer</div>
    </div>
    <div class="box acc" style="margin-top:8px">
      <div class="b">Audited unsafe blocks</div>
      <div class="s">Bounds-checked before every <span class="mono">read_unaligned</span> and <span class="mono">from_raw_parts</span>; invariants hold on every return and panic path.</div>
    </div>
  </div>
</div>
<div class="s" style="margin-top:10px">Making even one invariant field <span class="mono">pub</span> lets safe code break the invariant and turns the module unsound.</div>"""


# Chapter 13: kvstore BufferView architecture
D["22120318-d4f9"] = """<h1>BufferView&lt;'a&gt;: safe raw-pointer reads over a slice or memory map</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("kv13") + "".join([
    line_of(2, 14, "BufferView&lt;'a&gt; (16 bytes + 0-byte PhantomData) wraps a contiguous byte region", 12.5, "ink", 650),
    word(2, 28, 134, 42, "base: NonNull&lt;u8&gt;", "8 bytes (non-null)", "acc"),
    word(144, 28, 152, 42, "len: usize", "8 bytes (≤ isize::MAX)", "blue"),
    word(304, 28, 188, 42, "PhantomData&lt;&amp;'a [u8]&gt;", "0 bytes (ties lifetime 'a)", "green"),
    '<path d="M66 70 V106" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#kv13)"/>',
    line_of(76, 94, "read provenance over [base, base + len)", 11.5),
    # Backing buffer strip
    line_of(2, 126, "Backing bytes: &amp;'a [u8] via from_slice (Ch 13)  or  mmap via from_raw_parts (Ch 17)", 12, "ink", 650),
    grid(2, 138, [("Header 0 (24 B)", 7, "acc"), ("key", 3, "blue"), ("val", 4, "green"), ("Header 1 (24 B)", 7, "acc"), ("key", 3, "blue"), ("…", 2, "grey")], 24),
    line_of(2, 188, "offset 0", 11, "muted", 400, CODE),
    line_of(334, 188, "next_offset (may be unaligned)", 11, "muted", 400, CODE),
    # Operations
    '<rect x="2" y="206" width="302" height="68" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(12, 224, "read_header_at(offset)", 12, "ink", 650, CODE),
    line_of(12, 241, "Checks offset + 24 ≤ len, then byte_add +", 11.5),
    line_of(12, 257, "read_unaligned for each little-endian field.", 11.5),
    '<rect x="316" y="206" width="310" height="68" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(326, 224, "read_record_at(offset)  &amp;  scan()", 12, "ink", 650, CODE),
    line_of(326, 241, "Checks offset + total ≤ len, then borrows key", 11.5),
    line_of(326, 257, "and value via slice::from_raw_parts for 'a.", 11.5),
]) + "</svg>"


# Chapter 13: Project B after Chapter 13
D["61358387-2833"] = (
    "<h1>Project B after Chapter 13: kvstore adds a raw-pointer buffer view</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Tests</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">The code they check</div></div>'
    + checks(
        box("Record tests", "Byte offsets, round-trips and malformed records", "blue"),
        box("src/record.rs", "<b>Header</b>, <b>RecordKind</b>, <b>Record</b>, <b>LayoutError</b>, <b>encode_record</b> and <b>decode_record</b>", "blue"),
    )
    + '<div style="height:6px"></div>'
    + checks(
        box("View tests &amp; compile-fail doctest", "Aligned &amp; unaligned offsets, scan(), null/overflow rejection and lifetime safety", "acc"),
        box("src/view.rs", "<b>BufferView&lt;'a&gt;</b> and <b>RecordIter&lt;'a&gt;</b>: documented raw-pointer header &amp; record reader", "acc"),
    )
    + '<div class="row" style="margin:5px 0"><div style="flex:1"></div><div class="arrow" style="visibility:hidden">→</div><div class="c arrow" style="flex:1">↑ re-exports</div></div>'
    + checks(
        '<div class="box" style="flex:1;visibility:hidden"></div>',
        box("src/lib.rs", "Crate root for <b>kvstore</b> (re-exports <b>record</b> and <b>view</b>; zero dependencies)", "acc"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="lbl" style="margin:16px 0 5px">Still to come</div>'
    + '<div class="row" style="margin-bottom:8px">'
    + later("Read buffers", "Chapter 14") + later("File guards", "Chapter 15") + later("Sync &amp; signals", "Chapter 16")
    + '</div><div class="row">'
    + later("Log, WAL &amp; mmap", "Chapter 17") + later("Checksums &amp; compaction", "Chapter 18") + later("TCP server", "Chapter 19")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added. Blue is existing. Dashed boxes are planned.</div>'
)


# Chapter 14: concept map
D["70d94675-9e29"] = "<h1>Chapter 14 at a glance: uninitialized memory, MaybeUninit and volatile</h1>" + DOWN.join([
    band("The starting state (14.1)",
         box("Uninitialized memory &amp; ZSTs", "Why uninit bytes are UB, and how zero-sized types avoid touching memory", "blue")),
    band("Safe construction (14.2 and 14.3)",
         box("MaybeUninit&lt;T&gt;", "Transparent union that holds uninit bytes without running Drop", "acc"),
         box("Partial init &amp; cleanup", "Drop guards that clean up 0..i on errors or panics without UB", "acc")),
    band("Hardware vs threads (14.4 and 14.5)",
         box("Volatile operations", "read_volatile and write_volatile for MMIO and externally visible I/O", "warm"),
         box("Volatile is not atomic", "No synchronization, no data-race freedom — use atomics (Ch 22)", "warm")),
    band("Across language boundaries (14.6)",
         box("FFI-safe initialization", "Out-pointers, C read buffers and why #[repr(C)] padding stays uninit", "grey")),
    band("Put it together (14.7)",
         box("Project B grows", "ReadBuffer: a reusable uninitialized heap buffer feeding BufferView", "green")),
])


# Chapter 14: uninitialized byte state + ZST properties
D["c4797a00-4221"] = """<h1>Uninitialized bytes have no fixed value; zero-sized types touch no bytes</h1>
<div class="row" style="align-items:stretch;margin-bottom:10px">
  <div class="box acc" style="flex:1">
    <div class="b" style="margin-bottom:4px">Uninitialized memory (even for u8)</div>
    <div class="s">In Rust's abstract machine, an uninitialized byte is a special <span class="mono">uninit</span> state — not an arbitrary fixed bit pattern.<br><br>Reading it into <b>any</b> type (even <span class="mono">u8</span> or <span class="mono">i32</span>) is immediate UB. <span class="mono">mem::uninitialized()</span> is deprecated because it triggers UB before you can write.</div>
  </div>
  <div class="box blue" style="flex:1">
    <div class="b" style="margin-bottom:4px">Zero-sized types (ZSTs)</div>
    <div class="s">Size is <b>0 bytes</b>, though alignment can be &gt; 1:<br><span class="mono">()</span>, <span class="mono">struct Marker;</span> → size 0, align 1<br><span class="mono">[u64; 0]</span> → size 0, align 8<br><span class="mono">#[repr(align(64))] struct E;</span> → size 0, align 64<br><br>Zero-byte reads/writes never touch memory (still need non-null, aligned pointers).</div>
  </div>
</div>
<div class="box green">
  <div class="b">Vec&lt;Marker&gt;::with_capacity(1_000) makes zero heap allocations</div>
  <div class="s" style="margin-top:4px"><span class="mono">as_ptr() == NonNull::dangling()</span> · <span class="mono">capacity() == usize::MAX</span> · <span class="mono">len()</span> counts items without storing bytes.</div>
</div>"""


# Chapter 14: MaybeUninit lifecycle and niche loss
D["bf10d887-245b"] = """<h1>MaybeUninit&lt;T&gt; lifecycle and layout transparency</h1>
<svg viewBox="0 0 628 290" width="628" height="290">""" + marker("mu14") + "".join([
    line_of(2, 14, "Lifecycle: uninit storage → write value → assume_init transfers ownership to Rust", 12.5, "ink", 650),
    word(2, 28, 130, 48, "1. uninit()", "uninit bytes · no Drop", "grey"),
    '<path d="M132 52 H156" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#mu14)"/>',
    word(164, 28, 142, 48, "2. write(val)", "safe · returns &amp;mut T", "blue"),
    '<path d="M306 52 H330" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#mu14)"/>',
    word(338, 28, 132, 48, "3. assume_init()", "unsafe · yields T", "acc"),
    '<path d="M470 52 H494" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#mu14)"/>',
    word(502, 28, 124, 48, "4. owned T", "Drop runs normally", "green"),
    line_of(2, 96, "Pitfall: *slot.as_mut_ptr() = val before write drops uninitialized garbage (UB). Use slot.write(val) or ptr::write.", 11.5),
    '<path d="M0 112 H628" stroke="var(--divider)" stroke-width="1"/>',
    line_of(2, 136, "Same size and alignment as T (#[repr(transparent)]), but no niches for Option", 12.5, "ink", 650),
    # Option<bool> vs Option<MaybeUninit<bool>>
    word(2, 152, 138, 44, "Option&lt;bool&gt;", "1 byte (2 = None)", "green"),
    word(152, 152, 198, 44, "Option&lt;MaybeUninit&lt;bool&gt;&gt;", "2 bytes (1 tag + 1 payload)", "warm"),
    # Option<&u32> vs Option<MaybeUninit<&u32>>
    word(2, 208, 138, 44, "Option&lt;&amp;u32&gt;", "8 bytes (0 = None)", "green"),
    word(152, 208, 198, 44, "Option&lt;MaybeUninit&lt;&amp;u32&gt;&gt;", "16 bytes (tag + 7 pad + 8 ptr)", "warm"),
    '<rect x="364" y="152" width="262" height="100" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(374, 172, "Why container transmutes are subtle", 12, "ink", 650),
    line_of(374, 190, "[MaybeUninit&lt;T&gt;; N] ↔ [T; N] works", 11.5, "ink", 400, CODE),
    line_of(374, 206, "because arrays have fixed layout.", 11.5),
    line_of(374, 224, "Option&lt;MaybeUninit&lt;T&gt;&gt; ≠ Option&lt;T&gt;", 11.5, "ink", 400, CODE),
    line_of(374, 240, "because MaybeUninit erases niches.", 11.5),
    line_of(2, 276, "64-bit sizes on Rust 1.100. Prefer Box::new_uninit_slice and slice::write_copy_of_slice over transmutes.", 11.5),
]) + "</svg>"


# Chapter 14: partial initialization and InitGuard cleanup
D["5773692b-8454"] = """<h1>Partial initialization: InitGuard drops 0..i on error or panic</h1>
<svg viewBox="0 0 628 282" width="628" height="282">""" + PAD + marker("ig14") + "".join([
    line_of(2, 14, "Initializing [MaybeUninit&lt;T&gt;; 4] when make(2) returns Err or panics", 12.5, "ink", 650),
    grid(2, 28, [("slot[0]: init", 4, "green"), ("slot[1]: init", 4, "green"), ("slot[2]: uninit", 4, "grey"), ("slot[3]: uninit", 4, "grey")], 38),
    # Watermark arrow
    '<path d="M306 94 V72" fill="none" stroke="var(--svg-acc)" stroke-width="2" marker-end="url(#ig14)"/>',
    line_of(258, 110, "guard.initialized = 2", 12, "ink", 650, CODE),
    # Three outcomes
    '<rect x="2" y="130" width="198" height="136" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    line_of(12, 150, "No guard", 12, "ink", 650),
    line_of(12, 170, "MaybeUninit never runs Drop.", 11.5),
    line_of(12, 188, "slot[0] and slot[1] leak", 11.5),
    line_of(12, 206, "their heap memory or FDs.", 11.5),
    line_of(12, 232, "Memory safe, but leaky.", 11.5, "muted", 600),

    '<rect x="214" y="130" width="198" height="136" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(224, 150, "Drop all 4 (wrong!)", 12, "ink", 650),
    line_of(224, 170, "Calling assume_init on the", 11.5),
    line_of(224, 188, "whole array drops uninit", 11.5),
    line_of(224, 206, "slot[2] and slot[3].", 11.5),
    line_of(224, 232, "Immediate UB!", 11.5, "ink", 650),

    '<rect x="426" y="130" width="200" height="136" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(436, 150, "InitGuard (sound)", 12, "ink", 650),
    line_of(436, 170, "Drop runs assume_init_drop", 11.5),
    line_of(436, 188, "on slots[..2] only; skips", 11.5),
    line_of(436, 206, "uninit slots[2..4].", 11.5),
    line_of(436, 232, "mem::forget(guard) on Ok.", 11.5, "ink", 650, CODE),
]) + "</svg>"


# Chapter 14: normal vs volatile accesses
D["01119c58-9a72"] = """<h1>Ordinary accesses can be cached or deleted; volatile accesses stay intact</h1>
<div class="row" style="align-items:stretch;margin-bottom:10px">
  <div class="box grey" style="flex:1">
    <div class="b" style="margin-bottom:6px">Ordinary reads &amp; writes (*ptr)</div>
    <div class="s">Optimizer assumes only this program touches the memory:<br><br>
    • <b>Loop read</b> <span class="mono">while *status == 0 {}</span> → hoisted to a single read (infinite loop if hardware flips it)<br>
    • <b>Two writes</b> <span class="mono">*tx = a; *tx = b;</span> → first write deleted (dead store)<br>
    • <b>Final wipe</b> <span class="mono">secret.fill(0)</span> before drop → deleted if never read again</div>
  </div>
  <div class="box acc" style="flex:1">
    <div class="b" style="margin-bottom:6px">Volatile reads &amp; writes (ptr::read/write_volatile)</div>
    <div class="s">Treated as externally observable I/O events:<br><br>
    • <b>Never elided:</b> every read/write emits a real memory access<br>
    • <b>Never coalesced:</b> consecutive writes to a FIFO register all execute<br>
    • <b>Preserved order:</b> compiler will not reorder across other volatile ops or syscalls<br>
    • <b>MMIO addresses:</b> may target hardware addresses outside Rust allocations via <span class="mono">without_provenance_mut</span></div>
  </div>
</div>
<div class="s">Note: volatile constrains the <b>compiler</b>, not CPU reordering of normal RAM — and volatile operations on ZSTs are no-ops.</div>"""


# Chapter 14: volatile vs atomic comparison
D["df5a6999-0fb0"] = """<h1>Volatile talks to hardware; atomics talk to other threads</h1>
<div class="row" style="align-items:stretch;margin-bottom:8px">
  <div class="box warm" style="flex:1">
    <div class="b" style="margin-bottom:6px">read_volatile / write_volatile</div>
    <div class="s">✓ Stops compiler from eliding or merging I/O accesses<br>
    ✓ Works on hardware MMIO registers outside Rust allocations<br>
    ✗ <b>NOT</b> thread-safe — concurrent read+write is a <b>data race (UB)</b><br>
    ✗ <b>NOT</b> indivisible — no atomic read-modify-write (<span class="mono">fetch_add</span>)<br>
    ✗ <b>NOT</b> a synchronization barrier between threads</div>
  </div>
  <div class="box green" style="flex:1">
    <div class="b" style="margin-bottom:6px">std::sync::atomic (Chapter 22)</div>
    <div class="s">✓ Defined cross-thread behavior — <b>no data race</b><br>
    ✓ Hardware-atomic loads, stores and RMW (<span class="mono">fetch_add</span>, <span class="mono">compare_exchange</span>)<br>
    ✓ Explicit memory orderings (<span class="mono">Acquire</span>/<span class="mono">Release</span>/<span class="mono">SeqCst</span>) establish happens-before<br>
    ✓ Safe API over <span class="mono">&amp;AtomicBool</span>, <span class="mono">&amp;AtomicUsize</span> (no <span class="mono">unsafe</span> needed)<br>
    ✗ Not for MMIO registers with hardware side effects</div>
  </div>
</div>
<div class="s">Never port C or Java's <span class="mono">volatile bool stop</span> pattern into Rust: use <span class="mono">AtomicBool</span> (Chapter 22) or a <span class="mono">Mutex</span> (Chapter 20).</div>"""


# Chapter 14: FFI-safe initialization sequence
D["a5c67f24-c883"] = """<h1>FFI-safe initialization: check the C return code before assume_init</h1>
<svg viewBox="0 0 628 274" width="628" height="274">""" + PAD + marker("ffi14") + "".join([
    line_of(2, 14, "Out-parameter or read-buffer call across the Rust ↔ C boundary", 12.5, "ink", 650),
    word(2, 28, 144, 46, "1. Rust allocates", "MaybeUninit&lt;CStat&gt;", "blue"),
    '<path d="M146 51 H174" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ffi14)"/>',
    word(182, 28, 134, 46, "2. Pass *mut ptr", "out.as_mut_ptr()", "acc"),
    '<path d="M316 51 H344" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ffi14)"/>',
    word(352, 28, 120, 46, "3. Check rc", "rc == 0 / n ≥ 0?", "warm"),
    '<path d="M472 51 H500" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ffi14)"/>',
    word(508, 28, 118, 46, "4. assume_init", "only on success!", "green"),
    line_of(2, 94, "If rc != 0 (or n &lt; 0), return Err immediately — never call assume_init on untouched output.", 11.5),
    '<path d="M0 110 H628" stroke="var(--divider)" stroke-width="1"/>',
    line_of(2, 134, "Hidden trap: #[repr(C)] padding bytes stay uninitialized even after all fields are set", 12.5, "ink", 650),
    grid(2, 148, [("tag (u8)", 1, "blue"), ("", 3, None), ("length (u32)", 4, "green")], 76),
    line_of(192, 170, "padding (3 uninit bytes)", 11.5, "ink", 600).replace("<text ", '<text text-anchor="middle" '),
    ticks(2, 198, [0, 1, 4, 8], 76),
    line_of(2, 234, "Casting &amp;CPaddedHeader to &amp;[u8] reads uninitialized bytes 1..4 → immediate UB.", 11.5, "ink", 600),
    line_of(2, 254, "Encode field by field (12.7) or pass a byte buffer — never slice a padded struct.", 11.5),
]) + "</svg>"


# Chapter 14: kvstore ReadBuffer three-zone layout
D["076bec3d-f7b6"] = """<h1>kvstore::ReadBuffer: three memory zones avoid wasted zeroing</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + PAD + marker("rb14") + "".join([
    line_of(2, 14, "Backed by Box&lt;[MaybeUninit&lt;u8&gt;]&gt; with invariant:  0 ≤ filled ≤ initialized ≤ capacity", 12.5, "ink", 650),
    # Three-zone strip
    '<rect x="2" y="30" width="210" height="44" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(107, 49, "0 .. filled", 12, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    line_of(107, 65, "filled data (&amp;[u8] / BufferView)", 11).replace("<text ", '<text text-anchor="middle" '),

    '<rect x="212" y="30" width="176" height="44" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(300, 49, "filled .. initialized", 12, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    line_of(300, 65, "initialized spare (reused free)", 11).replace("<text ", '<text text-anchor="middle" '),

    '<rect x="388" y="30" width="238" height="44" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    line_of(507, 49, "initialized .. capacity", 12, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    line_of(507, 65, "uninitialized spare (never zeroed)", 11).replace("<text ", '<text text-anchor="middle" '),

    # Watermark labels
    line_of(2, 92, "0", 11, "muted", 400, CODE),
    line_of(194, 92, "filled", 11, "ink", 650, CODE),
    line_of(354, 92, "initialized", 11, "ink", 650, CODE),
    line_of(572, 92, "capacity", 11, "muted", 400, CODE),

    # Four operations boxes
    '<rect x="2" y="114" width="306" height="72" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(12, 134, "spare_capacity_mut() + unsafe advance(n)", 11.5, "ink", 650, CODE),
    line_of(12, 152, "Raw OS/FFI read writes straight into uninit tail;", 11.5),
    line_of(12, 168, "advance(n) moves filled (and initialized if needed).", 11.5),

    '<rect x="320" y="114" width="306" height="72" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(330, 134, "read_from(&amp;mut reader, max_bytes)", 11.5, "ink", 650, CODE),
    line_of(330, 152, "Safe std::io::Read bridge: zeroes only newly", 11.5),
    line_of(330, 168, "touched bytes past initialized — never re-zeroes.", 11.5),

    '<rect x="2" y="198" width="306" height="72" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(12, 218, "as_slice() / as_view() -&gt; BufferView&lt;'_&gt;", 11.5, "ink", 650, CODE),
    line_of(12, 236, "Safely exposes 0..filled via assume_init_ref()", 11.5),
    line_of(12, 252, "and connects straight to Chapter 13's scanner.", 11.5),

    '<rect x="320" y="198" width="306" height="72" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    line_of(330, 218, "clear()  (O(1), zero writes)", 11.5, "ink", 650, CODE),
    line_of(330, 236, "Resets filled = 0 while keeping initialized", 11.5),
    line_of(330, 252, "intact so the next read reuses warmed memory.", 11.5),
]) + "</svg>"


# Chapter 14: Project B after Chapter 14
D["bb60f6f7-49e9"] = (
    "<h1>Project B after Chapter 14: kvstore adds uninitialized read buffers</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Tests</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">The code they check</div></div>'
    + checks(
        box("Record tests", "Byte offsets, round-trips and malformed records", "blue"),
        box("src/record.rs", "<b>Header</b>, <b>RecordKind</b>, <b>Record</b>, <b>LayoutError</b>, <b>encode_record</b> and <b>decode_record</b>", "blue"),
    )
    + '<div style="height:6px"></div>'
    + checks(
        box("View tests &amp; doctest", "Aligned &amp; unaligned offsets, scan(), null/overflow checks and lifetime safety", "blue"),
        box("src/view.rs", "<b>BufferView&lt;'a&gt;</b> and <b>RecordIter&lt;'a&gt;</b>: documented raw-pointer header &amp; record reader", "blue"),
    )
    + '<div style="height:6px"></div>'
    + checks(
        box("Buffer tests &amp; compile-fail doctest", "Three-zone watermarks, spare capacity + advance, chunk reuse and E0133 safety gate", "acc"),
        box("src/buffer.rs", "<b>ReadBuffer</b>: reusable <span class=\"mono\">Box&lt;[MaybeUninit&lt;u8&gt;]&gt;</span> feeding <b>BufferView</b>", "acc"),
    )
    + '<div class="row" style="margin:5px 0"><div style="flex:1"></div><div class="arrow" style="visibility:hidden">→</div><div class="c arrow" style="flex:1">↑ re-exports</div></div>'
    + checks(
        '<div class="box" style="flex:1;visibility:hidden"></div>',
        box("src/lib.rs", "Crate root for <b>kvstore</b> (re-exports <b>record</b>, <b>view</b> and <b>buffer</b>; zero dependencies)", "acc"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="lbl" style="margin:16px 0 5px">Still to come</div>'
    + '<div class="row" style="margin-bottom:8px">'
    + later("File guards", "Chapter 15") + later("Sync &amp; signals", "Chapter 16") + later("Log, WAL &amp; mmap", "Chapter 17")
    + '</div><div class="row">'
    + later("Checksums &amp; compaction", "Chapter 18") + later("TCP server", "Chapter 19")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added. Blue is existing. Dashed boxes are planned.</div>'
)

