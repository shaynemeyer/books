"""Part I diagrams (Chapters 1 to 11), keyed by figure id."""

D = {}

DOWN = '<div class="c arrow" style="margin:5px 0">↓</div>'


def box(title, body, cls=""):
    return f'<div class="box {cls}" style="flex:1"><span class="b">{title}</span><br><span class="s">{body}</span></div>'


def band(label, *boxes):
    return f'<div class="lbl" style="margin-bottom:5px">{label}</div><div class="row">{"".join(boxes)}</div>'


# Chapter 1: concept map
D["5b1e7c94-a2d6"] = "<h1>Chapter 1 at a glance: why Rust for systems programming</h1>" + DOWN.join([
    band("What systems programming demands",
         box("Control", "Over memory, data layout and the operating system", "blue"),
         box("Performance", "Fast, predictable and light on resources", "blue"),
         box("Reliability", "No crashes, corruption or security holes", "blue")),
    band("From C to Rust",
         box("C delivers control and performance", "Reliability depends on the programmer getting every pointer right", "grey")),
    band("What Rust offers for each demand",
         box("Low-level access", "Raw pointers, layout control and C interop, with <b>unsafe</b> marking the risky parts", "acc"),
         box("Compiled, with no GC", "Native code, no collector pauses, and abstractions designed to cost nothing extra", "acc"),
         box("Compile-time checks", "Ownership and borrowing rule out use-after-free and data races in safe code", "acc")),
    band("Deciding when to use it",
         box("Rust is the right choice", "When the demands above matter more than a gentle learning curve", "green"),
         box("Rust is not", "When quick iteration or an existing ecosystem matters more", "warm")),
    band("How this book teaches it",
         box("Six connected projects", "From a text-analysis command to an MCP server that Claude can call", "grey")),
])


# Chapter 1: project map
def node(x, y, title, lines, color, h=74):
    text = "".join(
        f'<text x="{x + 75}" y="{y + 41 + 15 * i}" text-anchor="middle" font-size="11" fill="var(--svg-muted)">{line}</text>'
        for i, line in enumerate(lines))
    return (f'<rect x="{x}" y="{y}" width="150" height="{h}" rx="9" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
            f'<text x="{x + 75}" y="{y + 23}" text-anchor="middle" font-size="13" font-weight="650" fill="var(--svg-ink)">{title}</text>{text}')


def edge(path, lx, ly, label):
    w = len(label) * 5.6 + 8
    return (f'<path d="{path}" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#tip)"/>'
            f'<rect x="{lx - w / 2}" y="{ly - 8}" width="{w}" height="16" fill="var(--bg)"/>'
            f'<text x="{lx}" y="{ly + 4}" text-anchor="middle" font-size="11" fill="var(--svg-ink)">{label}</text>')


D["c83f06da-71be"] = """<h1>How the six projects connect</h1>
<svg viewBox="0 0 628 372" width="628" height="372">
<defs><marker id="tip" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0 L8 4 L0 8 Z" fill="var(--arrow)"/></marker></defs>
""" + "".join([
    edge("M150 41 L242 88", 196, 64, "TUI code"),
    edge("M150 158 L242 118", 196, 138, "archive sizes"),
    edge("M150 188 L242 228", 196, 208, "archive input"),
    edge("M150 297 L242 260", 196, 279, "data sink"),
    edge("M394 103 L476 160", 435, 131, "tools"),
    edge("M394 243 L476 194", 435, 219, "tools"),
    edge("M150 341 H553 V216", 350, 341, "tools"),
    edge("M553 138 V80", 553, 109, "MCP"),
    node(0, 4, "A: textkit", ["log and text analyzer", "Ch 2-11"], "blue"),
    node(0, 136, "E: archive", ["C library wrapper", "Ch 25-26"], "blue"),
    node(0, 282, "B: kvstore", ["key-value storage engine", "Ch 12-19"], "blue"),
    node(244, 66, "C: diskmap", ["macOS storage manager", "Ch 16-22"], "warm"),
    node(244, 206, "D: etl", ["streaming data pipeline", "Ch 21-24"], "warm"),
    node(478, 140, "F: MCP server", ["the capstone", "Ch 23-33"], "acc"),
    node(478, 4, "Claude", ["calls B, C and D", "through F"], "green"),
]) + """</svg>
<div class="s" style="margin-top:10px">Arrows run from the provider to the user. Blue projects are building blocks, gold ones are applications built with them, and the MCP server is the capstone.</div>"""


