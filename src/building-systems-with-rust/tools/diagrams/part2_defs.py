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


# Chapter 13: split_at_mut disjoint slice halves (13.1)
D["8c6a0ba2-ffec"] = """<h1>Why safe Rust rejects split_halves — and why split_at_mut is sound</h1>
<svg viewBox="0 0 628 268" width="628" height="268">""" + marker("sp13") + "".join([
    line_of(2, 14, "One backing slice: values: &amp;mut [u32] of length 6, split at mid = 3", 12.5, "ink", 650),
    grid(2, 28, [("0", 2, "blue"), ("1", 2, "blue"), ("2", 2, "blue"), ("3", 2, "green"), ("4", 2, "green"), ("5", 2, "green")], 52),
    ticks(2, 78, [0, 1, 2, 3, 4, 5, 6], 104),
    # Safe borrow checker view
    line_of(2, 114, "Safe Rust (&amp;mut slice[..mid], &amp;mut slice[mid..]): borrow checker tracks whole slice → E0499", 12, "ink", 650),
    '<rect x="2" y="124" width="624" height="22" rx="3" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(314, 139, "1st &amp;mut borrow locks ALL of slice  ←  2nd &amp;mut borrow collides here!", 11.5, "ink", 600).replace("<text ", '<text text-anchor="middle" '),
    # split_at_mut view
    line_of(2, 174, "split_at_mut (after assert!(mid &lt;= len)): two disjoint raw-pointer halves", 12, "ink", 650),
    '<rect x="2" y="184" width="310" height="36" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(157, 200, "from_raw_parts_mut(ptr, mid)", 11.5, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    line_of(157, 214, "indices [0, 3) · exclusive &amp;mut", 11).replace("<text ", '<text text-anchor="middle" '),
    '<rect x="316" y="184" width="310" height="36" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(471, 200, "from_raw_parts_mut(ptr.add(mid), len - mid)", 11, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    line_of(471, 214, "indices [3, 6) · exclusive &amp;mut", 11).replace("<text ", '<text text-anchor="middle" '),
    line_of(2, 244, "Both returned halves inherit the input borrow's lifetime and never overlap in memory.", 11.5),
    line_of(2, 260, "Bounds check runs in safe Rust first; unsafe covers only constructing the two disjoint slices.", 11.5),
]) + "</svg>"


# Chapter 13: packed struct raw borrow vs misaligned reference (13.2)
D["eacb2a57-3a02"] = """<h1>Packed struct fields: &amp;raw const skips the misaligned reference</h1>
<svg viewBox="0 0 628 268" width="628" height="268">""" + marker("pk13") + "".join([
    line_of(2, 14, "#[repr(C, packed)] PackedHeader (11 bytes, align 1): timestamp crosses 8-byte boundary", 12.5, "ink", 650),
    grid(2, 28, [("del", 1, "blue"), ("timestamp (u64, bytes 1..9)", 8, "acc"), ("len", 2, "green")], 56),
    boundaries(2, 28, 8, 2, 56),
    ticks(2, 78, [0, 1, 8, 9, 11], 56),
    # Bad path
    '<rect x="2" y="108" width="302" height="114" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(12, 128, "Wrong: &amp;header.timestamp as *const u64", 11.5, "ink", 650, CODE),
    line_of(12, 148, "1. Creates an intermediate &amp;u64 at offset 1.", 11.5),
    line_of(12, 166, "2. Safe Rust rejects it with E0793; forcing it", 11.5),
    line_of(12, 182, "   in unsafe is immediate UB (even unread!).", 11.5),
    line_of(12, 204, "References MUST be 8-byte aligned for u64.", 11.5, "ink", 600),
    # Good path
    '<rect x="316" y="108" width="310" height="114" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(326, 128, "Right: &amp;raw const header.timestamp", 11.5, "ink", 650, CODE),
    line_of(326, 148, "1. Forms *const u64 directly — no reference.", 11.5),
    line_of(326, 166, "2. Unaligned raw pointers are completely valid.", 11.5),
    line_of(326, 182, "3. ptr::read_unaligned(raw) copies 8 bytes.", 11.5),
    line_of(326, 204, "Sound on every architecture and alignment.", 11.5, "ink", 600),
    line_of(2, 250, "The red line marks byte offset 8: timestamp starts at offset 1, not a multiple of align_of::&lt;u64&gt;() = 8.", 11.5),
]) + "</svg>"


# Chapter 13: aliasing optimizer diagram for compute(&u32, &mut u32) (13.4)
D["f1da2399-f59d"] = """<h1>Why aliasing &amp;u32 and &amp;mut u32 breaks the optimizer</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("al13") + "".join([
    line_of(2, 14, "compute(input: &amp;u32, output: &amp;mut u32) called with both pointing at x = 12 (UB!)", 12.5, "ink", 650),
    # Left: unoptimized
    '<rect x="2" y="30" width="302" height="214" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    line_of(12, 50, "Unoptimized (reloads memory each line)", 12, "ink", 650),
    word(12, 62, 282, 34, "1. if *input (12) &gt; 10 → *output = 1", "", "blue"),
    '<path d="M153 96 V112" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#al13)"/>',
    word(12, 118, 282, 34, "2. x in RAM is now 1 (aliased!)", "", "warm"),
    '<path d="M153 152 V168" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#al13)"/>',
    word(12, 174, 282, 34, "3. if *input (1) &gt; 5 → false · leaves x = 1", "", "grey"),
    line_of(12, 230, "Result in dev build: x = 1", 12, "ink", 650, CODE),

    # Right: optimized under noalias
    '<rect x="316" y="30" width="310" height="214" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(326, 50, "Optimized (compiler assumes noalias)", 12, "ink", 650),
    word(326, 62, 290, 34, "1. Load *input (12) once into register r0", "", "blue"),
    '<path d="M471 96 V112" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#al13)"/>',
    word(326, 118, 290, 34, "2. Since r0 &gt; 10 implies r0 &gt; 5:", "", "acc"),
    '<path d="M471 152 V168" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#al13)"/>',
    word(326, 174, 290, 34, "3. Fold *output = 1; *output *= 2 → *output = 2", "", "warm"),
    line_of(326, 230, "Result in release build: x = 2", 12, "ink", 650, CODE),

    line_of(2, 268, "Same function, same input, different answer: LLVM emits noalias on &amp;mut T and assumes no aliasing.", 11.5),
]) + "</svg>"


# Chapter 13: TaggedU32Ptr bit-level layout (13.5)
D["cd082dd9-06fe"] = """<h1>TaggedU32Ptr&lt;'a&gt;: packing a 2-bit tag without losing provenance</h1>
<svg viewBox="0 0 628 262" width="628" height="262">""" + marker("tg13") + "".join([
    line_of(2, 14, "Any aligned &amp;u32 address is a multiple of 4, so bits 1..0 are always 00", 12.5, "ink", 650),
    # 64-bit pointer strip
    '<rect x="2" y="28" width="490" height="40" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(247, 46, "bits 63..2: aligned u32 address", 12, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    line_of(247, 62, "62 upper bits (preserved unchanged)", 11).replace("<text ", '<text text-anchor="middle" '),
    '<rect x="492" y="28" width="134" height="40" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(559, 46, "bits 1..0: tag", 12, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    line_of(559, 62, "00, 01, 10, or 11", 11).replace("<text ", '<text text-anchor="middle" '),
    line_of(2, 84, "bit 63", 10.5, "muted", 400, CODE),
    line_of(474, 84, "bit 2", 10.5, "muted", 400, CODE),
    line_of(596, 84, "bit 0", 10.5, "muted", 400, CODE),

    # Three strict provenance steps
    word(2, 106, 186, 52, "1. Store tag", "base.map_addr(|a| a | tag)", "blue"),
    '<path d="M188 132 H214" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#tg13)"/>',
    word(222, 106, 182, 52, "2. Read tag (safe)", "(raw.addr() &amp; 0b11) as u8", "warm"),
    '<path d="M404 132 H430" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#tg13)"/>',
    word(438, 106, 188, 52, "3. Untag &amp; deref", "raw.map_addr(|a| a &amp; !0b11)", "green"),

    '<rect x="2" y="176" width="624" height="72" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(12, 196, "Why this stays sound under Strict Provenance", 12, "ink", 650),
    line_of(12, 214, "• Zero as usize / as *const u32 casts — map_addr copies target's provenance onto the new pointer.", 11.5),
    line_of(12, 232, "• PhantomData&lt;&amp;'a u32&gt; binds TaggedU32Ptr&lt;'a&gt; to target's lifetime so it can never dangle.", 11.5),
]) + "</svg>"


# Chapter 13: ByteCursor stepping and PhantomData lifetime (13.6)
D["2032d8ab-6b62"] = """<h1>ByteCursor&lt;'a&gt;: stepping ptr and len while PhantomData pins 'a</h1>
<svg viewBox="0 0 628 274" width="628" height="274">""" + marker("bc13") + "".join([
    line_of(2, 14, "Backing slice: 8 bytes [01, 02, 03, 04, 'a', 'b', 'c', 0xFF] borrowed for lifetime 'a", 12.5, "ink", 650),
    grid(2, 28, [("01", 1, "blue"), ("02", 1, "blue"), ("03", 1, "blue"), ("04", 1, "blue"), ("'a'", 1, "green"), ("'b'", 1, "green"), ("'c'", 1, "green"), ("FF", 1, "grey")], 78),
    # Step 1
    '<path d="M2 88 V66" fill="none" stroke="var(--blue-border)" stroke-width="2" marker-end="url(#bc13)"/>',
    line_of(10, 88, "Start: ptr = base + 0, len = 8", 11.5, "ink", 650, CODE),
    # Step 2
    '<path d="M314 114 V66" fill="none" stroke="var(--green-border)" stroke-width="2" marker-end="url(#bc13)"/>',
    line_of(322, 114, "read_u32_le(): ptr + 4, len = 4", 11.5, "ink", 650, CODE),
    # Step 3
    '<path d="M548 140 V66" fill="none" stroke="var(--acc-border)" stroke-width="2" marker-end="url(#bc13)"/>',
    line_of(268, 140, "read_bytes(3): ptr + 7, len = 1  →", 11.5, "ink", 650, CODE),

    '<path d="M0 160 H628" stroke="var(--divider)" stroke-width="1"/>',
    '<rect x="2" y="176" width="302" height="84" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(12, 196, "Every step preserves the type invariant", 12, "ink", 650),
    line_of(12, 214, "Checks len &gt;= n before calling ptr.byte_add(n)", 11.5),
    line_of(12, 230, "and len -= n, so [ptr, ptr + len) never", 11.5),
    line_of(12, 246, "leaves the original slice allocation.", 11.5),

    '<rect x="316" y="176" width="310" height="84" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(326, 196, "Why PhantomData&lt;&amp;'a [u8]&gt; is mandatory", 12, "ink", 650),
    line_of(326, 214, "Raw NonNull&lt;u8&gt; carries no lifetime. Without", 11.5),
    line_of(326, 230, "PhantomData&lt;&amp;'a [u8]&gt;, callers could drop the", 11.5),
    line_of(326, 246, "Vec&lt;u8&gt; while keeping the cursor (blocked: E0597).", 11.5),
]) + "</svg>"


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


# Chapter 14: uninitialized byte state + ZST stack/heap layout (upgraded to spatial SVG)
D["c4797a00-4221"] = """<h1>Uninit is a 257th byte state; zero-sized types touch zero heap bytes</h1>
<svg viewBox="0 0 628 308" width="628" height="308">""" + PAD + marker("uz14") + "".join([
    line_of(2, 14, "Abstract machine bytes: an uninitialized byte is NOT an arbitrary fixed u8 value", 12.5, "ink", 650),
    grid(2, 28, [("0x41", 2, "green"), ("0x00", 2, "green"), ("", 2, None), ("", 2, None)], 78),
    line_of(392, 50, "uninit", 12, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    line_of(548, 50, "uninit", 12, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    line_of(2, 82, "Initialized: fixed 0x00..=0xFF", 11.5, "ink", 600),
    line_of(316, 82, "Uninitialized: reading into ANY type (even u8) is UB", 11.5, "ink", 600),
    '<path d="M0 100 H628" stroke="var(--divider)" stroke-width="1"/>',

    # Bottom: ZSTs and Vec<Marker>
    line_of(2, 124, "Zero-sized types (ZSTs): 0 bytes of data, arbitrary alignment, zero heap allocation", 12.5, "ink", 650),
    word(2, 138, 136, 44, "() / Marker", "size 0 · align 1", "blue"),
    word(148, 138, 136, 44, "[u64; 0]", "size 0 · align 8", "blue"),
    word(294, 138, 160, 44, "#[repr(align(64))]", "size 0 · align 64", "warm"),
    word(464, 138, 162, 44, "PhantomData&lt;T&gt;", "size 0 · align 1", "grey"),

    # Vec<Marker> stack header pointing to dangling
    line_of(2, 206, "Vec&lt;Marker&gt;::with_capacity(1_000) after 10 pushes:", 12, "ink", 650),
    word(2, 218, 160, 44, "ptr: NonNull::dangling()", "non-null, aligned", "acc"),
    word(168, 218, 134, 44, "cap: usize::MAX", "infinite ZST room", "green"),
    word(308, 218, 100, 44, "len: 10", "only counter", "blue"),
    '<path d="M416 240 H456" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#uz14)"/>',
    '<rect x="464" y="218" width="162" height="44" rx="4" fill="none" stroke="var(--svg-stroke)" stroke-width="1.4" stroke-dasharray="4 3"/>',
    line_of(545, 238, "Heap: 0 bytes", 12, "ink", 650).replace("<text ", '<text text-anchor="middle" '),
    line_of(545, 254, "no alloc call ever made", 11).replace("<text ", '<text text-anchor="middle" '),
    line_of(2, 290, "HashSet&lt;T&gt; uses this same rule by wrapping HashMap&lt;T, ()&gt; — storing zero bytes per value.", 11.5),
]) + "</svg>"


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


# Chapter 14: Vec::spare_capacity_mut and Box::new_uninit_slice heap diagram (NEW 14.2)
D["af88b390-f46e"] = """<h1>Writing straight into Vec::spare_capacity_mut() without pre-zeroing</h1>
<svg viewBox="0 0 628 282" width="628" height="282">""" + PAD + marker("sp14") + "".join([
    line_of(2, 14, "Before: dst = b\"hdr:\".to_vec(); dst.reserve(7) — len = 4, cap = 11", 12.5, "ink", 650),
    grid(2, 28, [("h", 1, "green"), ("d", 1, "green"), ("r", 1, "green"), (":", 1, "green"), ("", 7, None)], 56),
    line_of(422, 50, "spare_capacity_mut(): &amp;mut [MaybeUninit&lt;u8&gt;] (7 uninit)", 11.5, "ink", 600).replace("<text ", '<text text-anchor="middle" '),
    ticks(2, 78, [0, 4, 11], 56),

    '<path d="M112 96 V126" fill="none" stroke="var(--arrow)" stroke-width="1.8" marker-end="url(#sp14)"/>',
    line_of(126, 116, "1. spare[..7].write_copy_of_slice(b\"payload\")  (safe, Rust 1.93)", 11.5, "ink", 650, CODE),

    line_of(2, 148, "After write_copy_of_slice + unsafe { dst.set_len(11) }:", 12.5, "ink", 650),
    grid(2, 162, [("h", 1, "green"), ("d", 1, "green"), ("r", 1, "green"), (":", 1, "green"), ("payload (7 bytes initialized)", 7, "blue")], 56),
    ticks(2, 212, [0, 4, 11], 56),

    line_of(2, 246, "Box::new_uninit_slice(n) works the same way for a fixed-size heap buffer: allocate uninit,", 11.5),
    line_of(2, 264, "fill via write_copy_of_slice, then call Box::assume_init() in O(1) without moving bytes.", 11.5),
]) + "</svg>"


# Chapter 14: Field-by-field struct init byte grid (NEW 14.3)
D["25b7c0d0-796e"] = """<h1>Field-by-field initialization inside MaybeUninit&lt;RecordMeta&gt;</h1>
<svg viewBox="0 0 628 270" width="628" height="270">""" + PAD + marker("fb14") + "".join([
    line_of(2, 14, "slot: MaybeUninit&lt;RecordMeta&gt; (48 bytes on 64-bit: String 24 B + Vec&lt;u8&gt; 24 B)", 12.5, "ink", 650),
    # Step 1: Prepare owned values in safe Rust
    word(2, 28, 294, 42, "1. Prepare fallible values first (safe)", "name.to_owned() and tags.to_vec()", "blue"),
    '<path d="M296 49 H326" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#fb14)"/>',
    word(334, 28, 292, 42, "2. Commit via &amp;raw mut + .write()", "No panic possible between the two writes!", "green"),

    # Memory strip
    line_of(2, 96, "In-place writes through ptr = slot.as_mut_ptr():", 12, "ink", 650),
    '<rect x="2" y="108" width="290" height="44" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(147, 127, "(&amp;raw mut (*ptr).name).write(owned_name)", 11, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    line_of(147, 143, "bytes 0..24 (String: ptr, len, cap)", 11).replace("<text ", '<text text-anchor="middle" '),

    '<rect x="292" y="108" width="290" height="44" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(437, 127, "(&amp;raw mut (*ptr).tags).write(owned_tags)", 11, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    line_of(437, 143, "bytes 24..48 (Vec&lt;u8&gt;: ptr, len, cap)", 11).replace("<text ", '<text text-anchor="middle" '),

    '<rect x="582" y="108" width="44" height="44" fill="url(#pad)" stroke="var(--svg-stroke)" stroke-width="1" stroke-dasharray="3 3"/>',
    line_of(604, 134, "pad", 10.5, "muted", 600).replace("<text ", '<text text-anchor="middle" '),

    line_of(2, 178, "Why &amp;raw mut instead of &amp;mut (*ptr).name:", 12, "ink", 650),
    line_of(2, 196, "• Forming &amp;mut String to uninitialized bytes is immediate UB, and *field = val would drop garbage.", 11.5),
    line_of(2, 214, "• &amp;raw mut creates a raw pointer with no validity check, and .write() overwrites without dropping.", 11.5),
    line_of(2, 234, "• Any struct padding bytes may stay uninitialized before calling unsafe { slot.assume_init() }.", 11.5),
]) + "</svg>"


# Chapter 14: normal vs volatile accesses (upgraded to before/after optimizer SVG)
D["01119c58-9a72"] = """<h1>How the optimizer transforms ordinary accesses vs volatile accesses</h1>
<svg viewBox="0 0 628 304" width="628" height="304">""" + marker("vo14") + "".join([
    line_of(2, 14, "Case A: polling a hardware status register (while *status == 0 {})", 12.5, "ink", 650),
    '<rect x="2" y="26" width="302" height="86" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    line_of(12, 46, "Ordinary read (*status)", 12, "ink", 650),
    line_of(12, 66, "r0 = load [status]   // hoisted out!", 11.5, "ink", 400, CODE),
    line_of(12, 82, "if r0 == 0 { loop {} }  // hangs forever", 11.5, "muted", 400, CODE),
    line_of(12, 102, "Optimizer assumes RAM never changes externally.", 11),

    '<rect x="316" y="26" width="310" height="86" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(326, 46, "ptr::read_volatile(status)", 12, "ink", 650, CODE),
    line_of(326, 66, "loop: r0 = load_volatile [status]", 11.5, "ink", 400, CODE),
    line_of(326, 82, "      if r0 == 0 { goto loop }", 11.5, "ink", 400, CODE),
    line_of(326, 102, "Every iteration issues a real load from hardware.", 11),

    '<path d="M0 128 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 152, "Case B: consecutive FIFO writes (*tx = a; *tx = b;) or final secret wipe", 12.5, "ink", 650),
    '<rect x="2" y="164" width="302" height="92" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    line_of(12, 184, "Ordinary writes", 12, "ink", 650),
    line_of(12, 204, "store [tx] = b  // write a DELETED!", 11.5, "ink", 400, CODE),
    line_of(12, 222, "secret.fill(0)  // wipe DELETED on drop!", 11.5, "muted", 400, CODE),
    line_of(12, 244, "Dead-store elimination drops unseen writes.", 11),

    '<rect x="316" y="164" width="310" height="92" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(326, 184, "ptr::write_volatile(tx, ...)", 12, "ink", 650, CODE),
    line_of(326, 204, "store_volatile [tx] = a", 11.5, "ink", 400, CODE),
    line_of(326, 222, "store_volatile [tx] = b  // both emitted!", 11.5, "ink", 400, CODE),
    line_of(326, 244, "Neither elided nor reordered across volatile ops.", 11),

    line_of(2, 284, "Volatile constrains the compiler only — not CPU reordering of normal RAM. Volatile on ZSTs is a no-op.", 11.5),
]) + "</svg>"


# Chapter 14: Two memory domains of volatile (NEW 14.4)
D["a853c209-5428"] = """<h1>Two volatile domains in Rust 1.100: inside vs outside Rust allocations</h1>
<svg viewBox="0 0 628 242" width="628" height="242">""" + marker("vd14") + "".join([
    '<rect x="2" y="14" width="302" height="184" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(12, 36, "Domain 1: Inside a Rust allocation", 12.5, "ink", 650),
    line_of(12, 54, "e.g., scrub_secret(&amp;mut [u8]) or DMA buffer", 11.5, "muted"),
    word(12, 68, 282, 42, "ptr = &amp;mut secret[i]", "carries Rust allocation provenance", "green"),
    '<path d="M153 110 V130" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#vd14)"/>',
    word(12, 136, 282, 48, "write_volatile(ptr, 0)", "must obey all alignment, bounds &amp; provenance", "blue"),

    '<rect x="316" y="14" width="310" height="184" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(326, 36, "Domain 2: Outside any Rust allocation", 12.5, "ink", 650),
    line_of(326, 54, "e.g., hardware MMIO register (Chapter 27)", 11.5, "muted"),
    word(326, 68, 290, 42, "ptr::without_provenance_mut(0x4000_0000)", "fixed hardware address · no Rust allocation", "warm"),
    '<path d="M471 110 V130" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#vd14)"/>',
    word(326, 136, 290, 48, "read_volatile / write_volatile", "provenance irrelevant; hardware defines semantics", "acc"),

    line_of(2, 224, "Both domains are still non-atomic: neither provides thread synchronization or data-race freedom.", 11.5),
]) + "</svg>"


# Chapter 14: volatile vs atomic two-thread timeline (upgraded to spatial SVG)
D["df5a6999-0fb0"] = """<h1>Two threads: volatile is a data race (UB); atomics synchronize cleanly</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + marker("va14") + "".join([
    line_of(2, 14, "Wrong: sharing a flag with write_volatile / read_volatile across threads", 12.5, "ink", 650),
    line_of(2, 48, "Thread 1", 11.5, "ink", 650),
    '<path d="M68 44 H624" stroke="var(--svg-stroke)" stroke-width="1.2"/>',
    word(76, 24, 144, 38, "data = 42;", "ordinary write", "grey"),
    word(236, 24, 194, 38, "write_volatile(stop, true)", "no release fence!", "warm"),

    line_of(2, 108, "Thread 2", 11.5, "ink", 650),
    '<path d="M68 104 H624" stroke="var(--svg-stroke)" stroke-width="1.2"/>',
    word(266, 84, 186, 38, "read_volatile(stop)", "concurrent access = DATA RACE", "acc"),
    word(466, 84, 156, 38, "read(data) → 0 or UB!", "CPU may reorder RAM", "warm"),
    '<path d="M350 62 V82" fill="none" stroke="var(--svg-red)" stroke-width="2" stroke-dasharray="3 2"/>',

    '<path d="M0 144 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 168, "Right: std::sync::atomic::AtomicBool (zero unsafe; full treatment in Chapter 22)", 12.5, "ink", 650),
    line_of(2, 206, "Thread 1", 11.5, "ink", 650),
    '<path d="M68 202 H624" stroke="var(--svg-stroke)" stroke-width="1.2"/>',
    word(76, 182, 144, 38, "prepare work", "ordinary writes", "blue"),
    word(236, 182, 202, 38, "stop.store(true, Release)", "publishes prior writes", "green"),

    line_of(2, 268, "Thread 2", 11.5, "ink", 650),
    '<path d="M68 264 H624" stroke="var(--svg-stroke)" stroke-width="1.2"/>',
    word(280, 244, 198, 38, "stop.load(Acquire) == true", "synchronizes-with store", "green"),
    word(492, 244, 130, 38, "sees all writes!", "data-race free", "blue"),
    '<path d="M350 220 L374 242" fill="none" stroke="var(--green-border)" stroke-width="2" marker-end="url(#va14)"/>',
    line_of(390, 236, "happens-before", 11, "ink", 650),

    line_of(2, 302, "Volatile talks to hardware outside Rust's memory model; atomics synchronize threads inside it.", 11.5),
]) + "</svg>"


# Chapter 14: Safe std::io::Read vs raw C read buffer boundary (NEW 14.6)
D["1e7ca06a-0961"] = """<h1>Why std::io::Read needs initialized bytes while raw C read() does not</h1>
<svg viewBox="0 0 628 242" width="628" height="242">""" + PAD + marker("rd14") + "".join([
    '<rect x="2" y="14" width="302" height="190" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(12, 36, "Safe trait: Read::read(&amp;mut self, buf: &amp;mut [u8])", 11.5, "ink", 650),
    line_of(12, 56, "Any safe crate can implement Read and inspect buf:", 11),
    '<rect x="12" y="68" width="282" height="34" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(22, 89, "let old = buf[0]; // legal in Read!", 11, "ink", 600, CODE),
    line_of(12, 122, "Passing uninit memory as &amp;mut [u8] triggers UB", 11.5, "ink", 600),
    line_of(12, 138, "even if std::fs::File itself wouldn't read it.", 11.5),
    line_of(12, 166, "Fix on stable: zero once &amp; track initialized.", 11.5),
    line_of(12, 184, "Nightly: std::io::BorrowedBuf (not stable in 1.100).", 11, "muted"),

    '<rect x="316" y="14" width="310" height="190" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(326, 36, "Raw OS/C API: read(fd, dst: *mut u8, cap) -&gt; isize", 11.5, "ink", 650),
    line_of(326, 56, "Kernel/C writes directly into Box&lt;[MaybeUninit&lt;u8&gt;]&gt;:", 11),
    grid(326, 68, [("n bytes written", 4, "green"), ("", 4, None)], 36),
    line_of(542, 89, "uninit", 11, "ink", 600, CODE).replace("<text ", '<text text-anchor="middle" '),
    line_of(326, 122, "1. Check n &gt;= 0 and (n as usize) &lt;= cap.", 11.5),
    line_of(326, 140, "2. Expose ONLY raw[..n].assume_init_ref().", 11.5),
    line_of(326, 166, "Zero bytes pre-zeroed before the read!", 11.5, "ink", 650),
    line_of(326, 184, "Tail raw[n..] remains untouched MaybeUninit.", 11, "muted"),

    line_of(2, 228, "kvstore::ReadBuffer (14.7) supports BOTH paths cleanly behind one three-zone invariant.", 11.5),
]) + "</svg>"