# Chapter 1: where systems software sits
def layer(title, body, cls, projects=""):
    tag = f'<div class="s" style="width:150px;flex:none;align-self:center;text-align:right">{projects}</div>'
    return f'<div class="row">{box(title, body, cls)}{tag}</div>'


D["1d90b5e2-4fc7"] = """<h1>Systems software is what other software runs on</h1>
<div class="row lbl" style="margin-bottom:6px"><div style="flex:1">Layer</div><div style="width:150px;text-align:right">Built in this book</div></div>
<div class="col" style="gap:8px">""" + "".join([
    layer("Applications", "What people use: editors, shops, games, business tools", "", "A: text analyzer<br>C: storage manager"),
    layer("Services and engines", "Databases, web servers, data pipelines, browsers", "acc", "B: storage engine<br>D: data pipeline<br>F: MCP server"),
    layer("Runtimes and libraries", "Language runtimes, C libraries, compression, cryptography", "acc", "E: C library wrapper"),
    layer("Operating system", "Kernel, drivers, file systems, network stack", "acc", "called from every project"),
    layer("Hardware", "CPU, memory, storage, devices", "grey"),
]) + """</div>
<div class="s" style="margin-top:10px">The highlighted layers are systems software: many programs depend on them, so their bugs and delays spread upward.</div>"""


# Chapter 1: the same bug in C and Rust
def lane(title, steps, outcome, cls):
    rows = "".join(
        f'<div class="box {c}" style="padding:7px 10px"><span class="mono">{code}</span><br><span class="s">{note}</span></div>'
        for code, note, c in steps)
    return f'<div class="col" style="flex:1;gap:7px"><div class="lbl">{title}</div>{rows}<div class="box {cls}" style="flex:1"><span class="b">{outcome[0]}</span><br><span class="s">{outcome[1]}</span></div></div>'


D["e27a4b18-90d3"] = "<h1>The same bug in C and in Rust</h1>" + '<div class="row" style="gap:16px">' + "".join([
    lane("C", [
        ("report = malloc(8)", "Memory is allocated", "grey"),
        ("view = report", "A second pointer to the same memory", "grey"),
        ("free(report)", "Memory is returned; view now dangles", "warm"),
        ('printf("%s", view)', "Reads memory that was already freed", "warm"),
    ], ("The compiler accepts it", "Built without a warning, then printed garbage and exited normally"), "warm"),
    lane("Rust", [
        ('report = String::from("disk ok")', "report owns the memory", "grey"),
        ("view = &amp;report", "view borrows from report", "grey"),
        ("drop(report)", "Error E0505: report is still borrowed", "acc"),
        ('println!("{view}")', "The later use that keeps the borrow alive", "grey"),
    ], ("The compiler rejects it", "There is no program to run until the order is fixed"), "acc"),
]) + "</div>"


# Chapter 1: what safe Rust does and doesn't guarantee
def bullets(title, items, cls):
    rows = "".join(f'<div style="margin-top:6px"><span class="b">{a}</span><br><span class="s">{b}</span></div>' for a, b in items)
    return f'<div class="box {cls}" style="flex:1"><div class="b" style="font-size:14px">{title}</div>{rows}</div>'


D["94c6f1a7-38be"] = "<h1>What safe Rust guarantees, and what it doesn't</h1>" + '<div class="row">' + "".join([
    bullets("Ruled out in safe code", [
        ("Dangling references", "Rejected at compile time"),
        ("Data races", "Rejected at compile time"),
        ("Out-of-bounds access", "Stopped by a panic at run time"),
    ], "green"),
    bullets("Still your job", [
        ("Deadlocks and race conditions", "Safe code can still get the timing wrong"),
        ("Memory leaks", "Wasteful, but not unsafe"),
        ("Integer overflow and logic errors", "Wrong answers, but not undefined behavior"),
    ], "warm"),
]) + """</div>
<div class="box acc" style="margin-top:10px"><span class="b">Inside an unsafe block</span><br><span class="s">Five extra operations become available, such as dereferencing a raw pointer. Keeping the guarantees on the left is then up to the programmer.</span></div>"""


# Chapter 1: timeline
EVENTS = [
    ("1969-1973", "C takes shape alongside Unix", "Ritchie calls 1972 the most creative year", "grey"),
    ("1979", "Work on C++ begins", "First commercial release in October 1985", "grey"),
    ("2006", "Rust begins", "Graydon Hoare's side project while at Mozilla", "acc"),
    ("2009", "Mozilla sponsors Rust", "Engineers are paid to work on it", "acc"),
    ("2013", "Garbage collector removed", "Ownership has made it unnecessary", "acc"),
    ("May 2015", "Rust 1.0", "The commitment to stability begins", "acc"),
    ("2021", "Rust Foundation set up", "Funded by major technology companies", "acc"),
    ("Feb 2025", "Rust 2024 edition", "Stable in Rust 1.85; used in this book", "acc"),
    ("Dec 2025", "Rust stays in Linux", "Kernel maintainers end the experiment", "acc"),
]


def event(i, when, title, body, cls):
    y, color = 40 * i, {"grey": "svg-stroke", "acc": "svg-acc"}[cls]
    return (f'<circle cx="112" cy="{y + 14}" r="6" fill="var(--{color})"/>'
            f'<text x="92" y="{y + 18}" text-anchor="end" font-size="12" font-weight="650" fill="var(--svg-ink)">{when}</text>'
            f'<text x="134" y="{y + 18}" font-size="13" font-weight="650" fill="var(--svg-ink)">{title}</text>'
            f'<text x="330" y="{y + 18}" font-size="12" fill="var(--svg-muted)">{body}</text>')


D["6f02d8c5-b17a"] = f"""<h1>From C to Rust</h1>
<svg viewBox="0 0 628 {40 * len(EVENTS) - 8}" width="628" height="{40 * len(EVENTS) - 8}">
<line x1="112" y1="14" x2="112" y2="{40 * len(EVENTS) - 26}" stroke="var(--divider)" stroke-width="3"/>
{"".join(event(i, *e) for i, e in enumerate(EVENTS))}</svg>
<div class="s" style="margin-top:8px">Spacing shows order, not elapsed time. Rust events are highlighted.</div>"""


# Chapter 1: choosing Rust
def question(q, why, answer, cls):
    return (f'<div class="row" style="align-items:center"><div class="box" style="flex:1.5"><span class="b">{q}</span><br><span class="s">{why}</span></div>'
            f'<div class="arrow c" style="width:44px">yes →</div><div class="box {cls}" style="flex:1"><span class="b">{answer}</span></div></div>')


NO = '<div class="arrow" style="margin:4px 0 4px 170px">no ↓</div>'
D["a8e351fc-0d64"] = "<h1>Is Rust the right choice? Four questions</h1>" + NO.join([
    question("Is it a short script or throwaway prototype?", "You'll change it more often than you run it", "Use a scripting language", "warm"),
    question("Does it depend on an ecosystem in another language?", "Or on a large codebase that already works", "Stay there; add Rust at the edges", "warm"),
    question("Would a garbage collector be a problem?", "Tight memory, strict latency, or embedding in other programs", "Rust is a strong fit", "green"),
    question("Is a crash or a security hole expensive?", "Untrusted input, shared data, long-running services", "Rust is a good fit", "green"),
]) + NO + box("Use what your team knows best", "Rust would work, but it may not repay the time spent learning it", "grey")