# Chapter 14: ReadBuffer watermark progression timeline (NEW 14.7)
D["4804c212-567d"] = """<h1>kvstore::ReadBuffer in action: watermarks across four calls</h1>
<svg viewBox="0 0 628 292" width="628" height="292">""" + PAD + "".join([
    line_of(2, 14, "ReadBuffer::with_capacity(1024): how filled and initialized move (not to scale)", 12.5, "ink", 650),
    # Row 1: fresh
    line_of(2, 42, "1. with_capacity(1024)", 11.5, "ink", 650, CODE),
    '<rect x="196" y="26" width="430" height="28" fill="url(#pad)" stroke="var(--svg-stroke)" stroke-width="1" stroke-dasharray="3 3"/>',
    line_of(411, 44, "0..1024 uninit  (filled=0, init=0 · 0 B zeroed)", 11, "ink", 600).replace("<text ", '<text text-anchor="middle" '),

    # Row 2: read_from 24
    line_of(2, 92, "2. read_from(&amp;mut f, 24)", 11.5, "ink", 650, CODE),
    '<rect x="196" y="76" width="84" height="28" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(238, 94, "0..24", 11, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    '<rect x="280" y="76" width="346" height="28" fill="url(#pad)" stroke="var(--svg-stroke)" stroke-width="1" stroke-dasharray="3 3"/>',
    line_of(453, 94, "24..1024 uninit  (filled=24, init=24)", 11, "ink", 600).replace("<text ", '<text text-anchor="middle" '),

    # Row 3: read_from 64 (returns 12)
    line_of(2, 142, "3. read_from(&amp;mut f, 64)", 11.5, "ink", 650, CODE),
    '<rect x="196" y="126" width="128" height="28" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(260, 144, "0..36 filled", 11, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    '<rect x="324" y="126" width="114" height="28" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(381, 144, "36..88 init", 11, "ink", 600, CODE).replace("<text ", '<text text-anchor="middle" '),
    '<rect x="438" y="126" width="188" height="28" fill="url(#pad)" stroke="var(--svg-stroke)" stroke-width="1" stroke-dasharray="3 3"/>',
    line_of(532, 144, "88..1024 uninit", 11, "ink", 600).replace("<text ", '<text text-anchor="middle" '),

    # Row 4: clear() + read_from 16 (returns 5)
    line_of(2, 192, "4. clear() + read(16)", 11.5, "ink", 650, CODE),
    '<rect x="196" y="176" width="52" height="28" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(222, 194, "0..5", 11, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    '<rect x="248" y="176" width="190" height="28" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(343, 194, "5..88 init spare (0 B zeroed!)", 11, "ink", 600).replace("<text ", '<text text-anchor="middle" '),
    '<rect x="438" y="176" width="188" height="28" fill="url(#pad)" stroke="var(--svg-stroke)" stroke-width="1" stroke-dasharray="3 3"/>',
    line_of(532, 194, "88..1024 uninit", 11, "ink", 600).replace("<text ", '<text text-anchor="middle" '),

    '<rect x="2" y="224" width="624" height="56" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(12, 244, "Verified by kvstore::buffer unit tests (read_from chunk reuse)", 11.5, "ink", 650, CODE),
    line_of(12, 264, "Because initialized stays at 88 across clear(), step 4 reuses warmed memory with zero re-zeroing.", 11.5),
]) + "</svg>"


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


# Chapter 15: concept map
D["e3fcd4f4-e405"] = "<h1>Chapter 15 at a glance: the Drop trait, RAII and safe resource teardown</h1>" + DOWN.join([
    band("How destruction works (15.1 and 15.2)",
         box("Drop &amp; drop order", "Locals LIFO, struct fields in declaration order, Rust 2024 temp scopes", "blue"),
         box("The RAII pattern", "Tie OS handles and temp files to ownership so every exit cleans up", "blue")),
    band("Controlling cleanup (15.3 and 15.4)",
         box("Drop guards", "ScopeGuard with Option or ManuallyDrop — solving E0509 in into_inner", "acc"),
         box("Move, drop flags &amp; Clone", "Conditional moves toggle stack drop flags; exclusive handles skip Clone", "acc")),
    band("Limits &amp; API design (15.5 and 15.6)",
         box("Leak &amp; forget semantics", "Drop is not guaranteed to run — unsafe code must never rely on it", "warm"),
         box("Resource-safe APIs", "Two-phase teardown: explicit close() -> Result plus Drop fallback", "warm")),
    band("Put it together (15.7)",
         box("Project B grows", "LockFile and DataFileGuard add safe file-handle &amp; lock guards to kvstore", "green")),
])


# Chapter 15: destruction order (locals LIFO vs struct fields declaration order)
D["39b5dce0-9004"] = """<h1>Destruction order: locals drop LIFO, struct fields drop in declaration order</h1>
<svg viewBox="0 0 628 282" width="628" height="282">""" + marker("do15") + "".join([
    line_of(2, 14, "Block declares _a, then _b, then _c = Container { first, second }", 12.5, "ink", 650),
    # Left: declaration order
    '<rect x="2" y="28" width="218" height="214" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(12, 48, "1. Created in scope", 12, "ink", 650),
    word(12, 58, 198, 34, "let _a = LogDrop(\"local:a\")", "", "grey"),
    word(12, 100, 198, 34, "let _b = LogDrop(\"local:b\")", "", "grey"),
    '<rect x="12" y="142" width="198" height="90" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(22, 160, "let _c = Container", 12, "ink", 650, CODE),
    line_of(22, 182, "• first:  \"field:first\"", 11.5, "ink", 400, CODE),
    line_of(22, 200, "• second: \"field:second\"", 11.5, "ink", 400, CODE),
    line_of(22, 220, "impl Drop for Container", 11, "muted", 400, CODE),

    '<path d="M222 135 H254" fill="none" stroke="var(--arrow)" stroke-width="1.8" marker-end="url(#do15)"/>',

    # Right: drop sequence
    '<rect x="262" y="28" width="364" height="214" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(272, 48, "2. Exact drop order at closing }", 12, "ink", 650),
    word(272, 58, 344, 30, "1. Container::drop(&amp;mut _c)   (outer Drop first)", "", "acc"),
    word(272, 94, 344, 30, "2. _c.first   (\"field:first\")  (field 1)", "", "warm"),
    word(272, 130, 344, 30, "3. _c.second  (\"field:second\") (field 2)", "", "warm"),
    word(272, 166, 344, 30, "4. _b         (\"local:b\")      (LIFO)", "", "blue"),
    word(272, 202, 344, 30, "5. _a         (\"local:a\")      (LIFO)", "", "blue"),

    line_of(2, 266, "Arrays and slices drop front-to-back (0, 1, 2). Call std::mem::drop(x) to drop a local earlier.", 11.5),
]) + "</svg>"


# Chapter 15: RAII lifecycle of TempFile across 3 exits
D["fdb906b9-d42d"] = """<h1>RAII ties resource cleanup to ownership across every exit path</h1>
<svg viewBox="0 0 628 242" width="628" height="242">""" + marker("ra15") + "".join([
    '<rect x="2" y="80" width="174" height="68" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(89, 102, "TempFile::create()", 12.5, "ink", 650).replace("<text ", '<text text-anchor="middle" '),
    line_of(89, 120, "acquires file handle", 11.5).replace("<text ", '<text text-anchor="middle" '),
    line_of(89, 136, "keep = false", 11.5, "muted", 400, CODE).replace("<text ", '<text text-anchor="middle" '),
    # Three branches
    '<path d="M176 98 L234 42" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ra15)"/>',
    '<path d="M176 114 H234" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ra15)"/>',
    '<path d="M176 130 L234 188" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ra15)"/>',

    word(242, 14, 166, 52, "Normal scope exit", "leaves block cleanly", "grey"),
    '<path d="M408 40 H440" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ra15)"/>',
    word(448, 14, 178, 52, "Drop runs", "closes handle &amp; removes file", "green"),

    word(242, 88, 166, 52, "Early ? or panic!", "stack unwinds automatically", "warm"),
    '<path d="M408 114 H440" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ra15)"/>',
    word(448, 88, 178, 52, "Drop still runs", "closes handle &amp; removes file", "green"),

    word(242, 162, 166, 52, "tmp.persist()", "flushes, sets keep = true", "acc"),
    '<path d="M408 188 H440" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ra15)"/>',
    word(448, 162, 178, 52, "File kept on disk", "returns PathBuf to caller", "blue"),

    line_of(2, 232, "Closing the File handle before fs::remove_file keeps the same RAII guard portable to Windows.", 11.5),
]) + "</svg>"


# Chapter 15: Rust 2021 vs Rust 2024 temporary scope timeline (NEW 15.1)
D["de52d8e0-d1d9"] = """<h1>Rust 2024 shortened temporary scopes prevent borrow panics in else</h1>
<svg viewBox="0 0 628 274" width="628" height="274">""" + marker("ts15") + "".join([
    line_of(2, 14, "if let Some(v) = *cell.borrow() { v } else { *cell.borrow_mut() = Some(42); 42 }", 11.5, "ink", 650, CODE),
    # Rust 2021 lane
    line_of(2, 46, "Rust 2021 (before):", 12, "ink", 650),
    '<rect x="136" y="30" width="490" height="32" rx="3" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(146, 50, "Ref guard from cell.borrow() stays ALIVE all the way past else!", 11.5, "ink", 600),
    '<rect x="318" y="68" width="276" height="28" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(456, 86, "cell.borrow_mut() → PANIC / deadlock!", 11, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    '<path d="M456 62 V66" fill="none" stroke="var(--svg-red)" stroke-width="2"/>',

    '<path d="M0 112 H628" stroke="var(--divider)" stroke-width="1"/>',

    # Rust 2024 lane
    line_of(2, 142, "Rust 2024 (now):", 12, "ink", 650),
    '<rect x="136" y="126" width="184" height="32" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(228, 146, "Ref guard dropped here", 11.5, "ink", 650).replace("<text ", '<text text-anchor="middle" '),
    '<path d="M320 142 H346" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ts15)"/>',
    '<rect x="354" y="126" width="272" height="32" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(490, 146, "else: cell.borrow_mut() succeeds cleanly!", 11.5, "ink", 650).replace("<text ", '<text text-anchor="middle" '),

    # Tail expression note box
    '<rect x="2" y="182" width="624" height="78" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(12, 202, "Tail expression temporary scope (also fixed in Rust 2024)", 12, "ink", 650),
    line_of(12, 222, "fn tail_expr_len() -&gt; usize { let c = RefCell::new(\"kvstore\"); c.borrow().len() }", 11, "ink", 600, CODE),
    line_of(12, 244, "The temporary Ref drops BEFORE local c, so returning .len() compiles without an extra binding.", 11.5),
]) + "</svg>"


# Chapter 15: Multi-resource unwind stack vs C goto cleanup (NEW 15.2)
D["ec747a4f-6fe6"] = """<h1>Early ? return unwinds acquired RAII guards automatically in LIFO order</h1>
<svg viewBox="0 0 628 274" width="628" height="274">""" + marker("un15") + "".join([
    line_of(2, 14, "Acquiring three resources in sequence, then hitting an I/O error on step 3", 12.5, "ink", 650),
    # Left column: acquisition stack
    '<rect x="2" y="28" width="274" height="202" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(12, 48, "1. Acquired on the stack", 12, "ink", 650),
    word(12, 58, 254, 34, "let lock = LockFile::acquire(...)?;", "", "blue"),
    word(12, 100, 254, 34, "let tmp = TempFile::create(...)?;", "", "blue"),
    word(12, 142, 254, 34, "let data = DataFileGuard::open(...)?;", "", "blue"),
    word(12, 184, 254, 34, "write_payload(&amp;mut data)?;  ← Err!", "", "warm"),

    '<path d="M278 130 H314" fill="none" stroke="var(--arrow)" stroke-width="1.8" marker-end="url(#un15)"/>',

    # Right column: automatic LIFO unwind
    '<rect x="322" y="28" width="304" height="202" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(332, 48, "2. Automatic LIFO unwind on ? or panic!", 12, "ink", 650),
    word(332, 58, 284, 34, "1. Drop data (flushes &amp; closes handle)", "", "acc"),
    word(332, 100, 284, 34, "2. Drop tmp (closes &amp; removes temp file)", "", "acc"),
    word(332, 142, 284, 34, "3. Drop lock (closes &amp; removes lock file)", "", "acc"),
    word(332, 184, 284, 34, "4. Return Err(e) cleanly to caller", "", "green"),

    line_of(2, 256, "No goto-cleanup labels to keep in sync: adding a 4th resource automatically joins the unwind chain.", 11.5),
]) + "</svg>"


# Chapter 15: ScopeGuard solving E0509 (upgraded to memory-layout & state transition SVG)
D["bd0ba365-e642"] = """<h1>Solving E0509: Option::take() vs ManuallyDrop + mem::forget(self)</h1>
<svg viewBox="0 0 628 304" width="628" height="304">""" + marker("sg15") + "".join([
    line_of(2, 14, "SafeScopeGuard&lt;T, F&gt; (0 unsafe): Option&lt;(T, F)&gt; transitions Some → None", 12.5, "ink", 650),
    word(2, 28, 174, 48, "Active: Some((T, F))", "tag = Some · holds value + fn", "blue"),
    '<path d="M176 52 H208" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#sg15)"/>',
    word(216, 28, 188, 48, "into_inner: inner.take()", "returns T · drops unused F", "green"),
    '<path d="M404 52 H436" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#sg15)"/>',
    word(444, 28, 182, 48, "Drop sees None", "no-op · compiler happy!", "grey"),

    '<path d="M0 94 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 118, "ScopeGuard&lt;T, F&gt; (0 tag overhead): ManuallyDrop&lt;T&gt; + ManuallyDrop&lt;F&gt;", 12.5, "ink", 650),
    word(2, 132, 166, 52, "Active struct", "ManuallyDrop&lt;T&gt; + F", "acc"),
    '<path d="M168 158 H196" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#sg15)"/>',
    '<rect x="204" y="132" width="218" height="52" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(313, 152, "into_inner (unsafe)", 12, "ink", 650).replace("<text ", '<text text-anchor="middle" '),
    line_of(313, 170, "take(value) + drop(on_drop)", 11, "muted", 400, CODE).replace("<text ", '<text text-anchor="middle" '),
    '<path d="M422 158 H450" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#sg15)"/>',
    word(458, 132, 168, 52, "mem::forget(self)", "Drop::drop never runs", "green"),

    '<rect x="2" y="204" width="624" height="84" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(12, 224, "Why direct fn into_inner(self) -&gt; String { self.0 } fails with E0509", 12, "ink", 650),
    line_of(12, 244, "Rust always runs Drop::drop(&amp;mut self) when into_inner returns, requiring every field to remain", 11.5),
    line_of(12, 262, "valid. Option::take leaves None; ManuallyDrop + mem::forget(self) suppresses Drop altogether.", 11.5),
]) + "</svg>"


# Chapter 15: runtime drop flags on conditional move
D["982b3adb-62f8"] = """<h1>Drop flags let Rust drop conditionally moved locals exactly once</h1>
<svg viewBox="0 0 628 258" width="628" height="258">""" + marker("df15") + "".join([
    line_of(2, 14, "let item = LogDrop::new(...);  if move_early { drop(item); }", 12.5, "ink", 650, CODE),
    word(2, 74, 168, 52, "let item = ...", "drop_flag = true", "blue"),
    '<path d="M170 94 L218 62" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#df15)"/>',
    '<path d="M170 106 L218 148" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#df15)"/>',

    # True branch
    '<rect x="226" y="30" width="176" height="64" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(314, 50, "move_early == true", 12, "ink", 650).replace("<text ", '<text text-anchor="middle" '),
    line_of(314, 68, "drop(item) runs here", 11.5).replace("<text ", '<text text-anchor="middle" '),
    line_of(314, 84, "drop_flag = false", 11, "muted", 400, CODE).replace("<text ", '<text text-anchor="middle" '),
    '<path d="M402 62 H434" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#df15)"/>',
    '<rect x="442" y="30" width="184" height="64" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(534, 50, "At end of function", 12, "ink", 650).replace("<text ", '<text text-anchor="middle" '),
    line_of(534, 68, "drop_flag is false", 11.5).replace("<text ", '<text text-anchor="middle" '),
    line_of(534, 84, "→ skip Drop (no double drop)", 11).replace("<text ", '<text text-anchor="middle" '),

    # False branch
    '<rect x="226" y="114" width="176" height="64" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    line_of(314, 134, "move_early == false", 12, "ink", 650).replace("<text ", '<text text-anchor="middle" '),
    line_of(314, 152, "if branch skipped", 11.5).replace("<text ", '<text text-anchor="middle" '),
    line_of(314, 168, "drop_flag stays true", 11, "muted", 400, CODE).replace("<text ", '<text text-anchor="middle" '),
    '<path d="M402 146 H434" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#df15)"/>',
    '<rect x="442" y="114" width="184" height="64" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(534, 134, "At end of function", 12, "ink", 650).replace("<text ", '<text text-anchor="middle" '),
    line_of(534, 152, "drop_flag is true", 11.5).replace("<text ", '<text text-anchor="middle" '),
    line_of(534, 168, "→ run Drop once here", 11).replace("<text ", '<text text-anchor="middle" '),

    line_of(2, 212, "Drop flags live on the stack (not inside the struct!), and are optimized away whenever initialization", 11.5),
    line_of(2, 230, "state is known statically. Partial moves only work on structs without a custom Drop impl.", 11.5),
]) + "</svg>"


# Chapter 15: Overwrite drop order & mem::take / mem::replace (NEW 15.4)
D["8988cf4f-a62a"] = """<h1>Assignment drops the old value after evaluating the new one</h1>
<svg viewBox="0 0 628 264" width="628" height="264">""" + marker("ow15") + "".join([
    line_of(2, 14, "Overwriting a binding:  let mut slot = first;  slot = next;", 12.5, "ink", 650),
    word(2, 28, 176, 48, "1. Evaluate next", "new value built first", "blue"),
    '<path d="M178 52 H212" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ow15)"/>',
    word(220, 28, 186, 48, "2. Move next into slot", "slot now owns second", "green"),
    '<path d="M406 52 H440" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ow15)"/>',
    word(448, 28, 178, 48, "3. Drop old first", "runs immediately here", "acc"),

    '<path d="M0 96 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 120, "Moving a field out of a Drop struct safely with mem::take / mem::replace", 12.5, "ink", 650),
    word(2, 134, 184, 52, "AuditBuffer (impl Drop)", "pending: \"entry-1\"", "blue"),
    '<path d="M186 160 H218" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ow15)"/>',
    word(226, 134, 198, 52, "mem::replace(&amp;mut pending)", "swaps in \"entry-2\" in place", "green"),
    '<path d="M424 160 H456" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ow15)"/>',
    word(464, 134, 162, 52, "Returns \"entry-1\"", "struct stays valid for Drop!", "acc"),

    line_of(2, 214, "mem::take(&amp;mut field) is shorthand for mem::replace(&amp;mut field, Default::default()) — leaving an", 11.5),
    line_of(2, 232, "empty String (0 heap allocs) inside the struct while handing ownership of the buffer to the caller.", 11.5),
]) + "</svg>"


# Chapter 15: Naive Clone hazard on OS handle vs Exclusive / Arc (NEW 15.4)
D["73a344b7-4e75"] = """<h1>Why exclusive OS resource guards must omit Clone</h1>
<svg viewBox="0 0 628 268" width="628" height="268">""" + marker("cl15") + "".join([
    line_of(2, 14, "Wrong: deriving Clone on a LockFile that unlinks its path in Drop", 12.5, "ink", 650),
    word(2, 28, 146, 44, "lock_a: LockFile", "path = \"db.lock\"", "warm"),
    '<path d="M148 50 H182" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#cl15)"/>',
    word(190, 28, 152, 44, "lock_b = lock_a.clone()", "two owners of same file!", "warm"),
    '<path d="M342 50 H376" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#cl15)"/>',
    word(384, 28, 242, 44, "drop(lock_b) deletes db.lock!", "lock_a thinks it still holds the lock!", "acc"),

    '<path d="M0 92 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 116, "Two sound ownership designs for OS resources", 12.5, "ink", 650),
    '<rect x="2" y="130" width="302" height="122" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(12, 150, "Option A: Exclusive ownership (no Clone)", 12, "ink", 650),
    line_of(12, 170, "Used by kvstore::LockFile &amp; DataFileGuard.", 11.5),
    line_of(12, 190, "Move-only: exactly one owner can write or", 11.5),
    line_of(12, 206, "release; borrow via &amp;mut for temporary use.", 11.5),
    line_of(12, 232, "Compile-time exclusion, zero refcount cost.", 11.5, "ink", 600),

    '<rect x="316" y="130" width="310" height="122" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(326, 150, "Option B: Shared ownership via Arc&lt;Inner&gt;", 12, "ink", 650),
    line_of(326, 170, "Clone increments Arc's strong count (11.2).", 11.5),
    line_of(326, 190, "Inner's Drop runs ONCE — only when the", 11.5),
    line_of(326, 206, "very last Arc handle is dropped.", 11.5),
    line_of(326, 232, "Pair with Mutex for shared mutable handles.", 11.5, "ink", 600),
]) + "</svg>"


# Chapter 15: Leak and forget semantics — why JoinGuard was unsound vs thread::scope (upgraded to spatial SVG)
D["d524e290-9f3e"] = """<h1>Why unsafe code must never rely on Drop: JoinGuard vs thread::scope</h1>
<svg viewBox="0 0 628 314" width="628" height="314">""" + marker("lk15") + "".join([
    line_of(2, 14, "Unsound design: a droppable JoinGuard borrowing a local stack array", 12.5, "ink", 650),
    line_of(2, 48, "Caller", 11.5, "ink", 650),
    '<path d="M62 44 H624" stroke="var(--svg-stroke)" stroke-width="1.2"/>',
    word(70, 24, 134, 38, "let nums = [1,2,3];", "on caller stack", "blue"),
    word(214, 24, 156, 38, "mem::forget(guard);", "skips Drop (safe!)", "warm"),
    word(380, 24, 130, 38, "function returns", "stack frame popped!", "acc"),

    line_of(2, 108, "Worker", 11.5, "ink", 650),
    '<path d="M62 104 H624" stroke="var(--svg-stroke)" stroke-width="1.2"/>',
    word(224, 84, 166, 38, "reading &amp;nums...", "still running", "grey"),
    word(406, 84, 218, 38, "reads freed stack → UAF (UB!)", "Drop never ran to join!", "acc"),
    '<path d="M445 62 V82" fill="none" stroke="var(--svg-red)" stroke-width="2" stroke-dasharray="3 2"/>',

    '<path d="M0 144 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 168, "Sound design: std::thread::scope(|s| ...) enforces a join barrier before return", 12.5, "ink", 650),
    line_of(2, 206, "Caller", 11.5, "ink", 650),
    '<path d="M62 202 H624" stroke="var(--svg-stroke)" stroke-width="1.2"/>',
    word(70, 182, 128, 38, "let nums = [..];", "stays alive", "blue"),
    word(208, 182, 174, 38, "thread::scope(|s| ...)", "blocks until all join", "green"),
    word(472, 182, 152, 38, "scope() returns", "safe to pop nums", "blue"),

    line_of(2, 266, "Worker", 11.5, "ink", 650),
    '<path d="M62 262 H624" stroke="var(--svg-stroke)" stroke-width="1.2"/>',
    word(236, 242, 168, 38, "s.spawn(|| sum(&amp;nums))", "finishes before barrier", "green"),
    '<path d="M404 260 L468 214" fill="none" stroke="var(--green-border)" stroke-width="2" marker-end="url(#lk15)"/>',
    line_of(446, 254, "joined!", 11, "ink", 650),

    line_of(2, 304, "mem::forget, Box::leak, Rc/Arc cycles and process::exit can all skip Drop safely in Rust.", 11.5),
]) + "</svg>"


# Chapter 15: BufWriter silent error loss vs DataFileGuard::close() (NEW 15.6)
D["7ccc6f64-2760"] = """<h1>Why DataFileGuard needs close(): BufWriter::drop swallows I/O errors</h1>
<svg viewBox="0 0 628 242" width="628" height="242">""" + marker("er15") + "".join([
    line_of(2, 14, "Scenario: disk fills up (ENOSPC) while flushing buffered records", 12.5, "ink", 650),
    # Top path: relying on Drop
    line_of(2, 52, "Rely on Drop:", 11.5, "ink", 650),
    word(112, 30, 154, 44, "BufWriter::drop()", "attempts flush()", "warm"),
    '<path d="M266 52 H298" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#er15)"/>',
    word(306, 30, 134, 44, "OS returns ENOSPC", "write failed!", "acc"),
    '<path d="M440 52 H472" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#er15)"/>',
    word(480, 30, 146, 44, "Error SILENTLY LOST", "Drop returns () — lost!", "warm"),

    '<path d="M0 94 H628" stroke="var(--divider)" stroke-width="1"/>',

    # Bottom path: explicit close()
    line_of(2, 136, "Call close():", 11.5, "ink", 650),
    word(112, 114, 154, 44, "guard.close()", "into_inner() + sync_all()", "blue"),
    '<path d="M266 136 H298" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#er15)"/>',
    word(306, 114, 134, 44, "OS returns ENOSPC", "flush/sync failed", "acc"),
    '<path d="M440 136 H472" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#er15)"/>',
    word(480, 114, 146, 44, "Returns Err(ENOSPC)", "caller alerts or retries!", "green"),

    '<rect x="2" y="178" width="624" height="52" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(12, 198, "std::fs::File and std::io::BufWriter both document that errors during Drop are ignored.", 11.5, "ink", 650),
    line_of(12, 216, "Explicit close(mut self) -&gt; io::Result&lt;()&gt; surfaces flush and fsync errors; Drop is only the fallback.", 11.5),
]) + "</svg>"


# Chapter 15: Two-phase teardown & let _ vs let _guard
D["ebf02f94-c567"] = """<h1>Two-phase teardown and the let _ = guard timing trap</h1>
<svg viewBox="0 0 628 292" width="628" height="292">""" + marker("tp15") + "".join([
    line_of(2, 14, "Two-phase teardown: report errors via explicit close(self), clean up best-effort in Drop", 12.5, "ink", 650),
    '<rect x="2" y="28" width="302" height="68" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(12, 48, "Happy path: close(self) -&gt; io::Result&lt;()&gt;", 11.5, "ink", 650, CODE),
    line_of(12, 66, "Consumes self, flushes &amp; syncs, returns errors.", 11.5),
    line_of(12, 82, "Marks closed so Drop becomes a no-op.", 11.5),

    '<rect x="316" y="28" width="310" height="68" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(326, 48, "Fallback path: Drop::drop(&amp;mut self)", 11.5, "ink", 650, CODE),
    line_of(326, 66, "Runs on early ?, panic, or forgotten close().", 11.5),
    line_of(326, 82, "Best-effort flush/unlink; ignores errors, no panic.", 11.5),
    '<path d="M0 112 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 136, "Watch out: let _ = ... drops immediately; let _guard = ... holds until }", 12.5, "ink", 650),
    # let _ = timeline
    word(2, 150, 174, 42, "let _ = acquire();", "drops RIGHT HERE!", "warm"),
    '<path d="M176 171 H214" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#tp15)"/>',
    word(222, 150, 404, 42, "critical section runs UNLOCKED!", "guard was already dropped at the semicolon", "grey"),

    # let _guard = timeline
    word(2, 208, 174, 42, "let _guard = acquire();", "bound to local _guard", "blue"),
    '<path d="M176 229 H214" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#tp15)"/>',
    word(222, 208, 240, 42, "critical section runs LOCKED", "_guard stays live", "green"),
    '<path d="M462 229 H494" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#tp15)"/>',
    word(502, 208, 124, 42, "closing }", "_guard drops here", "blue"),

    line_of(2, 276, "Mark guard structs #[must_use] so bare acquire(); warns at compile time — and bind guards to a name.", 11.5),
]) + "</svg>"


# Chapter 15: kvstore LockFile & DataFileGuard (upgraded to layered persistence-path SVG)
D["4cfb0420-f825"] = """<h1>kvstore::guard: layered write path from append_bytes to durable disk</h1>
<svg viewBox="0 0 628 308" width="628" height="308">""" + marker("kv15") + "".join([
    line_of(2, 14, "DataFileGuard (#[must_use], no Clone): explicit close() flushes every layer to disk", 12.5, "ink", 650),
    word(2, 28, 128, 52, "append_bytes()", "encode_record (Ch 12)", "blue"),
    '<path d="M130 54 H152" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#kv15)"/>',
    word(160, 28, 134, 52, "BufWriter&lt;File&gt;", "userspace buffer", "warm"),
    '<path d="M294 54 H316" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#kv15)"/>',
    word(324, 28, 144, 52, "Kernel page cache", "into_inner() flushes", "acc"),
    '<path d="M468 54 H490" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#kv15)"/>',
    word(498, 28, 128, 52, "Durable disk", "file.sync_all()", "green"),

    line_of(2, 98, "close(self) returns io::Result&lt;()&gt; and consumes self (preventing use-after-close: E0382).", 11.5),
    '<path d="M0 116 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 140, "LockFile (#[must_use], no Clone): Windows-portable close-before-unlink order", 12.5, "ink", 650),
    word(2, 154, 186, 48, "1. LockFile::acquire(path)", "create_new(true) + write PID", "acc"),
    '<path d="M188 178 H216" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#kv15)"/>',
    word(224, 154, 182, 48, "2. drop(self.file.take())", "closes OS handle FIRST", "blue"),
    '<path d="M406 178 H434" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#kv15)"/>',
    word(442, 154, 184, 48, "3. fs::remove_file(path)", "succeeds on macOS/Linux/Win", "green"),

    '<rect x="2" y="222" width="624" height="72" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(12, 242, "End-to-end persistence pipeline verified across Chapters 12–15 (#![forbid(unsafe_code)] in guard.rs)", 11.5, "ink", 650),
    line_of(12, 264, "encode_record (Ch 12) → DataFileGuard::append_bytes &amp; close() (Ch 15)", 11.5, "ink", 400, CODE),
    line_of(12, 282, "→ ReadBuffer::read_from (Ch 14) → BufferView::scan (Ch 13)", 11.5, "ink", 400, CODE),
]) + "</svg>"


# Chapter 15: Project B after Chapter 15
D["2e5e2605-53d5"] = (
    "<h1>Project B after Chapter 15: kvstore adds RAII file and lock guards</h1>"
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
        box("Buffer tests &amp; doctest", "Three-zone watermarks, spare capacity + advance, chunk reuse and E0133 safety gate", "blue"),
        box("src/buffer.rs", "<b>ReadBuffer</b>: reusable <span class=\"mono\">Box&lt;[MaybeUninit&lt;u8&gt;]&gt;</span> feeding <b>BufferView</b>", "blue"),
    )
    + '<div style="height:6px"></div>'
    + checks(
        box("Guard tests &amp; compile-fail doctests", "Lock exclusion, panic cleanup, close() flush+sync, E0382 and unused_must_use", "acc"),
        box("src/guard.rs", "<b>LockFile</b> and <b>DataFileGuard</b>: safe RAII guards with explicit <b>close()</b> / <b>release()</b>", "acc"),
    )
    + '<div class="row" style="margin:5px 0"><div style="flex:1"></div><div class="arrow" style="visibility:hidden">→</div><div class="c arrow" style="flex:1">↑ re-exports</div></div>'
    + checks(
        '<div class="box" style="flex:1;visibility:hidden"></div>',
        box("src/lib.rs", "Crate root for <b>kvstore</b> (re-exports <b>record</b>, <b>view</b>, <b>buffer</b> and <b>guard</b>; zero dependencies)", "acc"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="lbl" style="margin:16px 0 5px">Still to come</div>'
    + '<div class="row">'
    + later("Sync &amp; signals", "Chapter 16") + later("Log, WAL &amp; mmap", "Chapter 17") + later("Checksums &amp; compaction", "Chapter 18") + later("TCP server", "Chapter 19")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added. Blue is existing. Dashed boxes are planned.</div>'
)


# ---------------------------------------------------------------------------
# Chapter 16: System Calls and OS Interfaces
# ---------------------------------------------------------------------------

def word2(x, y, w, h, top, sub1, sub2, color):
    return (f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="4" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
            + f'<text x="{x + w / 2}" y="{y + 18}" text-anchor="middle" font-size="11.5" font-weight="650" font-family="{CODE}" fill="var(--svg-ink)">{top}</text>'
            + f'<text x="{x + w / 2}" y="{y + 34}" text-anchor="middle" font-size="10.5" fill="var(--svg-muted)">{sub1}</text>'
            + f'<text x="{x + w / 2}" y="{y + 49}" text-anchor="middle" font-size="10.5" fill="var(--svg-muted)">{sub2}</text>')

# Chapter 16: concept map (16.1–16.7)
D["a1c4e9b2-3d70"] = "<h1>Chapter 16 at a glance: crossing from Rust into the operating system</h1>" + DOWN.join([
    band("Talking to the kernel (16.1 and 16.2)",
         box("libc and syscalls", "Trap into the kernel, check -1 + errno, retry EINTR, and uphold I/O safety", "blue"),
         box("Platform abstractions", "Isolate #[cfg] behind a private mod imp backend with a portable facade", "blue")),
    band("Processes and their environment (16.3 and 16.4)",
         box("Subprocesses", "Command, pipes, avoiding pipe deadlocks, reaping zombies, and unsafe pre_exec", "acc"),
         box("Env &amp; arguments", "OsStr / OsString boundaries and why env::set_var is unsafe in Rust 2024", "acc")),
    band("Interrupts and portability (16.5 and 16.6)",
         box("Signals &amp; interrupts", "Async-signal-safety, AtomicBool flags via sigaction, and waking syscalls", "warm"),
         box("Cross-platform design", "Target consts, path lists, and macOS / Linux / Windows differences", "warm")),
    band("Put it together (16.7)",
         box("Project B: sync &amp; shutdown", "F_FULLFSYNC / F_BARRIERFSYNC, parent-dir sync, and signal-safe close()", "green"),
         box("Project C starts: diskmap", "macOS MetadataExt + libc::statfs isolated from a portable fallback", "green")),
])


# Chapter 16: User space <-> kernel boundary (16.1)
D["b7e2f4a8-19c3"] = """<h1>Crossing the user-space / kernel boundary on Unix and Windows</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + marker("sc16") + "".join([
    line_of(2, 14, "Safe Rust calls std; std calls libc (or Win32); the CPU traps into kernel privilege ring", 12.2, "ink", 650),
    # User space box
    '<rect x="2" y="28" width="624" height="94" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(12, 46, "USER SPACE (unprivileged)", 11, "muted", 650),
    word(14, 56, 174, 52, "Your Rust code", "File::open / sync_all()", "blue"),
    '<path d="M188 82 H214" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#sc16)"/>',
    word(222, 56, 184, 52, "std::sys (PAL)", "converts paths, checks -1", "grey"),
    '<path d="M406 82 H432" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#sc16)"/>',
    word(440, 56, 174, 52, "libc / libSystem", "open(), fcntl(), errno", "acc"),

    # Privilege boundary line
    '<path d="M2 146 H626" stroke="var(--svg-red)" stroke-width="2" stroke-dasharray="6 4"/>',
    line_of(152, 141, "CPU trap: svc #0 (AArch64) / syscall (x86-64)", 11.5, "ink", 650, CODE),

    # Arrow down & up across boundary (clean, zero box overlap)
    '<path d="M527 108 V164" fill="none" stroke="var(--arrow)" stroke-width="1.8" marker-end="url(#sc16)"/>',
    '<path d="M101 170 V114" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#sc16)"/>',

    # Kernel space box
    '<rect x="2" y="170" width="624" height="74" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    line_of(12, 188, "KERNEL SPACE (privileged)", 11, "muted", 650),
    word(14, 196, 174, 38, "Return fd or -1", "sets thread-local errno", "green"),
    '<path d="M222 215 H194" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#sc16)"/>',
    word(222, 196, 184, 38, "VFS / APFS / ext4", "permissions, page cache", "grey"),
    '<path d="M440 215 H412" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#sc16)"/>',
    word(440, 196, 174, 38, "Syscall dispatch", "validates args &amp; fd table", "acc"),

    # Explanatory callout cleanly at the bottom
    '<rect x="2" y="256" width="624" height="56" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.2"/>',
    line_of(12, 275, "Why Rust calls libc instead of raw syscall instructions on macOS &amp; Windows:", 11.4, "ink", 650),
    line_of(12, 293, "macOS (libSystem) and Windows (ntdll/kernel32) do not stabilize raw syscall numbers;", 11.2),
    line_of(12, 307, "only Linux stabilizes its syscall ABI — and libc still manages thread-local errno.", 11.2),
]) + "</svg>"


# Chapter 16: cvt / cvt_r error pipeline and I/O safety (16.1)
D["c3d8a1e6-50b4"] = """<h1>From raw -1 / errno to io::Result and I/O-safe descriptors</h1>
<svg viewBox="0 0 628 292" width="628" height="292">""" + marker("io16") + "".join([
    line_of(2, 14, "1. Wrapping a C syscall: read last_os_error() immediately and retry EINTR", 12.2, "ink", 650),
    word(2, 28, 142, 48, "unsafe { libc::op() }", "returns i32 or -1", "acc"),
    '<path d="M144 52 H166" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#io16)"/>',
    word(174, 28, 146, 48, "check_syscall(ret)", "ret &lt; 0 → last_os_error()", "blue"),
    '<path d="M320 52 H342" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#io16)"/>',
    word(350, 28, 134, 48, "kind == Interrupted?", "EINTR: loop &amp; retry", "warm"),
    '<path d="M484 52 H506" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#io16)"/>',
    word(514, 28, 112, 48, "io::Result&lt;T&gt;", "Ok(fd) or Err(e)", "green"),
    '<path d="M417 76 V96 H73 V82" fill="none" stroke="var(--warm-border)" stroke-width="1.5" stroke-dasharray="4 3" marker-end="url(#io16)"/>',
    line_of(148, 91, "yes (EINTR) — retry via retry_eintr()", 11, "muted", 600),

    '<path d="M0 112 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 134, "2. I/O safety (std::os::fd): ownership for file descriptors, just like references for memory", 12.2, "ink", 650),
    word2(2, 148, 186, 62, "RawFd (i32)", "Copy, unchecked integer", "may be closed or -1!", "warm"),
    word2(208, 148, 200, 62, "BorrowedFd&lt;'a&gt;", "Copy, lifetime-bound borrow", "cannot outlive owner or close", "blue"),
    word2(428, 148, 198, 62, "OwnedFd (4 B)", "Exclusive owner, closes on Drop", "never -1 → Option is 4 B!", "green"),

    '<rect x="2" y="226" width="624" height="54" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(12, 246, "Never let another OS call run between a failing libc call and io::Error::last_os_error() —", 11.5, "ink", 650),
    line_of(12, 264, "even formatting or logging can overwrite thread-local errno before you read it.", 11.5),
]) + "</svg>"


# Chapter 16: Platform abstraction strategies (16.2)
D["d9f0c5b7-82a1"] = """<h1>Platform abstraction: one portable facade over per-OS backends</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("pa16") + "".join([
    line_of(2, 14, "The mod imp pattern keeps #[cfg(...)] out of callers and makes every OS compile cleanly", 12.2, "ink", 650),
    '<rect x="74" y="28" width="480" height="50" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(92, 48, "Public portable API (src/lib.rs)", 12, "ink", 650),
    line_of(92, 66, "disk_block_info(path: &amp;Path) -&gt; io::Result&lt;DiskBlockInfo&gt;", 11.3, "ink", 400, CODE),

    '<path d="M314 78 V106" fill="none" stroke="var(--arrow)" stroke-width="1.5"/>',
    '<path d="M104 106 H524" fill="none" stroke="var(--arrow)" stroke-width="1.5"/>',
    '<path d="M104 106 V126" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#pa16)"/>',
    '<path d="M314 106 V126" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#pa16)"/>',
    '<path d="M524 106 V126" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#pa16)"/>',

    # Three backend boxes
    '<rect x="2" y="132" width="200" height="92" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(12, 150, "#[cfg(target_os = \"macos\")]", 10.5, "ink", 650, CODE),
    line_of(12, 168, "mod macos", 11.5, "ink", 650, CODE),
    line_of(12, 186, "std::os::macos::fs", 11, "muted", 400, CODE),
    line_of(12, 202, "st_blocks*512, st_flags,", 11),
    line_of(12, 216, "libc::statfs, F_FULLFSYNC", 11),

    '<rect x="214" y="132" width="200" height="92" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(224, 150, "#[cfg(all(unix, not(macos)))]", 10.2, "ink", 650, CODE),
    line_of(224, 168, "mod unix", 11.5, "ink", 650, CODE),
    line_of(224, 186, "std::os::unix::fs", 11, "muted", 400, CODE),
    line_of(224, 202, "blocks()*512, ino(), dev(),", 11),
    line_of(224, 216, "fsync(2) / fdatasync(2)", 11),

    '<rect x="426" y="132" width="200" height="92" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    line_of(436, 150, "#[cfg(not(unix))]", 10.5, "ink", 650, CODE),
    line_of(436, 168, "mod windows / portable", 11.5, "ink", 650, CODE),
    line_of(436, 186, "std::fs::Metadata", 11, "muted", 400, CODE),
    line_of(436, 202, "meta.len() fallback,", 11),
    line_of(436, 216, "FlushFileBuffers", 11),

    line_of(2, 248, "Every backend exposes the exact same internal function signatures, so adding a new caller", 11.5),
    line_of(2, 266, "never duplicates #[cfg] blocks — the exact strategy used by Rust's std::sys and Project C.", 11.5),
]) + "</svg>"


# Chapter 16: Unix fork + exec + wait lifecycle (16.3)
D["e4a7b2d9-61f8"] = """<h1>Unix subprocess lifecycle: spawn, pre_exec hazard, execve, and wait</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + marker("pr16") + "".join([
    line_of(2, 14, "Child has no Drop impl — you must call wait() or wait_with_output() to reap zombies", 12.2, "ink", 650),

    # Three lanes
    line_of(2, 58, "Parent", 11.5, "ink", 650),
    '<path d="M62 54 H624" stroke="var(--svg-stroke)" stroke-width="1.2"/>',
    word(68, 34, 134, 40, "Command::spawn()", "creates pipes + forks", "blue"),
    word(236, 34, 162, 40, "writes stdin &amp; drops it", "sends EOF to child", "blue"),
    word(434, 34, 188, 40, "child.wait() / output()", "reaps exit code or signal", "green"),

    line_of(2, 134, "Child", 11.5, "ink", 650),
    '<path d="M62 130 H624" stroke="var(--svg-stroke)" stroke-width="1.2"/>',
    word(132, 110, 140, 40, "unsafe pre_exec", "async-signal-safe ONLY!", "warm"),
    '<path d="M272 130 H294" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#pr16)"/>',
    word(302, 110, 118, 40, "execve(prog)", "replaces image", "acc"),
    '<path d="M420 130 H442" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#pr16)"/>',
    word(450, 110, 140, 40, "exits → ZOMBIE", "until parent calls wait()", "grey"),

    # Arrows between parent and child
    '<path d="M135 74 V104" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#pr16)"/>',
    '<path d="M520 110 V80" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#pr16)"/>',

    '<path d="M0 170 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 194, "ExitStatus on Unix: two mutually exclusive ways a child ends", 12, "ink", 650),
    '<rect x="2" y="206" width="302" height="58" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(12, 226, "Normal exit (e.g. exit(0) or exit(2))", 11.5, "ink", 650),
    line_of(12, 246, "status.code() == Some(n),  signal() == None", 11, "ink", 400, CODE),

    '<rect x="320" y="206" width="306" height="58" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(330, 226, "Killed by signal (e.g. SIGTERM = 15)", 11.5, "ink", 650),
    line_of(330, 246, "status.code() == None,  signal() == Some(15)", 11, "ink", 400, CODE),

    line_of(2, 286, "Without pre_exec, std uses posix_spawn on macOS &amp; Linux to avoid fork's multithreaded hazards.", 11.3),
]) + "</svg>"


# Chapter 16: Subprocess pipe deadlock vs wait_with_output (16.3)
D["f0c9d3e1-47b6"] = """<h1>Pipe deadlock when parent waits before draining child stdout</h1>
<svg viewBox="0 0 628 264" width="628" height="264">""" + marker("pp16") + "".join([
    line_of(2, 14, "Broken: calling child.wait() while stdout is piped and unread", 12.2, "ink", 650),
    word(2, 28, 174, 48, "Parent", "blocked inside child.wait()", "warm"),
    '<path d="M176 44 H222" fill="none" stroke="var(--svg-red)" stroke-width="1.5" marker-end="url(#pp16)"/>',
    word(230, 28, 168, 48, "OS pipe buffer (FULL)", "64 KiB full — write blocks!", "acc"),
    '<path d="M444 60 H404" fill="none" stroke="var(--svg-red)" stroke-width="1.5" marker-end="url(#pp16)"/>',
    word(452, 28, 174, 48, "Child", "blocked writing to stdout", "warm"),
    line_of(198, 94, "DEADLOCK: neither process can ever make progress", 11.5, "ink", 650),

    '<path d="M0 112 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 134, "Safe: close stdin for EOF, then drain stdout &amp; stderr with wait_with_output()", 12.2, "ink", 650),
    word(2, 148, 186, 52, "1. drop(child.stdin.take())", "closes write end → child sees EOF", "blue"),
    '<path d="M188 174 H214" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#pp16)"/>',
    word(222, 148, 194, 52, "2. child.wait_with_output()", "drains stdout &amp; stderr concurrently", "green"),
    '<path d="M416 174 H442" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#pp16)"/>',
    word(450, 148, 176, 52, "3. waitpid() reaps child", "returns Output { status, .. }", "green"),

    line_of(2, 224, "For large stdin payloads (> pipe buffer), write stdin on a scoped thread while draining stdout", 11.5),
    line_of(2, 242, "so parent writing stdin and child writing stdout cannot fill both pipes at the same time.", 11.5),
]) + "</svg>"


# Chapter 16: Why std::env::set_var became unsafe in Rust 2024 (16.4)
D["18b6e4a9-7c25"] = """<h1>Why Rust 2024 made std::env::set_var and remove_var unsafe</h1>
<svg viewBox="0 0 628 292" width="628" height="292">""" + marker("ev16") + "".join([
    line_of(2, 14, "POSIX has no lock around global char **environ — concurrent setenv + getenv is UB!", 12.2, "ink", 650),

    line_of(2, 54, "Thread 1", 11.5, "ink", 650),
    '<path d="M72 50 H624" stroke="var(--svg-stroke)" stroke-width="1.2"/>',
    word(82, 30, 172, 40, "env::set_var(\"K\", \"V\")", "calls libc::setenv()", "warm"),
    '<path d="M254 50 H282" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ev16)"/>',
    word(290, 30, 210, 40, "realloc(environ) moves array", "old environ pointer is FREED!", "acc"),

    line_of(2, 118, "Thread 2", 11.5, "ink", 650),
    '<path d="M72 114 H624" stroke="var(--svg-stroke)" stroke-width="1.2"/>',
    word(138, 94, 176, 40, "C lib / localtime_r / getenv", "reads global environ", "blue"),
    '<path d="M314 114 H342" fill="none" stroke="var(--svg-red)" stroke-width="1.5" marker-end="url(#ev16)"/>',
    word(350, 94, 244, 40, "reads freed/torn pointer → UB!", "C code ignores any Rust Mutex", "acc"),
    '<path d="M395 70 V90" fill="none" stroke="var(--svg-red)" stroke-width="2" stroke-dasharray="3 2"/>',

    '<path d="M0 154 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 178, "Safe alternatives that never mutate the parent's global environ:", 12.2, "ink", 650),
    '<rect x="2" y="192" width="304" height="84" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(12, 212, "1. Pass env to child via Command::env", 11.5, "ink", 650),
    line_of(12, 232, "Command::new(prog).env(\"K\", \"V\")", 11, "ink", 400, CODE),
    line_of(12, 252, "Mutates only the child's envp array;", 11.3),
    line_of(12, 268, "100% safe, zero effect on other threads.", 11.3),

    '<rect x="320" y="192" width="306" height="84" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(330, 212, "2. Inject lookup closure in library code", 11.5, "ink", 650),
    line_of(330, 232, "parse(args, |k| env::var_os(k))", 11, "ink", 400, CODE),
    line_of(330, 252, "Tests pass a HashMap closure in parallel", 11.3),
    line_of(330, 268, "without ever calling unsafe set_var().", 11.3),
]) + "</svg>"


# Chapter 16: OsStr / OsString encoding boundaries (16.4)
D["2d5f8c1b-93e4"] = """<h1>OS strings vs UTF-8: why args_os and var_os never panic</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + marker("os16") + "".join([
    line_of(2, 14, "Operating systems do not guarantee UTF-8 in filenames, arguments, or environment values", 12.2, "ink", 650),

    # Unix row
    word2(2, 30, 174, 58, "Unix (macOS / Linux)", "arbitrary non-NUL bytes", "e.g. [0x66, 0xFF, 0x6F]", "blue"),
    '<path d="M176 59 H204" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#os16)"/>',
    word2(212, 30, 186, 58, "OsStr / OsString", "opaque platform encoding", "OsStrExt::as_bytes() on Unix", "acc"),
    '<path d="M398 59 H426" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#os16)"/>',
    word2(434, 30, 192, 58, "Safe conversion", "to_str() → Option&lt;&amp;str&gt;", "to_string_lossy() → Cow", "green"),

    # Windows row
    word2(2, 102, 174, 58, "Windows (Win32)", "arbitrary 16-bit code units", "may hold unpaired surrogates", "grey"),
    '<path d="M176 131 H204" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#os16)"/>',
    word2(212, 102, 186, 58, "OsStr / OsString", "WTF-8 superset of UTF-8", "OsStrExt::encode_wide()", "acc"),
    '<path d="M398 131 H426" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#os16)"/>',
    word2(434, 102, 192, 58, "Path / PathBuf", "wraps OsStr / OsString", "round-trips any OS path!", "green"),

    '<path d="M0 174 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 198, "Compare panicking vs non-panicking std::env APIs:", 12, "ink", 650),
    '<rect x="2" y="210" width="302" height="72" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(12, 230, "env::args() / env::var(\"K\")", 11.5, "ink", 650, CODE),
    line_of(12, 250, "args() PANICS on non-UTF-8;", 11),
    line_of(12, 266, "var() returns Err(VarError::NotUnicode)", 11),

    '<rect x="320" y="210" width="306" height="72" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(330, 230, "env::args_os() / env::var_os(\"K\")", 11.5, "ink", 650, CODE),
    line_of(330, 250, "Never panics on raw OS bytes;", 11),
    line_of(330, 266, "feeds directly into PathBuf &amp; CString", 11),
]) + "</svg>"


# Chapter 16: Asynchronous signal delivery & deadlock hazard (16.5)
D["3e9a1d7f-b408"] = """<h1>Why signal handlers must only call async-signal-safe operations</h1>
<svg viewBox="0 0 628 300" width="628" height="300">""" + marker("sg16") + "".join([
    line_of(2, 14, "A Unix signal hijacks an arbitrary thread mid-instruction — on the SAME thread's stack!", 12.2, "ink", 650),

    # Left column: broken handler
    line_of(2, 42, "BROKEN: println! or malloc inside handler", 12, "ink", 650),
    '<rect x="2" y="52" width="300" height="206" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    word(14, 64, 276, 40, "1. Thread holds stdout / malloc lock", "inside println! or Vec::push", "blue"),
    '<path d="M152 104 V120" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#sg16)"/>',
    line_of(162, 116, "SIGINT interrupts thread!", 11, "ink", 650),
    word(14, 126, 276, 44, "2. Signal handler runs on same stack", "calls println!(\"shutting down\")", "acc"),
    '<path d="M152 170 V188" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#sg16)"/>',
    word(14, 194, 276, 52, "3. Tries to lock SAME stdout mutex", "DEADLOCK FOREVER (self-lock!)", "warm"),

    # Right column: safe handler
    line_of(326, 42, "SAFE: AtomicBool store inside handler", 12, "ink", 650),
    '<rect x="326" y="52" width="300" height="206" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    word(338, 64, 276, 40, "1. Thread holds stdout / malloc lock", "running normal Rust code", "blue"),
    '<path d="M476 104 V120" fill="none" stroke="var(--arrow)" stroke-width="1.8" marker-end="url(#sg16)"/>',
    line_of(486, 116, "SIGINT interrupts thread", 11, "ink", 650),
    word(338, 126, 276, 44, "2. extern \"C\" fn handler", "FLAG.store(true, Relaxed)", "green"),
    '<path d="M476 170 V188" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#sg16)"/>',
    word(338, 194, 276, 52, "3. Handler returns immediately", "thread resumes, unlocks, sees flag", "green"),

    line_of(2, 282, "Also forbidden in handlers: panicking (unwinding across C FFI is UB), allocating, or locking any Mutex.", 11.3),
]) + "</svg>"


# Chapter 16: Signal-safe shutdown loop (16.5)
D["4f2c6b8e-05d9"] = """<h1>Cooperative signal-safe shutdown: sigaction flag + EINTR wakeup</h1>
<svg viewBox="0 0 628 248" width="628" height="248">""" + marker("sd16") + "".join([
    line_of(2, 14, "Keep signal handlers trivial and move all real cleanup back to the normal Rust event loop", 12.2, "ink", 650),

    word2(2, 32, 132, 58, "SIGINT / SIGTERM", "OS delivers signal", "async interrupt", "acc"),
    '<path d="M134 61 H156" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#sd16)"/>',
    word2(164, 32, 144, 58, "sigaction handler", "SHUTDOWN.store(true)", "no SA_RESTART", "warm"),
    '<path d="M308 61 H330" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#sd16)"/>',
    word2(338, 32, 134, 58, "Main loop wakes", "sees EINTR or flag", "finishes batch", "blue"),
    '<path d="M472 61 H494" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#sd16)"/>',
    word2(502, 32, 124, 58, "guard.close()", "flushes &amp; fsyncs,", "releases LockFile", "green"),

    '<rect x="2" y="108" width="624" height="126" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(12, 128, "Scaling up for blocking event loops &amp; production services:", 12, "ink", 650),
    line_of(12, 150, "• Leaving SA_RESTART clear makes blocking read()/accept() return EINTR so the loop re-checks the flag.", 11.4),
    line_of(12, 170, "• The self-pipe trick writes 1 byte to a nonblocking pipe (write(2) is async-signal-safe) to wake poll/kqueue/epoll.", 11.4),
    line_of(12, 190, "• Production crates (signal-hook, ctrlc, tokio::signal) wrap these patterns and add Windows Ctrl+C support.", 11.4),
    line_of(12, 212, "• Never rely on signals for SIGKILL — only WAL + fsync (Ch 16–18) survives SIGKILL or power loss.", 11.1, "ink", 600),
]) + "</svg>"


# Chapter 16: Cross-platform OS divergence visual stack (16.6)
D["5a8d3e2c-f16b"] = """<h1>Where macOS, Linux, and Windows diverge at the OS boundary</h1>
<svg viewBox="0 0 628 294" width="628" height="294">""" + "".join([
    line_of(2, 14, "Four OS behaviors that break Unix-only assumptions if you do not plan for them early", 12.2, "ink", 650),

    # Header row
    '<rect x="2" y="28" width="136" height="28" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(12, 46, "OS mechanism", 11.5, "ink", 650),
    '<rect x="144" y="28" width="156" height="28" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.2"/>',
    line_of(154, 46, "macOS (Darwin)", 11.5, "ink", 650),
    '<rect x="306" y="28" width="156" height="28" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.2"/>',
    line_of(316, 46, "Linux", 11.5, "ink", 650),
    '<rect x="468" y="28" width="158" height="28" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.2"/>',
    line_of(478, 46, "Windows", 11.5, "ink", 650),

    # Row 1: Durable sync
    '<rect x="2" y="62" width="136" height="48" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1"/>',
    line_of(10, 82, "Durable sync", 11.3, "ink", 650),
    line_of(10, 98, "File::sync_all()", 10.5, "muted", 400, CODE),
    '<rect x="144" y="62" width="156" height="48" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1"/>',
    line_of(152, 82, "fcntl(F_FULLFSYNC)", 10.8, "ink", 600, CODE),
    line_of(152, 98, "fsync() leaves drive cache", 10.5),
    '<rect x="306" y="62" width="156" height="48" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1"/>',
    line_of(314, 82, "fsync / fdatasync", 10.8, "ink", 600, CODE),
    line_of(314, 98, "plus dir fsync on create", 10.5),
    '<rect x="468" y="62" width="158" height="48" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1"/>',
    line_of(476, 82, "FlushFileBuffers", 10.8, "ink", 600, CODE),
    line_of(476, 98, "no File::open on dirs", 10.5),

    # Row 2: Unlink while open
    '<rect x="2" y="116" width="136" height="48" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1"/>',
    line_of(10, 136, "Delete open file", 11.3, "ink", 650),
    line_of(10, 152, "fs::remove_file", 10.5, "muted", 400, CODE),
    '<rect x="144" y="116" width="156" height="48" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1"/>',
    line_of(152, 136, "Allowed (POSIX unlink)", 10.8, "ink", 600),
    line_of(152, 152, "freed on last fd close", 10.5),
    '<rect x="306" y="116" width="156" height="48" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1"/>',
    line_of(314, 136, "Allowed (POSIX unlink)", 10.8, "ink", 600),
    line_of(314, 152, "freed on last fd close", 10.5),
    '<rect x="468" y="116" width="158" height="48" rx="3" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.2"/>',
    line_of(476, 136, "Sharing violation!", 10.8, "ink", 650),
    line_of(476, 152, "close handle FIRST", 10.5),

    # Row 3: Paths & env
    '<rect x="2" y="170" width="136" height="48" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1"/>',
    line_of(10, 190, "Paths &amp; PATH", 11.3, "ink", 650),
    line_of(10, 206, "sep / encoding", 10.5, "muted", 400),
    '<rect x="144" y="170" width="156" height="48" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1"/>',
    line_of(152, 190, "/ and :  (UTF-8 APFS)", 10.8, "ink", 600),
    line_of(152, 206, "case-insensitive default", 10.5),
    '<rect x="306" y="170" width="156" height="48" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1"/>',
    line_of(314, 190, "/ and :  (raw bytes)", 10.8, "ink", 600),
    line_of(314, 206, "case-sensitive ext4", 10.5),
    '<rect x="468" y="170" width="158" height="48" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1"/>',
    line_of(476, 190, "\\ and ;  (UTF-16/WTF-8)", 10.8, "ink", 600),
    line_of(476, 206, "drive letters &amp; .exe", 10.5),

    # Row 4: Shutdown / signals
    '<rect x="2" y="224" width="136" height="48" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1"/>',
    line_of(10, 244, "Interrupts", 11.3, "ink", 650),
    line_of(10, 260, "Ctrl+C / stop", 10.5, "muted", 400),
    '<rect x="144" y="224" width="156" height="48" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1"/>',
    line_of(152, 244, "POSIX sigaction()", 10.8, "ink", 600, CODE),
    line_of(152, 260, "SIGINT, SIGTERM, SIGPIPE", 10.5),
    '<rect x="306" y="224" width="156" height="48" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1"/>',
    line_of(314, 244, "POSIX sigaction()", 10.8, "ink", 600, CODE),
    line_of(314, 260, "SIGINT, SIGTERM, signalfd", 10.5),
    '<rect x="468" y="224" width="158" height="48" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1"/>',
    line_of(476, 244, "Console Ctrl handler", 10.8, "ink", 600),
    line_of(476, 260, "SetConsoleCtrlHandler", 10.5),
]) + "</svg>"


# Chapter 16: fsync vs F_BARRIERFSYNC vs F_FULLFSYNC + parent directory sync (16.7)
D["6b1e9f4a-c27d"] = """<h1>How far each sync call pushes bytes — and why parent directories need syncing too</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + marker("fs16") + "".join([
    line_of(2, 14, "Four storage layers between BufWriter::write_all and permanent non-volatile flash/platters", 12.2, "ink", 650),

    # Four storage columns
    '<rect x="2" y="28" width="142" height="162" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.2"/>',
    line_of(12, 46, "1. App buffer", 11.5, "ink", 650),
    line_of(12, 62, "BufWriter&lt;File&gt;", 10.8, "muted", 400, CODE),

    '<rect x="162" y="28" width="142" height="162" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(172, 46, "2. OS page cache", 11.5, "ink", 650),
    line_of(172, 62, "kernel RAM", 10.8, "muted", 400),

    '<rect x="322" y="28" width="142" height="162" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.2"/>',
    line_of(332, 46, "3. Drive cache", 11.5, "ink", 650),
    line_of(332, 62, "volatile SSD RAM!", 10.8, "muted", 400),

    '<rect x="482" y="28" width="144" height="162" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(492, 46, "4. Stable media", 11.5, "ink", 650),
    line_of(492, 62, "survives power loss", 10.8, "ink", 600),

    # Horizontal arrows showing reach of each call
    line_of(12, 86, "writer.flush()", 10.5, "ink", 650, CODE),
    '<path d="M12 94 H228" fill="none" stroke="var(--blue-border)" stroke-width="2.5" marker-end="url(#fs16)"/>',

    line_of(12, 118, "macOS fsync(2) / F_BARRIERFSYNC (ordered barrier)", 10.5, "ink", 650, CODE),
    '<path d="M12 126 H392" fill="none" stroke="var(--warm-border)" stroke-width="2.5" marker-end="url(#fs16)"/>',

    line_of(12, 152, "File::sync_all() → macOS F_FULLFSYNC / Linux fsync / Win FlushFileBuffers", 10.5, "ink", 650, CODE),
    '<path d="M12 162 H568" fill="none" stroke="var(--green-border)" stroke-width="2.8" marker-end="url(#fs16)"/>',

    '<path d="M0 206 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 228, "Don't forget the parent directory on Unix (kvstore::sync_parent_dir):", 12, "ink", 650),
    word(2, 240, 196, 52, "1. Create &amp; write data.log", "sync_file(&amp;file, Full)", "blue"),
    '<path d="M198 266 H224" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#fs16)"/>',
    word(232, 240, 192, 52, "2. Open parent directory", "File::open(parent)?.sync_all()", "acc"),
    '<path d="M424 266 H450" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#fs16)"/>',
    word(458, 240, 168, 52, "3. Name is durable too", "file exists after power cut", "green"),
]) + "</svg>"


# Chapter 16: Project B after Chapter 16 (16.7)
D["7c4f2a6d-e83b"] = (
    "<h1>Project B after Chapter 16: kvstore adds durable sync modes and signal-safe shutdown</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Tests</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">The code they check</div></div>'
    + checks(
        box("Record, view &amp; buffer tests", "Ch 12–14 layout, raw-pointer scan and uninitialized read buffers", "blue"),
        box("src/record.rs · view.rs · buffer.rs", "<b>Header</b>, <b>Record</b>, <b>BufferView</b> and <b>ReadBuffer</b>", "blue"),
    )
    + '<div style="height:6px"></div>'
    + checks(
        box("Guard tests &amp; doctests", "LockFile exclusion, close_with_sync(), E0382 and unused_must_use", "acc"),
        box("src/guard.rs", "<b>LockFile</b> and <b>DataFileGuard</b> (now wired to <b>SyncMode</b> + parent-dir sync)", "acc"),
    )
    + '<div style="height:6px"></div>'
    + checks(
        box("Sync tests", "Full, Data and Barrier modes (F_BARRIERFSYNC on macOS) + parent-dir sync", "acc"),
        box("src/sync.rs", "<b>SyncMode</b>, <b>sync_file</b> and <b>sync_parent_dir</b>", "acc"),
    )
    + '<div style="height:6px"></div>'
    + checks(
        box("Shutdown tests", "Cooperative loop flush + Unix SIGUSR2 sigaction flag delivery", "acc"),
        box("src/shutdown.rs", "<b>ShutdownSignal</b> and <b>install_signal_handlers</b> (libc on Unix)", "acc"),
    )
    + '<div class="row" style="margin:5px 0"><div style="flex:1"></div><div class="arrow" style="visibility:hidden">→</div><div class="c arrow" style="flex:1">↑ re-exports</div></div>'
    + checks(
        '<div class="box" style="flex:1;visibility:hidden"></div>',
        box("src/lib.rs", "Crate root for <b>kvstore</b> (adds <span class=\"mono\">libc</span> on Unix targets only)", "acc"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="lbl" style="margin:16px 0 5px">Still to come</div>'
    + '<div class="row">'
    + later("Log, WAL &amp; mmap", "Chapter 17") + later("Checksums &amp; compaction", "Chapter 18") + later("TCP server", "Chapter 19")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added or updated. Blue is existing. Dashed boxes are planned.</div>'
)


# Chapter 16: Project C (diskmap) starts: macOS metadata & statfs architecture (16.7)
D["8d7a5b9e-14f2"] = """<h1>Project C starts: diskmap isolates macOS calls behind one platform boundary</h1>
<svg viewBox="0 0 628 326" width="628" height="326">""" + marker("dm16") + "".join([
    line_of(2, 14, "crates/project-c-diskmap (lib diskmap): macOS power with full Linux &amp; Windows CI coverage", 12.2, "ink", 650),

    # Top portable facade
    '<rect x="2" y="28" width="624" height="58" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(12, 48, "src/lib.rs — Portable public API (zero #[cfg] required in callers)", 12, "ink", 650),
    line_of(12, 68, "FileMetadata · BsdFlags · VolumeInfo · inspect_file(path) · inspect_volume(path)", 11.2, "ink", 400, CODE),

    # Arrows down to two backends
    '<path d="M168 86 V112" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#dm16)"/>',
    '<path d="M466 86 V112" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#dm16)"/>',

    # macOS backend
    '<rect x="2" y="118" width="346" height="122" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(12, 138, "src/macos.rs  #[cfg(target_os = \"macos\")]", 11.0, "ink", 650, CODE),
    line_of(12, 160, "• std::os::macos::fs::MetadataExt (lstat):", 11.2, "ink", 600),
    line_of(20, 176, "st_size, st_blocks*512, st_ino, st_dev, st_nlink", 9.9, "muted", 400, CODE),
    line_of(20, 192, "st_flags → UF_COMPRESSED, UF_HIDDEN, SF_DATALESS", 9.9, "muted", 400, CODE),
    line_of(12, 212, "• libc::statfs via MaybeUninit&lt;libc::statfs&gt;:", 11.2, "ink", 600),
    line_of(20, 228, "f_fstypename (\"apfs\"), f_bsize, total &amp; avail", 9.9, "muted", 400, CODE),

    # Portable backend
    '<rect x="360" y="118" width="266" height="122" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(370, 138, "src/portable.rs  #[cfg(not(macos))]", 10.6, "ink", 650, CODE),
    line_of(370, 160, "• Linux / other Unix:", 11.2, "ink", 600),
    line_of(378, 176, "std::os::unix::fs::MetadataExt", 10.2, "muted", 400, CODE),
    line_of(370, 196, "• Windows:", 11.2, "ink", 600),
    line_of(378, 212, "fs::symlink_metadata().len()", 10.2, "muted", 400, CODE),
    line_of(370, 228, "• inspect_volume → ErrorKind::Unsupported", 10.4, "muted", 400),

    # Roadmap strip
    line_of(2, 264, "Still to come in Project C:", 11.5, "ink", 650),
    '<rect x="2" y="274" width="146" height="40" rx="4" fill="none" stroke="var(--svg-stroke)" stroke-width="1.2" stroke-dasharray="4 3"/>',
    line_of(12, 291, "Dir walk &amp; APFS clones", 10.8, "ink", 600),
    line_of(12, 305, "Chapter 17", 10.3, "muted"),

    '<rect x="162" y="274" width="146" height="40" rx="4" fill="none" stroke="var(--svg-stroke)" stroke-width="1.2" stroke-dasharray="4 3"/>',
    line_of(172, 291, "Parallel worker pool", 10.8, "ink", 600),
    line_of(172, 305, "Chapter 20", 10.3, "muted"),

    '<rect x="322" y="274" width="146" height="40" rx="4" fill="none" stroke="var(--svg-stroke)" stroke-width="1.2" stroke-dasharray="4 3"/>',
    line_of(332, 291, "Scanner → TUI channel", 10.8, "ink", 600),
    line_of(332, 305, "Chapter 21", 10.3, "muted"),

    '<rect x="482" y="274" width="144" height="40" rx="4" fill="none" stroke="var(--svg-stroke)" stroke-width="1.2" stroke-dasharray="4 3"/>',
    line_of(492, 291, "Atomics, dedup &amp; Trash", 10.8, "ink", 600),
    line_of(492, 305, "Chapter 22", 10.3, "muted"),
]) + "</svg>"


# ---------------------------------------------------------------------------
# Chapter 17: Filesystem and File I/O
# ---------------------------------------------------------------------------

# Chapter 17: concept map (17.1–17.7)
D["9e2b4c7a-1d83"] = "<h1>Chapter 17 at a glance: paths, descriptors, buffering, mmap, and trees</h1>" + DOWN.join([
    band("Paths and file handles (17.1 and 17.2)",
         box("Paths &amp; components", "Path/PathBuf over OsStr, Path::join traps, and absolute vs canonicalize", "blue"),
         box("Descriptors &amp; locks", "Kernel open file descriptions, shared cursors, pread/pwrite, and File::try_lock", "blue")),
    band("Throughput and directory trees (17.3 and 17.4)",
         box("Buffered vs raw I/O", "Collapsing thousands of syscalls with BufWriter/BufReader and line reuse", "acc"),
         box("Directories &amp; rename", "Iterative walks, symlink-cycle defense, and atomic temp-sync-rename", "acc")),
    band("Virtual memory and metadata (17.5 and 17.6)",
         box("Memory-mapped files", "Zero-copy mmap into page cache, and why concurrent mutation/truncation is unsafe", "warm"),
         box("Permissions &amp; metadata", "Unix mode bits, atomic 0o600 creation, and symlink_metadata vs metadata", "warm")),
    band("Put it together (17.7)",
         box("Project B: WAL &amp; mmap", "AppendLog, WriteAheadLog replay, and MappedLog feeding BufferView", "green"),
         box("Project C: walk &amp; clones", "Iterative walk_dir, logical vs physical bytes, and APFS ATTR_CMNEXT_CLONEID", "green")),
])


# Chapter 17: Path::join trap and absolute vs canonicalize (17.1)
D["b4f1d8c2-6e90"] = """<h1>Path::join replaces the base on absolute inputs; absolute vs canonicalize</h1>
<svg viewBox="0 0 628 292" width="628" height="292">""" + marker("pt17") + "".join([
    line_of(2, 14, "1. Joining untrusted input with Path::join can escape the base directory completely", 12.2, "ink", 650),
    word2(2, 28, 196, 56, "Path::new(\"/var/lib/kv\")", "base directory", "trusted prefix", "blue"),
    '<path d="M198 56 H226" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#pt17)"/>',
    word2(234, 28, 168, 56, ".join(\"/etc/passwd\")", "starts with RootDir!", "replaces base!", "warm"),
    '<path d="M402 56 H430" fill="none" stroke="var(--svg-red)" stroke-width="1.5" marker-end="url(#pt17)"/>',
    word2(438, 28, 188, 56, "\"/etc/passwd\"", "base discarded silently!", "use join_confined()", "acc"),

    '<path d="M0 102 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 124, "2. Inspecting components() rejects RootDir, Prefix, and ParentDir (..)", 12.2, "ink", 650),
    word(2, 138, 134, 42, "Prefix(\"C:\")", "Windows drive/UNC", "warm"),
    word(148, 138, 114, 42, "RootDir (/)", "replaces base", "warm"),
    word(274, 138, 118, 42, "ParentDir (..)", "escapes upward", "warm"),
    word(404, 138, 96, 42, "CurDir (.)", "skip safely", "grey"),
    word(512, 138, 114, 42, "Normal(seg)", "safe to push", "green"),

    '<path d="M0 198 H628" stroke="var(--divider)" stroke-width="1"/>',

    '<rect x="2" y="212" width="304" height="68" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(12, 232, "std::path::absolute(p)  (Rust 1.79)", 11.4, "ink", 650, CODE),
    line_of(12, 250, "No filesystem syscalls; works on missing paths;", 11),
    line_of(12, 266, "preserves symlinks and does not add \\\\?\\ on Win.", 11),

    '<rect x="320" y="212" width="306" height="68" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(330, 232, "std::fs::canonicalize(p)", 11.4, "ink", 650, CODE),
    line_of(330, 250, "Resolves every symlink (realpath); fails if missing;", 11),
    line_of(330, 266, "returns extended \\\\?\\ UNC paths on Windows.", 11),
]) + "</svg>"


# Chapter 17: Kernel three-level file descriptor table (17.2)
D["c8a3e5f1-20b7"] = """<h1>Kernel file tables: why try_clone shares a cursor while File::open does not</h1>
<svg viewBox="0 0 628 308" width="628" height="308">""" + marker("fd17") + "".join([
    line_of(2, 14, "Three kernel structures sit behind every open Unix file handle", 12.2, "ink", 650),

    # Column headers
    line_of(14, 38, "1. Process fd table", 11.5, "ink", 650),
    line_of(204, 38, "2. Open file descriptions", 11.5, "ink", 650),
    line_of(454, 38, "3. Inode / vnode table", 11.5, "ink", 650),

    # Process fd boxes
    word(2, 48, 162, 44, "fd 3  (f1)", "File::open(p)", "blue"),
    word(2, 104, 162, 44, "fd 4  (f2)", "f1.try_clone()", "blue"),
    word(2, 174, 162, 44, "fd 5  (independent)", "second File::open(p)", "green"),

    # Open file descriptions
    '<rect x="198" y="54" width="214" height="86" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(208, 74, "Open File Description A", 11.5, "ink", 650),
    line_of(208, 94, "offset = 2  (SHARED!)", 11.2, "ink", 600, CODE),
    line_of(208, 112, "flags: O_RDWR | O_CLOEXEC", 10.5, "muted", 400, CODE),
    line_of(208, 128, "refcount = 2 (f1 + f2)", 10.5, "muted"),

    '<rect x="198" y="164" width="214" height="72" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(208, 184, "Open File Description B", 11.5, "ink", 650),
    line_of(208, 204, "offset = 0  (INDEPENDENT)", 11.2, "ink", 600, CODE),
    line_of(208, 222, "flags: O_RDONLY | O_CLOEXEC", 10.5, "muted", 400, CODE),

    # Single inode box
    '<rect x="448" y="88" width="178" height="114" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    line_of(458, 110, "Inode #65090192", 11.5, "ink", 650),
    line_of(458, 130, "size, mode, owner,", 11),
    line_of(458, 146, "nlink, block extents,", 11),
    line_of(458, 162, "page cache pages,", 11),
    line_of(458, 182, "advisory locks", 11, "ink", 600),

    # Connecting arrows
    '<path d="M164 70 L194 82" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#fd17)"/>',
    '<path d="M164 126 L194 114" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#fd17)"/>',
    '<path d="M164 196 H194" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#fd17)"/>',
    '<path d="M412 96 L444 124" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#fd17)"/>',
    '<path d="M412 200 L444 168" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#fd17)"/>',

    # Bottom note on positional I/O
    '<rect x="2" y="250" width="624" height="48" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.2"/>',
    line_of(12, 270, "Positional I/O (FileExt::read_at / pread on Unix): takes &amp;self (shared!) and an explicit offset,", 11.3, "ink", 650),
    line_of(12, 286, "bypassing the shared seek cursor so multiple threads can read one File concurrently without seeking.", 11.2),
]) + "</svg>"


# Chapter 17: Advisory locks (File::try_lock) vs LockFile (17.2)
D["d2e9b6a4-73c1"] = """<h1>Kernel advisory locks (File::try_lock, Rust 1.89) vs create_new LockFile</h1>
<svg viewBox="0 0 628 242" width="628" height="242">""" + marker("lk17") + "".join([
    line_of(2, 14, "File::try_lock() acquires a kernel-managed lock that auto-releases even after SIGKILL", 12.2, "ink", 650),

    word2(2, 30, 186, 58, "Handle 1: f1.try_lock()", "exclusive lock granted", "Ok(())", "green"),
    '<path d="M188 59 H222" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#lk17)"/>',
    word2(230, 30, 168, 58, "Kernel inode lock", "held while fd is open", "freed on crash/SIGKILL", "blue"),
    '<path d="M438 59 H404" fill="none" stroke="var(--svg-red)" stroke-width="1.5" marker-end="url(#lk17)"/>',
    word2(446, 30, 180, 58, "Handle 2: f2.try_lock()", "blocked immediately!", "Err(WouldBlock)", "warm"),

    '<path d="M0 106 H628" stroke="var(--divider)" stroke-width="1"/>',

    '<rect x="2" y="120" width="304" height="108" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(12, 140, "File::try_lock / try_lock_shared (1.89)", 11.4, "ink", 650),
    line_of(12, 160, "• Kernel releases lock on close or crash/SIGKILL.", 11),
    line_of(12, 178, "• Supports shared readers + exclusive writer.", 11),
    line_of(12, 196, "• Advisory on Unix (cooperating processes only);", 11),
    line_of(12, 212, "  mandatory on Windows (blocks other reads/writes).", 11),

    '<rect x="320" y="120" width="306" height="108" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(330, 140, "LockFile via OpenOptions::create_new (15.7)", 11.4, "ink", 650),
    line_of(330, 160, "• Visible on disk (can store owning PID inside).", 11),
    line_of(330, 178, "• Works uniformly on network filesystems where", 11),
    line_of(330, 194, "  kernel flock(2) may be unreliable.", 11),
    line_of(330, 212, "• Leaves a stale lock file after SIGKILL / power cut.", 11),
]) + "</svg>"


# Chapter 17: Buffered vs raw I/O syscall count (17.3)
D["e6c0a2d8-45f9"] = """<h1>Buffering collapses thousands of user/kernel traps into a handful of syscalls</h1>
<svg viewBox="0 0 628 264" width="628" height="264">""" + marker("bf17") + "".join([
    line_of(2, 14, "Writing 4,096 records of 16 bytes each (64 KiB total) — verified in ch17/buffered.rs", 12.2, "ink", 650),

    # Top row: Unbuffered
    line_of(2, 54, "Unbuffered", 11.5, "ink", 650),
    word2(96, 30, 152, 52, "4,096 × write_all()", "16 bytes per call", "no userspace buffer", "warm"),
    '<path d="M248 56 H286" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#bf17)"/>',
    word2(294, 30, 176, 52, "4,096 write(2) syscalls", "4,096 user↔kernel traps!", "dominates runtime", "acc"),
    '<path d="M470 56 H498" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#bf17)"/>',
    word2(506, 30, 120, 52, "65,536 bytes", "in kernel cache", "slow!", "grey"),

    '<path d="M0 100 H628" stroke="var(--divider)" stroke-width="1"/>',

    # Bottom row: Buffered
    line_of(2, 144, "BufWriter", 11.5, "ink", 650),
    word2(96, 118, 152, 52, "4,096 × write_all()", "copies into 8 KiB RAM", "pure userspace", "blue"),
    '<path d="M248 144 H286" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#bf17)"/>',
    word2(294, 118, 176, 52, "8 write(2) syscalls", "512× fewer kernel traps!", "8 × 8,192 bytes", "green"),
    '<path d="M470 144 H498" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#bf17)"/>',
    word2(506, 118, 120, 52, "65,536 bytes", "in kernel cache", "fast!", "green"),

    '<rect x="2" y="190" width="624" height="62" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.2"/>',
    line_of(12, 210, "Same rule for reading (BufReader, default 8 KiB): reading 4,096 lines takes only 9 read(2) calls.", 11.3, "ink", 650),
    line_of(12, 228, "Reuse one String buffer with line.clear() + reader.read_line(&amp;mut line) instead of reader.lines()", 11.2),
    line_of(12, 244, "to avoid 4,096 per-line heap allocations (keeping Chapter 7.4's promise).", 11.2),
]) + "</svg>"


# Chapter 17: Real benchmark chart from buffered_io.csv (17.3)
def buffered_io_rows():
    path = Path(__file__).resolve().parent / "buffered_io.csv"
    with path.open() as f:
        return [
            (int(r["records"]), int(r["raw_syscalls"]), int(r["buf_syscalls"]), float(r["raw_us"]), float(r["buf_us"]), float(r["speedup"]))
            for r in csv.DictReader(f)
        ]


def buffered_io_bars():
    rows = buffered_io_rows()
    max_us = max(r[3] for r in rows)
    parts = [
        line_of(2, 14, "Median of 11 release runs writing 16-byte records to disk (microseconds; shorter is faster)", 11.8),
        '<rect x="2" y="28" width="12" height="12" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.2"/>',
        line_of(20, 38, "Unbuffered File::write_all", 11.5, "ink", 650),
        '<rect x="220" y="28" width="12" height="12" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.2"/>',
        line_of(238, 38, "BufWriter (8 KiB buffer)", 11.5, "ink", 650),
    ]
    for i, (recs, raw_sys, buf_sys, raw_us, buf_us, speedup) in enumerate(rows):
        y = 62 + i * 62
        rw = max(4.0, raw_us / max_us * 330)
        bw = max(4.0, buf_us / max_us * 330)
        parts.append(line_of(2, y + 15, f"{recs:,} recs", 11.8, "ink", 650, CODE))
        parts.append(line_of(2, y + 31, f"{speedup:.1f}x faster", 11, "muted", 400))
        parts.append(f'<rect x="116" y="{y}" width="{rw:.1f}" height="18" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.2"/>')
        parts.append(line_of(124 + rw, y + 13, f"{raw_us:,.1f} us ({raw_sys:,} calls)", 11))
        parts.append(f'<rect x="116" y="{y + 22}" width="{bw:.1f}" height="18" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.2"/>')
        parts.append(line_of(124 + bw, y + 35, f"{buf_us:,.1f} us ({buf_sys} calls)", 11))
    parts.append(line_of(2, 326, "Apple M4 Pro, macOS 27.2, Rust 1.100.0 (cargo run --release --example buffered_io). Bars are to scale.", 11.2))
    return "".join(parts)


D["f1d7b3e5-89a2"] = """<h1>BufWriter cuts 25,000 small file writes from 36.0 ms down to 0.32 ms</h1>
<svg viewBox="0 0 628 338" width="628" height="338">""" + buffered_io_bars() + "</svg>"


# Chapter 17: Iterative directory walk & symlink-cycle defense (17.4)
D["14a8c9e2-3b60"] = """<h1>Iterative directory traversal with an explicit stack and symlink-cycle defense</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("dw17") + "".join([
    line_of(2, 14, "An explicit Vec&lt;PathBuf&gt; stack avoids call-stack overflow; file_type() skips symlink cycles", 12.2, "ink", 650),

    # Left: Directory tree
    line_of(2, 42, "Directory tree on disk", 11.8, "ink", 650),
    word(2, 54, 134, 38, "root/", "popped first", "blue"),
    '<path d="M69 92 V114 H104" fill="none" stroke="var(--arrow)" stroke-width="1.5"/>',
    '<path d="M69 114 V166 H104" fill="none" stroke="var(--arrow)" stroke-width="1.5"/>',
    word(106, 98, 128, 36, "a.txt", "is_file() → count", "green"),
    word(106, 148, 128, 36, "sub/", "is_dir() → push", "blue"),

    '<path d="M170 184 V206 H204" fill="none" stroke="var(--arrow)" stroke-width="1.5"/>',
    '<path d="M170 206 V252 H204" fill="none" stroke="var(--svg-red)" stroke-width="1.5" stroke-dasharray="4 3"/>',
    word(206, 190, 148, 36, "deep/b.txt", "is_file() → count", "green"),
    word(206, 236, 148, 36, "loop → root/", "is_symlink() → SKIP!", "warm"),

    # Cycle arrow curving cleanly around the right edge of deep/b.txt back to root
    '<path d="M354 254 C396 248 394 70 142 70" fill="none" stroke="var(--svg-red)" stroke-width="1.4" stroke-dasharray="4 3" marker-end="url(#dw17)"/>',
    line_of(264, 140, "cycle avoided!", 11, "ink", 650),

    # Right: Explicit heap stack
    '<rect x="406" y="42" width="220" height="232" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    line_of(418, 62, "Heap stack: Vec&lt;PathBuf&gt;", 11.5, "ink", 650),
    word(418, 74, 196, 38, "1. pop root/", "read_dir() + sort children", "blue"),
    word(418, 120, 196, 38, "2. pop sub/", "push sub/deep, skip loop", "blue"),
    word(418, 166, 196, 38, "3. pop sub/deep/", "count b.txt, stack empty", "green"),
    line_of(418, 226, "• Never overflows thread stack", 11),
    line_of(418, 244, "• file_type() does not follow", 11),
    line_of(418, 260, "  symlinks (free on most OSes)", 11),
]) + "</svg>"


# Chapter 17: Atomic file replacement (17.4)
D["27b5e1d4-9c08"] = """<h1>Atomic file replacement: temp file, sync, rename, and parent-dir sync</h1>
<svg viewBox="0 0 628 242" width="628" height="242">""" + marker("at17") + "".join([
    line_of(2, 14, "Overwriting a file in place can leave half-written data on crash; rename(2) swaps atomically", 12, "ink", 650),

    word2(2, 32, 140, 58, "1. .file.tmp", "same directory!", "create_new(true)", "blue"),
    '<path d="M142 61 H162" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#at17)"/>',
    word2(170, 32, 136, 58, "2. write + sync", "write_all() +", "file.sync_all()", "acc"),
    '<path d="M306 61 H326" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#at17)"/>',
    word2(334, 32, 136, 58, "3. fs::rename()", "atomic directory", "entry swap", "green"),
    '<path d="M470 61 H490" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#at17)"/>',
    word2(498, 32, 128, 58, "4. sync parent", "dir.sync_all()", "persists rename", "green"),

    '<rect x="2" y="114" width="624" height="114" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.2"/>',
    line_of(12, 134, "Three subtle rules for atomic replacement:", 11.8, "ink", 650),
    line_of(12, 156, "1. Put the temp file in the SAME directory as the target — rename(2) fails with EXDEV across mounts.", 11.2),
    line_of(12, 176, "2. Always sync the temp file BEFORE calling rename(2), or a crash can leave a 0-byte renamed file.", 11.2),
    line_of(12, 196, "3. Close the temp file handle before fs::rename() so Windows does not reject it with a sharing error.", 11.2),
    line_of(12, 214, "   (On Unix, readers holding the old file open keep seeing the old inode until they close it.)", 11),
]) + "</svg>"


# Chapter 17: mmap virtual memory to page cache mapping (17.5)
D["3a9c6f0e-5d12"] = """<h1>Memory-mapped files: virtual pages point straight into the kernel page cache</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("mm17") + "".join([
    line_of(2, 14, "mmap eliminates the read(2) copy into userspace — BufferView reads directly from page cache", 12, "ink", 650),

    # Process virtual address space
    '<rect x="2" y="30" width="184" height="176" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(12, 50, "Process virtual memory", 11.5, "ink", 650),
    word(14, 62, 160, 38, "Page 0  (0..4K)", "BufferView base ptr", "acc"),
    word(14, 108, 160, 38, "Page 1  (4K..8K)", "faulted on first read", "blue"),
    word(14, 154, 160, 38, "Page 2  (8K..12K)", "not yet resident", "grey"),

    # Page table
    '<rect x="224" y="54" width="144" height="128" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    line_of(236, 76, "CPU page table", 11.5, "ink", 650),
    line_of(236, 98, "PTE 0 → Frame A (R)", 10.6, "ink", 600, CODE),
    line_of(236, 122, "PTE 1 → Frame B (R)", 10.6, "ink", 600, CODE),
    line_of(236, 146, "PTE 2 → not present", 10.6, "muted", 400, CODE),
    line_of(236, 168, "(page fault loads it)", 10.3, "muted"),

    # Kernel page cache + disk
    '<rect x="406" y="30" width="220" height="176" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(416, 50, "Kernel page cache (RAM)", 11.5, "ink", 650),
    word(418, 62, 196, 38, "Physical Frame A", "data.log bytes 0..4096", "green"),
    word(418, 108, 196, 38, "Physical Frame B", "data.log bytes 4096..8192", "green"),
    word(418, 156, 196, 38, "SSD / APFS blocks", "loaded lazily on fault", "warm"),

    # Arrows
    '<path d="M186 81 H220" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#mm17)"/>',
    '<path d="M186 127 H220" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#mm17)"/>',
    '<path d="M368 95 H402" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#mm17)"/>',
    '<path d="M368 122 H402" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#mm17)"/>',

    '<rect x="2" y="220" width="624" height="56" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(12, 240, "Edge case: POSIX mmap(2) rejects len == 0 with EINVAL, so always handle empty files before mmap().", 11.3, "ink", 650),
    line_of(12, 258, "On Drop, MappedLog calls libc::munmap(ptr, len) to release the virtual address range cleanly.", 11.3),
]) + "</svg>"


# Chapter 17: Why mmap is unsafe in Rust: UB & SIGBUS (17.5)
D["4d2e8a1b-7f34"] = """<h1>Why mapping a file is always unsafe in Rust: data-race UB and SIGBUS</h1>
<svg viewBox="0 0 628 278" width="628" height="278">""" + marker("ub17") + "".join([
    line_of(2, 14, "The OS cannot enforce Rust's borrowing rules across external processes touching the same file", 12, "ink", 650),

    # Hazard 1: concurrent write
    line_of(2, 42, "Hazard 1: another process writes to the mapped file while Rust holds &amp;[u8]", 11.8, "ink", 650),
    word2(2, 54, 190, 52, "Your Rust thread", "holds &amp;[u8] (immutable!)", "reads record header", "blue"),
    '<path d="M192 80 H226" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ub17)"/>',
    word2(234, 54, 164, 52, "Shared page cache", "bytes change mid-read!", "breaks &amp;[u8] promise", "acc"),
    '<path d="M438 80 H404" fill="none" stroke="var(--svg-red)" stroke-width="1.5" marker-end="url(#ub17)"/>',
    word2(446, 54, 180, 52, "External writer", "writes to data.log", "Instant UB in Rust!", "warm"),

    '<path d="M0 124 H628" stroke="var(--divider)" stroke-width="1"/>',

    # Hazard 2: truncation SIGBUS
    line_of(2, 148, "Hazard 2: another process truncates the file beneath a live mapping", 11.8, "ink", 650),
    word2(2, 160, 190, 52, "External ftruncate(0)", "file shrinks to 0 bytes", "backing pages vanish", "warm"),
    '<path d="M192 186 H226" fill="none" stroke="var(--svg-red)" stroke-width="1.5" marker-end="url(#ub17)"/>',
    word2(234, 160, 164, 52, "Rust reads map[4096]", "CPU triggers page fault", "no backing disk block", "acc"),
    '<path d="M398 186 H432" fill="none" stroke="var(--svg-red)" stroke-width="1.5" marker-end="url(#ub17)"/>',
    word2(440, 160, 186, 52, "Kernel sends SIGBUS", "process aborts immediately", "cannot be caught safely!", "warm"),

    line_of(2, 238, "This is why both our MappedLog::open() and the popular memmap2::Mmap::map() are unsafe fn:", 11.5, "ink", 650),
    line_of(2, 256, "the caller must guarantee immutable/untruncated files (e.g., sealed segments or exclusive locks).", 11.5),
]) + "</svg>"


# Chapter 17: Unix permissions & avoiding the TOCTOU creation window (17.6)
D["5f6b3c9d-0e48"] = """<h1>Unix permission bits and avoiding the TOCTOU window when creating private files</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("pm17") + "".join([
    line_of(2, 14, "1. Octal mode bits (std::os::unix::fs::PermissionsExt): 0o600 = owner rw-, group ---, other ---", 12, "ink", 650),

    # Bit grid for 0o600
    word(2, 28, 198, 44, "Owner: 6  (1 1 0)", "read + write, no exec", "green"),
    word(214, 28, 198, 44, "Group: 0  (0 0 0)", "no access", "grey"),
    word(426, 28, 200, 44, "Other: 0  (0 0 0)", "no access", "grey"),

    '<path d="M0 90 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 114, "2. Two-step create + chmod has a security race (TOCTOU); OpenOptionsExt::mode(0o600) is atomic", 11.8, "ink", 650),

    # Broken timeline
    line_of(2, 152, "Racy:", 11.5, "ink", 650),
    word(64, 130, 162, 44, "File::create(p)", "mode 0o644 (world-read!)", "warm"),
    '<path d="M226 152 H254" fill="none" stroke="var(--svg-red)" stroke-width="1.5" marker-end="url(#pm17)"/>',
    word(262, 130, 164, 44, "WINDOW OF EXPOSURE", "local user opens p!", "acc"),
    '<path d="M426 152 H454" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#pm17)"/>',
    word(462, 130, 164, 44, "set_permissions(0o600)", "too late — fd already open!", "warm"),

    # Atomic timeline
    line_of(2, 214, "Atomic:", 11.5, "ink", 650),
    word(64, 192, 250, 44, "create_new(true) + mode(0o600)", "single open(2) syscall", "green"),
    '<path d="M314 214 H346" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#pm17)"/>',
    word(354, 192, 272, 44, "Born private at 0o600 (zero exposure!)", "fails if path/symlink already exists", "green"),

    line_of(2, 260, "On Windows, std::fs::Permissions exposes only the readonly bit; full ACLs use OS-specific APIs.", 11.3),
]) + "</svg>"


# Chapter 17: Project B WAL + MappedLog + BufferView architecture (17.7)
D["6c1a7e4f-82b5"] = """<h1>Project B storage flow: WAL durability on writes, zero-copy MappedLog on reads</h1>
<svg viewBox="0 0 628 308" width="628" height="308">""" + marker("wl17") + "".join([
    line_of(2, 14, "Write path (src/wal.rs, #![forbid(unsafe_code)]): WAL first, then data.log + index", 12, "ink", 650),
    word2(2, 28, 136, 56, "put(ts, k, v)", "encode_record()", "Ch 12 layout", "blue"),
    '<path d="M138 56 H158" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#wl17)"/>',
    word2(166, 28, 142, 56, "1. wal.log", "append + sync()", "SyncMode (Ch 16)", "acc"),
    '<path d="M308 56 H328" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#wl17)"/>',
    word2(336, 28, 138, 56, "2. data.log", "AppendLog offset", "DataFileGuard", "acc"),
    '<path d="M474 56 H494" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#wl17)"/>',
    word2(502, 28, 124, 56, "3. HashMap", "key → u64 offset", "live index", "green"),

    '<path d="M0 104 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 126, "Restart replay path: rebuilds HashMap index from data.log using Ch 13 + Ch 14", 12, "ink", 650),
    word(2, 140, 178, 44, "File::open(data.log)", "reads chunks", "blue"),
    '<path d="M180 162 H208" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#wl17)"/>',
    word(216, 140, 186, 44, "ReadBuffer (Ch 14)", "uninit heap chunks", "blue"),
    '<path d="M402 162 H430" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#wl17)"/>',
    word(438, 140, 188, 44, "BufferView::scan() (Ch 13)", "applies Put &amp; Delete", "green"),

    '<path d="M0 202 H628" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 224, "Zero-copy read path (src/mmap.rs): applies Ch 13's BufferView::from_raw_parts directly to mmap", 11.8, "ink", 650),
    word2(2, 238, 188, 56, "unsafe MappedLog::open()", "libc::mmap(PROT_READ)", "unmaps in Drop", "warm"),
    '<path d="M190 266 H216" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#wl17)"/>',
    word2(224, 238, 190, 56, "mapped.as_view()", "BufferView::from_raw_parts", "lifetime tied to &amp;self", "acc"),
    '<path d="M414 266 H440" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#wl17)"/>',
    word2(448, 238, 178, 56, "read_record_at(off)", "zero-copy Record&lt;'_&gt;", "straight from page cache", "green"),
]) + "</svg>"


# Chapter 17: Project B after Chapter 17 (17.7)
D["7e4d2b8a-91c6"] = (
    "<h1>Project B after Chapter 17: kvstore adds append-only logs, WAL replay, and mmap reads</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Tests</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">The code they check</div></div>'
    + checks(
        box("Ch 12–16 foundation tests", "Record layout, BufferView, ReadBuffer, LockFile, SyncMode &amp; signals", "blue"),
        box("record · view · buffer · guard · sync · shutdown", "Core layout, safe pointer view, I/O buffers, RAII guards and OS sync", "blue"),
    )
    + '<div style="height:6px"></div>'
    + checks(
        box("WAL &amp; replay tests", "Append offsets, Put/Delete tombstones and reopen index replay", "acc"),
        box("src/wal.rs", "<b>AppendLog</b>, <b>WriteAheadLog</b> and <b>LogError</b> (<span class=\"mono\">#![forbid(unsafe_code)]</span>)", "acc"),
    )
    + '<div style="height:6px"></div>'
    + checks(
        box("MappedLog tests &amp; E0133 doctest", "Empty-file handling, WAL indexed point reads, scan() and unsafe gate", "acc"),
        box("src/mmap.rs", "<b>MappedLog</b>: <span class=\"mono\">libc::mmap</span> / <span class=\"mono\">munmap</span> feeding <b>BufferView</b> zero-copy", "acc"),
    )
    + '<div class="row" style="margin:5px 0"><div style="flex:1"></div><div class="arrow" style="visibility:hidden">→</div><div class="c arrow" style="flex:1">↑ re-exports</div></div>'
    + checks(
        '<div class="box" style="flex:1;visibility:hidden"></div>',
        box("src/lib.rs", "Crate root for <b>kvstore</b> (re-exports all 8 modules; <span class=\"mono\">libc</span> on Unix only)", "acc"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="lbl" style="margin:16px 0 5px">Still to come</div>'
    + '<div class="row">'
    + later("Checksums &amp; compaction", "Chapter 18") + later("TCP server", "Chapter 19")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added. Blue is existing. Dashed boxes are planned.</div>'
)


# Chapter 17: Project C directory walk: logical vs physical vs APFS clones (17.7)
D["8a9f5c3e-40d1"] = """<h1>Project C (diskmap): why logical, apparent physical, and true disk usage differ on APFS</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + marker("ap17") + "".join([
    line_of(2, 14, "Four 64 KiB files in one directory — and how diskmap::walk_dir accounts for each", 12.2, "ink", 650),

    # Four file cards across the top
    '<rect x="2" y="28" width="146" height="106" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(10, 46, "1. orig.bin", 11.4, "ink", 650, CODE),
    line_of(10, 64, "ino: 65090192", 10.3, "muted", 400, CODE),
    line_of(10, 80, "clone_id: 9001", 10.3, "muted", 400, CODE),
    line_of(10, 96, "logical:  64 KiB", 10.5),
    line_of(10, 112, "physical: 64 KiB", 10.5, "ink", 600),
    line_of(10, 126, "counted once", 10.2, "muted"),

    '<rect x="162" y="28" width="146" height="106" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(170, 46, "2. hardlink.bin", 11.2, "ink", 650, CODE),
    line_of(170, 64, "ino: 65090192", 10.3, "ink", 650, CODE),
    line_of(170, 80, "nlink: 2 (SAME!)", 10.3, "ink", 600, CODE),
    line_of(170, 96, "logical:  64 KiB", 10.5),
    line_of(170, 112, "physical: 64 KiB", 10.5),
    line_of(170, 126, "dedup by (dev,ino)", 10.2, "ink", 600),

    '<rect x="322" y="28" width="146" height="106" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(330, 46, "3. cloned.bin", 11.2, "ink", 650, CODE),
    line_of(330, 64, "ino: 65090193", 10.3, "muted", 400, CODE),
    line_of(330, 80, "clone_id: 9001!", 10.3, "ink", 650, CODE),
    line_of(330, 96, "logical:  64 KiB", 10.5),
    line_of(330, 112, "physical: 64 KiB", 10.5),
    line_of(330, 126, "dedup by clone_id", 10.2, "ink", 600),

    '<rect x="482" y="28" width="144" height="106" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(490, 46, "4. sparse.bin", 11.2, "ink", 650, CODE),
    line_of(490, 64, "ino: 65090194", 10.3, "muted", 400, CODE),
    line_of(490, 80, "EF_IS_SPARSE", 10.3, "ink", 600, CODE),
    line_of(490, 96, "logical:  64 KiB", 10.5),
    line_of(490, 112, "physical:  4 KiB", 10.5, "ink", 650),
    line_of(490, 126, "holes cost 0 disk", 10.2, "muted"),

    # Arrows down to shared physical extents
    '<path d="M75 134 V168" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#ap17)"/>',
    '<path d="M235 134 L125 168" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#ap17)"/>',
    '<path d="M395 134 L195 168" fill="none" stroke="var(--warm-border)" stroke-width="1.8" stroke-dasharray="4 3" marker-end="url(#ap17)"/>',
    '<path d="M554 134 V168" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#ap17)"/>',

    # Physical storage strip
    '<rect x="2" y="174" width="388" height="44" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(12, 194, "Shared APFS Physical Extent: 64 KiB (stored ONCE on SSD)", 11.3, "ink", 650),
    line_of(12, 210, "shared by orig.bin, hardlink.bin (inode) and cloned.bin (clone_id)", 10.4, "muted"),

    '<rect x="404" y="174" width="222" height="44" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(414, 194, "Sparse Extent: 4 KiB on SSD", 11.3, "ink", 650),
    line_of(414, 210, "60 KiB of unallocated zero holes", 10.4, "muted"),

    # Three totals summary strip
    '<rect x="2" y="234" width="200" height="72" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(12, 254, "logical_bytes", 11.5, "ink", 650, CODE),
    line_of(12, 274, "256 KiB (4 × 64 KiB)", 11.5, "ink", 600),
    line_of(12, 294, "sum of st_size", 10.5, "muted"),

    '<rect x="214" y="234" width="200" height="72" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.2"/>',
    line_of(224, 254, "apparent_physical_bytes", 11.2, "ink", 650, CODE),
    line_of(224, 274, "196 KiB (3×64 + 4 KiB)", 11.5, "ink", 600),
    line_of(224, 294, "naive sum of st_blocks*512", 10.5, "muted"),

    '<rect x="426" y="234" width="200" height="72" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(436, 254, "deduplicated_physical", 11.2, "ink", 650, CODE),
    line_of(436, 274, "68 KiB (64 + 4 KiB!)", 11.5, "ink", 650),
    line_of(436, 294, "true unique SSD space", 10.5, "muted"),
]) + "</svg>"





def cline(x, y, text, size=12, color="muted", weight=400, font="inherit"):
    f = font or "inherit"
    return f'<text x="{x}" y="{y}" text-anchor="middle" font-size="{size}" font-weight="{weight}" style="font-family:{f}" fill="var(--svg-{color})">{text}</text>'


# =============================================================================
# Chapter 18: Binary Formats and Serialization
# =============================================================================

# Chapter 18: concept map (18.0)
D["1c7a4e92-b038"] = "<h1>Chapter 18 at a glance: byte order, manual framing, Serde, compact encodings, and safety</h1>" + DOWN.join([
    band("Bytes on the wire and on disk (18.1 and 18.2)",
         box("Endianness &amp; byte order", "Explicit big- vs little-endian integers and IEEE 754 float bits", "blue"),
         box("Manual binary parsing", "Zero-copy ByteReader cursor with checked splits and explicit framing", "blue")),
    band("Frameworks and compact encodings (18.3 and 18.4)",
         box("Serde data model", "Decouples Rust types from JSON, postcard, CBOR, and MessagePack", "acc"),
         box("Compact binary formats", "LEB128 varints, ZigZag signed ints, and measured size/speed trade-offs", "acc")),
    band("Hostile input and zero-copy speed (18.5 and 18.6)",
         box("Untrusted binary input", "Hard caps, checked bounds, depth budgets, and CRC32 integrity checks", "warm"),
         box("Memory-efficient decoding", "Borrowed slices (#[serde(borrow)], Cow) and direct wire views", "warm")),
    band("Part II engine-core milestone (18.7)",
         box("Project B: kvstore core complete", "IEEE CRC32 records, torn-tail &amp; WAL crash recovery, and atomic compaction", "green")),
])


# Chapter 18: Big-endian vs little-endian byte order for 0x1234_5678 (18.1)
D["2d8b5f03-c149"] = """<h1>Big-endian vs little-endian: same u32 value (0x1234_5678), reversed byte order</h1>
<svg viewBox="0 0 628 302" width="628" height="302">""" + marker("be18") + "".join([
    line_of(2, 14, "Value in a CPU register:  0x1234_5678   (MSB = 0x12,  LSB = 0x78)", 12.2, "ink", 650, CODE),

    # Big-endian row
    line_of(2, 46, "Big-endian (network byte order: to_be_bytes) — MSB at lowest offset", 11.8, "ink", 650),
    '<rect x="2" y="56" width="96" height="44" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(50, 76, "0x12", 13, "ink", 700, CODE),
    cline(50, 93, "offset +0 (MSB)", 9.8, "muted", 400, None),
    '<rect x="102" y="56" width="96" height="44" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(150, 76, "0x34", 13, "ink", 650, CODE),
    cline(150, 93, "offset +1", 9.8, "muted", 400, None),
    '<rect x="202" y="56" width="96" height="44" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(250, 76, "0x56", 13, "ink", 650, CODE),
    cline(250, 93, "offset +2", 9.8, "muted", 400, None),
    '<rect x="302" y="56" width="96" height="44" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(350, 76, "0x78", 13, "ink", 700, CODE),
    cline(350, 93, "offset +3 (LSB)", 9.8, "muted", 400, None),
    word(414, 56, 212, 44, "TCP/IP, DNS, PNG, TLS", "standard network wire order", "blue"),

    # Little-endian row
    line_of(2, 132, "Little-endian (x86-64, AArch64, kvstore: to_le_bytes) — LSB at lowest offset", 11.8, "ink", 650),
    '<rect x="2" y="142" width="96" height="44" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(50, 162, "0x78", 13, "ink", 700, CODE),
    cline(50, 179, "offset +0 (LSB)", 9.8, "muted", 400, None),
    '<rect x="102" y="142" width="96" height="44" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(150, 162, "0x56", 13, "ink", 650, CODE),
    cline(150, 179, "offset +1", 9.8, "muted", 400, None),
    '<rect x="202" y="142" width="96" height="44" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(250, 162, "0x34", 13, "ink", 650, CODE),
    cline(250, 179, "offset +2", 9.8, "muted", 400, None),
    '<rect x="302" y="142" width="96" height="44" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(350, 162, "0x12", 13, "ink", 700, CODE),
    cline(350, 179, "offset +3 (MSB)", 9.8, "muted", 400, None),
    word(414, 142, 212, 44, "x86-64, AArch64, kvstore", "zero-cost on modern CPUs", "green"),

    # Warning box
    '<rect x="2" y="206" width="624" height="86" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.4"/>',
    line_of(14, 227, "Never persist to_ne_bytes() (native endianness) into a file or network protocol!", 11.8, "ink", 650),
    line_of(14, 246, "Pick ONE order in your spec (little-endian for kvstore, big-endian for TCP/IP) and call", 11.2),
    line_of(14, 264, "to_le_bytes()/from_le_bytes() or to_be_bytes()/from_be_bytes() explicitly. On matching CPUs", 11.2),
    line_of(14, 281, "the compiler emits zero byte-swap instructions; on opposite CPUs it emits a single bswap/rev.", 10.6, "muted"),
]) + "</svg>"


# Chapter 18: ByteReader zero-copy cursor advancing with checked splits (18.2)
D["3e9c6014-d25a"] = """<h1>Zero-copy ByteReader cursor: advancing safely with split_first_chunk and split_at_checked</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("br18") + "".join([
    line_of(2, 14, "Input packet buffer (&amp;[u8], 30 bytes) — decoded without a single heap allocation or panic", 12, "ink", 650),

    # Byte strip
    '<rect x="2" y="30" width="84" height="42" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(44, 49, "\"METR\"", 11.5, "ink", 650, CODE),
    cline(44, 64, "magic (4B)", 9.8, "muted", 400, None),

    '<rect x="86" y="30" width="44" height="42" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(108, 49, "1", 11.5, "ink", 650, CODE),
    cline(108, 64, "ver", 9.8, "muted", 400, None),

    '<rect x="130" y="30" width="84" height="42" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(172, 49, "77_u32", 11.5, "ink", 650, CODE),
    cline(172, 64, "seq (4B)", 9.8, "muted", 400, None),

    '<rect x="214" y="30" width="58" height="42" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(243, 49, "12_u16", 11, "ink", 650, CODE),
    cline(243, 64, "nlen", 9.8, "muted", 400, None),

    '<rect x="272" y="30" width="166" height="42" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(355, 49, "\"disk.latency\"", 11.5, "ink", 650, CODE),
    cline(355, 64, "borrowed &amp;'a str (12B)", 9.8, "muted", 400, None),

    '<rect x="438" y="30" width="64" height="42" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(470, 49, "3_u32", 11, "ink", 650, CODE),
    cline(470, 64, "plen", 9.8, "muted", 400, None),

    '<rect x="502" y="30" width="124" height="42" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(564, 49, "[01, 02, 03]", 11.2, "ink", 650, CODE),
    cline(564, 64, "borrowed &amp;'a [u8]", 9.8, "muted", 400, None),

    # Step progression
    line_of(2, 98, "Each method shrinks self.buf from the front and increments self.offset:", 11.6, "ink", 650),
    word2(2, 110, 198, 62, "1. read_array::<4>()", "buf.split_first_chunk::<4>()", "returns (&[u8; 4], rest)", "acc"),
    '<path d="M200 141 H212" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#br18)"/>',
    word2(215, 110, 198, 62, "2. read_str(12)", "buf.split_at_checked(12)", "str::from_utf8(head) -> &'a str", "green"),
    '<path d="M413 141 H425" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#br18)"/>',
    word2(428, 110, 198, 62, "3. reader.finish()", "checks buf.is_empty()", "rejects trailing garbage", "blue"),

    # Borrowed struct output
    '<rect x="2" y="192" width="624" height="84" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.3"/>',
    line_of(14, 212, "MetricPacket<'a> borrows name (&'a str) and payload (&'a [u8]) directly inside input:", 11.5, "ink", 650),
    line_of(14, 232, "No panicking buf[i..j] · No unsafe · Exact ParseError::UnexpectedEof { offset, needed }", 10.2, "muted", 400, CODE),
    line_of(14, 252, "Lifetime 'a ties MetricPacket<'a> to the input slice at compile time (cannot outlive input).", 11.2),
    line_of(14, 268, "If the input ends 1 byte early, split_at_checked returns None -> clean Err instead of panicking.", 10.8, "muted"),
]) + "</svg>"


# Chapter 18: Three binary framing patterns (18.2)
D["4f0d7125-e36b"] = """<h1>Three binary framing patterns: fixed header, length-prefixed, and TLV</h1>
<svg viewBox="0 0 628 290" width="628" height="290">""" + "".join([
    line_of(2, 16, "1. Fixed-size header + variable payload (used by kvstore records, IPv4, PNG chunks)", 11.8, "ink", 650),
    '<rect x="2" y="26" width="146" height="36" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.4"/>',
    cline(75, 48, "fixed header (24 B)", 11, "ink", 650, CODE),
    '<rect x="148" y="26" width="210" height="36" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.4"/>',
    cline(253, 48, "key bytes (key_len)", 11, "ink", 600, CODE),
    '<rect x="358" y="26" width="268" height="36" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    cline(492, 48, "value bytes (value_len)", 11, "ink", 600, CODE),
    line_of(2, 77, "Fast O(1) header decode and fixed field offsets; adding new header fields requires a version bump or reserved bytes.", 10.7, "muted"),

    line_of(2, 108, "2. Length-prefixed frames (used on TCP byte streams and RPC protocols)", 11.8, "ink", 650),
    '<rect x="2" y="118" width="90" height="36" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.4"/>',
    cline(47, 140, "len: u32", 11, "ink", 650, CODE),
    '<rect x="92" y="118" width="210" height="36" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.4"/>',
    cline(197, 140, "frame 1 body (len bytes)", 11, "ink", 600, CODE),
    '<rect x="308" y="118" width="90" height="36" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.4"/>',
    cline(353, 140, "len: u32", 11, "ink", 650, CODE),
    '<rect x="398" y="118" width="228" height="36" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.4"/>',
    cline(512, 140, "frame 2 body (len bytes)", 11, "ink", 600, CODE),
    line_of(2, 169, "Turns an unstructured byte stream (TCP) into discrete messages; always cap len before allocating!", 10.7, "muted"),

    line_of(2, 200, "3. Tag-Length-Value (TLV — used by TLS extensions, ASN.1/DER, and extensible records)", 11.8, "ink", 650),
    '<rect x="2" y="210" width="52" height="36" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.4"/>',
    cline(28, 232, "tag=1", 10.5, "ink", 650, CODE),
    '<rect x="54" y="210" width="56" height="36" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.4"/>',
    cline(82, 232, "len=4", 10.5, "ink", 650, CODE),
    '<rect x="110" y="210" width="136" height="36" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    cline(178, 232, "value (4 bytes)", 10.8, "ink", 600, CODE),
    '<rect x="256" y="210" width="60" height="36" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4" stroke-dasharray="4 3"/>',
    cline(286, 232, "tag=99", 10.5, "muted", 650, CODE),
    '<rect x="316" y="210" width="58" height="36" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.4"/>',
    cline(345, 232, "len=8", 10.5, "ink", 650, CODE),
    '<rect x="374" y="210" width="252" height="36" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4" stroke-dasharray="4 3"/>',
    cline(500, 232, "unknown tag: reader skips 8 bytes safely", 10.5, "muted", 400, None),
    line_of(2, 264, "Forward-compatible: older readers can skip unknown optional tags using Length without breaking parsing.", 10.7, "muted"),
    line_of(2, 281, "Nested TLVs require an explicit recursion depth limit to prevent stack-overflow attacks (18.5).", 10.7, "muted"),
]) + "</svg>"


# Chapter 18: Serde N x M -> N + M architecture (18.3)
D["501e8236-f47c"] = """<h1>Serde decouples Rust data structures from wire formats through one shared data model</h1>
<svg viewBox="0 0 628 274" width="628" height="274">""" + marker("sd18") + "".join([
    line_of(2, 14, "N Rust types + M wire formats need only N + M implementations (instead of N × M)", 12, "ink", 650),

    # Left column: Rust types
    cline(86, 40, "Rust Types (N)", 11.8, "ink", 650, None),
    word(2, 48, 170, 44, "EngineConfig", "#[derive(Serialize, ...)]", "blue"),
    word(2, 102, 170, 44, "CommandFrame", "tagged enum", "blue"),
    word(2, 156, 170, 44, "TelemetryEvent", "struct with primitives", "blue"),
    word(2, 210, 170, 44, "Vec&lt;T&gt;, HashMap&lt;K,V&gt;", "built-in std impls", "grey"),

    # Arrows left -> center
    '<path d="M172 70 L236 128" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#sd18)"/>',
    '<path d="M172 124 L236 142" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#sd18)"/>',
    '<path d="M172 178 L236 156" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#sd18)"/>',
    '<path d="M172 232 L236 172" fill="none" stroke="var(--grey-border)" stroke-width="1.5" marker-end="url(#sd18)"/>',

    # Center box: Serde Data Model
    '<rect x="242" y="66" width="144" height="162" rx="6" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="2"/>',
    cline(314, 92, "Serde Data Model", 12.2, "ink", 700, None),
    cline(314, 112, "29 abstract types", 10.6, "muted", 400, None),
    cline(314, 136, "Serialize", 11.2, "ink", 650, CODE),
    cline(314, 154, "Deserialize<'de>", 11.2, "ink", 650, CODE),
    '<path d="M258 168 H370" stroke="var(--acc-border)" stroke-width="1" stroke-dasharray="3 3"/>',
    cline(314, 188, "Serializer", 11.2, "ink", 650, CODE),
    cline(314, 206, "Deserializer<'de>", 11.2, "ink", 650, CODE),
    cline(314, 222, "monomorphized (no dyn)", 9.8, "muted", 400, None),

    # Arrows center -> right
    '<path d="M386 128 L450 70" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#sd18)"/>',
    '<path d="M386 142 L450 124" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#sd18)"/>',
    '<path d="M386 156 L450 178" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#sd18)"/>',
    '<path d="M386 172 L450 232" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#sd18)"/>',

    # Right column: Formats
    cline(540, 40, "Data Formats (M)", 11.8, "ink", 650, None),
    word(456, 48, 170, 44, "serde_json", "human-readable text", "green"),
    word(456, 102, 170, 44, "postcard", "compact varint binary", "green"),
    word(456, 156, 170, 44, "TOML / YAML", "configuration files", "green"),
    word(456, 210, 170, 44, "CBOR / MessagePack", "self-describing binary", "green"),
]) + "</svg>"


# Chapter 18: Serde enum tagging representations (18.3)
D["612f9347-058d"] = """<h1>Serde's four enum tagging styles in JSON for CommandFrame::Put</h1>
<svg viewBox="0 0 628 256" width="628" height="256">""" + "".join([
    line_of(2, 14, "Same Rust value: CommandFrame::Put { key: \"host\", value: \"alpha\" }", 11.8, "ink", 650, CODE),

    '<rect x="2" y="28" width="306" height="96" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(12, 48, "1. Externally tagged (Serde default)", 11.5, "ink", 650),
    line_of(12, 66, "no attribute required", 10.2, "muted", 400, CODE),
    line_of(12, 88, "{\"Put\":{\"key\":\"host\",\"value\":\"alpha\"}}", 10.5, "ink", 600, CODE),
    line_of(12, 112, "Unambiguous; works in all formats (incl. binary)", 10.3, "muted"),

    '<rect x="320" y="28" width="306" height="96" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(330, 48, "2. Internally tagged", 11.5, "ink", 650),
    line_of(330, 66, "#[serde(tag = \"op\", rename_all = \"snake_case\")]", 10, "muted", 400, CODE),
    line_of(330, 88, "{\"op\":\"put\",\"key\":\"host\",\"value\":\"alpha\"}", 10.4, "ink", 600, CODE),
    line_of(330, 112, "Idiomatic JSON APIs; needs buffering when decoding", 10.3, "muted"),

    '<rect x="2" y="138" width="306" height="96" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(12, 158, "3. Adjacently tagged", 11.5, "ink", 650),
    line_of(12, 176, "#[serde(tag = \"op\", content = \"data\")]", 10.2, "muted", 400, CODE),
    line_of(12, 198, "{\"op\":\"Put\",\"data\":{\"key\":\"host\",...}}", 10.4, "ink", 600, CODE),
    line_of(12, 222, "Supports tuple variants too; explicit payload key", 10.3, "muted"),

    '<rect x="320" y="138" width="306" height="96" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(330, 158, "4. Untagged", 11.5, "ink", 650),
    line_of(330, 176, "#[serde(untagged)]", 10.2, "muted", 400, CODE),
    line_of(330, 198, "{\"key\":\"host\",\"value\":\"alpha\"}", 10.5, "ink", 600, CODE),
    line_of(330, 222, "Matches variants in order; vague error messages", 10.3, "muted"),

    line_of(2, 250, "Note: compact non-self-describing binary formats like postcard work best with Serde's default external tagging.", 10.8, "muted"),
]) + "</svg>"


# Chapter 18: LEB128 varints and ZigZag signed encoding (18.4)
D["7230a458-169e"] = """<h1>LEB128 varints (7 payload bits + 1 continuation bit) and ZigZag signed mapping</h1>
<svg viewBox="0 0 628 298" width="628" height="298">""" + marker("vv18") + "".join([
    line_of(2, 14, "Unsigned LEB128 encoding of 300 (binary 10_0101100 = 0x12C) into 2 bytes instead of 8", 11.8, "ink", 650),

    # Byte 0: 0xAC = 1 0101100
    line_of(2, 42, "Byte 0: 0xAC", 11.5, "ink", 650, CODE),
    '<rect x="110" y="26" width="54" height="32" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(137, 46, "1", 12, "ink", 700, CODE),
    '<rect x="164" y="26" width="182" height="32" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(255, 46, "0 1 0 1 1 0 0", 12, "ink", 650, CODE),
    line_of(360, 40, "MSB = 1: more bytes follow", 10.6, "ink", 600),
    line_of(360, 54, "low 7 bits = 44 (0x2C)", 10.3, "muted"),

    # Byte 1: 0x02 = 0 0000010
    line_of(2, 86, "Byte 1: 0x02", 11.5, "ink", 650, CODE),
    '<rect x="110" y="70" width="54" height="32" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(137, 90, "0", 12, "ink", 700, CODE),
    '<rect x="164" y="70" width="182" height="32" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(255, 90, "0 0 0 0 0 1 0", 12, "ink", 650, CODE),
    line_of(360, 84, "MSB = 0: final byte!", 10.6, "ink", 600),
    line_of(360, 98, "next 7 bits = 2 -> (2 << 7) | 44 = 300", 10.3, "muted"),

    '<path d="M2 118 H626" stroke="var(--divider)" stroke-width="1"/>',

    # ZigZag section
    line_of(2, 140, "Why signed integers need ZigZag before varint encoding:", 11.8, "ink", 650),
    line_of(2, 158, "In two's complement, -1_i64 is 0xFFFF_FFFF_FFFF_FFFF (ten varint bytes!). ZigZag maps small negatives to small odds:", 10.8, "muted"),

    # Mapping strip
    '<rect x="2" y="172" width="118" height="54" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.3"/>',
    cline(61, 193, "0_i64 -> 0", 11.5, "ink", 650, CODE),
    cline(61, 214, "1 byte (0x00)", 10, "muted", 400, None),

    '<rect x="128" y="172" width="118" height="54" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(187, 193, "-1_i64 -> 1", 11.5, "ink", 700, CODE),
    cline(187, 214, "1 byte (0x01)!", 10, "ink", 600, None),

    '<rect x="254" y="172" width="118" height="54" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.3"/>',
    cline(313, 193, "1_i64 -> 2", 11.5, "ink", 650, CODE),
    cline(313, 214, "1 byte (0x02)", 10, "muted", 400, None),

    '<rect x="380" y="172" width="118" height="54" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(439, 193, "-2_i64 -> 3", 11.5, "ink", 700, CODE),
    cline(439, 214, "1 byte (0x03)!", 10, "ink", 600, None),

    '<rect x="506" y="172" width="120" height="54" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.3"/>',
    cline(566, 193, "2_i64 -> 4", 11.5, "ink", 650, CODE),
    cline(566, 214, "1 byte (0x04)", 10, "muted", 400, None),

    '<rect x="2" y="240" width="624" height="48" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.2"/>',
    line_of(14, 260, "Formula (branchless, constant-time):   encode(n) = ((n << 1) ^ (n >> 63)) as u64", 11.2, "ink", 650, CODE),
    line_of(14, 278, "Used by postcard (Rust) and Protocol Buffers (sint32/sint64) to keep small signed deltas 1 byte wide.", 10.6, "muted"),
]) + "</svg>"


# Chapter 18: Real measured benchmark chart from format_compare.csv (18.4)
def format_compare_rows():
    path = Path(__file__).resolve().parent / "format_compare.csv"
    with path.open() as f:
        return [
            (r["format"], int(r["total_bytes"]), float(r["bytes_per_record"]), float(r["encode_us"]), float(r["decode_us"]))
            for r in csv.DictReader(f)
        ]


def format_compare_bars():
    rows = format_compare_rows()
    max_b = max(r[2] for r in rows)
    max_us = max(max(r[3], r[4]) for r in rows)
    labels = {
        "json": ("JSON (serde_json)", "warm"),
        "postcard": ("postcard (varint)", "acc"),
        "manual": ("Manual fixed binary", "green"),
    }
    parts = [
        line_of(2, 14, "10,000 TelemetryEvents (median of 15 release runs): size per record vs encode/decode time", 11.8, "ink", 650),
        line_of(2, 38, "A. Average encoded size (bytes / record — shorter is smaller)", 11.4, "ink", 650),
    ]
    for i, (fmt, _tot, bpr, _enc, _dec) in enumerate(rows):
        name, color = labels[fmt]
        y = 48 + i * 28
        w = max(6.0, bpr / max_b * 340)
        parts.append(line_of(2, y + 14, name, 11.2, "ink", 600))
        parts.append(f'<rect x="150" y="{y}" width="{w:.1f}" height="20" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.3"/>')
        parts.append(line_of(158 + w, y + 14, f"{bpr:.1f} B/rec", 11, "ink", 600, CODE))

    parts.append('<path d="M2 142 H626" stroke="var(--divider)" stroke-width="1"/>')
    parts.append(line_of(2, 162, "B. Encode &amp; decode time for 10,000 events (microseconds — shorter is faster)", 11.4, "ink", 650))
    parts.append('<rect x="2" y="172" width="12" height="10" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.2"/>')
    parts.append(line_of(20, 181, "Encode", 10.8, "ink", 600))
    parts.append('<rect x="86" y="172" width="12" height="10" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.2"/>')
    parts.append(line_of(104, 181, "Decode", 10.8, "ink", 600))

    for i, (fmt, _tot, _bpr, enc_us, dec_us) in enumerate(rows):
        name, _color = labels[fmt]
        y = 194 + i * 44
        ew = max(6.0, enc_us / max_us * 355)
        dw = max(6.0, dec_us / max_us * 355)
        parts.append(line_of(2, y + 20, name, 11.2, "ink", 600))
        parts.append(f'<rect x="150" y="{y}" width="{ew:.1f}" height="15" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.2"/>')
        parts.append(line_of(158 + ew, y + 11, f"{enc_us:,.1f} us", 10.5, "ink", 400, CODE))
        parts.append(f'<rect x="150" y="{y + 18}" width="{dw:.1f}" height="15" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.2"/>')
        parts.append(line_of(158 + dw, y + 29, f"{dec_us:,.1f} us", 10.5, "ink", 400, CODE))

    parts.append(line_of(2, 336, "Apple M4 Pro, macOS 27.2, Rust 1.100.0 (cargo run --release --example format_compare). Bars are to scale.", 10.8, "muted"))
    return "".join(parts)


D["8341b569-27af"] = """<h1>Measured size and speed: JSON vs postcard (varint) vs manual fixed binary</h1>
<svg viewBox="0 0 628 348" width="628" height="348">""" + format_compare_bars() + "</svg>"


# Chapter 18: Untrusted length-field OOM bomb vs bounded pre-check (18.5)
D["9452c67a-38b0"] = """<h1>Length-field OOM bomb: why you must never pre-allocate from an untrusted length</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("om18") + "".join([
    line_of(2, 14, "Hostile 8-byte packet: [FF, FF, FF, FF, 00, 00, 00, 00] (claims 4 GiB payload!)", 11.4, "ink", 650, CODE),

    # Top: Naive parser
    line_of(2, 42, "Naive parser (vulnerable to instant DoS / OOM abort):", 11.6, "ink", 650),
    word2(2, 52, 178, 56, "len = u32::MAX", "4,294,967,295 bytes", "from 4 wire bytes", "warm"),
    '<path d="M180 80 H208" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#om18)"/>',
    word2(214, 52, 200, 56, "Vec::with_capacity(len)", "asks allocator for 4 GiB", "before reading body!", "warm"),
    '<path d="M414 80 H442" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#om18)"/>',
    word2(448, 52, 178, 56, "OOM Abort / Crash!", "8 bytes killed server", "process terminated", "acc"),

    '<path d="M2 128 H626" stroke="var(--divider)" stroke-width="1"/>',

    # Bottom: Defensive parser
    line_of(2, 150, "Defensive parser (ch18/untrusted.rs &amp; kvstore::Header::decode):", 11.6, "ink", 650),
    word2(2, 160, 144, 62, "1. Check hard cap", "len <= MAX_FRAME", "(64 KiB cap)", "green"),
    '<path d="M146 191 H162" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#om18)"/>',
    word2(166, 160, 148, 62, "2. Check input len", "checked_add(4)", "<= rest.len()", "green"),
    '<path d="M314 191 H330" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#om18)"/>',
    word2(334, 160, 142, 62, "3. Verify CRC32", "over header + body", "zero allocation!", "blue"),
    '<path d="M476 191 H492" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#om18)"/>',
    word2(496, 160, 130, 62, "4. Borrow or copy", "returns &amp;[u8]", "or bounded Err", "green"),

    line_of(2, 248, "Same defense applies to integer overflow in bounds checks: never write offset + len <= buf.len()", 11, "ink", 600),
    line_of(2, 266, "because release builds wrap on overflow — use offset.checked_add(len) or split_at_checked(len).", 11, "muted"),
]) + "</svg>"


# Chapter 18: Five-stage defensive parsing pipeline (18.5)
D["a563d78b-49c1"] = """<h1>Five layers of defense when parsing untrusted binary files or network packets</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + "".join([
    line_of(2, 14, "Reject malformed, oversized, or deeply nested input before allocating or recursing", 12, "ink", 650),

    '<rect x="2" y="28" width="624" height="42" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.4"/>',
    line_of(14, 46, "Layer 1 · Checked Bounds", 11.4, "ink", 650),
    line_of(200, 46, "split_first_chunk / split_at_checked / checked_add (no panics, no wrap)", 10.8),
    line_of(14, 62, "Stops: truncated reads &amp; integer-overflow bounds bypasses", 10.2, "muted"),

    '<rect x="2" y="78" width="624" height="42" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.4"/>',
    line_of(14, 96, "Layer 2 · Explicit Size Caps", 11.4, "ink", 650),
    line_of(200, 96, "MAX_KEY_LEN (64 KiB), MAX_VALUE_LEN (16 MiB), MAX_FRAME_LEN", 10.8),
    line_of(14, 112, "Stops: 8-byte OOM allocation bombs", 10.2, "muted"),

    '<rect x="2" y="128" width="624" height="42" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.4"/>',
    line_of(14, 146, "Layer 3 · Nesting Depth Budget", 11.4, "ink", 650),
    line_of(200, 146, "Explicit depth_left counter (serde_json defaults to 128; TLV caps at 16)", 10.8),
    line_of(14, 162, "Stops: recursive stack-overflow crashes on nested lists or JSON arrays", 10.2, "muted"),

    '<rect x="2" y="178" width="624" height="42" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    line_of(14, 196, "Layer 4 · Integrity Checksum", 11.4, "ink", 650),
    line_of(200, 196, "IEEE CRC32 catches bit rot &amp; torn writes (use HMAC/AEAD vs attackers)", 10.8),
    line_of(14, 212, "Stops: silent disk corruption and partial crash writes", 10.2, "muted"),

    '<rect x="2" y="228" width="624" height="42" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4"/>',
    line_of(14, 246, "Layer 5 · Strict Validation", 11.4, "ink", 650),
    line_of(200, 246, "TryFrom&lt;u8&gt; enums, canonical varints, zero reserved bytes, no junk", 10.8),
    line_of(14, 262, "Stops: ambiguous parsing, invalid discriminants &amp; smuggling attacks", 10.2, "muted"),
]) + "</svg>"


# Chapter 18: Owned vs zero-copy borrowed deserialization (18.6)
D["b674e89c-5ad2"] = """<h1>Owned deserialization copies every string; zero-copy borrows straight from the input buffer</h1>
<svg viewBox="0 0 628 292" width="628" height="292">""" + marker("zc18") + "".join([
    # Left panel: Owned
    line_of(2, 16, "Owned struct (String fields)", 12, "ink", 650),
    '<rect x="2" y="26" width="296" height="252" rx="4" fill="none" stroke="var(--warm-border)" stroke-width="1.4" stroke-dasharray="4 3"/>',
    '<rect x="14" y="40" width="272" height="44" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(22, 58, "Input buffer (JSON / binary)", 10.8, "ink", 650),
    line_of(22, 74, "{\"seq\":1,\"host\":\"edge-01\",\"message\":\"hit\"}", 9.6, "muted", 400, CODE),

    word(14, 114, 126, 48, "host: String", "alloc #1 (heap)", "warm"),
    word(160, 114, 126, 48, "message: String", "alloc #2 (heap)", "warm"),
    '<path d="M95 84 L77 112" fill="none" stroke="var(--warm-border)" stroke-width="1.5" marker-end="url(#zc18)"/>',
    '<path d="M210 84 L223 112" fill="none" stroke="var(--warm-border)" stroke-width="1.5" marker-end="url(#zc18)"/>',

    word(14, 186, 126, 38, "\"edge-01\"", "copied bytes", "acc"),
    word(160, 186, 126, 38, "\"hit\"", "copied bytes", "acc"),
    '<path d="M77 162 V184" fill="none" stroke="var(--arrow)" stroke-width="1.4" marker-end="url(#zc18)"/>',
    '<path d="M223 162 V184" fill="none" stroke="var(--arrow)" stroke-width="1.4" marker-end="url(#zc18)"/>',
    line_of(14, 246, "2 heap allocs + 2 memcpy calls per log line.", 10.6, "ink", 600),
    line_of(14, 264, "Required when input buffer is dropped/streamed.", 10.2, "muted"),

    # Right panel: Zero-copy
    line_of(330, 16, "Zero-copy struct (#[serde(borrow)] + Cow)", 12, "ink", 650),
    '<rect x="330" y="26" width="296" height="252" rx="4" fill="none" stroke="var(--green-border)" stroke-width="1.5"/>',
    '<rect x="342" y="40" width="272" height="44" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    line_of(350, 58, "Input buffer (lives for 'a)", 10.8, "ink", 650),
    line_of(350, 74, "{\"seq\":1,\"host\":\"edge-01\",\"message\":\"hit\"}", 9.6, "ink", 600, CODE),

    word(342, 134, 126, 52, "host: &'a str", "ptr + len (0 allocs!)", "green"),
    word(488, 134, 126, 52, "message: Cow<'a>", "Borrowed (0 allocs!)", "green"),
    '<path d="M405 134 L445 86" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#zc18)"/>',
    '<path d="M551 134 L575 86" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#zc18)"/>',

    '<rect x="342" y="202" width="272" height="62" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.2"/>',
    line_of(352, 221, "Escaped JSON (\"line1\\nline2\"):", 10.8, "ink", 650),
    line_of(352, 239, "Cow<'a, str> falls back to Cow::Owned cleanly;", 10.4),
    line_of(352, 255, "postcard binary always stays Cow::Borrowed!", 10.4, "ink", 600),
]) + "</svg>"


# Chapter 18: Checksummed kvstore 24-byte record layout (18.7)
D["c785f9ad-6be3"] = """<h1>Project B checksummed record format: IEEE CRC32 covers header bytes 4..24 plus key and value</h1>
<svg viewBox="0 0 628 242" width="628" height="242">""" + marker("rc18") + "".join([
    line_of(2, 14, "Every kvstore record on disk (little-endian; 24-byte header + variable key &amp; value)", 12, "ink", 650),

    # Bracket showing CRC32 coverage
    '<path d="M104 44 V32 H624 V44" fill="none" stroke="var(--green-border)" stroke-width="2"/>',
    cline(364, 28, "IEEE CRC32 (0xEDB8_8320) computed over bytes 4..total", 11.2, "ink", 650, None),

    # Arrow from bracket back to checksum field
    '<path d="M104 38 H52 V50" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#rc18)"/>',

    # Byte boxes
    '<rect x="2" y="54" width="98" height="54" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.8"/>',
    cline(51, 76, "checksum", 11.2, "ink", 700, CODE),
    cline(51, 94, "0..4 (u32 LE)", 9.6, "muted", 400, None),

    '<rect x="100" y="54" width="116" height="54" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(158, 76, "timestamp", 11.2, "ink", 650, CODE),
    cline(158, 94, "4..12 (u64 LE)", 9.6, "muted", 400, None),

    '<rect x="216" y="54" width="76" height="54" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(254, 76, "key_len", 10.6, "ink", 650, CODE),
    cline(254, 94, "12..16", 9.6, "muted", 400, None),

    '<rect x="292" y="54" width="84" height="54" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(334, 76, "value_len", 10.6, "ink", 650, CODE),
    cline(334, 94, "16..20", 9.6, "muted", 400, None),

    '<rect x="376" y="54" width="46" height="54" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(399, 76, "kind", 10.2, "ink", 650, CODE),
    cline(399, 94, "20", 9.6, "muted", 400, None),

    '<rect x="422" y="54" width="48" height="54" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    cline(446, 76, "0,0,0", 10, "muted", 600, CODE),
    cline(446, 94, "21..24", 9.6, "muted", 400, None),

    '<rect x="470" y="54" width="66" height="54" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(503, 76, "key", 11.2, "ink", 650, CODE),
    cline(503, 94, "≤64 KiB", 9.4, "muted", 400, None),

    '<rect x="536" y="54" width="90" height="54" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(581, 76, "value", 11.2, "ink", 650, CODE),
    cline(581, 94, "≤16 MiB", 9.4, "muted", 400, None),

    # Two verification callouts
    '<rect x="2" y="128" width="306" height="102" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.3"/>',
    line_of(12, 148, "Verified on BOTH decode paths:", 11.4, "ink", 650),
    line_of(12, 168, "• Safe decode_record(&amp;[u8]) (src/record.rs)", 10.6),
    line_of(12, 186, "• Raw-pointer BufferView::read_record_at", 10.6),
    line_of(12, 204, "  (covers ReadBuffer scans &amp; MappedLog)", 10.4, "muted"),
    line_of(12, 220, "1 flipped bit anywhere -> ChecksumMismatch", 10.4, "ink", 600),

    '<rect x="320" y="128" width="306" height="102" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.3"/>',
    line_of(330, 148, "Untrusted-input bounds checked first:", 11.4, "ink", 650),
    line_of(330, 168, "• MAX_KEY_LEN = 64 KiB (KeyTooLarge)", 10.6),
    line_of(330, 186, "• MAX_VALUE_LEN = 16 MiB (ValueTooLarge)", 10.6),
    line_of(330, 204, "• reserved == [0,0,0], Delete -> value_len==0", 10.4),
    line_of(330, 220, "• Zero unsafe code in crc.rs, record.rs, engine.rs", 10.4, "ink", 600),
]) + "</svg>"


# Chapter 18: Crash recovery and atomic log compaction sequence (18.7)
D["d8960abe-7cf4"] = """<h1>Project B crash recovery (torn-tail truncation + WAL replay) and atomic compaction</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + marker("cr18") + "".join([
    # Band A: Crash recovery
    line_of(2, 14, "A. On KvEngine::open(dir): recover data.log &amp; wal.log before serving any request", 11.8, "ink", 650),

    word2(2, 28, 144, 62, "1. Scan data.log", "verify CRC32s", "truncate torn tail", "warm"),
    '<path d="M146 59 H162" fill="none" stroke="var(--arrow)" stroke-width="1.6" marker-end="url(#cr18)"/>',
    word2(166, 28, 146, 62, "2. Scan wal.log", "verify CRC32s", "truncate torn tail", "warm"),
    '<path d="M312 59 H328" fill="none" stroke="var(--arrow)" stroke-width="1.6" marker-end="url(#cr18)"/>',
    word2(332, 28, 148, 62, "3. Replay WAL", "ts > max_data_ts", "append + sync data", "acc"),
    '<path d="M480 59 H496" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#cr18)"/>',
    word2(500, 28, 126, 62, "4. Index ready", "live HashMap", "RecoveryReport", "green"),

    line_of(2, 110, "Torn tail bytes are removed cleanly with File::set_len(valid_bytes) + sync_file; WAL commits survive mid-write crashes.", 10.6, "muted"),

    '<path d="M2 128 H626" stroke="var(--divider)" stroke-width="1"/>',

    # Band B: Atomic compaction
    line_of(2, 148, "B. On KvEngine::compact(): reclaim overwritten &amp; tombstoned bytes without losing durability", 11.8, "ink", 650),

    # Before strip
    line_of(2, 174, "Before:", 11, "ink", 650),
    '<rect x="64" y="160" width="96" height="24" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2" stroke-dasharray="3 2"/>',
    cline(112, 176, "k1=v1 (dead)", 9.8, "muted", 400, CODE),
    '<rect x="160" y="160" width="96" height="24" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2" stroke-dasharray="3 2"/>',
    cline(208, 176, "k2=old (dead)", 9.8, "muted", 400, CODE),
    '<rect x="256" y="160" width="110" height="24" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    cline(311, 176, "k1=v20 (LIVE)", 9.8, "ink", 650, CODE),
    '<rect x="366" y="160" width="110" height="24" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2" stroke-dasharray="3 2"/>',
    cline(421, 176, "DEL k2 (dead)", 9.8, "muted", 400, CODE),
    '<rect x="476" y="160" width="114" height="24" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    cline(533, 176, "keep=alive (LIVE)", 9.8, "ink", 650, CODE),

    # Compaction pipeline
    word2(2, 200, 150, 56, "1. Write sibling tmp", "only LIVE records", "create_new + sync", "blue"),
    '<path d="M152 228 H166" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#cr18)"/>',
    word2(170, 200, 144, 56, "2. Close handles", "data &amp; wal guards", "(Windows-safe!)", "blue"),
    '<path d="M314 228 H328" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#cr18)"/>',
    word2(332, 200, 144, 56, "3. Atomic swap", "fs::rename -> data", "+ sync_parent_dir", "acc"),
    '<path d="M476 228 H490" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#cr18)"/>',
    word2(494, 200, 132, 56, "4. Clear WAL", "truncate wal.log", "rebuild offsets", "green"),

    # After strip
    line_of(2, 286, "After:", 11, "ink", 650),
    '<rect x="64" y="272" width="128" height="26" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(128, 289, "k1=v20 (LIVE)", 10.2, "ink", 650, CODE),
    '<rect x="192" y="272" width="136" height="26" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(260, 289, "keep=alive (LIVE)", 10.2, "ink", 650, CODE),
    line_of(338, 289, "wal.log = 0 B · crash at any step leaves data.log intact!", 10.5, "ink", 600),
]) + "</svg>"


# Chapter 18: Project B after Chapter 18 — Engine-Core Milestone Complete! (18.7)
D["e9a71bcf-8d05"] = (
    "<h1>Project B milestone after Chapter 18: embedded storage engine core complete</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Tests</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">The code they check</div></div>'
    + checks(
        box("Ch 12–17 foundation tests", "ReadBuffer, LockFile, SyncMode, signals, WAL &amp; MappedLog", "blue"),
        box("buffer · guard · sync · shutdown · wal · mmap", "Uninitialized I/O, RAII guards, OS sync, WAL and zero-copy mmap", "blue"),
    )
    + '<div style="height:6px"></div>'
    + checks(
        box("CRC32 &amp; bounds tests (record + view)", "IEEE check vector 0xCBF4_3926, bit-flip detection &amp; field caps", "acc"),
        box("src/crc.rs · src/record.rs · src/view.rs", "<b>Crc32</b>/<b>crc32</b>, checksummed records, <b>MAX_KEY_LEN</b>/<b>MAX_VALUE_LEN</b>", "acc"),
    )
    + '<div style="height:6px"></div>'
    + checks(
        box("Engine recovery &amp; compaction tests", "CRUD, torn-tail truncation, WAL replay, bit-flip error &amp; compact()", "acc"),
        box("src/engine.rs", "<b>KvEngine</b>, <b>RecoveryReport</b> &amp; <b>CompactionReport</b> (<span class=\"mono\">#![forbid(unsafe_code)]</span>)", "acc"),
    )
    + '<div class="row" style="margin:5px 0"><div style="flex:1"></div><div class="arrow" style="visibility:hidden">→</div><div class="c arrow" style="flex:1">↑ re-exports</div></div>'
    + checks(
        '<div class="box" style="flex:1;visibility:hidden"></div>',
        box("src/lib.rs", "Crate root for <b>kvstore</b> — engine core complete (10 modules; <span class=\"mono\">libc</span> on Unix only)", "green"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="lbl" style="margin:16px 0 5px">Still to come in Part II</div>'
    + '<div class="row">'
    + later("TCP server (blocking + mio)", "Chapter 19")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added. Blue is existing. Green marks the completed engine core. Dashed boxes are planned.</div>'
)


# =============================================================================
# Chapter 19: Networking and Sockets
# =============================================================================

# Chapter 19: concept map (19.0)
D["a19f0c12-40b1"] = "<h1>Chapter 19 at a glance: sockets, TCP/UDP, nonblocking mio, protocols, and Project B complete</h1>" + DOWN.join([
    band("Address families and transports (19.1, 19.2 and 19.3)",
         box("Sockets &amp; addresses", "IPv4, IPv6, Unix domain sockets, loopback vs wildcard bind", "blue"),
         box("TCP &amp; UDP", "Ordered byte streams (handshake, half-close) vs connectionless datagrams", "blue")),
    band("Scaling I/O and framing bytes (19.4 and 19.5)",
         box("Nonblocking I/O &amp; mio", "kqueue/epoll/AFD readiness loop, Token dispatch &amp; WouldBlock draining", "acc"),
         box("Sans-I/O protocols", "Pure incremental codecs decoupled from blocking or nonblocking transports", "acc")),
    band("Surviving real networks (19.6)",
         box("Network error handling", "Classifying ErrorKind, timeouts, bounded backoff, and anti-OOM caps", "warm")),
    band("Part II milestone complete (19.7)",
         box("Project B complete: kvstore server", "Shared mini-Redis protocol driving BlockingServer and single-threaded MioServer", "green")),
])


# Chapter 19: Socket types and address families (19.1)
D["b29e1d23-51c2"] = """<h1>Rust socket types mapped to OS address families and kernel transport layers</h1>
<svg viewBox="0 0 628 294" width="628" height="294">""" + marker("sk19") + "".join([
    line_of(2, 14, "Three core socket abstractions in std::net and std::os::unix::net", 12, "ink", 650),

    # Three top cards
    '<rect x="2" y="28" width="198" height="120" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(101, 48, "TcpListener / TcpStream", 11.4, "ink", 650, CODE),
    cline(101, 66, "AF_INET / AF_INET6", 10.2, "muted", 400, CODE),
    cline(101, 82, "SOCK_STREAM (TCP)", 10.2, "ink", 600, CODE),
    cline(101, 104, "Ordered, reliable byte stream", 10.3, "ink", 400),
    cline(101, 120, "127.0.0.1:0 · [::1]:6379", 10, "muted", 400, CODE),
    cline(101, 138, "Portable (macOS/Linux/Win)", 9.8, "muted", 400),

    '<rect x="215" y="28" width="198" height="120" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(314, 48, "UdpSocket", 11.4, "ink", 650, CODE),
    cline(314, 66, "AF_INET / AF_INET6", 10.2, "muted", 400, CODE),
    cline(314, 82, "SOCK_DGRAM (UDP)", 10.2, "ink", 600, CODE),
    cline(314, 104, "Discrete datagrams, best-effort", 10.3, "ink", 400),
    cline(314, 120, "No handshake · ~1,200 B MTU", 10, "muted", 400, CODE),
    cline(314, 138, "Portable (macOS/Linux/Win)", 9.8, "muted", 400),

    '<rect x="428" y="28" width="198" height="120" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(527, 48, "UnixListener / UnixStream", 11.2, "ink", 650, CODE),
    cline(527, 66, "AF_UNIX (local IPC)", 10.2, "muted", 400, CODE),
    cline(527, 82, "SOCK_STREAM / DGRAM", 10.2, "ink", 600, CODE),
    cline(527, 104, "Filesystem path, skips TCP/IP", 10.3, "ink", 400),
    cline(527, 120, "/tmp/kvstore.sock", 10, "muted", 400, CODE),
    cline(527, 138, "Unix only (fs permissions!)", 9.8, "muted", 400),

    # Arrows down to kernel
    '<path d="M101 148 V174" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#sk19)"/>',
    '<path d="M314 148 V174" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#sk19)"/>',
    '<path d="M527 148 V174" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#sk19)"/>',

    # Kernel bar
    '<rect x="2" y="180" width="411" height="44" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4"/>',
    cline(207, 199, "Kernel TCP/IP Network Stack (IPv4 / IPv6 routing, NIC or loopback)", 11, "ink", 650),
    cline(207, 215, "Bind 127.0.0.1 for local-only services · 0.0.0.0 / :: exposes every interface", 10, "muted"),

    '<rect x="428" y="180" width="198" height="44" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    cline(527, 199, "Kernel Memory Buffers", 11, "ink", 650),
    cline(527, 215, "Zero IP headers or ports", 10, "muted"),

    # Ephemeral port tip
    '<rect x="2" y="238" width="624" height="46" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.2"/>',
    line_of(12, 257, "Test tip: bind(\"127.0.0.1:0\") asks the OS for an unused ephemeral port; read it via local_addr().", 11, "ink", 650),
    line_of(12, 274, "Parallel tests never collide on hardcoded ports like :6379, and loopback stays unreachable from LAN.", 10.4, "muted"),
]) + "</svg>"


# Chapter 19: TCP connection lifecycle (19.2)
D["c39d2e34-62d3"] = """<h1>TCP lifecycle: three-way handshake, full-duplex stream, half-close, and TIME_WAIT</h1>
<svg viewBox="0 0 628 320" width="628" height="320">""" + marker("tc19") + "".join([
    # Lifelines
    word(24, 6, 150, 42, "Client (TcpStream)", "connect()", "blue"),
    word(454, 6, 150, 42, "Server (TcpListener)", "bind() + accept()", "green"),
    '<path d="M99 48 V292" stroke="var(--blue-border)" stroke-width="1.6" stroke-dasharray="4 3"/>',
    '<path d="M529 48 V292" stroke="var(--green-border)" stroke-width="1.6" stroke-dasharray="4 3"/>',

    # Phase 1: Handshake
    line_of(2, 68, "1. Handshake", 10.6, "ink", 650),
    '<path d="M106 70 L522 84" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#tc19)"/>',
    cline(314, 70, "SYN (seq = x)", 10.5, "ink", 650, CODE),
    '<path d="M522 98 L106 112" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#tc19)"/>',
    cline(314, 98, "SYN-ACK (seq = y, ack = x+1)", 10.5, "ink", 650, CODE),
    '<path d="M106 124 L522 136" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#tc19)"/>',
    cline(314, 124, "ACK (ack = y+1) -> ESTABLISHED", 10.5, "ink", 650, CODE),

    # Phase 2: Data transfer
    '<rect x="122" y="148" width="384" height="44" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.4"/>',
    cline(314, 167, "2. Full-duplex byte stream (read / write concurrently)", 11.2, "ink", 650),
    cline(314, 183, "set_nodelay(true) disables Nagle to avoid 40-200 ms delayed-ACK stalls", 10.1, "muted"),

    # Phase 3: Graceful half-close & teardown
    line_of(2, 214, "3. Half-close", 10.6, "ink", 650),
    '<path d="M106 216 L522 228" fill="none" stroke="var(--warm-border)" stroke-width="1.6" marker-end="url(#tc19)"/>',
    cline(314, 214, "shutdown(Shutdown::Write) -> FIN (server read() sees Ok(0))", 10.2, "ink", 650, CODE),

    '<path d="M522 246 L106 258" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#tc19)"/>',
    cline(314, 244, "Server finishes final reply + drops stream -> FIN + ACK", 10.2, "ink", 600),

    '<path d="M106 274 L522 286" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#tc19)"/>',
    cline(314, 274, "Final ACK -> active closer enters TIME_WAIT (2x MSL)", 10.2, "muted"),

    line_of(2, 310, "Rust's TcpListener::bind sets SO_REUSEADDR on Unix so servers can restart cleanly while old sockets linger in TIME_WAIT.", 10.1, "muted"),
]) + "</svg>"


# Chapter 19: TCP is a byte stream, not a message stream (19.2)
D["d49c3f45-73e4"] = """<h1>TCP is a byte stream: one write() does not guarantee one matching read()</h1>
<svg viewBox="0 0 628 276" width="628" height="276">""" + marker("bs19") + "".join([
    line_of(2, 14, "Sender calls write_all() twice — kernel TCP segments may merge OR split bytes arbitrarily!", 11.8, "ink", 650),

    # Sender writes
    line_of(2, 44, "Sender:", 11.2, "ink", 650),
    '<rect x="74" y="28" width="248" height="32" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.4"/>',
    cline(198, 48, "write #1: \"PING\\r\\n\"", 11, "ink", 650, CODE),
    '<rect x="332" y="28" width="294" height="32" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    cline(479, 48, "write #2: \"GET host\\r\\n\"", 11, "ink", 650, CODE),

    '<path d="M314 64 V86" fill="none" stroke="var(--arrow)" stroke-width="1.6" marker-end="url(#bs19)"/>',
    line_of(326, 80, "TCP segments + OS receive buffer (no message boundaries!)", 10.4, "muted"),

    # Case A: Coalesced
    line_of(2, 114, "Case A (coalesced):", 11, "ink", 650),
    '<rect x="148" y="96" width="478" height="34" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(387, 117, "Single read() returns ALL 16 bytes: \"PING\\r\\nGET host\\r\\n\"", 10.8, "ink", 650, CODE),

    # Case B: Split mid-message
    line_of(2, 162, "Case B (split):", 11, "ink", 650),
    '<rect x="148" y="144" width="144" height="34" rx="3" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(220, 165, "read #1: \"PIN\"", 10.6, "ink", 650, CODE),
    '<rect x="302" y="144" width="194" height="34" rx="3" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(399, 165, "read #2: \"G\\r\\nGET ho\"", 10.6, "ink", 650, CODE),
    '<rect x="506" y="144" width="120" height="34" rx="3" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(566, 165, "read #3: \"st\\r\\n\"", 10.6, "ink", 650, CODE),

    # Takeaway box
    '<rect x="2" y="198" width="624" height="68" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.3"/>',
    line_of(12, 218, "Rule: ALWAYS frame TCP messages explicitly (delimiter like \\r\\n or a length prefix) and loop!", 11.4, "ink", 650),
    line_of(12, 237, "Never assume read() returns a complete request or only one request — accumulate bytes into a", 10.8),
    line_of(12, 254, "per-connection buffer and keep decoding while complete frames remain (19.5).", 10.8, "muted"),
]) + "</svg>"


# Chapter 19: TCP vs UDP side by side (19.3)
D["e59b4056-84f5"] = """<h1>TCP byte streams vs UDP datagrams: reliability vs message boundaries and latency</h1>
<svg viewBox="0 0 628 282" width="628" height="282">""" + "".join([
    # Left panel: TCP
    '<rect x="2" y="8" width="304" height="264" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.6"/>',
    cline(154, 30, "TCP (TcpStream)", 12.5, "ink", 700),
    cline(154, 48, "Connection-oriented byte stream", 10.5, "muted"),
    '<path d="M18 58 H290" stroke="var(--blue-border)" stroke-width="1" stroke-dasharray="3 3"/>',
    line_of(16, 80, "• 3-way handshake before data flows", 10.8, "ink", 600),
    line_of(16, 102, "• No message boundaries (must frame!)", 10.8),
    line_of(16, 124, "• Guaranteed in-order delivery", 10.8),
    line_of(16, 146, "• Automatic retransmission &amp; flow control", 10.8),
    line_of(16, 168, "• Head-of-line blocking on packet loss", 10.8),
    '<rect x="16" y="186" width="276" height="72" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(26, 206, "Best for:", 10.8, "ink", 650),
    line_of(26, 224, "Databases (kvstore), HTTP/1.1 &amp; 2, RPC,", 10.4),
    line_of(26, 242, "SSH, file transfer — exact bytes matter.", 10.4, "muted"),

    # Right panel: UDP
    '<rect x="322" y="8" width="304" height="264" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(474, 30, "UDP (UdpSocket)", 12.5, "ink", 700),
    cline(474, 48, "Connectionless datagrams", 10.5, "muted"),
    '<path d="M338 58 H610" stroke="var(--acc-border)" stroke-width="1" stroke-dasharray="3 3"/>',
    line_of(336, 80, "• Zero handshake — send immediately", 10.8, "ink", 600),
    line_of(336, 102, "• 1 send_to() = 1 recv_from() datagram", 10.8),
    line_of(336, 124, "• May drop, duplicate, or reorder", 10.8),
    line_of(336, 146, "• Undersized recv buffer truncates packet", 10.8),
    line_of(336, 168, "• connect() sets peer filter (no packets)", 10.8),
    '<rect x="336" y="186" width="276" height="72" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(346, 206, "Best for:", 10.8, "ink", 650),
    line_of(346, 224, "DNS, metrics/StatsD, voice/video, games,", 10.4),
    line_of(346, 242, "QUIC/HTTP3 (builds custom reliability).", 10.4, "muted"),
]) + "</svg>"


# Chapter 19: Blocking thread-per-connection vs single-threaded mio (19.4)
D["f69a5167-9506"] = """<h1>Before vs after: thread-per-connection blocking I/O vs single-threaded mio polling</h1>
<svg viewBox="0 0 628 302" width="628" height="302">""" + marker("bm19") + "".join([
    # Left: Blocking thread-per-connection
    line_of(2, 16, "Before: Blocking thread-per-connection", 12, "ink", 650),
    '<rect x="2" y="26" width="296" height="264" rx="4" fill="none" stroke="var(--warm-border)" stroke-width="1.5" stroke-dasharray="4 3"/>',

    word(14, 40, 120, 44, "Client 1", "idle socket", "grey"),
    word(164, 40, 122, 44, "OS Thread #1", "2 MiB stack", "warm"),
    '<path d="M134 62 H160" fill="none" stroke="var(--warm-border)" stroke-width="1.5" marker-end="url(#bm19)"/>',

    word(14, 96, 120, 44, "Client 2", "idle socket", "grey"),
    word(164, 96, 122, 44, "OS Thread #2", "2 MiB stack", "warm"),
    '<path d="M134 118 H160" fill="none" stroke="var(--warm-border)" stroke-width="1.5" marker-end="url(#bm19)"/>',

    word(14, 152, 120, 44, "Client 10,000", "idle socket", "grey"),
    word(164, 152, 122, 44, "OS Thread #10k", "2 MiB stack", "warm"),
    '<path d="M134 174 H160" fill="none" stroke="var(--warm-border)" stroke-width="1.5" marker-end="url(#bm19)"/>',

    line_of(14, 222, "Simple sequential code, easy to debug.", 10.6, "ink", 600),
    line_of(14, 240, "10k idle clients = ~20 GiB virtual stacks +", 10.4, "muted"),
    line_of(14, 256, "heavy kernel context-switching overhead.", 10.4, "muted"),
    line_of(14, 276, "Great up to ~hundreds of clients.", 10.4, "ink", 600),

    # Right: Nonblocking mio event loop
    line_of(330, 16, "After: Nonblocking mio::Poll event loop", 12, "ink", 650),
    '<rect x="330" y="26" width="296" height="264" rx="4" fill="none" stroke="var(--green-border)" stroke-width="1.6"/>',

    word(342, 40, 108, 38, "Client 1", "Token(2)", "blue"),
    word(342, 88, 108, 38, "Client 2", "Token(3)", "blue"),
    word(342, 136, 108, 38, "Client 10,000", "Token(10001)", "blue"),

    '<path d="M450 59 L492 102" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#bm19)"/>',
    '<path d="M450 107 H492" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#bm19)"/>',
    '<path d="M450 155 L492 114" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#bm19)"/>',

    '<rect x="498" y="54" width="118" height="106" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(557, 78, "1 OS Thread", 11.4, "ink", 700),
    cline(557, 98, "mio::Poll", 11.2, "ink", 650, CODE),
    cline(557, 118, "kqueue / epoll", 10, "muted"),
    cline(557, 134, "/ Windows AFD", 10, "muted"),
    cline(557, 150, "ConnState map", 9.8, "ink", 600),

    line_of(342, 200, "Per-connection cost: a few KB in HashMap.", 10.6, "ink", 600),
    line_of(342, 218, "1 thread multiplexes thousands of sockets", 10.4, "muted"),
    line_of(342, 234, "with zero lock contention on KvEngine!", 10.4, "muted"),
    line_of(342, 256, "Trade-off: explicit per-socket state machines", 10.4, "ink", 600),
    line_of(342, 274, "(foundation of Tokio async in Chapter 23).", 10.2, "muted"),
]) + "</svg>"


# Chapter 19: mio::Poll edge-triggered readiness loop (19.4)
D["07996278-a617"] = """<h1>The mio::Poll event loop: wake on OS readiness, dispatch by Token, drain until WouldBlock</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + marker("mp19") + "".join([
    line_of(2, 14, "One readiness cycle in MioServer::run() (src/mio_server.rs)", 12, "ink", 650),

    # Top row: Poll -> Events -> Match Token
    word2(2, 32, 186, 62, "1. poll.poll(&amp;mut events)", "sleeps in kqueue / epoll / AFD", "0% CPU while idle", "blue"),
    '<path d="M188 63 H216" fill="none" stroke="var(--arrow)" stroke-width="1.6" marker-end="url(#mp19)"/>',
    word2(220, 32, 188, 62, "2. for ev in events.iter()", "inspect ev.token()", "is_readable / is_writable", "acc"),
    '<path d="M408 63 H436" fill="none" stroke="var(--arrow)" stroke-width="1.6" marker-end="url(#mp19)"/>',
    word2(440, 32, 186, 62, "3. Dispatch by Token", "0=Listener · 1=Waker", "2..N=Client ConnState", "green"),

    # Three branch cards below
    '<path d="M533 94 V116" fill="none" stroke="var(--arrow)" stroke-width="1.5"/>',
    '<path d="M101 116 H533" fill="none" stroke="var(--arrow)" stroke-width="1.5"/>',
    '<path d="M101 116 V132" fill="none" stroke="var(--blue-border)" stroke-width="1.5" marker-end="url(#mp19)"/>',
    '<path d="M314 116 V132" fill="none" stroke="var(--acc-border)" stroke-width="1.5" marker-end="url(#mp19)"/>',
    '<path d="M533 116 V132" fill="none" stroke="var(--warm-border)" stroke-width="1.5" marker-end="url(#mp19)"/>',

    '<rect x="2" y="136" width="198" height="84" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.4"/>',
    cline(101, 155, "Token(0): Listener", 11.2, "ink", 650),
    line_of(12, 174, "loop { listener.accept() }", 10.2, "ink", 600, CODE),
    line_of(12, 192, "register each client Token", 10.2, "muted"),
    line_of(12, 209, "break on WouldBlock!", 10.2, "ink", 650),

    '<rect x="215" y="136" width="198" height="84" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.4"/>',
    cline(314, 155, "Token(n): Client", 11.2, "ink", 650),
    line_of(225, 174, "drain read() -> read_buf", 10.2, "ink", 600, CODE),
    line_of(225, 192, "decode + execute + write()", 10.2, "muted"),
    line_of(225, 209, "toggle WRITABLE if queued", 10.2, "ink", 650),

    '<rect x="428" y="136" width="198" height="84" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.4"/>',
    cline(527, 155, "Token(1): Waker", 11.2, "ink", 650),
    line_of(438, 174, "waker.wake() from ctrl-c", 10.2, "ink", 600, CODE),
    line_of(438, 192, "breaks 'event_loop cleanly", 10.2, "muted"),
    line_of(438, 209, "flushes &amp; syncs KvEngine!", 10.2, "ink", 650),

    # Golden rules footer
    '<rect x="2" y="236" width="624" height="50" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(12, 255, "Two golden rules of mio (edge-triggered readiness):", 11, "ink", 650),
    line_of(12, 273, "1. Always handle spurious WouldBlock cleanly.   2. Always drain accept/read/write until WouldBlock.", 10.5, "muted"),
]) + "</svg>"


# Chapter 19: Sans-I/O protocol architecture (19.5)
D["18987389-b728"] = """<h1>Sans-I/O protocol design: one pure codec drives tests, blocking TCP, mio, and async</h1>
<svg viewBox="0 0 628 266" width="628" height="266">""" + marker("si19") + "".join([
    line_of(2, 14, "Keep socket I/O completely out of your parser — test every framing edge case in microseconds", 11.8, "ink", 650),

    # Left: 4 transports
    word(2, 34, 184, 44, "Unit tests (1-byte trickle)", "zero sockets, 0.00s", "grey"),
    word(2, 88, 184, 44, "BlockingServer (19.7)", "std::net::TcpStream", "blue"),
    word(2, 142, 184, 44, "MioServer (19.7)", "mio::net::TcpStream", "acc"),
    word(2, 196, 184, 44, "Async Tokio (Ch 23)", "tokio::net::TcpStream", "warm"),

    '<path d="M186 56 L246 122" fill="none" stroke="var(--grey-border)" stroke-width="1.5" marker-end="url(#si19)"/>',
    '<path d="M186 110 L246 132" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#si19)"/>',
    '<path d="M186 164 L246 144" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#si19)"/>',
    '<path d="M186 218 L246 156" fill="none" stroke="var(--warm-border)" stroke-width="1.5" stroke-dasharray="4 3" marker-end="url(#si19)"/>',

    # Center: Pure Sans-I/O Protocol
    '<rect x="252" y="64" width="176" height="148" rx="6" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="2"/>',
    cline(340, 88, "src/protocol.rs", 12, "ink", 700, CODE),
    cline(340, 106, "Pure Sans-I/O Codec", 10.6, "muted"),
    '<path d="M268 118 H412" stroke="var(--green-border)" stroke-width="1" stroke-dasharray="3 3"/>',
    cline(340, 138, "try_decode_command(&amp;mut buf)", 10, "ink", 650, CODE),
    cline(340, 158, "encode_response(&amp;resp)", 10, "ink", 650, CODE),
    cline(340, 178, "execute_command(&amp;mut eng)", 10, "ink", 650, CODE),
    cline(340, 198, "Zero sockets · Zero unsafe", 9.8, "ink", 600),

    # Right: KvEngine
    '<path d="M428 138 H468" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#si19)"/>',
    '<rect x="474" y="84" width="152" height="108" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.6"/>',
    cline(550, 110, "KvEngine", 12.2, "ink", 700, CODE),
    cline(550, 130, "put · get · delete", 10.4, "ink", 600, CODE),
    cline(550, 148, "compact · CRC32", 10.4, "ink", 600, CODE),
    cline(550, 168, "WAL + data.log", 10, "muted"),
]) + "</svg>"


# Chapter 19: Incremental TCP frame accumulation (19.5)
D["2997849a-c839"] = """<h1>Incremental decoding: assembling three partial TCP reads into two complete commands</h1>
<svg viewBox="0 0 628 308" width="628" height="308">""" + marker("ia19") + "".join([
    line_of(2, 14, "How ConnState.read_buf + try_decode_command() handles arbitrary TCP fragmentation", 11.8, "ink", 650),

    # Step 1
    line_of(2, 54, "Read #1 (9 B):", 11, "ink", 650),
    '<rect x="108" y="34" width="176" height="34" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.4"/>',
    cline(196, 55, "\"SET slow \"", 10.6, "ink", 650, CODE),
    '<path d="M292 51 H324" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ia19)"/>',
    word(330, 30, 296, 42, "Ok(None) — incomplete header", "keep 9 bytes in read_buf, wait for next event", "grey"),

    # Step 2
    line_of(2, 114, "Read #2 (10 B):", 11, "ink", 650),
    '<rect x="108" y="94" width="176" height="34" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.4"/>',
    cline(196, 115, "\"SET slow 5\\r\\nhe\"", 10.4, "ink", 650, CODE),
    '<path d="M292 111 H324" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#ia19)"/>',
    word(330, 90, 296, 42, "Ok(None) — need 5 B + \\r\\n", "only 2 value bytes arrived; wait cleanly", "grey"),

    # Step 3
    line_of(2, 174, "Read #3 (11 B):", 11, "ink", 650),
    '<rect x="108" y="154" width="194" height="34" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(205, 175, "\"...llo\\r\\nPING\\r\\n\"", 10.4, "ink", 650, CODE),
    '<path d="M308 171 H324" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#ia19)"/>',
    word(330, 150, 296, 42, "Loop yields TWO commands!", "1. Set(slow, hello)   2. Ping", "green"),

    # Drain result
    '<rect x="2" y="212" width="624" height="84" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.4"/>',
    line_of(12, 234, "Critical loop rule: ALWAYS call try_decode_command(&amp;mut read_buf) in a while/loop!", 11.4, "ink", 650),
    line_of(12, 254, "Read #3 delivered the tail of SET AND a pipelined PING in one syscall. If you decoded only", 10.8),
    line_of(12, 274, "one command per read(), PING would sit stranded in read_buf forever waiting for new bytes!", 10.8, "ink", 600),
]) + "</svg>"


# Chapter 19: Socket io::ErrorKind decision chart (19.6)
D["3a9695ab-d94a"] = """<h1>Classifying socket io::ErrorKind values: retry, wait, backoff, or close cleanly</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + "".join([
    line_of(2, 14, "Four operational buckets for every socket I/O error in Rust (ch19/errors.rs)", 12, "ink", 650),

    '<rect x="2" y="28" width="624" height="54" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(14, 49, "1. RetryNow", 11.6, "ink", 700),
    line_of(188, 49, "ErrorKind::Interrupted (EINTR from Unix signal)", 11, "ink", 600, CODE),
    line_of(14, 69, "Action: immediately continue the syscall loop — the socket is completely healthy.", 10.4, "muted"),

    '<rect x="2" y="90" width="624" height="54" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 111, "2. WaitForReadiness", 11.6, "ink", 700),
    line_of(188, 111, "ErrorKind::WouldBlock (EAGAIN / EWOULDBLOCK)", 11, "ink", 600, CODE),
    line_of(14, 131, "Action: stop draining this socket and return to Poll::poll() — normal nonblocking completion!", 10.4, "muted"),

    '<rect x="2" y="152" width="624" height="54" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(14, 173, "3. RetryWithBackoff", 11.6, "ink", 700),
    line_of(188, 173, "TimedOut · ConnectionRefused · ConnectionAborted", 11, "ink", 600, CODE),
    line_of(14, 193, "Action: client retries idempotent ops with bounded exponential backoff (base * 2^n, capped).", 10.4, "muted"),

    '<rect x="2" y="214" width="624" height="60" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(14, 235, "4. CloseConnection", 11.6, "ink", 700),
    line_of(188, 235, "BrokenPipe · ConnectionReset · UnexpectedEof · InvalidData", 10.6, "ink", 600, CODE),
    line_of(14, 255, "Action: deregister from Poll, drop the TcpStream, and keep serving every other peer — never panic!", 10.4, "muted"),
]) + "</svg>"


# Chapter 19: Defensive per-connection limits & fault isolation (19.6)
D["4b95a6bc-ea5b"] = """<h1>Per-connection defenses: timeouts, buffer caps, and isolating hostile peers</h1>
<svg viewBox="0 0 628 266" width="628" height="266">""" + marker("df19") + "".join([
    line_of(2, 14, "One malicious or stalled client must never crash or starve healthy connections", 12, "ink", 650),

    # Hostile client path
    word2(2, 34, 184, 58, "Hostile client", "sends SET bomb 99999999", "(99 MiB length bomb)", "warm"),
    '<path d="M186 63 H216" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#df19)"/>',
    word2(220, 34, 192, 58, "MAX_COMMAND_BUF check", "64 KiB hard ceiling", "checked BEFORE buffering", "acc"),
    '<path d="M412 63 H442" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#df19)"/>',
    word2(446, 34, 180, 58, "-ERR + deregister", "connection closed cleanly", "0 bytes wasted on body", "acc"),

    '<path d="M2 110 H626" stroke="var(--divider)" stroke-width="1"/>',

    # Healthy client path
    word2(2, 126, 184, 58, "Healthy client", "sends PING / SET / GET", "normal traffic", "blue"),
    '<path d="M186 155 H216" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#df19)"/>',
    word2(220, 126, 192, 58, "MioServer event loop", "unaffected Token(n)", "continues at full speed", "green"),
    '<path d="M412 155 H442" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#df19)"/>',
    word2(446, 126, 180, 58, "+PONG / +OK / $len", "served with 0 disruption", "verified by unit test!", "green"),

    # Three guardrails summary
    '<rect x="2" y="202" width="624" height="54" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(12, 222, "Three mandatory production guardrails on every public TCP listener:", 11, "ink", 650),
    line_of(12, 241, "1. Read/write timeouts (slowloris)   2. Max per-socket buffer cap (OOM)   3. Graceful Waker shutdown", 10.4, "muted"),
]) + "</svg>"


# Chapter 19: Mini-Redis protocol sequence (19.7)
D["5c94b7cd-fb6c"] = """<h1>Project B mini-Redis protocol sequence: SET, GET, and COMPACT over TCP</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + marker("mr19") + "".join([
    word(8, 6, 152, 42, "KvClient", "TCP client", "blue"),
    word(238, 6, 152, 42, "Server + protocol.rs", "Blocking or Mio", "acc"),
    word(468, 6, 152, 42, "KvEngine", "WAL + data.log", "green"),

    '<path d="M84 48 V306" stroke="var(--blue-border)" stroke-width="1.5" stroke-dasharray="4 3"/>',
    '<path d="M314 48 V306" stroke="var(--acc-border)" stroke-width="1.5" stroke-dasharray="4 3"/>',
    '<path d="M544 48 V306" stroke="var(--green-border)" stroke-width="1.5" stroke-dasharray="4 3"/>',

    # SET
    '<path d="M90 74 H306" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#mr19)"/>',
    cline(198, 68, "SET host 5\\r\\nalpha\\r\\n", 10, "ink", 650, CODE),
    '<path d="M320 86 H536" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#mr19)"/>',
    cline(428, 80, "put(host, alpha) -> WAL sync", 9.8, "ink", 600, CODE),
    '<path d="M536 106 H320" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#mr19)"/>',
    cline(428, 100, "Ok(offset) + CRC32", 9.8, "muted", 400, CODE),
    '<path d="M306 118 H90" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#mr19)"/>',
    cline(198, 112, "+OK\\r\\n", 10.2, "ink", 700, CODE),

    # GET
    '<path d="M90 156 H306" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#mr19)"/>',
    cline(198, 150, "GET host\\r\\n", 10, "ink", 650, CODE),
    '<path d="M320 168 H536" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#mr19)"/>',
    cline(428, 162, "get(host) -> seek + CRC32", 9.8, "ink", 600, CODE),
    '<path d="M536 188 H320" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#mr19)"/>',
    cline(428, 182, "Ok(Some(b\"alpha\"))", 9.8, "muted", 400, CODE),
    '<path d="M306 200 H90" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#mr19)"/>',
    cline(198, 194, "$5\\r\\nalpha\\r\\n", 10.2, "ink", 700, CODE),

    # COMPACT
    '<path d="M90 238 H306" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#mr19)"/>',
    cline(198, 232, "COMPACT\\r\\n", 10, "ink", 650, CODE),
    '<path d="M320 250 H536" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#mr19)"/>',
    cline(428, 244, "compact() -> atomic rename", 9.8, "ink", 600, CODE),
    '<path d="M536 270 H320" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#mr19)"/>',
    cline(428, 264, "CompactionReport", 9.8, "muted", 400, CODE),
    '<path d="M306 282 H90" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#mr19)"/>',
    cline(198, 276, "+1 98 33\\r\\n", 10.2, "ink", 700, CODE),
]) + "</svg>"


# Chapter 19: Project B's two server architectures sharing protocol + KvEngine (19.7)
D["6d93c8de-0c7d"] = """<h1>Project B's two TCP servers share one sans-I/O protocol and one KvEngine</h1>
<svg viewBox="0 0 628 272" width="628" height="272">""" + marker("sv19") + "".join([
    # Left server: BlockingServer
    '<rect x="2" y="10" width="298" height="108" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.6"/>',
    cline(151, 32, "BlockingServer (src/server.rs)", 11.4, "ink", 700, CODE),
    line_of(14, 54, "• std::net::TcpListener + TcpStream", 10.4),
    line_of(14, 72, "• Sequential connections (serve_one / until)", 10.4),
    line_of(14, 90, "• ShutdownSignal cooperative exit", 10.4),
    line_of(14, 108, "• Companion KvClient for tests &amp; CLIs", 10.4, "muted"),

    # Right server: MioServer
    '<rect x="328" y="10" width="298" height="108" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(477, 32, "MioServer (src/mio_server.rs)", 11.4, "ink", 700, CODE),
    line_of(340, 54, "• mio::Poll + mio::net::TcpListener", 10.4),
    line_of(340, 72, "• Many interleaved clients on 1 thread", 10.4),
    line_of(340, 90, "• Drains accept/read/write to WouldBlock", 10.4),
    line_of(340, 108, "• mio::Waker clean shutdown + OOM isolation", 10.4, "muted"),

    # Arrows down to shared protocol
    '<path d="M151 118 L244 152" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#sv19)"/>',
    '<path d="M477 118 L384 152" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#sv19)"/>',

    # Shared protocol layer
    '<rect x="24" y="156" width="580" height="42" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(314, 174, "src/protocol.rs — Shared Sans-I/O Mini-Redis Codec (#![forbid(unsafe_code)])", 11.2, "ink", 650),
    cline(314, 190, "try_decode_command · encode_response · execute_command · MAX_COMMAND_BUF = 64 KiB", 9.8, "muted", 400, CODE),

    '<path d="M314 198 V218" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#sv19)"/>',

    # Shared engine layer
    '<rect x="24" y="222" width="580" height="42" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    cline(314, 240, "KvEngine (Ch 12–18): WAL + Checksummed Records + BufferView + MappedLog + Compaction", 10.6, "ink", 650),
    cline(314, 256, "Every single storage guarantee works identically over TCP!", 10, "muted"),
]) + "</svg>"


# Chapter 19: Project B COMPLETE — End of Part II! (19.7)
D["7e92d9ef-1d8e"] = (
    "<h1>Project B complete after Chapter 19: kvstore full embedded engine + TCP servers (End of Part II)</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Tests</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">The code they check</div></div>'
    + checks(
        box("Ch 12–18 storage core tests (28 unit + 6 doc)", "Record layout, BufferView, ReadBuffer, guards, sync, WAL, mmap, CRC32 &amp; KvEngine", "blue"),
        box("10 storage modules (record · view · ... · engine)", "Complete durable, checksummed, self-recovering, compacting key-value engine", "blue"),
    )
    + '<div style="height:6px"></div>'
    + checks(
        box("Sans-I/O protocol tests", "1-byte trickled binary SET, pipelined commands &amp; 99 MiB length-bomb rejection", "acc"),
        box("src/protocol.rs", "<b>Command</b>, <b>Response</b>, <b>try_decode_command</b> &amp; <b>execute_command</b> (<span class=\"mono\">#![forbid(unsafe_code)]</span>)", "acc"),
    )
    + '<div style="height:6px"></div>'
    + checks(
        box("Blocking &amp; mio TCP server tests", "Full CRUD+COMPACT via KvClient, interleaved trickled clients &amp; peer OOM isolation", "acc"),
        box("src/server.rs · src/mio_server.rs", "<b>BlockingServer</b>, <b>KvClient</b> &amp; single-threaded nonblocking <b>MioServer</b> (<span class=\"mono\">mio</span> 1.2.6)", "acc"),
    )
    + '<div class="row" style="margin:5px 0"><div style="flex:1"></div><div class="arrow" style="visibility:hidden">→</div><div class="c arrow" style="flex:1">↑ re-exports</div></div>'
    + checks(
        '<div class="box" style="flex:1;visibility:hidden"></div>',
        box("src/lib.rs — Project B Milestone Complete!", "13 modules, 33 unit tests &amp; 6 doc tests — ready for Project D (Ch 24) &amp; Project F MCP (Ch 33)", "green"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="s" style="margin-top:12px">Orange marks what Chapter 19 added. Blue is the Ch 12–18 storage engine core. Green marks Project B complete at the end of Part II!</div>'
)
