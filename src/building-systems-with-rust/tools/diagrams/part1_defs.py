"""Part I diagrams (Chapters 1 to 11), keyed by figure id."""
from pathlib import Path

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
    edge("M150 41 L242 88", 196, 64, "TUI design"),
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


# Chapter 2: concept map
D["b94d20e7-61cf"] = "<h1>Chapter 2 at a glance: from source code to a tested program</h1>" + DOWN.join([
    band("Install the tools (2.1)",
         box("rustup", "Installs Rust, keeps it up to date and adds support for other targets", "blue")),
    band("Describe the project (2.3)",
         box("Cargo.toml", "The package's name, edition, minimum Rust version and dependencies", "grey"),
         box("src/ and tests/", "Library, program and test code, each in the place Cargo looks for it", "grey")),
    band("Cargo plans the build (2.4, 2.5)",
         box("Dependencies", "Picks a version of each one and records it in Cargo.lock", "acc"),
         box("Features and profiles", "Choose which code is included and how it is optimized", "acc"),
         box("Build scripts", "Run before the package that needs them is compiled", "acc")),
    band("rustc compiles each crate (2.2)",
         box("Check, then generate code", "Types and borrows are checked first, then LLVM turns the result into machine code", "acc")),
    band("What you get (2.6, 2.7)",
         box("A native program", "Runs on your machine:<br>cargo build", "green"),
         box("A cross-compiled one", "Runs on another target:<br>cargo build --target …", "green"),
         box("Test results", "Unit, integration and doc tests:<br>cargo test", "green")),
])


# Chapter 2: how rustup picks a toolchain
def rule(n, title, example):
    return (f'<div style="display:flex;gap:10px;align-items:center;padding:4px 0"><div class="step-badge">{n}</div>'
            f'<div style="flex:1"><span class="b">{title}</span></div><div class="mono">{example}</div></div>')


D["3e71a0d9-c45b"] = "<h1>How rustup picks a toolchain</h1>" + DOWN.join([
    band("You run a command",
         box("cargo test", "The shell finds <b>cargo</b> in ~/.cargo/bin. It is a proxy, not the real Cargo", "blue")),
    '<div class="lbl" style="margin-bottom:5px">The proxy uses the first of these that is set</div><div class="box acc">' + "".join([
        rule(1, "A toolchain named on the command line", "cargo +1.100.0 test"),
        rule(2, "An environment variable", "RUSTUP_TOOLCHAIN"),
        rule(3, "An override for this directory", "rustup override set"),
        rule(4, "A file in the project", "rust-toolchain.toml"),
        rule(5, "Your default", "rustup default"),
    ]) + '<div class="s" style="margin-top:4px">Rules 3 and 4 also search parent directories. The closest match wins.</div></div>',
    band("The real tool runs, from one of the installed toolchains",
         box("stable", "cargo, rustc, rust-std, clippy, rustfmt …", "green"),
         box("1.100.0", "A fixed version, with its own copy of each tool", "grey"),
         box("nightly", "Experimental features, with its own copy of each tool", "grey")),
])


# Chapter 2: the rustc pipeline
def stage(name, form, work, cls):
    return (f'<div class="box {cls}" style="display:flex;gap:14px;align-items:center">'
            f'<div style="width:172px;flex:none"><span class="b">{name}</span><br><span class="s">{form}</span></div>'
            f'<div style="font-size:12.5px">{work}</div></div>')


D["7c4d15be-82fa"] = "<h1>What rustc does to one crate</h1>" + DOWN.join([
    stage("Source code", "Text in .rs files", "Split into tokens and parsed. Macros are expanded and names are resolved", "blue"),
    stage("HIR", "Simplified Rust", "<b>Type checking.</b> Types are inferred, and each trait use is matched to an impl", "acc"),
    stage("MIR", "Simple steps and jumps", "<b>Borrow checking,</b> then the first optimizations", "acc"),
]) + """<div style="display:flex;align-items:center;gap:10px;margin:12px 0">
<div style="flex:1;border-top:2px dashed var(--acc-border)"></div>
<div class="lbl">cargo check stops about here. cargo build carries on</div>
<div style="flex:1;border-top:2px dashed var(--acc-border)"></div></div>""" + DOWN.join([
    stage("LLVM IR", "Typed, low-level code", "<b>LLVM optimizes it.</b> Generic code has been copied out for each type it's used with", "warm"),
    stage("Object files", "Machine code", "<b>For a program, the linker joins them</b> with the other crates it uses. A library is packed into an archive", "warm"),
    stage("Program or library", "Ready to use", "One crate in, one program or library out", "green"),
])


# Chapter 2: workspace, package and crates
def nest(label, note, body, cls):
    return (f'<div class="box {cls}" style="flex:1;padding:11px 13px 13px"><span class="b">{label}</span> '
            f'<span class="s">{note}</span><div style="margin-top:9px">{body}</div></div>')


D["9b2e60fa-17dc"] = "<h1>How the book's workspace fits together</h1>" + nest(
    "Workspace", "Cargo.toml lists the members and shared settings",
    '<div class="col">' + nest(
        "Package: project-a-textkit", "in crates/project-a-textkit, with its own Cargo.toml",
        '<div class="row">'
        + box("Library crate", '<span class="mono">src/lib.rs</span><br>Named textkit. All the real work goes here', "acc")
        + box("Binary crate", '<span class="mono">src/main.rs</span><br>Also named textkit. The command you run', "acc")
        + box("Test crate", '<span class="mono">tests/cli.rs</span><br>Added in 2.7. Runs the command', "green")
        + "</div>", "blue")
    + '<div class="row">'
    + box("Package: book-examples", "Short examples from the text, as one library crate", "blue")
    + box("Later projects", "One package each, added when the project starts", "blue")
    + "</div>"
    + '<div class="row">'
    + box("Cargo.lock", "One for the whole workspace. Commit it", "warm")
    + box("target/", "One shared build folder. Don't commit it", "warm")
    + "</div></div>", "grey")


# Chapter 2: from a requirement to a locked version
D["d85f3c21-6e0b"] = "<h1>How Cargo chooses a version</h1>" + DOWN.join([
    band("You write a range in Cargo.toml",
         box('<span class="mono">regex = "1.10"</span>', "Any 1.x version from 1.10.0 up, but never 2.0.0", "blue")),
    band("Cargo looks in Cargo.lock first",
         box("It has a version in range", "Use that one, even if a newer version exists. <b>Nothing changes</b>", "green"),
         box("It has none, or it no longer fits", "Pick a version, following the rules below", "acc")),
    band("Picking a version",
         box("1. In range", "It meets every package's requirements", "acc"),
         box("2. Supports your Rust", "Versions that work with your rust-version are preferred", "acc"),
         box("3. Newest", "The highest version left", "acc")),
    band("The choice is written to Cargo.lock",
         box('<span class="mono">regex 1.13.2</span>', "Exact, for this package and everything it depends on. The next build starts from here", "warm")),
])


# Chapter 2: shared and duplicated dependencies
def wants(a, b, results, note):
    return ('<div class="box grey" style="flex:1">' + '<div class="row">' + a + b + "</div>" + DOWN
            + '<div class="row">' + results + f'</div><div class="s" style="margin-top:8px">{note}</div></div>')


def req(name, line):
    return box(name, f'<span class="mono">{line}</span>', "blue")


D["41ac97e5-b2d8"] = ("<h1>When two packages want the same dependency</h1>"
    '<div class="row"><div class="lbl" style="flex:1">Compatible: they share one version</div>'
    '<div class="lbl" style="flex:1">Incompatible: each gets its own</div></div>'
    '<div class="row" style="margin-top:5px">'
    + wants(req("Package A", 'bitflags = "1.0"'), req("Package B", 'bitflags = "1.1"'),
            box("bitflags 1.2.1", "One copy, compiled once", "green"),
            "Values can pass freely between A and B.")
    + wants(req("Package A", 'rand = "0.7"'), req("Package B", 'rand = "0.6"'),
            box("rand 0.7.3", "For A", "warm") + box("rand 0.6.5", "For B", "warm"),
            "Two copies to compile. To the compiler, their types are unrelated.")
    + "</div>")


# Chapter 2: what changes a build
D["c20d7a58-93ef"] = "<h1>Three ways to change a build, and when each one acts</h1>" + DOWN.join([
    band("1. Cargo works out what to build",
         box("Features", "Decide which optional dependencies are needed, and which parts of the code are included", "blue")),
    band("2. Before the package is compiled",
         box("Build script", "<b>build.rs</b> is compiled and run on your machine. It can generate code, build C libraries and send instructions to Cargo", "warm")),
    band("3. rustc compiles the package, using all of this",
         box("Your source", "Minus the parts whose features are off", "grey"),
         box("The script's results", "Generated code, libraries to link and variables", "warm"),
         box("The profile", "Optimization, overflow checks, debug information", "acc")),
    band("4. The result",
         box("target/debug", "From the dev profile", "green"),
         box("target/release", "From the release profile", "green")),
])


# Chapter 2: cross-compilation
D["5ea9c3b7-14d0"] = "<h1>What you need to build for another platform</h1>" + DOWN.join([
    band("On your machine, the host",
         box("Your source code", "The same for every platform, apart from any parts marked with cfg", "grey")),
    band("To check it: cargo check --target …",
         box("rustc", "You already have this. One compiler can generate code for many targets", "blue"),
         box("The target's standard library", "Add it with <b>rustup target add</b>", "acc")),
    band("To build it, you also need: cargo build --target …",
         box("A linker for the target", "The one for your own system often won't do. Set it in .cargo/config.toml", "acc"),
         box("The target's C libraries", "glibc for a gnu target, and any others your dependencies use. musl targets include their own", "warm")),
    band("To run it",
         box("The target itself", "A real machine, a container or an emulator", "green")),
])


# Chapter 2: three kinds of test
def kind(title, where, sees, question, cls):
    return (f'<div class="box {cls}" style="flex:1"><span class="b">{title}</span><br>'
            f'<span class="mono">{where}</span>'
            f'<div class="s" style="margin-top:8px"><b>Can use</b><br>{sees}</div>'
            f'<div class="s" style="margin-top:8px"><b>Answers</b><br>{question}</div></div>')


D["e6b84f02-7d1c"] = ("<h1>Three kinds of test, from the inside out</h1>"
    '<div class="lbl" style="margin-bottom:5px">cargo test builds and runs them in this order</div><div class="row">'
    + kind("1. Unit tests", "src/lib.rs", "Everything in the file, including private functions", "Does this piece of code work?", "blue")
    + kind("2. Integration tests", "tests/cli.rs", "The library's public functions, and the finished program", "Do the pieces work together, as a user would see them?", "acc")
    + kind("3. Doc tests", "/// in src/lib.rs", "The library's public functions", "Are the examples in the documentation still right?", "green")
    + "</div>" + DOWN
    + box("If anything fails", "Cargo stops after the group that failed, and reports an error. Use --no-fail-fast to run the rest", "warm"))


# Project A as of each chapter: new parts use "acc", existing parts "blue", later parts are dashed
def later(title, chapters):
    return (f'<div class="box" style="flex:1;border-style:dashed;background:transparent"><span class="b">{title}</span><br>'
            f'<span class="s">{chapters}</span></div>')


def checks(test, code):
    return f'<div class="row" style="align-items:center">{test}<div class="arrow">→</div>{code}</div>'


D["a37d92ce-50f4"] = ("<h1>Project A after Chapter 2: textkit prints its version</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Tests</div><div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">The code they check</div></div>'
    + checks(box("Integration test: tests/cli.rs", "Runs the program, and compares its output with the library", "acc"),
             box("The program: src/main.rs", "Prints what the library returns", "acc"))
    + '<div class="row" style="margin:5px 0"><div style="flex:1"></div><div class="arrow" style="visibility:hidden">→</div><div class="c arrow" style="flex:1">↓ calls</div></div>'
    + checks(box("Unit test and doc test", "Both are inside src/lib.rs, next to the code", "acc"),
             box("The library: src/lib.rs", "<b>version()</b> returns the name and version, using the number in Cargo.toml", "acc"))
    + '<div class="lbl" style="margin:16px 0 5px">Still to come</div><div class="row">'
    + later("Modules", "Chapter 3") + later("stats", "Chapters 4 to 7") + later("search", "Chapter 7")
    + later("freq", "Chapter 9") + later("tui", "Chapter 11")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added. Dashed boxes are planned.</div>')


# Chapter 3: concept map
D["f1c86b3a-40e7"] = "<h1>Chapter 3 at a glance: organizing a growing program</h1>" + DOWN.join([
    band("Know the pieces (3.1)",
         box("Package", "What Cargo manages", "grey"),
         box("Crate", "What rustc compiles", "grey"),
         box("Module", "How you divide the code inside a crate", "acc")),
    band("Arrange the code (3.2)",
         box("Modules and files", "Modules form a tree, and each one can have a file of its own", "blue")),
    band("Connect the modules (3.3, 3.4)",
         box("Visibility", "<b>pub</b> decides who is allowed to use an item", "acc"),
         box("Paths and use", "A path says where an item is, and <b>use</b> gives it a shorter name", "acc")),
    band("Let the compiler add or remove code (3.5, 3.6)",
         box("Derive macros", "<b>#[derive(…)]</b> writes routine code for you", "warm"),
         box("Conditional compilation", "<b>#[cfg(…)]</b> leaves out code that a build doesn't need", "warm")),
    band("Put it together (3.7)",
         box("textkit, divided into modules", "The core library, the command-line front end and the settings each get their own place", "green")),
])


# Chapter 3: what contains what
def function(name, who):
    return (f'<div class="box" style="margin-top:7px;padding:7px 10px"><span class="mono">{name}</span><br>'
            f'<span class="s">{who}</span></div>')


D["2d9e70b5-c8a4"] = "<h1>A package, its two crates and their modules</h1>" + nest(
    "Package: line-counter", "described by Cargo.toml",
    '<div class="row" style="align-items:stretch">'
    + nest("Library crate", '<br><span class="mono">src/lib.rs</span>, named line_counter',
           nest("Root module", "named crate, inside this crate",
                nest("Module: stats", "",
                     function("pub fn summary", "Public: the program can call it")
                     + function("fn count_lines", "Private: only for code inside stats"), "warm"), "grey"), "acc")
    + '<div class="c" style="align-self:center;width:58px"><div class="arrow">←</div><div class="s">uses</div></div>'
    + nest("Binary crate", '<br><span class="mono">src/main.rs</span>, named line-counter',
           nest("Root module", "also named crate, but a different one",
                function("fn main", "Where the program starts"), "grey"), "acc")
    + "</div>", "blue")


# Chapter 3: module tree and file tree
def module_row(depth, module, declared, file, cls):
    return (f'<div class="row" style="align-items:center"><div style="flex:none;width:330px;padding-left:{26 * depth}px">'
            f'<div class="box {cls}"><span class="b">{module}</span><br><span class="s">{declared}</span></div></div>'
            f'<div class="arrow">→</div><div class="box grey" style="flex:1"><span class="mono">{file}</span></div></div>')


D["84b6f1d3-9e2c"] = ("<h1>The module tree decides which files are used</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:none;width:330px">Module tree</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">Where rustc finds the code</div></div>'
    '<div class="col">'
    + module_row(0, "crate", "The root: rustc starts here", "src/lib.rs", "blue")
    + module_row(1, "crate::stats", "Declared in lib.rs: <b>pub mod stats;</b>", "src/stats.rs", "acc")
    + module_row(2, "crate::stats::words", "Declared in stats.rs: <b>mod words;</b>", "src/stats/words.rs", "acc")
    + '</div><div class="lbl" style="margin:16px 0 5px">Not in the tree</div>'
    '<div class="row" style="align-items:center"><div style="flex:none;width:330px"><div class="box" style="border-style:dashed;background:transparent">'
    '<span class="b">No module</span><br><span class="s">Nothing declares it, so rustc never reads it</span></div></div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="box" style="flex:1;border-style:dashed;background:transparent"><span class="mono">src/notes.rs</span></div></div>')


# Chapter 3: visibility scopes
def scope(where, visibility, body, cls):
    return (f'<div class="box {cls}" style="padding:11px 13px 13px"><div style="display:flex;justify-content:space-between;gap:12px">'
            f'<span class="b">{where}</span><span class="mono">{visibility}</span></div>'
            f'<div style="margin-top:9px">{body}</div></div>')


D["e37a5c90-1bd8"] = ("<h1>How far each visibility reaches</h1>"
    '<div class="row" style="margin-bottom:5px;justify-content:space-between"><div class="lbl">Who can use count</div>'
    '<div class="lbl">if it is marked</div></div>'
    + scope("Other crates, including main.rs", "pub",
        scope("Anywhere in this crate, such as crate::report", "pub(crate)",
            scope("The parent module, crate::stats", "pub(super)",
                scope("Its own module, crate::stats::words", "no pub: private",
                      box('<span class="mono">fn count</span>', "Any modules inside words can use it too, whatever it is marked"),
                      "acc"), "warm"), "blue"), "grey")
    + '<div class="s" style="margin-top:10px">Each level includes the ones inside it. To get as far as a level allows, the modules on the path must be visible there as well.</div>')


# Chapter 3: re-exports
def reexport(module, item, public):
    return ('<div class="row" style="align-items:center"><div style="width:318px;flex:none">'
            + nest(module, "private module", f'<div class="box" style="padding:7px 10px"><span class="mono">{item}</span></div>', "grey")
            + '</div><div class="c" style="width:74px;flex:none"><div class="arrow">→</div><div class="s">pub use</div></div>'
            + f'<div class="box green" style="flex:1"><span class="mono">{public}</span></div></div>')


D["0fa4d762-3c9b"] = ("<h1>One structure inside, a simpler one outside</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="width:402px;flex:none">Inside the crate</div>'
    '<div class="lbl" style="flex:1">What other crates see</div></div><div class="col">'
    + reexport("crate::report", "pub fn title", "line_counter::title")
    + reexport("crate::stats", "pub fn summary", "line_counter::summary")
    + '<div class="row" style="align-items:center"><div style="width:318px;flex:none">'
    + nest("crate::stats::words", "pub(crate) module", '<div class="box" style="padding:7px 10px"><span class="mono">pub fn count</span></div>', "grey")
    + '</div><div style="width:74px;flex:none"></div><div class="box" style="flex:1;border-style:dashed;background:transparent">'
    '<span class="b">Nothing</span><br><span class="s">Not re-exported, so it stays inside the crate</span></div></div></div>')


# Chapter 3: what a derive macro does
def code(*lines):
    return '<div class="mono" style="white-space:pre;line-height:1.55;margin-top:6px">' + "<br>".join(lines) + "</div>"


D["7be09a4f-62d1"] = "<h1>What a derive macro does</h1>" + DOWN.join([
    band("You write",
         '<div class="box blue" style="flex:1"><span class="b">A struct, with one line above it</span>'
         + code("<b>#[derive(PartialEq)]</b>", "pub struct Counts {", "    pub lines: usize,", "    pub words: usize,", "}") + "</div>"),
    band("While it compiles the crate, rustc runs the macro",
         box("The PartialEq derive macro", "Reads the struct's name and fields, and writes code to match. Your struct isn't changed", "acc")),
    band("The compiler carries on as if you had written",
         '<div class="box grey" style="flex:1"><span class="b">The struct</span><br><span class="s">Exactly as before</span></div>'
         '<div class="box green" style="flex:2.6"><span class="b">New code beside it</span>'
         + code("impl PartialEq for Counts {", "    fn eq(&amp;self, other: &amp;Self) -> bool {", "        self.lines == other.lines", "            && self.words == other.words", "    }", "}") + "</div>"),
])


# Chapter 3: three forms of cfg
def cfg_form(title, example, true, false, cls):
    return (f'<div class="box {cls}" style="flex:1"><span class="mono"><b>{title}</b></span>'
            f'<div class="s" style="margin-top:6px">{example}</div>'
            f'<div class="s" style="margin-top:10px"><b>If the condition is true</b><br>{true}</div>'
            f'<div class="s" style="margin-top:10px"><b>If it is false</b><br>{false}</div></div>')


D["c5d20e8b-47fa"] = ("<h1>Three ways to use a condition</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:2;padding-right:5px">These remove code</div>'
    '<div class="lbl" style="flex:1">This one doesn\'t</div></div><div class="row">'
    + cfg_form("#[cfg(…)]", "Goes above one item, such as a function or a module", "The item is kept", "The item is gone. Its types are never checked", "acc")
    + cfg_form("cfg_select! { … }", "Chooses between several versions", "The first version that matches is kept", "That version is gone, and the next one is tried", "acc")
    + cfg_form("cfg!(…)", "Goes inside an expression, such as an if", "It becomes <b>true</b>", "It becomes <b>false</b>. The code around it stays, and must still compile", "blue")
    + "</div>" + DOWN + box("The rest of the compiler sees only what is left", "Type checking, borrow checking and code generation all come afterward", "green"))


# Project A after Chapter 3
D["96e3b1af-08d7"] = ("<h1>Project A after Chapter 3: the library is divided into modules</h1>" + DOWN.join([
    band("The program",
         box("src/main.rs", "Unchanged. It still calls <b>textkit::version()</b>", "blue")),
    band("The library's public face",
         box("src/lib.rs", "Declares the modules, and re-exports <b>version</b>, <b>Config</b> and <b>Counts</b>", "acc")),
    band("Private modules, each in a file of its own",
         box("cli", "The command-line front end.<br>Now: <b>version</b>, with its tests", "acc"),
         box("config", "The settings for one run.<br>Now: <b>Config</b>, with the file to read", "acc"),
         box("stats", "The first part of the core.<br>Now: <b>Counts</b>, with nothing to fill it in yet", "acc")),
]) + '<div class="lbl" style="margin:16px 0 5px">Still to come</div><div class="row">'
    + later("Arguments", "cli, Chapter 4") + later("Counting", "stats, Chapters 4 to 7") + later("search", "Chapter 7")
    + later("freq", "Chapter 9") + later("tui", "Chapter 11")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added or changed. Blue was there already. Dashed boxes are planned.</div>')


# Chapter 4: concept map
D["4a91c7e2-b6d3"] = "<h1>Chapter 4 at a glance: from single values to a working command</h1>" + DOWN.join([
    band("Describe the data (4.1 to 4.3)",
         box("Primitive types", "Numbers, <b>bool</b> and <b>char</b>, each with a known size", "blue"),
         box("Type inference", "The compiler works out most types, and you fill in the rest", "blue"),
         box("Tuples and arrays", "Several values held together as one", "blue")),
    band("Name a piece of work (4.4)",
         box("Functions", "Typed values go in, and a typed value comes out", "acc")),
    band("Decide what runs (4.5)",
         box("if and match", "Choose between paths", "acc"),
         box("Loops", "Repeat a step", "acc")),
    band("Pass work around (4.6)",
         box("Closures", "Small functions written where they are used, often handed to another function", "warm")),
    band("Put it together (4.7)",
         box("textkit reads its arguments and counts", "The first version of <b>textkit stats</b> reports lines and bytes", "green")),
])


# Chapter 4: integer overflow
def outcome(method, result, meaning, cls):
    return (f'<div class="box {cls}" style="flex:1"><span class="mono"><b>{method}</b></span>'
            f'<div class="b" style="font-size:17px;margin:7px 0 4px">{result}</div><span class="s">{meaning}</span></div>')


D["1b8f53d0-2ae9"] = ("""<h1>250 + 10 doesn't fit in a u8</h1>
<svg viewBox="0 0 628 112" width="628" height="112">
<defs><marker id="over" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0 L8 4 L0 8 Z" fill="var(--svg-acc)"/></marker></defs>
<rect x="20" y="52" width="450" height="26" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>
<rect x="470" y="52" width="138" height="26" rx="5" fill="none" stroke="var(--svg-stroke)" stroke-width="1.5" stroke-dasharray="5 4"/>
<text x="245" y="69" text-anchor="middle" font-size="12" fill="var(--svg-ink)">Values a u8 can hold</text>
<text x="539" y="69" text-anchor="middle" font-size="12" fill="var(--svg-muted)">Out of range</text>
<path d="M430 48 C450 14 540 14 560 46" fill="none" stroke="var(--svg-acc)" stroke-width="2" marker-end="url(#over)"/>
<text x="495" y="14" text-anchor="middle" font-size="12" font-weight="650" fill="var(--svg-acc)">+ 10</text>
"""
    + "".join(f'<text x="{x}" y="98" text-anchor="middle" font-size="12" fill="var(--svg-ink)">{n}</text>'
              for x, n in [(24, 0), (430, 250), (466, 255), (560, 260)])
    + '</svg><div class="lbl" style="margin:12px 0 5px">Say what should happen, and you get the same result in every build</div><div class="row">'
    + outcome("checked_add", "None", "There is no answer, and your code decides what to do", "green")
    + outcome("strict_add", "Panic", "The program stops here", "acc")
    + outcome("saturating_add", "255", "Stay at the largest value", "warm")
    + outcome("wrapping_add", "4", "Start again from 0", "warm")
    + '</div><div class="lbl" style="margin:16px 0 5px">Use a plain +, and it depends on the profile</div><div class="row">'
    + box("dev", "Panics, like strict_add", "grey") + box("release", "Wraps, like wrapping_add", "grey") + "</div>"
    '<div class="s" style="margin-top:10px">The number line isn\'t to scale. The profiles are shown with their default settings.</div>')


# Chapter 4: type inference
def infer(n, title, line, knows, cls):
    return (f'<div class="box {cls}" style="display:flex;gap:12px;align-items:flex-start"><div class="step-badge">{n}</div>'
            f'<div style="flex:1"><span class="b">{title}</span>{code(line)}</div>'
            f'<div style="width:196px;flex:none"><span class="s">What is known about limit</span><br>{knows}</div></div>')


D["6c0e94ab-35f7"] = ("<h1>How the compiler finds the type of limit</h1>"
    + infer(1, "The variable is created", 'let limit = "80".parse().unwrap();', "Some type that text can be parsed into", "grey")
    + DOWN + infer(2, "Later, it is passed to a function", "is_too_long(line, limit)", "The same type as the second parameter", "blue")
    + DOWN + infer(3, "The function's signature gives the type", "fn is_too_long(line: &amp;str, limit: <b>usize</b>) -> bool", "<b>usize</b>", "acc")
    + DOWN + box("The answer applies from the start", "limit is a usize on every line. This is settled during the build, so when the program runs, <b>parse</b> reads the text as a usize", "green"))


# Chapter 4: array indexing
def cell(i, value):
    x = 14 + 118 * i
    return (f'<text x="{x + 59}" y="14" text-anchor="middle" font-size="12" fill="var(--svg-muted)">index {i}</text>'
            f'<rect x="{x}" y="24" width="118" height="44" fill="var(--{"acc" if i == 2 else "blue"}-bg)" stroke="var(--{"acc" if i == 2 else "blue"}-border)" stroke-width="1.5"/>'
            f'<text x="{x + 59}" y="51" text-anchor="middle" font-size="15" font-weight="650" fill="var(--svg-ink)">{value}</text>'
            f'<text x="{x}" y="86" text-anchor="middle" font-size="12" fill="var(--svg-ink)">{4 * i}</text>')


D["d27b4e08-91cf"] = ("""<h1>Finding an element of a [u32; 4]</h1>
<svg viewBox="0 0 628 110" width="628" height="110">
""" + "".join(cell(i, v) for i, v in enumerate([70, 80, 90, 100])) + """
<rect x="486" y="24" width="118" height="44" fill="none" stroke="var(--svg-stroke)" stroke-width="1.5" stroke-dasharray="5 4"/>
<text x="545" y="51" text-anchor="middle" font-size="12" fill="var(--svg-muted)">Something else</text>
<text x="486" y="86" text-anchor="middle" font-size="12" fill="var(--svg-ink)">16</text>
<text x="250" y="106" text-anchor="middle" font-size="12" fill="var(--svg-muted)">Bytes from the start of the array. Each u32 takes 4</text>
</svg>"""
    '<div class="row" style="margin-top:14px"><div class="col" style="flex:1;gap:5px">'
    + box("values[2]", "Is 2 less than the length, 4? Yes", "acc") + '<div class="c arrow">↓</div>'
    + box("Read the element", "It starts 2 × 4 = 8 bytes in. The value is 90", "green")
    + '</div><div class="col" style="flex:1;gap:5px">'
    + box("values[4]", "Is 4 less than the length, 4? No", "acc") + '<div class="c arrow">↓</div>'
    + box("Panic", "Nothing outside the array is read", "warm") + "</div></div>")


# Chapter 4: the value of a function body
def body(title, last, steps, cls):
    return (f'<div style="flex:1"><div class="lbl" style="margin-bottom:5px">{title}</div>'
            f'<div class="box grey">{code("fn average(…) -> usize {", f"    <b>{last}</b>", "}")}</div>'
            + DOWN + box(*steps[0], "blue") + DOWN + box(*steps[1], cls) + "</div>")


D["a9f5017c-6ed2"] = ("<h1>What one semicolon changes</h1>"
    '<div class="row">'
    + body("The last line is an expression", "bytes / lines", [
        ("The body has a value", "It is the value of the last expression"),
        ("Returns a usize", "This matches the signature")], "green")
    + body("The last line is a statement", "bytes / lines;", [
        ("The body has no value to give", "The division's result is thrown away"),
        ("Returns ()", "The signature says usize, so this is error E0308")], "acc")
    + "</div>")


# Chapter 4: choosing a match arm
def arm(pattern, test, result, cls, style=""):
    return (f'<div class="row" style="align-items:center"><div class="box {cls}" style="width:170px;flex:none;{style}"><span class="mono"><b>{pattern}</b></span></div>'
            f'<div class="box {cls}" style="flex:1;{style}"><span class="s">{test}</span></div>'
            f'<div class="arrow">→</div><div class="box {cls}" style="width:170px;flex:none;{style}"><span class="b">{result}</span></div></div>')


D["f83d16b0-a24c"] = ("<h1>How match chooses, for a length of 120</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="width:170px;flex:none">Pattern</div><div class="lbl" style="flex:1">Does 120 fit?</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="width:170px;flex:none">Result</div></div>'
    + arm("0", "No. Try the next one", "Skipped", "grey") + DOWN
    + arm("1..=80", "No. Try the next one", "Skipped", "grey") + DOWN
    + arm("_", "Yes. This matches anything", "too long", "acc")
    + '<div class="s" style="margin-top:12px">The first pattern that fits is used, and the rest are never tried. The result becomes the value of the whole match.</div>')


# Chapter 4: the path through a loop
D["35ce82d7-0b9f"] = """<h1>Three ways through the body of a loop</h1>
<svg viewBox="0 0 628 330" width="628" height="330">
<defs><marker id="lp" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0 L8 4 L0 8 Z" fill="var(--arrow)"/></marker></defs>
""" + "".join(
    f'<rect x="{x}" y="{y}" width="{w}" height="44" rx="9" fill="var(--{c}-bg)" stroke="var(--{c}-border)" stroke-width="1.5"/>'
    f'<text x="{x + w / 2}" y="{y + 27}" text-anchor="middle" font-size="13" font-weight="{b}" fill="var(--svg-ink)">{label}</text>'
    for x, y, w, c, b, label in [
        (190, 2, 250, "blue", 650, "Take the next line of the log"),
        (190, 82, 250, "grey", 400, "Is the line empty?"),
        (190, 162, 250, "grey", 400, "Is it the end marker?"),
        (190, 242, 250, "acc", 650, "Count it if it is an error"),
        (500, 242, 126, "green", 650, "After the loop")]
) + "".join(
    f'<path d="{p}" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#lp)"/>'
    for p in ["M315 46 V80", "M315 126 V160", "M315 206 V240",
              "M190 104 H110 V34 H188", "M190 264 H50 V14 H188",
              "M440 184 H545 V240", "M440 24 H590 V240"]
) + "".join(
    f'<text x="{x}" y="{y}" text-anchor="{a}" font-size="12" font-weight="{b}" fill="var(--svg-{c})">{label}</text>'
    for x, y, a, b, c, label in [
        (325, 67, "start", 400, "muted", "There is one"), (325, 147, "start", 400, "muted", "No"), (325, 227, "start", 400, "muted", "No"),
        (150, 98, "middle", 400, "muted", "Yes"), (118, 74, "start", 650, "acc", "continue"),
        (58, 180, "start", 400, "muted", "End of the body"),
        (465, 178, "middle", 400, "muted", "Yes"), (537, 218, "end", 650, "acc", "break"),
        (515, 18, "middle", 400, "muted", "No lines left")]
) + '<text x="0" y="322" font-size="11.5" fill="var(--svg-muted)">Both continue and the end of the body go back for another line. Only break and running out of lines leave the loop.</text></svg>'


# Chapter 4: a closure passed to filter
def filtered(line, answer, result, cls):
    return (f'<div class="row" style="align-items:center"><div class="box grey" style="width:170px;flex:none"><span class="mono">{line}</span></div>'
            f'<div class="arrow">→</div><div class="box blue" style="flex:1"><span class="s">filter calls the closure with this line</span></div>'
            f'<div class="arrow">→</div><div class="box {cls}" style="width:150px;flex:none"><span class="mono"><b>{answer}</b></span> <span class="s">{result}</span></div></div>')


D["e04b9d73-c81a"] = ("<h1>What filter does with a closure</h1>"
    '<div class="row"><div class="box acc" style="flex:1"><span class="b">The closure</span>' + code("|line| line.contains(<b>word</b>)") + "</div>"
    '<div class="c" style="align-self:center;width:58px"><div class="arrow">←</div><div class="s">uses</div></div>'
    '<div class="box warm" style="flex:1"><span class="b">A variable outside it</span>' + code('let <b>word</b> = "INFO";') + "</div></div>"
    '<div class="lbl" style="margin:16px 0 5px">You pass the closure once, and filter calls it for every line</div><div class="col">'
    + filtered("ERROR disk full", "false", "dropped", "grey")
    + filtered("INFO started", "true", "kept", "green")
    + filtered("ERROR timeout", "false", "dropped", "grey")
    + "</div>" + DOWN + box("count", "One line was kept, so the answer is 1", "green"))


# Project A after Chapter 4
D["72d1fe4a-95b3"] = ("<h1>Project A after Chapter 4: textkit counts lines and bytes</h1>" + DOWN.join([
    band("What the user types",
         box('textkit stats app.log', "The arguments arrive as a list", "grey")),
    band("The program: src/main.rs",
         box("main", "Passes the arguments to the library, prints the answer, and sets the exit code", "acc")),
    band("The front end: src/cli.rs",
         box("run", "Chooses a command with <b>match</b>, and fills in a <b>Config</b>", "acc"),
         box("read_input", "Reads the file in the <b>Config</b>, or standard input if there isn't one", "acc"),
         box("version", "Now printed by <b>--version</b>", "blue")),
    band("The core: src/stats.rs",
         box("count", "Takes a text, and returns a <b>Counts</b>. It knows nothing about files or arguments", "acc")),
]) + '<div class="lbl" style="margin:16px 0 5px">Still to come</div><div class="row">'
    + later("Command enum", "Chapter 5") + later("Words, search", "Chapter 7") + later("freq", "Chapter 9")
    + later("Clear errors", "Chapter 10") + later("tui", "Chapter 11")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added or changed. Blue was there already. Dashed boxes are planned.</div>')


# Chapter 5: concept map
D["0d6b82f5-91ae"] = "<h1>Chapter 5 at a glance: types that describe your problem</h1>" + DOWN.join([
    band("Values that belong together (5.1 and 5.2)",
         box("Structs", "Every field at once, each with a name", "blue"),
         box("Methods", "Functions attached to a type, written in an <b>impl</b> block", "blue")),
    band("One choice out of several (5.3 and 5.4)",
         box("Enums", "Exactly one variant, which can carry data of its own", "acc"),
         box("Option", "The standard library's enum for a value that may be missing", "acc")),
    band("Get the data back out (5.5)",
         box("Patterns", "Find out which variant you have, name its parts, and cover every case", "warm")),
    band("Design with them (5.6)",
         box("State as an enum", "Each state holds only what makes sense in it, so impossible combinations can't be written", "warm")),
    band("Put it together (5.7)",
         box("textkit gets a Command type", "<b>run</b> matches on real choices instead of pieces of text", "green")),
])


# Chapter 5: struct update syntax
def field_row(name, old, new, source, cls):
    return (f'<div class="row" style="align-items:center"><div class="box grey" style="width:214px;flex:none"><span class="mono">{name}: {old}</span></div>'
            f'<div class="c" style="flex:1"><span class="s">{source}</span></div>'
            f'<div class="box {cls}" style="width:214px;flex:none"><span class="mono">{name}: <b>{new}</b></span></div></div>')


D["b3e7195c-08fd"] = ("<h1>Where each field of wide comes from</h1>"
    '<div class="box blue">' + code("let wide = Rules { <b>max_length: 200</b>, ..normal };") + "</div>" + DOWN
    + '<div class="row" style="margin-bottom:5px"><div class="lbl" style="width:214px;flex:none">normal</div><div style="flex:1"></div>'
    '<div class="lbl" style="width:214px;flex:none">wide</div></div><div class="col">'
    + field_row("min_length", "1", "1", "copied from normal →", "grey")
    + field_row("max_length", "80", "200", "80 isn't used. You gave 200", "acc")
    + field_row("skip_comments", "true", "true", "copied from normal →", "grey")
    + '</div><div class="s" style="margin-top:12px">Orange marks the field you set. normal is unchanged, and the two values are separate from here on.</div>')


# Chapter 5: the three forms of self
def self_form(form, call, passes, can, after, cls):
    return (f'<div style="flex:1"><div class="box {cls}"><span class="mono" style="font-size:14px"><b>{form}</b></span>{code(call)}</div>'
            + DOWN + box("The method gets", passes, "grey") + DOWN + box("It can", can, "grey")
            + DOWN + box("Afterward", after, cls) + "</div>")


D["e5a90c34-7d2f"] = ("<h1>What each form of self means</h1>"
    '<div class="row">'
    + self_form("&amp;self", "rules.keeps(line)", "A loan of rules, to look at", "Read the fields", "You still have rules, unchanged", "blue")
    + self_form("&amp;mut self", "rules.make_room_for(line)", "A loan of rules, to work on", "Read and change the fields", "You still have rules, perhaps changed", "warm")
    + self_form("self", "rules.without_comments()", "The rules value itself", "Do anything, even take it apart", "rules is gone. Keep what the method returns", "acc")
    + "</div>")


# Chapter 5: an enum in memory
def variant_row(name, parts):
    cells = "".join(
        f'<div class="box {cls}" style="flex:{width};{"border-style:dashed;background:transparent" if not cls else ""}">{body}</div>'
        for width, cls, body in parts)
    return (f'<div><div class="mono" style="margin-bottom:5px">{name}</div>'
            f'<div class="row" style="gap:4px"><div class="box acc" style="width:118px;flex:none"><span class="b">{name.split("::")[1].split("(")[0].split(" ")[0]}</span></div>{cells}</div></div>')


UNUSED = '<span class="s">unused</span>'
D["f70b1d6e-c3a5"] = ("<h1>Every Event takes the same amount of memory</h1>"
    '<div class="row" style="gap:4px;margin-bottom:8px"><div class="lbl" style="width:118px;flex:none">Which variant</div><div class="lbl">Room for the data of the largest variant</div></div>'
    '<div class="col" style="gap:14px">'
    + variant_row("Event::Started", [(1, "", UNUSED)])
    + variant_row('Event::Message("disk full")', [(3, "blue", '<span class="b">String</span> <span class="s">the text</span>'), (1.2, "", UNUSED)])
    + variant_row('Event::Request { path: "/health", status: 200 }', [
        (3, "blue", '<span class="b">String</span> <span class="s">the path</span>'),
        (1.2, "blue", '<span class="b">u16</span> <span class="s">the status</span>')])
    + "</div>" + DOWN
    + box("match looks at the first part", "It tells the program which variant this is, and so what the rest of the memory means", "green"))


# Chapter 5: the ? operator
def try_row(log, first, second, result):
    def cell(value):
        if value is None:
            return '<div class="box" style="flex:1;border-style:dashed;background:transparent"><span class="s">never runs</span></div>'
        good = value != "None"
        note = "carry on" if good else "return now"
        return f'<div class="box {"blue" if good else "warm"}" style="flex:1"><span class="mono"><b>{value}</b></span><br><span class="s">{note}</span></div>'
    end = "warm" if result == "None" else "green"
    return (f'<div><div class="s" style="margin-bottom:5px">{log}</div><div class="row" style="align-items:stretch">'
            f'{cell(first)}<div class="arrow" style="align-self:center">→</div>{cell(second)}<div class="arrow" style="align-self:center">→</div>'
            f'<div class="box {end}" style="width:150px;flex:none"><span class="mono"><b>{result}</b></span><br><span class="s">returned</span></div></div></div>')


D["1c94e8a7-5db0"] = ("<h1>Where each call to first_message ends</h1>"
    '<div class="row" style="margin-bottom:10px"><div class="mono" style="flex:1"><b>first_error(log)?</b></div><div class="arrow" style="visibility:hidden">→</div>'
    '<div class="mono" style="flex:1"><b>line.split_once(\' \')?</b></div><div class="arrow" style="visibility:hidden">→</div>'
    '<div class="mono" style="width:150px;flex:none"><b>The result</b></div></div><div class="col" style="gap:14px">'
    + try_row("The log has the line <b>ERROR disk full</b>", "Some(line)", "Some(parts)", 'Some("disk full")')
    + try_row("The log has only <b>INFO started</b>", "None", None, "None")
    + try_row("The log has only the word <b>ERROR</b>, with nothing after it", "Some(line)", "None", "None")
    + '</div><div class="s" style="margin-top:12px">Gold marks a None. The first one ends the function, and becomes its result.</div>')


# Chapter 5: a value lined up with a pattern
def lined_up(value, pattern, title, body, cls):
    return (f'<div class="col" style="flex:1;gap:5px"><div class="box grey c"><span class="mono">{value}</span></div>'
            f'<div class="box {cls} c"><span class="mono"><b>{pattern}</b></span></div>'
            f'<div class="c arrow">↓</div><div class="box {cls}" style="flex:1"><span class="b">{title}</span><br><span class="s">{body}</span></div></div>')


D["a8d25f90-e1b7"] = ("<h1>Matching a request for /old that returned 404</h1>"
    '<div class="lbl" style="margin-bottom:5px">The value, with the pattern below it</div><div class="row">'
    + lined_up("Event::Request", "Event::Request", "Test", "Is it this variant? Yes", "blue")
    + lined_up('path: "/old"', "path", "Name", "Anything fits. Call it path", "warm")
    + lined_up("status: 404", "status: 404", "Test", "Is the status 404? Yes", "blue")
    + "</div>" + DOWN + box("Every test passed, so this arm runs", 'It can use path, and gives <b>"/old not found"</b>', "green"))


# Chapter 5: a state machine
def state(x, y, name, data, color):
    return (f'<rect x="{x}" y="{y}" width="168" height="62" rx="9" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
            f'<text x="{x + 84}" y="{y + 26}" text-anchor="middle" font-size="14" font-weight="650" fill="var(--svg-ink)">{name}</text>'
            f'<text x="{x + 84}" y="{y + 46}" text-anchor="middle" font-size="12" fill="var(--svg-muted)">{data}</text>')


D["93f6d0c2-4ae8"] = """<h1>The states of a download</h1>
<svg viewBox="0 0 628 262" width="628" height="262">
<defs><marker id="st" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0 L8 4 L0 8 Z" fill="var(--arrow)"/></marker></defs>
""" + state(2, 56, "Waiting", "no data", "grey") + state(230, 56, "Running", "received, total", "blue") + state(458, 56, "Done", "size", "green") + state(230, 172, "Failed", "reason", "warm") + "".join(
    f'<path d="{p}" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#st)"/>'
    for p in ["M170 87 H228", "M398 87 H456", "M290 56 C290 22 338 22 338 54", "M314 118 V170", "M86 118 V203 H228"]
) + "".join(
    f'<text x="{x}" y="{y}" text-anchor="{a}" font-size="12" font-weight="{w}" fill="var(--svg-{c})">{label}</text>'
    for x, y, a, w, c, label in [
        (199, 78, "middle", 650, "acc", "start"),
        (427, 78, "middle", 650, "acc", "receive"), (427, 106, "middle", 400, "muted", "the last"), (427, 121, "middle", 400, "muted", "bytes"),
        (314, 20, "middle", 650, "acc", "receive"), (352, 34, "start", 400, "muted", "more to come"),
        (322, 149, "start", 650, "acc", "fail"), (94, 160, "start", 650, "acc", "fail")]
) + '<text x="0" y="256" font-size="11.5" fill="var(--svg-muted)">No arrows leave Done or Failed, so a download that reaches one of them stays there.</text></svg>'


# Project A after Chapter 5
D["4be17a9d-02fc"] = ("<h1>Project A after Chapter 5: types between the steps</h1>" + DOWN.join([
    band("What the user types",
         box("textkit stats app.log", "The arguments arrive as a list of text", "grey")),
    band("src/command.rs",
         box("Command::from_args", "Turns the arguments into a <b>Command</b>, or gives None if they are wrong", "acc"),
         box("Command", "<b>Stats</b>, with a Config<br><b>Version</b>", "acc")),
    band("The front end: src/cli.rs",
         box("run", "Takes a <b>Command</b>, matches on it, and returns a <b>Report</b>", "acc"),
         box("read_input, version", "Read the file or standard input, and give the version", "blue")),
    band("The core: src/stats.rs",
         box("count", "Takes a text, and returns a <b>Counts</b>", "blue")),
    band("src/report.rs",
         box("Report", "<b>Stats</b>, with the Counts<br><b>Version</b>, with its text", "acc"),
         box("Report::to_text", "Turns the result into the line that <b>main</b> prints", "acc")),
]) + '<div class="lbl" style="margin:16px 0 5px">Still to come</div><div class="row">'
    + later("Words, search", "Chapter 7") + later("JSON and CSV", "Chapter 8") + later("freq", "Chapter 9")
    + later("Clear errors", "Chapter 10") + later("tui", "Chapter 11")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added or changed. Blue was there already. Dashed boxes are planned.</div>')


# Chapter 6 at a glance
D["c8027be4-69d1"] = "<h1>Chapter 6 at a glance: who is responsible for a value</h1>" + DOWN.join([
    band("Own it (6.1 and 6.2)",
         box("The rules", "One owner for each value, which cleans it up at the end", "blue"),
         box("Moves", "Hand a value to a new owner, and the old one can't use it", "blue")),
    band("Lend it (6.3 and 6.4)",
         box("References", "Many readers, or one writer, but not both at once", "acc"),
         box("Reborrowing", "Pass on a <b>&amp;mut</b> for a while, and get it back", "acc")),
    band("For how long (6.5 and 6.6)",
         box("Lifetimes", "Say which input a returned reference comes from", "warm"),
         box("Non-lexical lifetimes", "A borrow ends at its last use, not at the closing brace", "warm")),
    band("In closures (6.7)",
         box("Capturing", "A closure borrows the variables it uses, or takes them over", "grey")),
    band("Put it together (6.8)",
         box("textkit, explained", "A reason for every <b>&amp;</b>, and for every value that's handed over", "green")),
])


# Chapter 6: a String on the stack and the heap
def cells(x, y, texts, color, width=40):
    return "".join(
        f'<rect x="{x + i * width}" y="{y}" width="{width}" height="38" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"{dash}/>'
        f'<text x="{x + i * width + width / 2}" y="{y + 24}" text-anchor="middle" font-size="14" font-family="ui-monospace, Menlo, monospace" fill="var(--svg-ink)">{t}</text>'
        for i, t in enumerate(texts) for dash in ['' if t else ' stroke-dasharray="4 3"'])


D["27d5e9b0-a46c"] = """<h1>One String, in two places</h1>
<svg viewBox="0 0 628 206" width="628" height="206">
<defs><marker id="own" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0 L8 4 L0 8 Z" fill="var(--arrow)"/></marker></defs>
<text x="2" y="14" font-size="13" font-weight="650" fill="var(--svg-muted)">Stack: the variable name</text>
<text x="300" y="14" font-size="13" font-weight="650" fill="var(--svg-muted)">Heap: the text</text>
""" + "".join(
    f'<rect x="2" y="{y}" width="196" height="38" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>'
    f'<text x="14" y="{y + 24}" font-size="13.5" fill="var(--svg-ink)">{k}</text>'
    f'<text x="186" y="{y + 24}" text-anchor="end" font-size="13.5" font-weight="650" fill="var(--svg-ink)">{v}</text>'
    for y, k, v in [(26, "address", ""), (64, "length", "11"), (102, "capacity", "14")]
) + '<circle cx="180" cy="45" r="4" fill="var(--arrow)"/><path d="M180 45 H298" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#own)"/>' + cells(300, 26, list("app.log.old") + [""] * 3, "acc", 23) + """
<text x="300" y="84" font-size="12" fill="var(--svg-muted)">11 bytes in use, and room for 3 more (dashed)</text>
<text x="2" y="172" font-size="12" fill="var(--svg-muted)">The part on the stack always has the same size. The part on the heap can grow.</text>
<text x="2" y="192" font-size="12" fill="var(--svg-muted)">When name goes out of scope, both are given back.</text></svg>"""


# Chapter 6: the same String after a move and after a clone
def variable(y, name, gone=False):
    color, dash = ("grey", ' stroke-dasharray="4 3"') if gone else ("blue", "")
    ink = "var(--svg-muted)" if gone else "var(--svg-ink)"
    note = "can't be used" if gone else "address, 7, 7"
    return (f'<rect x="2" y="{y}" width="226" height="38" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"{dash}/>'
            f'<text x="14" y="{y + 24}" font-size="13.5" font-weight="650" fill="{ink}">{name}</text>'
            f'<text x="204" y="{y + 24}" text-anchor="end" font-size="12.5" fill="{ink}">{note}</text>')


def owns(y1, y2):
    return (f'<circle cx="216" cy="{y1 + 19}" r="4" fill="var(--arrow)"/>'
            f'<path d="M216 {y1 + 19} L358 {y2 + 19}" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#own2)"/>')


def line_of(x, y, text, size=12, color="muted", weight=400, font="inherit"):
    return f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" style="font-family:{font}" fill="var(--svg-{color})">{text}</text>'


CODE = "ui-monospace, Menlo, monospace"
D["e1b40d93-58f7"] = """<h1>A move hands over the text, and a clone makes another</h1>
<svg viewBox="0 0 628 336" width="628" height="336">
<defs><marker id="own2" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0 L8 4 L0 8 Z" fill="var(--arrow)"/></marker></defs>
""" + "".join([
    line_of(2, 14, "let saved = name;", 13.5, "ink", 650, CODE),
    line_of(360, 14, "Heap", 13, "muted", 650),
    variable(28, "name", gone=True), variable(74, "saved"),
    cells(360, 74, list("app.log"), "acc", 30), owns(74, 74),
    line_of(2, 136, "One text, with one owner. It's given back once, when saved goes out of scope."),
    '<path d="M0 162 H628" stroke="var(--divider)" stroke-width="1"/>',
    line_of(2, 194, "let saved = name.clone();", 13.5, "ink", 650, CODE),
    line_of(360, 194, "Heap", 13, "muted", 650),
    variable(208, "name"), variable(254, "saved"),
    cells(360, 208, list("app.log"), "acc", 30), owns(208, 208),
    cells(360, 254, list("app.log"), "acc", 30), owns(254, 254),
    line_of(2, 316, "Two texts, each with its own owner. Each is given back when its owner goes out of scope."),
]) + "</svg>"


# Chapter 6: a reference to a String
def marker(name, color="arrow"):
    return (f'<defs><marker id="{name}" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto">'
            f'<path d="M0 0 L8 4 L0 8 Z" fill="var(--{color})"/></marker></defs>')


def slot(x, y, width, name, note, color):
    return (f'<rect x="{x}" y="{y}" width="{width}" height="38" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
            f'<text x="{x + 12}" y="{y + 24}" font-size="13.5" font-weight="650" fill="var(--svg-ink)">{name}</text>'
            f'<text x="{x + width - 24}" y="{y + 24}" text-anchor="end" font-size="12.5" fill="var(--svg-ink)">{note}</text>')


def link(path, x, y, tip):
    return (f'<circle cx="{x}" cy="{y}" r="4" fill="var(--arrow)"/>'
            f'<path d="{path}" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#{tip})"/>')


D["50c7d2ae-1f96"] = """<h1>A reference points to the owner, and owns nothing</h1>
<svg viewBox="0 0 628 172" width="628" height="172">""" + marker("ref1") + "".join([
    line_of(2, 14, "let reader = &amp;name;", 13.5, "ink", 650, CODE),
    line_of(2, 46, "The reference", 13, "muted", 650), line_of(200, 46, "The owner", 13, "muted", 650),
    line_of(418, 46, "Heap: the text", 13, "muted", 650),
    slot(2, 58, 140, "reader", "address", "green"), slot(200, 58, 160, "name", "address, 7, 7", "blue"),
    cells(418, 58, list("app.log"), "acc", 30),
    link("M130 77 H198", 130, 77, "ref1"), link("M348 77 H416", 348, 77, "ref1"),
    line_of(2, 130, "When reader goes out of scope, nothing is given back."),
    line_of(2, 150, "The text is given back when name, its owner, goes out of scope."),
]) + "</svg>"


# Chapter 6: why a Vec can't grow while an element is borrowed
def names_list(x, y, names, color, gone=False):
    dash = ' stroke-dasharray="4 3"' if gone else ""
    ink = "muted" if gone else "ink"
    return "".join(
        f'<rect x="{x + i * 88}" y="{y}" width="88" height="38" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"{dash}/>'
        f'<text x="{x + i * 88 + 44}" y="{y + 24}" text-anchor="middle" font-size="12.5" fill="var(--svg-{ink})">{n}</text>'
        for i, n in enumerate(names))


D["b96e3f08-d4a1"] = """<h1>What could go wrong if push were allowed</h1>
<svg viewBox="0 0 628 342" width="628" height="342">""" + marker("ref2") + marker("bad", "svg-red") + "".join([
    line_of(2, 14, "Before: the list is full", 13, "muted", 650), line_of(280, 14, "Heap", 13, "muted", 650),
    slot(2, 26, 170, "names", "address, 2, 2", "blue"), slot(2, 96, 170, "first", "address", "green"),
    names_list(280, 26, ["app.log", "db.log"], "acc"),
    link("M160 45 H278", 160, 45, "ref2"), link("M160 115 H324 V66", 160, 115, "ref2"),
    '<path d="M0 154 H628" stroke="var(--divider)" stroke-width="1"/>',
    line_of(2, 180, "After push: the list has moved to a bigger piece", 13, "muted", 650),
    slot(2, 192, 170, "names", "address, 3, 4", "blue"), slot(2, 262, 170, "first", "address", "green"),
    names_list(280, 192, ["app.log", "db.log", "web.log"], "acc"),
    names_list(280, 262, ["given back", "given back"], "grey", gone=True),
    link("M160 211 H278", 160, 211, "ref2"),
    '<circle cx="160" cy="281" r="4" fill="var(--svg-red)"/><path d="M160 281 H278" fill="none" stroke="var(--svg-red)" stroke-width="1.5" marker-end="url(#bad)"/>',
    line_of(2, 328, "first would still hold the old address. Rust refuses to compile the push, so this can't happen."),
]) + "</svg>"


# Chapter 6: a reborrow over time
def borrow_lanes(lines, lanes, top=34, height=36, left=330, width=100):
    """Code down the left, and one lane per variable: 1 is usable, 0 is lent out, or (color, dash, label)."""
    parts = []
    for i, text in enumerate(lines):
        y = top + i * height
        parts.append(f'<path d="M0 {y} H628" stroke="var(--divider)" stroke-width="1"/>' + line_of(2, y + 23, text, 12.5, "ink", 400, CODE))
    for n, (name, runs) in enumerate(lanes):
        x = left + n * width
        parts.append(line_of(x + 45, 18, name, 13, "ink", 650).replace("<text ", '<text text-anchor="middle" '))
        for start, end, usable in runs:
            color, dash, label = usable if isinstance(usable, tuple) else (
                ("green", "", "in use") if usable else ("grey", ' stroke-dasharray="4 3"', "lent out"))
            y, h = top + start * height + 3, (end - start + 1) * height - 6
            parts.append(f'<rect x="{x}" y="{y}" width="90" height="{h}" rx="6" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"{dash}/>'
                         f'<text x="{x + 45}" y="{y + h / 2 + 4}" text-anchor="middle" font-size="12" fill="var(--svg-{"ink" if usable else "muted"})">{label}</text>')
    return "".join(parts)


D["6fa2d815-03ce"] = """<h1>A reborrow is a loan on top of a loan</h1>
<svg viewBox="0 0 628 290" width="628" height="290">""" + borrow_lanes(
    ["let mut name = String::from(…);", "let editor = &amp;mut name;", "let other = &amp;mut *editor;",
     'other.push_str(".old");', 'editor.push_str(".gz");', 'println!("{name}");'],
    [("name", [(0, 0, 1), (1, 4, 0), (5, 5, 1)]),
     ("editor", [(1, 1, 1), (2, 3, 0), (4, 4, 1)]),
     ("other", [(2, 3, 1)])]) + line_of(2, 278, "On every line, only one of the three can be used.") + "</svg>"


# Chapter 6: the lifetimes of two texts and a reference to one of them
LIVES = ("blue", "", "lives")
D["d74b19e6-a03f"] = """<h1>The result is valid only while both inputs are</h1>
<svg viewBox="0 0 628 346" width="628" height="346">""" + borrow_lanes(
    ["let first = String::from(…);", "let winner;", "{", "    let second = String::from(…);",
     "    winner = longer(&amp;first, &amp;second);", "}", 'println!("{winner}");'],
    [("first", [(0, 6, LIVES)]), ("second", [(3, 4, LIVES)]),
     ("winner", [(4, 4, ("green", "", "valid")), (5, 6, ("warm", ' stroke-dasharray="4 3"', "not valid"))])],
).replace("<text ", '<text xml:space="preserve" ') + line_of(2, 314, "winner may refer to second, and second is dropped at the inner closing brace.") \
    + line_of(2, 334, "The last line uses winner after that, so the program doesn't compile.") + "</svg>"


# Chapter 6: the same borrow under the old rule and the new one
BORROWED = ("green", "", "borrowed")
TOO_LONG = ("warm", ' stroke-dasharray="4 3"', "still borrowed")
D["0e95b7c4-d26a"] = """<h1>How long first borrows the list</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + borrow_lanes(
    ["let mut names = vec![…];", "let first = &amp;names[0];", 'println!("{first}");',
     "names.push(String::from(…));", 'println!("{}", names.len());', "}"],
    [("Before", [(1, 2, BORROWED), (3, 5, TOO_LONG)]), ("Now", [(1, 2, BORROWED)])], left=390, width=110,
) + line_of(2, 278, "Before: the borrow ran to the closing brace, so push was an error.") \
    + line_of(2, 298, "Now: it ends at the last use of first, so push is fine.") + "</svg>"


# Chapter 6: what a closure holds for each way of capturing
def capture(y, code, holds, color, variable_name, note, path, gone=False):
    target = (f'<rect x="440" y="{y + 12}" width="186" height="38" fill="var(--{"grey" if gone else "blue"}-bg)" stroke="var(--{"grey" if gone else "blue"}-border)" '
              f'stroke-width="1.5"{" stroke-dasharray=" + chr(34) + "4 3" + chr(34) if gone else ""}/>'
              f'<text x="452" y="{y + 36}" font-size="13.5" font-weight="650" fill="var(--svg-{"muted" if gone else "ink"})">{variable_name}</text>'
              f'<text x="614" y="{y + 36}" text-anchor="end" font-size="12" fill="var(--svg-muted)">{"can&#39;t be used" if gone else "still the owner"}</text>')
    arrow = "" if gone else link(f"M360 {y + 31} H438", 360, y + 31, "cap")
    return (line_of(2, y, code, 12.5, "ink", 650, CODE) + slot(2, y + 12, 370, "The closure holds", holds, color)
            + target + arrow + line_of(2, y + 70, note))


D["8c3de592-70b1"] = """<h1>What a closure holds</h1>
<svg viewBox="0 0 628 306" width="628" height="306">""" + marker("cap") + "".join([
    capture(14, "|line: &amp;str| line.contains(&amp;word)", "a shared reference", "green", "word", "Others can read word too.", ""),
    '<path d="M0 98 H628" stroke="var(--divider)" stroke-width="1"/>',
    capture(122, "|| errors += 1", "a mutable reference", "warm", "errors", "Nobody else can use errors until the last call.", ""),
    '<path d="M0 206 H628" stroke="var(--divider)" stroke-width="1"/>',
    capture(230, "move |line: &amp;str| line.contains(&amp;word)", "the String itself", "acc", "word", "The closure is the owner now, and drops the String when it's dropped.", "", gone=True),
]) + "</svg>"


# Project A after Chapter 6
D["b2f81ce4-39d7"] = ("<h1>Project A after Chapter 6: who owns what</h1>" + DOWN.join([
    band("src/main.rs",
         box("main", "Owns the arguments, the <b>Command</b> and the <b>Report</b>, and lends each one to the next step", "blue")),
    band("src/command.rs",
         box("Command::from_args", "Borrows the arguments, and hands over a <b>Command</b> with its own copy of the path", "blue")),
    band("The front end: src/cli.rs",
         box("run", "Borrows the <b>Command</b>. Owns the text while it's being counted", "blue"),
         box("read_input", "Borrows the <b>Config</b>, and hands over the text", "blue"),
         box("version", "Returns a reference to text that's part of the program", "acc")),
    band("The core: src/stats.rs",
         box("count", "Borrows the text, and returns numbers that don't refer to it", "blue")),
    band("src/report.rs",
         box("Report", "Owns its <b>Counts</b>. The version is now a reference", "acc"),
         box("Report::to_text", "Borrows the report, and hands over a new <b>String</b>", "blue")),
]) + '<div class="lbl" style="margin:16px 0 5px">Still to come</div><div class="row">'
    + later("Words, search", "Chapter 7") + later("JSON and CSV", "Chapter 8") + later("freq", "Chapter 9")
    + later("Clear errors", "Chapter 10") + later("tui", "Chapter 11")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter changed. Blue was there already. Dashed boxes are planned.</div>')


# Chapter 7: concept map
D["e94c07b3-5a1d"] = "<h1>Chapter 7 at a glance: text, and views of it</h1>" + DOWN.join([
    band("Who owns the text? (7.1)",
         box("Literal", "Text that's part of the program", "blue"),
         box("String", "Text that a value owns, and that can grow", "blue"),
         box("&amp;str", "A view of text that something else owns", "blue")),
    band("What's inside it? (7.2 and 7.3)",
         box("UTF-8", "A character takes one to four bytes, so positions need care", "acc"),
         box("Slices", "A view of part of a text or a list, without a copy", "acc")),
    band("At the edges (7.4 and 7.5)",
         box("Performance", "Which operations copy text, and how to avoid it", "warm"),
         box("Bytes and encodings", "Data that may not be valid text", "warm")),
    band("Your own types (7.6)",
         box("String-like types", "Text with a rule of its own, such as a name that's never empty", "grey")),
    band("Put it together (7.7)",
         box("Words and search in textkit", "More counts for <b>stats</b>, and matching lines borrowed from the input", "green")),
])


# Chapter 7: a literal, a String and a &str in memory
D["3fa6d18c-72e0"] = """<h1>Three variables, and two copies of the text</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + marker("str1") + "".join([
    line_of(2, 14, "Stack: the variables", 13, "muted", 650),
    line_of(400, 14, "In the program", 13, "muted", 650),
    slot(2, 26, 270, "literal: &amp;str", "address, 7", "green"),
    cells(400, 26, list("app.log"), "grey", 30),
    line_of(400, 82, "Can't be changed"),
    line_of(400, 112, "Heap", 13, "muted", 650),
    slot(2, 124, 270, "owned: String", "address, 7, 7", "blue"),
    cells(400, 124, list("app.log"), "acc", 30),
    line_of(400, 180, "Given back when owned is dropped"),
    slot(2, 194, 270, "borrowed: &amp;str", "address, 7", "green"),
    link("M260 45 H398", 260, 45, "str1"), link("M260 143 H398", 260, 143, "str1"),
    link("M260 213 H330 V155 H398", 260, 213, "str1"),
    line_of(2, 268, "A &amp;str is an address and a length, wherever the text is. A String also has a capacity."),
    line_of(2, 288, "borrowed leads straight to the text, not to the variable owned."),
]) + "</svg>"


# Chapter 7: the characters and bytes of a word
def byte_map(chars, unit=84, left=100):
    parts, at = [], 0
    for char in chars:
        data = char.encode()
        color, x = "acc" if len(data) > 1 else "blue", left + at * unit
        parts.append(f'<rect x="{x}" y="4" width="{unit * len(data)}" height="38" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
                     + line_of(x + unit * len(data) / 2, 29, char, 16, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '))
        parts.append(cells(x, 54, [str(b) for b in data], color, unit))
        for i in range(len(data)):
            parts.append(boundary(x + i * unit, at + i, i == 0))
        at += len(data)
    return "".join(parts) + boundary(left + at * unit, at, True)


def boundary(x, position, good):
    color, dash = ("arrow", "") if good else ("svg-red", ' stroke-dasharray="4 3"')
    return (f'<path d="M{x} 98 V116" stroke="var(--{color})" stroke-width="1.5"{dash}/>'
            f'<text x="{x}" y="132" text-anchor="middle" font-size="13" font-weight="650" fill="var(--{color})">{position}</text>')


D["a5c83e19-0d74"] = """<h1>Five characters, six bytes</h1>
<svg viewBox="0 0 628 196" width="628" height="196">""" + "".join([
    line_of(2, 28, "Characters", 13, "muted", 650), line_of(2, 78, "Bytes", 13, "muted", 650),
    line_of(2, 132, "Positions", 13, "muted", 650), byte_map("naïve"),
    line_of(2, 168, "A text can be cut at 0, 1, 2, 4, 5 and 6. Those are the character boundaries."),
    line_of(2, 188, "Position 3 (dashed) is inside ï, so cutting there is an error."),
]) + "</svg>"


# Chapter 7: a slice of a Vec
def counted(x, y, count, width):
    return "".join(line_of(x + (i + 0.5) * width, y, str(i), 12).replace("<text ", '<text text-anchor="middle" ') for i in range(count))


D["6eb2f947-c1d8"] = """<h1>Two variables, and one list of sizes</h1>
<svg viewBox="0 0 628 228" width="628" height="228">""" + marker("slice1") + "".join([
    line_of(2, 14, "Stack: the variables", 13, "muted", 650), line_of(368, 14, "Heap: the sizes", 13, "muted", 650),
    slot(2, 26, 270, "sizes: Vec&lt;u64&gt;", "address, 4, 4", "blue"),
    slot(2, 128, 270, "middle: &amp;[u64]", "address, 2", "green"),
    cells(368, 26, ["120", "", "", "96"], "acc", 64).replace(' stroke-dasharray="4 3"', ""),
    cells(432, 26, ["80", "4200"], "green", 64),
    link("M260 45 H366", 260, 45, "slice1"), link("M260 147 H440 V66", 260, 147, "slice1"),
    counted(368, 80, 4, 64), line_of(290, 80, "In sizes", 12),
    counted(432, 100, 2, 64), line_of(290, 100, "In middle", 12),
    line_of(2, 198, "middle is an address and a length. It leads into the list that sizes owns."),
    line_of(2, 218, "Each slice counts from 0, so middle[0] is the same number as sizes[1]."),
]) + "</svg>"


# Chapter 7: a String that outgrows its piece of the heap
def growth(y, used, room, note):
    unit = 7
    return (f'<rect x="90" y="{y}" width="{room * unit}" height="30" fill="var(--bg)" stroke="var(--acc-border)" stroke-width="1.5" stroke-dasharray="4 3"/>'
            f'<rect x="90" y="{y}" width="{used * unit}" height="30" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>'
            + line_of(2, y + 20, f"{room} bytes", 13, "ink", 650) + line_of(90 + room * unit + 12, y + 20, note))


D["b07d3ae6-94f1"] = """<h1>Each time it's full, the text moves to a bigger piece</h1>
<svg viewBox="0 0 628 246" width="628" height="246">""" + "".join([
    line_of(2, 14, "Capacity", 13, "muted", 650), line_of(90, 14, "The text on the heap", 13, "muted", 650),
    growth(26, 8, 8, "Full"),
    growth(68, 8, 16, "8 bytes copied, and room for 8 more"),
    growth(110, 16, 32, "16 bytes copied, and room for 16 more"),
    growth(152, 32, 64, ""),
    line_of(90 + 48 * 7, 172, "32 copied, room for 32").replace("<text ", '<text text-anchor="middle" '),
    line_of(2, 216, "Solid: the bytes in use right after the move. Dashed: free room."),
    line_of(2, 236, "The room doubles each time, so moves get rarer as the text gets longer."),
]) + "</svg>"


# Chapter 7: timings from joining.csv, made by the joining example in book-examples
TIMES = [row.split(",") for row in (Path(__file__).parent / "joining.csv").read_text().split()]


def timing(name):
    return [(int(count), float(time) / 1000) for way, count, time in TIMES if way == name and int(count) <= 10_000]


def time_line(name, label, color):
    points = [(70 + count * 0.046, 246 - time * 7) for count, time in timing(name)]
    path = " L".join(f"{x:.1f} {y:.1f}" for x, y in points)
    dots = "".join(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="5" fill="var(--{color})" stroke="var(--bg)" stroke-width="2"/>' for x, y in points)
    x, y = points[-1]
    return (f'<path d="M{path}" fill="none" stroke="var(--{color})" stroke-width="2" stroke-linejoin="round"/>{dots}'
            + line_of(x + 14, y - 13, label, 13, "ink", 650) + line_of(x + 14, y + 4, f"{timing(name)[-1][1]:.2g} ms", 12.5))


D["4d9e60c2-b83f"] = """<h1>Time to join lines into one text</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + "".join([
    line_of(2, 14, "Milliseconds", 12),
    "".join(f'<path d="M70 {246 - ms * 7} H530" stroke="var(--divider)" stroke-width="1"/>'
            + line_of(60, 250 - ms * 7, str(ms), 12).replace("<text ", '<text text-anchor="end" ') for ms in (0, 10, 20, 30)),
    "".join(line_of(70 + n * 0.046, 268, f"{n:,}", 12).replace("<text ", '<text text-anchor="middle" ') for n in range(0, 10_001, 2000)),
    line_of(300, 290, "Lines, 40 bytes each", 12).replace("<text ", '<text text-anchor="middle" '),
    time_line("rebuild", "rebuild", "svg-acc"), time_line("append", "append", "svg-blue"),
]) + "</svg>"


# Chapter 7: the same bytes in two encodings
def decoded(x, y, text, good):
    color, dash, ink = ("green", "", "ink") if good else ("warm", ' stroke-dasharray="4 3"', "muted")
    return (f'<rect x="{x}" y="{y}" width="140" height="38" rx="6" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"{dash}/>'
            f'<text x="{x + 70}" y="{y + 24}" text-anchor="middle" font-size="13.5" font-weight="650" fill="var(--svg-{ink})">{text}</text>')


D["c7f1a842-3e6b"] = """<h1>What the bytes mean depends on the encoding</h1>
<svg viewBox="0 0 628 226" width="628" height="226">""" + marker("enc") + "".join([
    line_of(2, 14, "The bytes", 13, "muted", 650), line_of(320, 14, "Read as UTF-8", 13, "muted", 650),
    line_of(484, 14, "Read as Latin-1", 13, "muted", 650),
    line_of(2, 44, "Written as UTF-8", 12), cells(2, 52, ["99", "97", "102", "195", "169"], "blue", 50),
    '<path d="M262 71 H310" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#enc)"/>',
    decoded(320, 52, "café", True), decoded(484, 52, "cafÃ©", False),
    line_of(2, 120, "Written as Latin-1", 12), cells(2, 128, ["99", "97", "102", "233"], "blue", 50),
    '<path d="M212 147 H310" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#enc)"/>',
    decoded(320, 128, "an error", False), decoded(484, 128, "café", True),
    line_of(2, 198, "Only the wrong UTF-8 reading is noticed. Latin-1 accepts any bytes, even when the"),
    line_of(2, 216, "result makes no sense."),
]) + "</svg>"


# Chapter 7: every ServiceName goes through new
def gate(x, y, width, text, color, dash=""):
    return (f'<rect x="{x}" y="{y}" width="{width}" height="38" rx="6" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"{dash}/>'
            + line_of(x + width / 2, y + 24, text, 12.5, "ink", 400, CODE).replace("<text ", '<text text-anchor="middle" xml:space="preserve" '))


def flow(path):
    return f'<path d="{path}" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#gate)"/>'


D["f2a6d05b-71c9"] = """<h1>One way in, so the rule always holds</h1>
<svg viewBox="0 0 628 218" width="628" height="218">""" + marker("gate") + "".join([
    line_of(2, 14, "Any text", 13, "muted", 650), line_of(206, 14, "The only way in", 13, "muted", 650),
    line_of(434, 14, "What comes out", 13, "muted", 650),
    gate(2, 26, 130, '" Web-1 "', "grey"), gate(2, 78, 130, '"web-1"', "grey"), gate(2, 130, 130, '"   "', "grey"),
    '<rect x="206" y="26" width="154" height="142" rx="9" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(283, 56, "ServiceName::new", 12.5, "ink", 650, CODE).replace("<text ", '<text text-anchor="middle" '),
    "".join(line_of(283, 84 + i * 22, t, 12).replace("<text ", '<text text-anchor="middle" ')
            for i, t in enumerate(["removes outer spaces", "refuses an empty name", "changes to lowercase"])),
    flow("M132 45 H204"), flow("M132 97 H204"), flow("M132 149 H204"),
    gate(434, 52, 192, 'ServiceName("web-1")', "green"), gate(434, 130, 192, "None", "warm", ' stroke-dasharray="4 3"'),
    flow("M360 71 H432"), flow("M360 149 H432"),
    line_of(2, 206, "The first two give the same name. Code that has a ServiceName never needs to check it again."),
]) + "</svg>"


# Project A after Chapter 7
D["0c8d35f1-a96e"] = ("<h1>Project A after Chapter 7: textkit searches</h1>" + DOWN.join([
    band("src/main.rs",
         box("main", "Now owns the <b>input</b> as well, so the results can borrow from it", "acc")),
    band("src/command.rs",
         box("Command", "<b>Stats</b>, with a Config<br><b>Version</b>", "blue"),
         box("Search", "A new variant, with the text to look for and a Config", "acc")),
    band("The front end: src/cli.rs",
         box("read_input", "Takes the <b>Command</b>, and hands the input to <b>main</b>", "acc"),
         box("run", "Borrows the <b>Command</b> and the input, and returns a <b>Report</b>", "acc")),
    band("The core: src/stats.rs and src/search.rs",
         box("count", "Lines and bytes, and now <b>words</b> and <b>characters</b> too", "acc"),
         box("search", "Returns a <b>Match</b> for each line it finds. The line is a slice of the input", "acc")),
    band("src/report.rs",
         box("Report::to_text", "Shows the counts, or one line for each <b>Match</b>", "acc")),
]) + '<div class="lbl" style="margin:16px 0 5px">Still to come</div><div class="row">'
    + later("JSON and CSV", "Chapter 8") + later("freq", "Chapter 9")
    + later("Clear errors", "Chapter 10") + later("tui", "Chapter 11")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added or changed. Blue was there already. Dashed boxes are planned.</div>')


# Chapter 8: concept map
D["91b5e0c7-2d4f"] = "<h1>Chapter 8 at a glance: one piece of code, many types</h1>" + DOWN.join([
    band("Write it once (8.1)",
         box("Generics", "Functions and types that leave a type open, to be filled in later", "blue")),
    band("Say what a type can do (8.2 and 8.3)",
         box("Traits", "A named set of methods that a type can implement", "acc"),
         box("Trait bounds", "Generic code that accepts only types with certain traits", "acc")),
    band("Keep it readable (8.4)",
         box("Associated types and aliases", "Types that belong to a trait, and short names for long types", "warm")),
    band("Other ways to choose (8.5 and 8.6)",
         box("Trait objects", "The type is chosen while the program runs", "grey"),
         box("Const generics", "Code that's generic over a number, such as a length", "grey")),
    band("Put it together (8.7)",
         box("Sources and formats in textkit", "Input from a file or standard input, and output as text, JSON or CSV", "green")),
])


# Chapter 8: monomorphization
def copy_of(call, signature, cls):
    return (f'<div style="flex:1"><div class="box grey c"><span class="mono">{call}</span></div>{DOWN}'
            f'<div class="box {cls}"><span class="b">{signature[0]}</span><br><span class="mono">{signature[1]}</span></div></div>')


D["d3a8f61e-70b4"] = ("<h1>One function in the source, one copy for each type</h1>"
    '<div class="lbl" style="margin-bottom:5px">What you write</div>'
    '<div class="box acc c"><span class="mono">fn first_and_last&lt;T&gt;(items: &amp;[T]) -&gt; Option&lt;(&amp;T, &amp;T)&gt;</span></div>'
    '<div class="lbl" style="margin:14px 0 5px">How it\'s called, and what the compiler makes of it</div><div class="row">'
    + copy_of("first_and_last(&amp;sizes)", ("The copy for i32", "(items: &amp;[i32])<br>-&gt; Option&lt;(&amp;i32, &amp;i32)&gt;"), "blue")
    + copy_of("first_and_last(&amp;names)", ("The copy for String", "(items: &amp;[String])<br>-&gt; Option&lt;(&amp;String, &amp;String)&gt;"), "green")
    + '</div><div class="s" style="margin-top:12px">Both copies end up in the program. A type that you never use gets no copy.</div>')


# Chapter 8: a trait and two types that implement it
def methods(title, rows):
    return (f'<div style="flex:1"><div class="lbl" style="margin-bottom:5px">{title}</div><div class="col" style="gap:7px">' + "".join(
        f'<div class="box {cls}" style="padding:7px 10px"><span class="mono">{name}</span><br><span class="s">{note}</span></div>'
        for name, note, cls in rows) + '</div></div>')


D["5b7e2c94-a1f0"] = "<h1>One trait, two types</h1>" + '<div class="row" style="gap:14px">' + "".join([
    methods("trait Check", [
        ("name", "Required", "acc"), ("is_ok", "Required", "acc"), ("report", "Has a default", "blue")]),
    methods("impl Check for Service", [
        ("name", "Its own code", "green"), ("is_ok", "Is it running?", "green"), ("report", "The default from the trait", "blue")]),
    methods("impl Check for Disk", [
        ("name", "Its own code", "green"), ("is_ok", "Is it under 90% full?", "green"), ("report", "Its own code, not the default", "green")]),
]) + ('</div><div class="s" style="margin-top:12px">Orange has no code yet. Blue is written once, in the trait. '
      'Green is written for one type.</div>')


# Chapter 8: the orphan rule
def rule_row(label, *boxes):
    return (f'<div class="row" style="margin-top:10px"><div class="lbl" style="width:110px;flex:none;align-self:center">{label}</div>'
            + "".join(boxes) + '</div>')


D["e60f9d3b-48c7"] = ("<h1>Which traits can you implement for which types?</h1>"
    '<div class="row"><div style="width:110px;flex:none"></div><div class="lbl" style="flex:1">Your type</div>'
    '<div class="lbl" style="flex:1">Somebody else\'s type</div></div>'
    + rule_row("Your trait", box("Allowed", '<span class="mono">impl Check for Disk</span>', "green"),
               box("Allowed", '<span class="mono">impl LogText for str</span>', "green"))
    + rule_row("Somebody else's trait", box("Allowed", '<span class="mono">impl Add&lt;usize&gt; for LineIndex</span>', "green"),
               box("Error E0117", '<span class="mono">impl Display for Vec&lt;String&gt;</span>', "warm"))
    + '<div class="s" style="margin-top:12px">"Yours" means defined in the crate you\'re writing. The standard library is somebody else\'s.</div>')


# Chapter 8: the two sides of a trait bound
D["2c8d4fa6-03be"] = ("<h1>A bound is checked on both sides</h1>"
    '<div class="box acc c"><span class="mono">fn larger&lt;T: PartialOrd&gt;(first: T, second: T) -&gt; T</span></div>'
    '<div class="row" style="gap:14px;margin-top:14px">'
    + methods("The caller has to meet the bound", [
        ("larger(120, 48)", "Fine: numbers can be compared", "green"),
        ("larger(web, db)", "Error E0277: Service doesn't have PartialOrd", "warm")])
    + methods("The body may use the bound, and no more", [
        ("first &gt; second", "Fine: PartialOrd allows it", "green"),
        ('println!("{first}")', "Error E0277: T may not have Display", "warm")])
    + '</div><div class="s" style="margin-top:12px">Neither side looks at the other. The signature is all they share.</div>')


# Chapter 8: an associated type is filled in by each implementation
def format_lane(name, record, cls):
    return (f'<div style="flex:1">{DOWN}<div class="box {cls} c"><span class="b">impl LineFormat for {name}</span><br>'
            f'<span class="mono">type Record = {record};</span></div>{DOWN}'
            f'<div class="box grey c"><span class="mono">parse_all(&amp;{name}, log)</span><br><span class="s">returns</span> '
            f'<span class="mono">Vec&lt;{record}&gt;</span></div></div>')


D["a7036be9-5dc1"] = ("<h1>The trait leaves a blank, and each type fills it in</h1>"
    '<div class="box acc c"><span class="b">trait LineFormat</span><br><span class="mono">type Record;</span></div>'
    '<div class="row">' + format_lane("Sizes", "u64", "blue") + format_lane("Levels", "String", "green")
    + '</div><div class="s" style="margin-top:12px">parse_all is written once, with Vec&lt;F::Record&gt; as its result. Choosing the format also chooses the record.</div>')


# Chapter 8: trait objects and their vtables
def trait_object(y, label, value, methods, color, tip):
    return "".join([
        line_of(2, y, label, 13, "muted", 650, CODE),
        slot(2, y + 10, 178, "value", "address", "acc"), slot(2, y + 48, 178, "vtable", "address", "acc"),
        slot(262, y + 4, 364, *value, color),
        "".join(slot(262 + i * 122, y + 52, 120, name, "", "grey") + line_of(274 + i * 122, y + 108, note, 11.5)
                for i, (name, note) in enumerate(methods)),
        link(f"M168 {y + 29} H260", 168, y + 29, tip), link(f"M168 {y + 67} H260", 168, y + 67, tip),
    ])


D["f81c6a07-e2d5"] = """<h1>A &amp;dyn Check is two addresses</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + marker("vtab") + "".join([
    trait_object(14, "items[0]: &amp;dyn Check", ("Service", 'name: "web-1", running: false'),
                 [("name", "for Service"), ("is_ok", "for Service"), ("report", "the default")], "blue", "vtab"),
    trait_object(160, "items[1]: &amp;dyn Check", ("Disk", 'name: "logs", percent_full: 93'),
                 [("name", "for Disk"), ("is_ok", "for Disk"), ("report", "for Disk")], "green", "vtab"),
    line_of(2, 290, "The gray boxes are the vtables. Each holds the address of every method of Check, for one type."),
]) + "</svg>"


# Chapter 8: a const parameter is settled by the type that the result is for
def field_call(x, width, color, call, reason, result):
    middle = x + width / 2
    return "".join([
        f'<path d="M{middle} 66 V94" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#len)"/>',
        f'<rect x="{x}" y="96" width="{width}" height="78" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>',
        line_of(x + 12, 118, call, 12.5, "ink", 650, CODE),
        line_of(x + 12, 140, reason[0]), line_of(x + 12, 160, reason[1]),
        f'<path d="M{middle} 176 V204" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#len)"/>',
        slot(x, 206, width, *result, color),
    ])


D["3d95a7e0-c1b8"] = """<h1>The result decides how many bytes are read</h1>
<svg viewBox="0 0 628 276" width="628" height="276">""" + marker("len") + "".join([
    line_of(2, 14, "The header: six bytes"),
    cells(64, 26, ["1", "0"], "blue", 70), cells(324, 26, ["44", "1", "0", "0"], "green", 70),
    field_call(2, 264, "blue", "field(bytes, 0)", ("u16::from_le_bytes takes a [u8; 2],", "so N is 2"), ("version", "1")),
    field_call(324, 280, "green", "field(bytes, 2)", ("u32::from_le_bytes takes a [u8; 4],", "so N is 4"), ("entries", "300")),
    line_of(2, 270, "The lowest byte comes first, so 44 and 1 make 44 + 1 × 256 = 300."),
]) + "</svg>"


# Chapter 8: Project A with its two traits
D["7a41d8c5-90ef"] = ("<h1>Project A after Chapter 8: textkit writes JSON and CSV</h1>" + DOWN.join([
    band("The front end: src/main.rs and src/cli.rs",
         box("parse_args", "Finds the format, then the <b>Command</b>", "acc"),
         box("read_input", "Reads from any <b>Source</b>", "acc"),
         box("run", "Returns a <b>Report</b>, as before", "blue")),
    band("src/source.rs: trait Source",
         box("StandardInput", "Reads standard input", "acc"),
         box("PathBuf", "Reads a file", "acc")),
    band("The core: src/stats.rs and src/search.rs",
         box("count", "Returns <b>Counts</b>", "blue"),
         box("search", "Returns a <b>Match</b> for each line it finds", "blue")),
    band("src/format.rs: trait Format",
         box("Text", "For people. The code was in <b>Report</b>", "acc"),
         box("Json", "For other programs", "acc"),
         box("Csv", "For spreadsheets", "acc")),
]) + '<div class="lbl" style="margin:16px 0 5px">Still to come</div><div class="row">'
    + later("freq", "Chapter 9") + later("Clear errors", "Chapter 10") + later("tui", "Chapter 11")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added or changed. Blue was there already. Dashed boxes are planned.</div>')


# Chapter 9: concept map
D["a1f74c26-e8d0"] = "<h1>Chapter 9 at a glance: where to keep things, and how to go through them</h1>" + DOWN.join([
    band("In a row (9.1 and 9.2)",
         box("Vec", "A list that grows at the end. The one to start with", "acc"),
         box("VecDeque and LinkedList", "Lists that can also change at the front", "blue")),
    band("By key, or by order (9.3 and 9.4)",
         box("HashMap and HashSet", "Look up a value by its key", "acc"),
         box("BTreeMap and BinaryHeap", "Keep keys sorted, or the largest item at hand", "blue")),
    band("Go through them (9.5 to 9.7)",
         box("Iterators", "Supply items one at a time, only when asked", "warm"),
         box("Adapters and consumers", "Filter, change, count and collect", "warm"),
         box("IntoIterator", "What a <b>for</b> loop uses", "warm")),
    band("Build and choose (9.8 and 9.9)",
         box("Your own collection", "A type that others can loop over", "grey"),
         box("Choosing", "Which collection suits which job", "grey")),
    band("Put it together (9.10)",
         box("freq in textkit", "Counts words in a HashMap, and ranks them with iterators", "green")),
])


# Chapter 9: the length and the capacity of a Vec
def room(y, code, used, capacity, note):
    return (line_of(2, y + 24, code, 12.5, "ink", 400, CODE)
            + cells(224, y, [str(size) for size in used] + [""] * (capacity - len(used)), "acc", 37).replace('font-size="14"', 'font-size="12.5"')
            + line_of(534, y + 16, f"length {len(used)}", 12, "ink", 650) + line_of(534, y + 33, note))


D["6b03e9d7-52fc"] = """<h1>The length is what's there, and the capacity is the room</h1>
<svg viewBox="0 0 628 324" width="628" height="324">""" + "".join([
    line_of(2, 14, "After this line", 13, "muted", 650), line_of(224, 14, "The list's piece of the heap", 13, "muted", 650),
    line_of(2, 50, "let mut sizes = Vec::new();", 12.5, "ink", 400, CODE), line_of(224, 50, "No piece yet"),
    line_of(534, 42, "length 0", 12, "ink", 650), line_of(534, 59, "capacity 0"),
    room(76, "sizes.push(120);", [120], 4, "capacity 4"),
    room(126, "sizes.push(96);", [120, 80, 4200, 96], 4, "capacity 4"),
    room(176, "sizes.push(310);", [120, 80, 4200, 96, 310], 8, "capacity 8"),
    room(226, "sizes.clear();", [], 8, "capacity 8"),
    line_of(2, 296, "Solid boxes are items, and dashed ones are free room. Only the first push and the one of 310 ask for"),
    line_of(2, 314, "memory, and the second of them moves the four items. clear drops the items, but keeps the room."),
]) + "</svg>"


# Chapter 9: two ways to remove an item
def file_cells(y, names, colors):
    return "".join(cells(92 + i * 100, y, [name], color, 100).replace('font-size="14"', 'font-size="12.5"')
                   for i, (name, color) in enumerate(zip(names, colors)))


def shift(x1, x2, y):
    return (f'<path d="M{x1} {y} L{x2} {y + 30}" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#shift)"/>')


D["d81c5a4f-07e3"] = """<h1>Two ways to take out the second item</h1>
<svg viewBox="0 0 628 322" width="628" height="322">""" + marker("shift") + "".join([
    line_of(2, 14, "names.remove(1)", 13.5, "ink", 650, CODE),
    line_of(2, 50, "Before"), file_cells(26, ["app.log", "db.log", "web.log", "old.log", "new.log"], ["blue", "warm", "acc", "acc", "acc"]),
    shift(342, 248, 66), shift(442, 348, 66), shift(542, 448, 66),
    line_of(2, 122, "After"), file_cells(98, ["app.log", "web.log", "old.log", "new.log", ""], ["blue", "acc", "acc", "acc", "grey"]),
    '<path d="M0 154 H628" stroke="var(--divider)" stroke-width="1"/>',
    line_of(2, 180, "names.swap_remove(1)", 13.5, "ink", 650, CODE),
    line_of(2, 216, "Before"), file_cells(192, ["app.log", "db.log", "web.log", "old.log", "new.log"], ["blue", "warm", "blue", "blue", "acc"]),
    shift(542, 248, 232),
    line_of(2, 288, "After"), file_cells(264, ["app.log", "new.log", "web.log", "old.log", ""], ["blue", "acc", "blue", "blue", "grey"]),
]) + ('</svg><div class="s" style="margin-top:8px">Yellow is taken out, orange moves, and blue stays where it is. '
      'remove keeps the order. swap_remove moves only one item, however long the list is.</div>')


# Chapter 9: a VecDeque reuses the room at the start
def ring(y, code, names, first, note):
    """Four slots with the item in each, or "" for free room, and the slot where the queue starts."""
    middle = 224 + first * 100 + 50
    return "".join([
        line_of(2, y + 44, code, 12.5, "ink", 400, CODE),
        line_of(middle, y + 8, "front", 12, "ink", 650).replace("<text ", '<text text-anchor="middle" '),
        "".join(cells(224 + i * 100, y + 20, [name], "grey" if not name else "green" if name == "new.log" else "acc", 100)
                .replace('font-size="14"', 'font-size="12.5"') for i, name in enumerate(names)),
        line_of(224, y + 76, note),
    ])


D["4e8a1c73-d92b"] = """<h1>A VecDeque goes around in a circle</h1>
<svg viewBox="0 0 628 346" width="628" height="346">""" + "".join([
    line_of(2, 14, "After this line", 13, "muted", 650), line_of(224, 14, "Its piece of the heap, with room for 4", 13, "muted", 650),
    ring(30, "VecDeque::from([…])", ["app.log", "db.log", "web.log", "old.log"], 0, "Full"),
    ring(126, "pop_front(), twice", ["", "", "web.log", "old.log"], 2, "Nothing moves. The front is now further along"),
    ring(222, 'push_back("new.log")', ["new.log", "", "web.log", "old.log"], 2, "Past the last place, it goes on at the first"),
    line_of(2, 338, "The order is web.log, old.log, new.log, although new.log comes first in memory."),
]) + "</svg>"


# Chapter 9: side by side, or one by one
def node(x, y, name):
    return "".join([
        f'<rect x="{x}" y="{y}" width="118" height="56" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
        line_of(x + 59, y + 22, name, 12.5, "ink", 650).replace("<text ", '<text text-anchor="middle" '),
        f'<path d="M{x} {y + 32} H{x + 118} M{x + 59} {y + 32} V{y + 56}" stroke="var(--blue-border)" stroke-width="1"/>',
        line_of(x + 29, y + 48, "before", 11).replace("<text ", '<text text-anchor="middle" '),
        line_of(x + 89, y + 48, "after", 11).replace("<text ", '<text text-anchor="middle" '),
    ])


def both_ways(x1, y1, x2, y2):
    return (f'<path d="M{x1} {y1} L{x2} {y2}" fill="none" stroke="var(--arrow)" stroke-width="1.5" '
            'marker-start="url(#node)" marker-end="url(#node)"/>')


D["c37f05d8-6ba1"] = """<h1>Three names in a Vec, and in a LinkedList</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("node").replace('orient="auto"', 'orient="auto-start-reverse"') + "".join([
    line_of(2, 14, "Vec: one piece of the heap", 13, "muted", 650),
    cells(2, 26, ["app.log", "db.log", "web.log"], "acc", 118).replace('font-size="14"', 'font-size="12.5"'),
    '<path d="M0 88 H628" stroke="var(--divider)" stroke-width="1"/>',
    line_of(2, 114, "LinkedList: one piece for each item, anywhere on the heap", 13, "muted", 650),
    node(2, 130, "app.log"), node(250, 186, "db.log"), node(500, 138, "web.log"),
    both_ways(122, 166, 248, 206), both_ways(370, 206, 498, 172),
    line_of(2, 280, "Each item also holds the addresses of the ones before and after it."),
]) + "</svg>"


# Chapter 9: how a HashMap finds the place for a key
def centered(x, y, text, size=12, color="muted", weight=400, font="inherit"):
    return line_of(x, y, text, size, color, weight, font).replace("<text ", '<text text-anchor="middle" ')


def hashed(x, key, number, place, color):
    """A key, its hash, and an arrow to the place in the table."""
    target = place * 78.5 + 39
    return "".join([
        cells(x, 26, [key], color, 130).replace('font-size="14"', 'font-size="12.5"'),
        f'<path d="M{x + 65} 64 V92" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#hash)"/>',
        centered(x + 65, 110, number, 13.5, "ink", 650, CODE),
        f'<path d="M{x + 65} 118 L{target} 178" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#hash)"/>',
    ])


D["7f2b90e6-c41a"] = """<h1>The key itself tells you where to look</h1>
<svg viewBox="0 0 628 304" width="628" height="304">""" + marker("hash") + "".join([
    line_of(2, 14, "The keys, and the number that the hash function makes of each", 13, "muted", 650),
    hashed(2, "app.log", "2026", 2, "blue"), hashed(248, "web.log", "913", 1, "green"), hashed(494, "db.log", "4711", 7, "acc"),
    "".join(f'<rect x="{i * 78.5}" y="180" width="78.5" height="50" fill="var(--{c}-bg)" stroke="var(--{c}-border)" stroke-width="1.5"'
            + ('' if k else ' stroke-dasharray="4 3"') + '/>'
            + centered(i * 78.5 + 39, 201, k, 12.5, "ink", 650) + centered(i * 78.5 + 39, 219, v, 12) + centered(i * 78.5 + 39, 248, str(i))
            for i, (k, v, c) in enumerate([("", "", "grey"), ("web.log", "310", "green"), ("app.log", "4200", "blue")]
                                          + [("", "", "grey")] * 4 + [("db.log", "80", "acc")])),
    line_of(2, 276, "The table has 8 places. Divide the number by 8, and the remainder is the place: 4711 = 588 × 8 + 7."),
    line_of(2, 296, "To find db.log again, do the same sum, and look in place 7."),
]) + "</svg>"


# Chapter 9: what entry does
D["ba650d3e-98f7"] = ('<h1>entry looks once, and always ends with a value</h1>'
    '<div class="box acc c"><span class="mono">counts.entry(level)</span><br><span class="s">Looks for the key</span></div>'
    '<div class="row" style="gap:14px">'
    + "".join(f'<div style="flex:1">{DOWN}<div class="box {cls} c"><span class="b">{title}</span><br><span class="s">{body}</span></div></div>'
              for title, body, cls in [("The key is there", "<b>or_insert(0)</b> leaves the value alone", "blue"),
                                       ("The key isn't there", "<b>or_insert(0)</b> adds the key, with the value 0", "warm")])
    + f'</div>{DOWN}<div class="box green c"><span class="mono">*… += 1</span><br>'
    '<span class="s">Either way, you get a mutable reference to the value, and can add 1</span></div>')


# Chapter 9: finding a key in a B-tree
def tree_node(x, y, keys, found=""):
    return "".join(cells(x + i * 62, y, [key], "acc" if key == found else "blue", 62).replace('font-size="14"', 'font-size="12.5"')
                   for i, key in enumerate(keys))


def branch(x1, x2, color="svg-stroke", width=1.5):
    return f'<path d="M{x1} 66 L{x2} 116" fill="none" stroke="var(--{color})" stroke-width="{width}"/>'


D["2c71e9f4-a05d"] = """<h1>Looking for 12-07 in a B-tree</h1>
<svg viewBox="0 0 628 222" width="628" height="222">""" + "".join([
    branch(252, 64), branch(376, 564), branch(314, 314, "svg-acc", 2.5),
    tree_node(252, 28, ["12-04", "12-10"]),
    line_of(392, 44, "12-07 is between these two,"), line_of(392, 60, "so take the middle branch"),
    tree_node(2, 116, ["11-30", "12-02"]), tree_node(221, 116, ["12-05", "12-07", "12-09"], "12-07"), tree_node(502, 116, ["12-12", "12-14"]),
    centered(64, 174, "before 12-04"), centered(314, 174, "between the two"), centered(564, 174, "after 12-10"),
    line_of(2, 212, "From left to right, the keys are in order. The values, which aren't shown, are stored with them."),
]) + "</svg>"


# Chapter 9: a binary heap as a tree and as a list
def heap_item(x, y, number, name, color):
    return (f'<rect x="{x - 62}" y="{y}" width="124" height="40" rx="8" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
            + centered(x, y + 17, str(number), 13, "ink", 650) + centered(x, y + 32, name, 11.5))


JOBS = [(9, "restart web", "acc"), (7, "send alert", "blue"), (2, "rotate logs", "blue"), (5, "check disk", "blue")]
D["d94b6038-17ec"] = """<h1>No item is larger than the one above it</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + "".join([
    line_of(2, 14, "How to picture it", 13, "muted", 650),
    '<path d="M314 64 L200 90 M314 64 L428 90 M200 130 L110 156" stroke="var(--svg-stroke)" stroke-width="1.5"/>',
    "".join(heap_item(x, y, *job) for (x, y), job in zip([(314, 24), (200, 90), (428, 90), (110, 156)], JOBS)),
    line_of(400, 40, "The largest is always at the top"),
    '<path d="M0 214 H628" stroke="var(--divider)" stroke-width="1"/>',
    line_of(2, 238, "How it's stored: a list, row by row", 13, "muted", 650),
    "".join(cells(2 + i * 80, 250, [str(number)], color, 80) for i, (number, _, color) in enumerate(JOBS)),
    line_of(2, 310, "2 is stored before 5, so the list isn't sorted. Only the first place is certain."),
]) + "</svg>"


# Chapter 9: an iterator remembers how far it has come
def progress(y, call, result, done):
    """The three lines of the log, with those already handed out in gray."""
    lines = ["INFO start", "ERROR disk full", "INFO done"]
    return (line_of(2, y + 24, call, 12.5, "ink", 400, CODE)
            + "".join(cells(140 + i * 122, y, [text], "grey" if i < done else "blue", 122).replace('font-size="14"', 'font-size="12"')
                      for i, text in enumerate(lines))
            + line_of(520, y + 24, result, 12))


D["8b0d47c1-e3f6"] = """<h1>next hands out one item, and moves on</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + "".join([
    line_of(2, 14, "The call", 13, "muted", 650), line_of(140, 14, "What's still to come, in blue", 13, "muted", 650),
    line_of(520, 14, "What you get", 13, "muted", 650),
    progress(26, "log.lines()", "The iterator", 0), progress(72, "lines.next()", "Line 1", 1),
    progress(118, "lines.next()", "Line 2", 2), progress(164, "lines.next()", "Line 3", 3), progress(210, "lines.next()", "None", 3),
    line_of(2, 278, "The text itself never changes. Only the iterator does, because it remembers the place."),
]) + "</svg>"


# Chapter 9: one call to next, passed along a chain
def ask(x1, x2, y, text, back=False):
    start, end = (x2, x1) if back else (x1, x2)
    color = "svg-acc" if back else "arrow"
    return (f'<path d="M{start} {y} H{end}" fill="none" stroke="var(--{color})" stroke-width="1.5" marker-end="url(#{"give" if back else "ask"})"/>'
            + centered((x1 + x2) / 2, y - 6, text, 11.5))


STAGES = [(2, "You", "grey"), (172, "map", "warm"), (342, "filter", "warm"), (512, "lines", "blue")]
D["f6392ea5-0c7b"] = """<h1>One call to errors.next()</h1>
<svg viewBox="0 0 628 344" width="628" height="344">""" + marker("ask") + marker("give", "svg-acc") + "".join([
    "".join(cells(x, 2, [name], color, 114).replace('font-size="14"', 'font-size="13"')
            + f'<path d="M{x + 57} 40 V300" stroke="var(--divider)" stroke-width="1.5"/>' for x, name, color in STAGES),
    ask(59, 229, 70, "next()"), ask(229, 399, 94, "next()"), ask(399, 569, 118, "next()"),
    ask(399, 569, 146, "INFO start", True), centered(322, 166, "Not an error, so ask again", 11.5),
    ask(399, 569, 192, "next()"), ask(399, 569, 220, "ERROR disk full", True),
    ask(229, 399, 248, "ERROR disk full", True), ask(59, 229, 276, "15", True),
    line_of(2, 336, "Arrows to the right ask, and arrows to the left give. The third line, INFO done, is never read."),
]) + "</svg>"


# Chapter 9: a chain of adapters as a pipeline
def small(x, y, text, color, width=122):
    return cells(x, y, [text], color, width).replace('font-size="14"', 'font-size="12"')


def onward(x, y):
    return f'<path d="M{x} {y} h24" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#on)"/>'


def pipe_row(y, texts):
    """One line of the log, as far as it gets along the chain."""
    reached = "".join(small(2 + i * 150, y, text, "blue" if i else "grey") + (onward(125 + i * 150, y + 19) if i < 3 else "")
                      for i, text in enumerate(texts))
    if len(texts) == 4:
        return reached
    return reached + line_of(2 + len(texts) * 150 + 4, y + 24, "Left out", 12)


D["a3d7158e-6b4f"] = """<h1>Each step passes on what the next one needs</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + marker("on") + "".join([
    "".join(line_of(2 + i * 150, 14, name, 12.5, "ink", 400, CODE) for i, name in enumerate(["lines", "filter_map", "filter", "map"])),
    pipe_row(28, ["/home 12", "(/home, 12)", "(/home, 12)", "12"]),
    pipe_row(76, ["/search 48", "(/search, 48)"]),
    pipe_row(124, ["bad line"]),
    pipe_row(172, ["/home 30", "(/home, 30)", "(/home, 30)", "30"]),
    f'<path d="M513 212 V230" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#on)"/>',
    small(452, 232, "42", "acc"), line_of(400, 256, "sum", 12.5, "ink", 400, CODE),
    line_of(2, 290, "The lines go through one at a time, from top to bottom. sum adds up what comes out of map."),
]) + "</svg>"


# Chapter 9: three ways to collect when one item is bad
def collected(y, code, parts, note, color="blue"):
    return (line_of(2, y, code, 12.5, "ink", 400, CODE)
            + "".join(small(2 + i * 100, y + 10, text, "acc" if "Err" in text else color, 100) for i, text in enumerate(parts))
            + line_of(418, y + 34, note, 12))


D["5e90c2b4-d718"] = """<h1>One bad item, three results</h1>
<svg viewBox="0 0 628 306" width="628" height="306">""" + "".join([
    collected(14, "The parts of the text", ["12", "48", "oops", "30"], "", "grey"),
    collected(92, "collect::&lt;Vec&lt;Result&lt;u32, _>>>()", ["Ok(12)", "Ok(48)", "Err(…)", "Ok(30)"], "All results, good and bad"),
    collected(170, "collect::&lt;Result&lt;Vec&lt;u32>, _>>()", ["Err(…)"], "The first error. 30 is never read"),
    collected(248, "filter_map(…) and collect::&lt;Vec&lt;u32>>()", ["12", "48", "30"], "Only the good ones"),
]) + "</svg>"


# Chapter 9: three loops over one list
def loop_row(y, code, method, item, after, color, note):
    return (line_of(2, y + 18, code, 12.5, "ink", 400, CODE) + line_of(2, y + 36, f"same as uploads.{method}", 11.5)
            + f'<path d="M222 {y + 22} h34" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#each)"/>'
            + small(260, y + 3, item, color, 112) + line_of(260, y + 60, note, 11.5)
            + "".join(small(440 + i * 80, y + 3, name, "blue", 80) if after else slot(440 + i * 80, y + 3, 80, "", "", "grey")
                      for i, name in enumerate(["a.log", "b.log"])))


D["c17a4e83-f09d"] = """<h1>Three ways to loop over uploads</h1>
<svg viewBox="0 0 628 270" width="628" height="270">""" + marker("each") + "".join([
    line_of(2, 14, "The loop", 13, "muted", 650), line_of(260, 14, "What upload is", 13, "muted", 650),
    line_of(440, 14, "The list afterward", 13, "muted", 650),
    loop_row(28, "for upload in &amp;uploads", "iter()", "&amp;Upload", True, "blue", "You can read it"),
    loop_row(108, "for upload in &amp;mut uploads", "iter_mut()", "&amp;mut Upload", True, "warm", "You can change it"),
    loop_row(188, "for upload in uploads", "into_iter()", "Upload", False, "acc", "It's yours"),
    line_of(440, 248, "Gone. uploads was moved", 11.5),
]) + "</svg>"


# Chapter 9: from a for loop to the items
D["6d25f9b0-3ac8"] = """<h1>How a loop over &amp;batch gets its items</h1>""" + DOWN.join([
    '<div class="row">' + box("for upload in &amp;batch", "The loop needs an iterator, so it calls <b>into_iter</b> on <b>&amp;batch</b>", "grey") + "</div>",
    '<div class="row">' + box("impl IntoIterator for &amp;Batch", "Your method runs once. It returns <b>self.uploads.iter()</b>", "acc") + "</div>",
    '<div class="row">' + box("std::slice::Iter", "The iterator of the <b>Vec</b>. The loop calls <b>next</b> on it until it gets <b>None</b>", "blue") + "</div>",
    '<div class="row">' + box("&amp;Upload, &amp;Upload, …", "The body runs once for each item", "grey") + "</div>",
])


# Chapter 9: every way into the collection leads through push
def way_in(y, code, via):
    return (small(2, y, code, "grey", 150)
            + f'<path d="M153 {y + 19} H214" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#in)"/>'
            + centered(184, y + 13, via, 11))


D["e82c5f17-0da9"] = """<h1>Every item comes in through push</h1>
<svg viewBox="0 28 628 206" width="628" height="206">""" + marker("in") + "".join([
    way_in(34, "last.push(item)", ""), way_in(94, "last.extend(items)", ""), way_in(154, "items.collect()", ""),
    '<rect x="218" y="34" width="110" height="158" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    centered(273, 108, "push", 14), centered(273, 128, "keeps the limit", 11.5),
    '<path d="M329 113 H380" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#in)"/>',
    '<rect x="384" y="34" width="242" height="158" rx="9" fill="none" stroke="var(--divider)" stroke-width="1.5" stroke-dasharray="5 4"/>',
    centered(505, 60, "Recent&lt;u32, 2>", 13), line_of(405, 90, "items, which is private", 12),
    "".join(cells(405, 98, ["85", "430"], "blue", 100)),
    line_of(405, 160, "Never more than 2", 12),
    line_of(2, 226, "The VecDeque inside has no limit of its own, so the only way to it is through push."),
]) + "</svg>"


# Chapter 9: which trait makes which code work
D["4fb61a09-d3e2"] = """<h1>Each trait opens one more door</h1>""" + "".join(
    f'<div class="row" style="margin-bottom:8px">{box(trait, body, color)}{box(use, why, "grey")}</div>'
    for trait, body, color, use, why in [
        ("IntoIterator for &amp;Recent", "Calls <b>iter</b>", "blue", "for time in &amp;last", "Reads the items"),
        ("IntoIterator for &amp;mut Recent", "Calls <b>iter_mut</b>", "blue", "for time in &amp;mut last", "Changes the items"),
        ("IntoIterator for Recent", "Hands over the items", "blue", "for time in last", "Takes the items"),
        ("Extend", "Calls <b>push</b> for each item", "acc", "last.extend([97, 101])", "Adds many items"),
        ("FromIterator", "Starts empty, and calls <b>extend</b>", "acc", "times.collect()", "Makes a new one"),
        ("Index", "Asks the <b>VecDeque</b>", "warm", "last[0]", "Reaches one item"),
    ])


# Chapter 9: choosing a collection
D["b3f70d2c-95ae"] = "<h1>What do you do with the items most often?</h1>" + NO.join([
    question("Look something up by its key?", "A count for a word, an address for a name", "HashMap, or BTreeMap if the order matters", "blue"),
    question("Only ask whether something is there?", "Words already seen, names that are taken", "HashSet, or BTreeSet if the order matters", "blue"),
    question("Always take the most important one?", "New items arrive in between", "BinaryHeap", "warm"),
    question("Take items from the front?", "Jobs that wait their turn, the last few lines", "VecDeque", "warm"),
]) + NO + box("Vec", "Add at the end, go through them all, sort them, reach one by its position", "green")


# Chapter 9: one log, three collections
def answer(name, what, rows, cls):
    lines = "<br>".join(rows)
    return f'<div class="box {cls}" style="flex:1"><span class="b">{what}</span><br><span class="s">{name}</span><div class="s" style="margin-top:8px;line-height:1.7">{lines}</div></div>'


D["1ad8e654-7c30"] = """<h1>One log, three questions</h1>""" + DOWN.join([
    band("The log", box("Four requests", "10:15 cem /home<br>09:40 ana /search<br>10:20 cem /search<br>09:55 ben /home", "grey")),
    '<div class="row">' + "".join([
        answer("BTreeMap, sorted by hour", "How many per hour?", ["09 → 2", "10 → 2"], "blue"),
        answer("HashMap with a Vec for each user", "Who asked for what?", ["cem → /home, /search", "ana → /search", "ben → /home"], "acc"),
        answer("Vec, with a HashSet to check", "Who was there, in order?", ["cem", "ana", "ben"], "green"),
    ]) + "</div>",
])


# Chapter 9: Project A with freq
D["96c2e0b7-4af3"] = ("<h1>Project A after Chapter 9: textkit ranks words</h1>" + DOWN.join([
    band("The front end: src/main.rs, src/cli.rs and src/command.rs",
         box("Command", "Has a new variant, <b>Freq</b>", "acc"),
         box("read_input", "Reads from any <b>Source</b>", "blue"),
         box("run", "Returns a <b>Report</b>, which can now be <b>Freq</b>", "acc")),
    band("The core: src/stats.rs, src/search.rs and src/freq.rs",
         box("count", "Returns <b>Counts</b>", "blue"),
         box("search", "Returns a <b>Match</b> for each line it finds", "blue"),
         box("freq", "Counts in a <b>HashMap</b>, and returns a sorted list of <b>WordCount</b>", "acc")),
    band("src/format.rs: trait Format, with a new method, freq",
         box("Text", "One word per line, after its count", "acc"),
         box("Json", "A list of objects", "acc"),
         box("Csv", "Two columns, with names", "acc")),
]) + '<div class="lbl" style="margin:16px 0 5px">Still to come</div><div class="row">'
    + later("Clear errors", "Chapter 10") + later("tui", "Chapter 11")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added or changed. Blue was there already. Dashed boxes are planned.</div>')


# Chapter 10: concept map
D["e5d02b91-6f3a"] = "<h1>Chapter 10 at a glance: from something going wrong to a clear message</h1>" + DOWN.join([
    band("Tell them apart (10.1)",
         box("An error you expect", "A missing file, or a typo. The function returns a <b>Result</b>", "blue"),
         box("A bug", "The code did something it never should. The program panics", "warm")),
    band("Pass it along (10.2)",
         box("The ? operator", "Takes the value, or returns the error to the caller", "acc")),
    band("Describe it (10.3 and 10.4)",
         box("Your own error types", "An enum that lists what can go wrong", "acc"),
         box("The Error trait", "Keeps the cause, and says what the program was doing", "acc")),
    band("Choose (10.5 and 10.6)",
         box("thiserror and anyhow", "One for libraries, the other for programs", "grey"),
         box("When to panic", "And when not to", "grey")),
    band("Put it together (10.7)",
         box("Clear errors in textkit", "A message that helps the user, and a fitting exit code", "green")),
])


# Chapter 10: an error goes back one caller at a time, and a panic goes all the way
def way_out(title, *boxes):
    rows = DOWN.join(f'<div class="row">{each}</div>' for each in boxes)
    return f'<div style="flex:1"><div class="lbl" style="margin-bottom:5px">{title}</div>{rows}</div>'


D["4c9a17f0-b2e8"] = ('<h1>An error is handed over, and a panic goes straight through</h1><div class="row" style="gap:18px">'
    + way_out("The file can't be read",
              box("fs::read_to_string", "Returns <b>Err(error)</b>", "blue"),
              box("retries", "Decides. A missing file becomes <b>Ok</b> with a 3. Any other error is passed on", "blue"),
              box("main", "Decides. It prints a message, and could go on", "blue"),
              box("The program ends normally", "With exit code 0", "green"))
    + way_out("The position doesn't exist",
              box("waits[attempt]", "Panics, and prints where it happened", "warm"),
              box("wait_before", "Isn't asked. It never returns, and its values are dropped", "grey"),
              box("main", "Isn't asked. The loop never goes on", "grey"),
              box("The program ends early", "With exit code 101", "warm"))
    + "</div>")


# Chapter 10: what the ? operator does
D["8e3b6c15-d047"] = ('<h1>? either hands over the value, or ends the function</h1>'
    '<div class="box acc c"><span class="mono">let count = text.trim().parse()?;</span><br><span class="s">Looks at the <b>Result</b></span></div>'
    '<div class="row" style="gap:14px">'
    + "".join(f'<div style="flex:1">{DOWN}<div class="box {cls} c"><span class="b">{title}</span><br><span class="s">{body}</span></div></div>'
              for title, body, cls in [("Ok(7)", "<b>count</b> is 7, and the function carries on with the next line", "blue"),
                                       ("Err(error)", "The function returns <b>Err(From::from(error))</b> at once. The lines after it don't run", "warm")])
    + '</div><div class="s" style="margin-top:10px">From::from converts the error into the type that the function returns. '
    'If there\'s no conversion, the code doesn\'t compile.</div>')


# Chapter 10: an error on its way to the user
def journey(function, does, value, kind, cls):
    return (f'<div class="row"><div class="box {cls}" style="flex:1"><span class="b">{function}</span><br><span class="s">{does}</span></div>'
            f'<div class="box {cls}" style="flex:2.2"><span class="mono">{value}</span><br><span class="s">{kind}</span></div></div>')


D["2f71a9d4-c5b3"] = ('<h1>The same error, on its way to the user</h1>'
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">The function, and what it does</div>'
    '<div class="lbl" style="flex:2.2">What it returns</div></div>'
    + DOWN.join([
        journey("fs::read_to_string", "Asks the operating system, which refuses", "Is a directory (os error 21)", "Err, with an io::Error", "blue"),
        journey("read_setting", "It isn't NotFound, so passes it on as it is", "Is a directory (os error 21)", "Err, with the same io::Error", "blue"),
        journey("retries", "map_err adds which file it was, and ? returns", "can't read retries.txt: Is a directory (os error 21)", "Err, with a String", "acc"),
        journey("main", "? returns it again", "can't read retries.txt: Is a directory (os error 21)", "Err, with the same String", "acc"),
        journey("Rust, after main", "Prints the error with {:?}, and chooses the exit code",
                'Error: "can\'t read retries.txt: Is a directory (os error 21)"', "On standard error, with exit code 1", "warm"),
    ]))


# Chapter 10: the parts of an error type, and who uses them
D["5a8c2e07-91fb"] = ('<h1>Each part of SettingError has a reader</h1>'
    + band("enum SettingError",
           box("Read { path, source }", "<b>path</b>: String, the file<br><b>source</b>: io::Error, what the system said", "blue"),
           box("NotANumber { path, source }", "<b>path</b>: String, the file<br><b>source</b>: ParseIntError, what parse said", "blue"))
    + DOWN
    + band("Who uses which part",
           box("The variant", "Code that decides what to do, with <b>match</b>", "acc"),
           box("Display", "A person, who reads one line about the whole error", "warm"),
           box("The fields", "Code that needs the details, such as the path or the kind of io::Error", "grey")))


# Chapter 10: a String error and an error type, side by side
def compare_row(question, before, after):
    return (f'<div class="row" style="margin-bottom:8px"><div class="box" style="flex:1"><span class="b">{question}</span></div>'
            f'<div class="box grey" style="flex:1.2"><span class="s">{before}</span></div>'
            f'<div class="box acc" style="flex:1.2"><span class="s">{after}</span></div></div>')


D["c64f1b3e-0a29"] = ('<h1>What the caller can do with each kind of error</h1>'
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">The question</div>'
    '<div class="lbl" style="flex:1.2">Result&lt;u32, String&gt; (10.2)</div><div class="lbl" style="flex:1.2">Result&lt;u32, SettingError&gt; (10.3)</div></div>'
    + compare_row("Was the file unreadable, or not a number?", "Search the text of the message, and hope it never changes", "Match on the variant")
    + compare_row("What should the user read?", "The text, which is all there is", "What Display writes")
    + compare_row("What did the system say?", "Only its words, inside the text", "The io::Error itself, with its kind")
    + compare_row("What if a new cause is added?", "Nothing tells the callers", "A match that leaves it out, with no _ arm, stops compiling")
    + compare_row("What does it cost?", "One line of map_err", "An enum, a Display, and a little more code at each call"))


# Chapter 10: a chain of errors, linked by source
def link_row(type_name, display, cls, last=False):
    note = "source() returns None" if last else "source() returns the next one ↓"
    return (f'<div class="row" style="align-items:center"><div class="box {cls}" style="flex:1"><span class="b">{type_name}</span><br>'
            f'<span class="s">Display: </span><span class="mono">{display}</span></div>'
            f'<div class="s" style="width:190px;flex:none">{note}</div></div>')


D["d3e9a64b-1f05"] = ('<h1>An error, and the error that caused it</h1>'
    + link_row("SettingError::NotANumber", "retries.txt should hold a number", "acc")
    + '<div style="height:12px"></div>'
    + link_row("ParseIntError", "invalid digit found in string", "blue", last=True)
    + DOWN
    + '<div class="box green"><span class="b">report(&amp;error) joins them, from the top</span><br>'
      '<span class="mono">retries.txt should hold a number: invalid digit found in string</span></div>'
    + '<div class="s" style="margin-top:10px">Each Display describes only its own part. The chain together tells the whole story.</div>')


# Chapter 10: what a Box<dyn Error> keeps
D["7b20f5c8-e4a1"] = ('<h1>Any error fits in a Box&lt;dyn Error&gt;</h1>'
    + band("What ? puts in it, in settings()",
           box("SettingError", "From <b>retries</b>", "blue"),
           box("io::Error", "From reading <b>wait.txt</b>", "blue"),
           box("ParseIntError", "From <b>parse</b>", "blue"),
           box("&amp;str", "From <b>\"the wait can't be 0 seconds\".into()</b>", "grey"))
    + DOWN
    + '<div class="row">'
    + box("Box&lt;dyn Error&gt;", "A pointer to the error on the heap, and to the methods for its type", "acc")
    + '</div>' + DOWN
    + '<div class="row">'
    + box("Still there", "Display, Debug and source, through the trait. And the real type, for <b>is</b> and <b>downcast_ref</b>", "green")
    + box("Gone", "The type, for the compiler. You can't <b>match</b> on the variants without asking first", "warm")
    + '</div>')


# Chapter 10: what #[derive(Error)] writes
def writes(attribute, generated, cls):
    return (f'<div class="row" style="align-items:center;margin-bottom:8px"><div class="box {cls}" style="flex:1"><span class="mono">{attribute}</span></div>'
            f'<div class="arrow" style="width:30px;text-align:center">→</div>'
            f'<div class="box grey" style="flex:1.25"><span class="s">{generated}</span></div></div>')


D["9f4d6a21-b8c3"] = ('<h1>Each attribute stands for code you wrote by hand in 10.3 and 10.4</h1>'
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">You write</div><div style="width:30px"></div>'
    '<div class="lbl" style="flex:1.25">thiserror writes</div></div>'
    + writes("#[derive(Debug, Error)]", "<b>impl Error</b>, with a <b>source</b> method. Debug is still derived as before", "acc")
    + writes('#[error("can\'t read {path}")]', "One arm of <b>impl Display</b>, with <b>{path}</b> taken from the field", "acc")
    + writes("a field named source", "The arm of <b>source</b> that returns it. <b>#[source]</b> does the same for another name", "acc")
    + writes("#[from] on a field", "<b>impl From</b> for the field's type, so <b>?</b> converts it. The field is the source as well", "acc")
    + '<div class="s" style="margin-top:6px">The result is the same code as by hand, so callers can\'t tell the difference, and no thiserror type appears in your public API.</div>')


# Chapter 10: where each crate fits in a program
D["e0b7c39d-5f62"] = ('<h1>Error types at the bottom, anyhow at the top</h1>'
    + band("The program: main and the code that runs a whole task",
           box("anyhow::Result", "<b>?</b> takes any error. <b>context</b> adds what this layer knows", "warm"),
           box("Report it", "Print the chain, and choose the exit code", "warm"))
    + '<div class="c arrow" style="margin:5px 0">↑ ? converts each error into an anyhow::Error, and keeps it as the source</div>'
    + band("Libraries and modules: code that other code calls",
           box("SettingError", "Made with thiserror. Its callers can match on the variants", "blue"),
           box("DownloadError", "One type for each group of operations", "blue"),
           box("io::Error, ParseIntError", "Errors from the standard library and other crates", "grey"))
    + '<div class="s" style="margin-top:10px">Callers that decide get a type to match on. The top only reports, so it takes anything.</div>')


# Chapter 10: should this panic?
D["b61c08e5-7d3a"] = "<h1>Should this panic? Ask who can cause the problem</h1>" + NO.join([
    question("Can a type or a const block rule it out?", "An array that can't be empty, an enum with only the valid choices",
             "Then the compiler refuses it. Nothing to check while the program runs", "green"),
    question("Can the user, a file or the network cause it?", "Input, settings, missing files, a server that doesn't answer",
             "Return a Result. It's a failure the program should expect", "blue"),
    question("Can only a mistake in the calling code cause it?", "A broken promise, as stated in a # Panics section",
             "assert! it, and document it. The panic is a bug report", "warm"),
    question("Can only a mistake in this code cause it?", "Something that your own code made sure of a moment ago",
             "expect, with a message saying why it should hold", "acc"),
])


# Chapter 10: when each kind of check runs
def check_level(macro, when, cost, cls):
    return (f'<div class="row" style="align-items:center;margin-bottom:8px"><div class="box {cls}" style="flex:1"><span class="mono">{macro}</span></div>'
            f'<div class="box grey" style="flex:1.2"><span class="b">{when}</span><br><span class="s">{cost}</span></div></div>')


D["2ac97d04-e6b1"] = ('<h1>Three places a check can run</h1>'
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">The check</div><div class="lbl" style="flex:1.2">When it fails</div></div>'
    + check_level("const { assert!(N > 0) }", "While the program is compiled", "A compile error. It costs nothing while the program runs, but only works for values known then", "green")
    + check_level("assert!(!waits.is_empty())", "In every build, while the program runs", "A panic. The check costs a little time, every time", "warm")
    + check_level("debug_assert!(waits.is_sorted())", "Only in development builds, unless debug-assertions is turned on", "A panic in development. In a release build, the check and its expression disappear", "acc")
    + '<div class="s" style="margin-top:6px">Move a check up the list whenever you can. The higher it is, the earlier a mistake is found.</div>')


# Chapter 10: Project A after Chapter 10
D["f3a85e1d-26c7"] = ("<h1>Project A after Chapter 10: textkit says what went wrong</h1>" + DOWN.join([
    band("src/main.rs: the only place that prints an error",
         box("run", "Uses <b>?</b> on each step, and returns a <b>Result</b>", "acc"),
         box("report", "Joins the message and its causes, as in 10.4", "acc"),
         box("exit code", "0 for success, 1 for a failure, 2 for wrong arguments", "acc")),
    band("The front end: src/cli.rs, src/command.rs and src/config.rs",
         box("parse_args, from_args", "Return <b>Result</b> instead of <b>Option</b>, with the reason", "acc"),
         box("Config::read", "Adds the path to an <b>io::Error</b>", "acc"),
         box("Source", "<b>read</b> returns an <b>io::Result</b>, and no longer panics", "acc")),
    band("src/error.rs: the library's error type, made with thiserror",
         box("Usage, UnknownFormat, Top", "Wrong arguments", "acc"),
         box("Read, StandardInput, Write", "Input or output that failed", "acc"),
         box("The core and the formats", "count, search, freq and Format can't fail, and didn't change", "blue")),
]) + '<div class="lbl" style="margin:16px 0 5px">Still to come</div><div class="row">'
    + later("textkit tui", "Chapter 11")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added or changed. Blue was there already. Dashed boxes are planned.</div>')


# Chapter 11: concept map
D["7c2e5a91-d4b8"] = "<h1>Chapter 11 at a glance: owning a value in other ways</h1>" + DOWN.join([
    band("One owner, on the heap (11.1)",
         box("Box", "Puts a value on the heap, and frees it when the box is dropped", "acc")),
    band("Many owners (11.2 and 11.4)",
         box("Rc and Arc", "Count the owners, and free the value when the last one is gone", "acc"),
         box("Weak", "Can reach the value without keeping it alive, which breaks cycles", "acc")),
    band("Change through a shared reference (11.3)",
         box("Cell and RefCell", "Check the borrowing rules while the program runs, not when it compiles", "warm")),
    band("Special cases (11.5 and 11.6)",
         box("Pin", "For values that mustn't move", "grey"),
         box("Your own smart pointers", "With Deref and Drop", "grey")),
    band("Put it together (11.7)",
         box("textkit tui", "A screen in the terminal, over the same library", "green")),
])


# Chapter 11: a Box on the stack and the heap
D["b3d7e0f2-5a64"] = """<h1>A Box is an address on the stack, and the value is on the heap</h1>
<svg viewBox="0 0 628 176" width="628" height="176">""" + marker("box1") + "".join([
    line_of(2, 14, "let limit = Box::new(4096_u64);", 13.5, "ink", 650, CODE),
    line_of(2, 46, "Stack: the box", 13, "muted", 650), line_of(380, 46, "Heap: the value", 13, "muted", 650),
    slot(2, 58, 250, "limit: Box&lt;u64&gt;", "address", "blue"),
    cells(380, 58, ["4096"], "acc", 110),
    link("M236 77 H378", 236, 77, "box1"),
    line_of(2, 116, "8 bytes: one address"), line_of(380, 116, "8 bytes: the u64"),
    line_of(2, 148, "*limit reads the value on the heap. When limit is dropped, the box frees the value."),
    line_of(2, 168, "Moving limit copies the address. The value stays where it is."),
]) + "</svg>"


# Chapter 11: a recursive type, without and with a Box
def tree_box(x, y, width, text, color="blue"):
    return (f'<rect x="{x}" y="{y}" width="{width}" height="38" rx="6" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
            f'<text x="{x + width / 2}" y="{y + 24}" text-anchor="middle" font-size="13" font-family="{CODE}" fill="var(--svg-ink)">{text}</text>')


def nested(depth):
    x, y, w, h = 10 + 16 * depth, 40 + 26 * depth, 230 - 32 * depth, 174 - 44 * depth
    dash = ' stroke-dasharray="4 3"' if depth == 3 else ""
    label = "…" if depth == 3 else "Not("
    return (f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="6" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"{dash}/>'
            f'<text x="{x + 10}" y="{y + (26 if depth == 3 else 18)}" font-size="12.5" font-family="{CODE}" fill="var(--svg-ink)">{label}</text>')


D["e8a1c4d6-93f0"] = """<h1>Without a Box, a Filter never ends. With one, each part has a size</h1>
<svg viewBox="0 0 628 280" width="628" height="280">""" + marker("box2") + "".join([
    line_of(2, 14, "Before: Not(Filter)", 13, "muted", 650),
    line_of(300, 14, "After: Not(Box&lt;Filter&gt;)", 13, "muted", 650),
    "".join(nested(depth) for depth in range(4)),
    tree_box(420, 40, 140, "And(Box, Box)"),
    tree_box(310, 120, 150, 'Word("error")'),
    tree_box(500, 120, 120, "Not(Box)"),
    tree_box(470, 198, 158, 'Word("timeout")'),
    link("M460 78 L392 118", 460, 78, "box2"),
    link("M520 78 L556 118", 520, 78, "box2"),
    link("M560 158 L552 196", 560, 158, "box2"),
    line_of(2, 244, "Each Not holds a whole Filter,"), line_of(2, 262, "so its size has no end."),
    line_of(300, 254, "Each part is 24 bytes, and points to the next."),
]) + "</svg>"


# Chapter 11: three owners of one Rc allocation
D["5f9b3e27-c1d0"] = """<h1>Three Rc pointers, one value, and a count of its owners</h1>
<svg viewBox="0 0 628 236" width="628" height="236">""" + marker("rc1") + "".join([
    line_of(2, 14, "The owners", 13, "muted", 650), line_of(380, 14, "Heap: one allocation", 13, "muted", 650),
    slot(2, 26, 270, "no_timeouts: Rc", "", "blue"),
    slot(2, 90, 270, "errors: And(…, Rc)", "", "blue"),
    slot(2, 154, 270, "warnings: And(…, Rc)", "", "blue"),
    f'<rect x="380" y="60" width="246" height="96" rx="6" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    f'<line x1="380" y1="98" x2="626" y2="98" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(394, 84, "owners: 3", 13.5, "ink", 650),
    line_of(394, 124, "Not(Word(\"timeout\"))", 13, "ink", 400, CODE),
    line_of(394, 144, "the value"),
    link("M256 45 H320 V80 H378", 256, 45, "rc1"),
    link("M256 109 H340 V100 H378", 256, 109, "rc1"),
    link("M256 173 H320 V136 H378", 256, 173, "rc1"),
    line_of(2, 214, "Rc::clone copies the address and adds 1 to the count. Dropping an Rc subtracts 1."),
    line_of(2, 232, "This is the idea, not the exact layout."),
]) + "</svg>"


# Chapter 11: the owner count over the life of the program
def count_step(x, code, count, color):
    return (f'<rect x="{x}" y="34" width="146" height="82" rx="6" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
            f'<text x="{x + 73}" y="62" text-anchor="middle" font-size="12" font-family="{CODE}" fill="var(--svg-ink)">{code}</text>'
            f'<text x="{x + 73}" y="96" text-anchor="middle" font-size="22" font-weight="650" fill="var(--svg-ink)">{count}</text>')


D["a2c6f8d1-4e73"] = """<h1>The count goes up with each clone, and the value goes when it reaches 0</h1>
<svg viewBox="0 0 628 168" width="628" height="168">""" + marker("rc2") + "".join([
    line_of(2, 14, "Rc::strong_count(&amp;no_timeouts) after each step", 13, "muted", 650),
    count_step(0, "Rc::new", "1", "blue"),
    count_step(160, "2 × Rc::clone", "3", "acc"),
    count_step(320, "drop(errors)", "2", "blue"),
    count_step(480, "end of main", "0", "grey"),
    "".join(f'<path d="M{x} 75 H{x + 12}" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#rc2)"/>' for x in (147, 307, 467)),
    line_of(2, 144, "At 0, Rc drops Not(Word(\"timeout\")) and frees its piece of the heap."),
    line_of(2, 162, "Nobody decides who goes last. The count does."),
]) + "</svg>"


# Chapter 11: a Counted value, shared by two Rc owners, with three cells inside
def field_row(y, name, kind, value, color):
    return (f'<rect x="330" y="{y}" width="296" height="38" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
            f'<text x="344" y="{y + 24}" font-size="13" font-weight="650" fill="var(--svg-ink)">{name}</text>'
            f'<text x="430" y="{y + 24}" font-size="12" font-family="{CODE}" fill="var(--svg-muted)">{kind}</text>'
            f'<text x="612" y="{y + 24}" text-anchor="end" font-size="12.5" fill="var(--svg-ink)">{value}</text>')


D["c4e1a7b9-3d58"] = """<h1>Two owners, one Counted, and three fields that change through &amp;self</h1>
<svg viewBox="0 0 628 266" width="628" height="266">""" + marker("cell1") + "".join([
    line_of(2, 14, "The owners", 13, "muted", 650), line_of(330, 14, "Heap: the Counted value", 13, "muted", 650),
    slot(2, 60, 230, "errors: Rc", "", "blue"),
    slot(2, 140, 230, "alerts: Rc", "", "blue"),
    link("M216 79 H272 V100 H328", 216, 79, "cell1"),
    link("M216 159 H272 V112 H328", 216, 159, "cell1"),
    field_row(26, "filter", "Filter", "never changes", "grey"),
    field_row(64, "hits", "Cell&lt;u32&gt;", "3", "acc"),
    field_row(102, "examples", "RefCell&lt;Vec&gt;", "2 lines", "acc"),
    field_row(140, "label", "OnceCell&lt;String&gt;", "set once", "acc"),
    line_of(2, 212, "Both owners only get a &amp;Counted. The orange fields can still change, each in its own way:"),
    line_of(2, 232, "Cell copies values in and out, RefCell lends them and checks while the program runs,"),
    line_of(2, 252, "and OnceCell is filled the first time it's needed."),
]) + "</svg>"


# Chapter 11: the borrow states of a RefCell
def state(x, y, w, title, note, color):
    return (f'<rect x="{x}" y="{y}" width="{w}" height="58" rx="10" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
            f'<text x="{x + w / 2}" y="{y + 25}" text-anchor="middle" font-size="13.5" font-weight="650" fill="var(--svg-ink)">{title}</text>'
            f'<text x="{x + w / 2}" y="{y + 45}" text-anchor="middle" font-size="12" fill="var(--svg-muted)">{note}</text>')


def edge_label(x, y, text, anchor="middle"):
    return f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-size="12" font-family="{CODE}" fill="var(--svg-ink)">{text}</text>'


def arrow(path, tip="cell2"):
    return f'<path d="{path}" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#{tip})"/>'


D["e7b2d9f4-6a1c"] = """<h1>A RefCell checks each borrow, and panics instead of breaking the rule</h1>
<svg viewBox="0 0 628 300" width="628" height="300">""" + marker("cell2") + "".join([
    state(0, 100, 160, "Shared", "1 or more Ref", "blue"),
    state(234, 100, 160, "Not borrowed", "", "grey"),
    state(468, 100, 160, "Exclusive", "1 RefMut", "acc"),
    state(234, 236, 160, "Panic", "already borrowed", "warm"),
    arrow("M234 118 H162"), edge_label(198, 92, "borrow()"),
    arrow("M160 144 H232"), edge_label(198, 182, "last Ref dropped"),
    arrow("M394 118 H466"), edge_label(430, 92, "borrow_mut()"),
    arrow("M468 144 H396"), edge_label(430, 182, "RefMut dropped"),
    arrow("M50 100 C 50 52, 110 52, 110 98"), edge_label(80, 46, "borrow()"),
    arrow("M80 158 V265 H232"), edge_label(88, 226, "borrow_mut()", "start"),
    arrow("M548 158 V265 H396"), edge_label(540, 226, "borrow() or borrow_mut()", "end"),
]) + "</svg>"


# Chapter 11: a group and a member that own each other, then a Weak link back
def rc_node(x, y, title, note, color):
    return (f'<rect x="{x}" y="{y}" width="250" height="56" rx="6" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
            f'<text x="{x + 14}" y="{y + 24}" font-size="13.5" font-weight="650" fill="var(--svg-ink)">{title}</text>'
            f'<text x="{x + 14}" y="{y + 44}" font-size="12.5" fill="var(--svg-ink)">{note}</text>')


def tie(path, tip, dashed=False):
    dash = ' stroke-dasharray="5 4"' if dashed else ""
    return f'<path d="{path}" fill="none" stroke="var(--arrow)" stroke-width="1.5"{dash} marker-end="url(#{tip})"/>'


D["9d4f1b6a-2c83"] = """<h1>Two Rc links in a circle keep each other alive. A Weak link back doesn't</h1>
<svg viewBox="0 0 628 330" width="628" height="330">""" + marker("wk1") + "".join([
    line_of(2, 14, "Before: group: Rc&lt;Group&gt;", 13, "muted", 650),
    line_of(340, 14, "After: group: Weak&lt;Group&gt;", 13, "muted", 650),
    line_of(2, 36, "After main's variables are gone:"), line_of(340, 36, "After main's variables are gone:"),
    rc_node(2, 56, "Group alerts", "strong: 1", "warm"),
    rc_node(2, 196, "Member disk", "strong: 1", "warm"),
    tie("M70 112 V194", "wk1"), line_of(80, 160, "members: Rc", 12, "ink", 400, CODE),
    tie("M190 196 V114", "wk1"), line_of(200, 140, "group:", 12, "ink", 400, CODE),
    line_of(200, 156, "Rc", 12, "ink", 400, CODE),
    rc_node(340, 56, "Group alerts", "strong: 0, so it's dropped", "grey"),
    rc_node(340, 196, "Member disk", "strong: 0, so it's dropped", "grey"),
    tie("M408 112 V194", "wk1"), line_of(418, 160, "members: Rc", 12, "ink", 400, CODE),
    tie("M528 196 V114", "wk1", dashed=True), line_of(538, 140, "group:", 12, "ink", 400, CODE),
    line_of(538, 156, "Weak", 12, "ink", 400, CODE),
    line_of(2, 290, "Each owns the other, so neither count"), line_of(2, 308, "reaches 0. Neither is ever freed."),
    line_of(340, 290, "A Weak doesn't count as an owner. The group"), line_of(340, 308, "is dropped, and drops its members with it."),
]) + "</svg>"


# Chapter 11: the life of an Rc allocation, with a strong and a weak count
def stage(x, title, lines, color):
    rows = "".join(f'<text x="{x + 95}" y="{108 + 20 * i}" text-anchor="middle" font-size="12.5" fill="var(--svg-ink)">{text}</text>'
                   for i, text in enumerate(lines))
    return (f'<rect x="{x}" y="56" width="190" height="104" rx="8" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
            f'<text x="{x + 95}" y="82" text-anchor="middle" font-size="13.5" font-weight="650" fill="var(--svg-ink)">{title}</text>' + rows)


D["3b8e6d0f-a417"] = """<h1>Rc owners keep the value alive. Weak ones keep only the memory</h1>
<svg viewBox="0 0 628 236" width="628" height="236">""" + marker("wk2") + "".join([
    line_of(2, 14, "One allocation: strong count, weak count and the value", 13, "muted", 650),
    stage(0, "strong ≥ 1", ["The value is alive.", "upgrade gives Some."], "blue"),
    stage(219, "strong 0, weak ≥ 1", ["The value is dropped.", "The memory is kept.", "upgrade gives None."], "acc"),
    stage(438, "strong 0, weak 0", ["The memory is freed."], "grey"),
    tie("M192 108 H217", "wk2"), tie("M411 108 H436", "wk2"),
    edge_label(204, 44, "last Rc dropped"), edge_label(423, 44, "last Weak dropped"),
    line_of(2, 192, "If no Weak is left when the last Rc goes, the middle stage is skipped."),
    line_of(2, 212, "Weak::new() makes a Weak with no allocation at all, so upgrade always gives None."),
    line_of(2, 230, "This is the idea, not the exact layout."),
]) + "</svg>"


# Chapter 11: a pointer into a value's own field, before and after a move
def self_value(x, label, color, stale=False):
    dash = ' stroke-dasharray="5 4"' if stale else ""
    return (line_of(x, 50, label, 12.5, "ink", 650, CODE)
            + f'<rect x="{x}" y="60" width="250" height="118" rx="6" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"{dash}/>'
            + f'<rect x="{x + 14}" y="74" width="222" height="38" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>'
            + line_of(x + 26, 98, 'text: "error: disk full"', 12.5, "ink", 400, CODE)
            + f'<rect x="{x + 14}" y="124" width="222" height="38" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>'
            + line_of(x + 26, 148, "level: pointer", 12.5, "ink", 400, CODE))


D["5c1e8a3f-b27d"] = """<h1>A move copies the bytes, so a pointer into the value still leads to the old place</h1>
<svg viewBox="0 0 628 290" width="628" height="290">""" + marker("pin1") + "".join([
    line_of(2, 14, "Before the move", 13, "muted", 650), line_of(370, 14, "After the move", 13, "muted", 650),
    self_value(2, "at address A", "acc"),
    self_value(370, "at address B", "acc"),
    tie("M236 143 C 270 143, 270 84, 240 84", "pin1"),
    tie("M384 143 C 330 143, 310 104, 240 104", "pin1", dashed=True),
    line_of(2, 214, "The pointer leads into the value's own text."),
    line_of(370, 214, "The bytes were copied, the pointer too. It"),
    line_of(370, 232, "still leads to address A, which may now hold"),
    line_of(370, 250, "something else."),
    line_of(2, 280, "Rust doesn't tell a value that it moved, so the value can't fix the pointer itself."),
]) + "</svg>"


# Chapter 11: what a pinned box allows, and what it refuses
D["e2a97d54-1c68"] = """<h1>Moving a Pin&lt;Box&gt; moves the address. The value stays where it is</h1>
<svg viewBox="0 0 628 300" width="628" height="300">""" + marker("pin2") + "".join([
    line_of(2, 14, "Stack", 13, "muted", 650), line_of(250, 14, "Heap", 13, "muted", 650),
    slot(2, 30, 200, "pinned", "moved from", "grey"),
    slot(2, 90, 200, "moved", "", "blue"),
    f'<rect x="250" y="52" width="160" height="56" rx="6" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(264, 76, "Watched", 13.5, "ink", 650), line_of(264, 96, "pinned until dropped"),
    tie("M202 49 H226 V70 H248", "pin2", dashed=True), tie("M202 109 H226 V90 H248", "pin2"),
    line_of(440, 40, "Allowed", 13, "muted", 650),
    line_of(440, 62, "moving the Pin&lt;Box&gt;", 12, "ink", 400, CODE),
    line_of(440, 82, "pinned.as_ref()", 12, "ink", 400, CODE),
    line_of(440, 102, "reading through &amp;", 12, "ink"),
    line_of(2, 160, "Refused for a type that isn't Unpin", 13, "muted", 650),
    line_of(2, 184, "let out = *pinned;", 12, "ink", 400, CODE), line_of(300, 184, "E0507: moves the value out"),
    line_of(2, 206, "mem::swap(&amp;mut *a, &amp;mut *b)", 12, "ink", 400, CODE), line_of(300, 206, "E0596: no &amp;mut to the value"),
    line_of(2, 228, "Pin::new(&amp;mut value)", 12, "ink", 400, CODE), line_of(300, 228, "E0277: use Box::pin or pin!"),
    line_of(2, 262, "For an Unpin type, such as String, swap and Pin::new compile, and into_inner gives the box back."),
    line_of(2, 282, "Only unsafe code can get a &amp;mut to a pinned value that isn't Unpin."),
]) + "</svg>"


# Chapter 11: the calls the compiler inserts for a smart pointer
def rewrite(y, written, becomes, note, color):
    return (f'<rect x="0" y="{y}" width="230" height="46" rx="6" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>'
            + line_of(12, y + 28, written, 12.5, "ink", 400, CODE)
            + f'<path d="M232 {y + 23} H258" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#own3)"/>'
            + f'<rect x="262" y="{y}" width="366" height="46" rx="6" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
            + line_of(274, y + 20, becomes, 12, "ink", 400, CODE)
            + line_of(274, y + 38, note, 12, "muted"))


D["7f3c9b2e-d046"] = """<h1>You write a method call. The compiler adds deref, deref_mut and drop</h1>
<svg viewBox="0 0 628 330" width="628" height="330">""" + marker("own3") + "".join([
    line_of(2, 14, "You write", 13, "muted", 650), line_of(264, 14, "The compiler calls", 13, "muted", 650),
    rewrite(28, "words.len()", "Vec::len(Deref::deref(&amp;words))", "reads: changed stays false", "grey"),
    rewrite(92, "words.push(word)", "Vec::push(DerefMut::deref_mut(&amp;mut words), word)", "may change: sets changed to true", "acc"),
    rewrite(156, "show(&amp;words)", "&amp;Tracked&lt;Vec&lt;String&gt;&gt; → &amp;Vec&lt;String&gt; → &amp;[String]", "deref, twice, to fit the parameter", "grey"),
    rewrite(220, "} // end of scope", "Drop::drop(&amp;mut words), then drop each field", "warns if changed, then frees the Vec", "warm"),
    line_of(2, 300, "Each call is chosen while compiling, from the types alone, so it costs no more than writing it by hand."),
    line_of(2, 320, "Which one is chosen depends only on whether the place is used mutably, not on what the code does."),
]) + "</svg>"


# Chapter 11: the states of a Tracked value
D["b4e60a1d-c95f"] = """<h1>deref_mut marks the value as changed, and drop reports it</h1>
<svg viewBox="0 0 628 270" width="628" height="270">""" + marker("cell3") + "".join([
    state(40, 80, 180, "Unchanged", "changed: false", "blue"),
    state(408, 80, 180, "Changed", "changed: true", "acc"),
    state(40, 206, 180, "Dropped quietly", "", "grey"),
    state(408, 206, 180, "Dropped with a warning", "never saved", "warm"),
    arrow("M220 98 H406", "cell3"), edge_label(314, 90, "deref_mut()"),
    arrow("M408 124 H222", "cell3"), edge_label(314, 144, "Tracked::mark_saved()"),
    arrow("M90 80 C 90 36, 170 36, 170 78", "cell3"), edge_label(130, 30, "deref()"),
    arrow("M458 80 C 458 36, 538 36, 538 78", "cell3"), edge_label(498, 30, "deref() or deref_mut()"),
    arrow("M130 138 V204", "cell3"), edge_label(140, 178, "drop", "start"),
    arrow("M498 138 V204", "cell3"), edge_label(508, 178, "drop", "start"),
]) + "</svg>"


# Chapter 11: the event loop of textkit tui, as a sequence across four lanes
LANES = {"bin": 70, "view": 230, "rat": 400, "term": 560}


def lane_head(key, title, color):
    x = LANES[key]
    return (f'<rect x="{x - 66}" y="4" width="132" height="34" rx="6" fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
            f'<text x="{x}" y="26" text-anchor="middle" font-size="12.5" font-weight="650" fill="var(--svg-ink)">{title}</text>'
            f'<path d="M{x} 38 V446" stroke="var(--divider)" stroke-width="1.5" stroke-dasharray="4 4"/>')


def call(y, start, end, n, label, dashed=False):
    x1, x2 = LANES[start], LANES[end]
    tip = x2 - 6 if x2 > x1 else x2 + 6
    dash = ' stroke-dasharray="5 4"' if dashed else ""
    mid = (x1 + x2) / 2
    return (f'<path d="M{x1} {y} H{tip}" fill="none" stroke="var(--arrow)" stroke-width="1.5"{dash} marker-end="url(#seq1)"/>'
            f'<text x="{mid}" y="{y - 7}" text-anchor="middle" font-size="12" fill="var(--svg-ink)"><tspan font-weight="650">{n}</tspan> {label}</text>')


D["d6a2f8c1-35e9"] = """<h1>textkit tui: set up the terminal, loop over draw and read, restore on the way out</h1>
<svg viewBox="0 0 628 470" width="628" height="470">""" + marker("seq1") + "".join([
    lane_head("bin", "tui.rs (binary)", "acc"), lane_head("view", "View (library)", "acc"),
    lane_head("rat", "ratatui, crossterm", "grey"), lane_head("term", "The terminal", "grey"),
    call(76, "bin", "rat", "1", "Screen::new: try_init"),
    call(104, "rat", "term", "", "raw mode, alternate screen"),
    f'<rect x="4" y="122" width="620" height="226" rx="8" fill="none" stroke="var(--warm-border)" stroke-width="1.5" stroke-dasharray="6 4"/>',
    line_of(12, 140, "loop", 12.5, "ink", 650),
    call(166, "bin", "view", "2", "visible, status"),
    call(196, "bin", "rat", "3", "draw(frame)"),
    call(224, "rat", "term", "", "changed cells"),
    call(256, "bin", "rat", "4", "event::read() waits"),
    call(284, "term", "rat", "", "a key press", dashed=True),
    call(330, "bin", "view", "5", "press(key, height)"),
    line_of(244, 335, "after to_key drops key releases", 12, "muted"),
    line_of(12, 380, "6", 12, "ink", 650), line_of(26, 380, "On Esc or Ctrl+C, press returns false. show returns, and screen is dropped.", 12, "ink"),
    call(414, "bin", "rat", "7", "Drop: restore"),
    call(440, "rat", "term", "", "raw mode off, main screen"),
]) + "</svg>"


# Chapter 11: Project A after Chapter 11, the end of Part I
D["a8c5e3b0-79d4"] = ("<h1>Project A after Chapter 11: textkit gets a screen in the terminal</h1>" + DOWN.join([
    band("src/main.rs and src/tui.rs: the binary",
         box("run", "Sends <b>tui FILE</b> to the screen, and everything else to a report, as before", "acc"),
         box("tui::show", "The event loop: draw, read a key, update the view", "acc"),
         box("Screen", "Owns the terminal. <b>Deref</b> to use it, <b>Drop</b> to restore it", "acc")),
    band("The library: src/view.rs is new",
         box("View", "The filter, the matching lines and the scroll position. No terminal code", "acc"),
         box("Key", "The keys the view understands, so it can be tested without a terminal", "acc"),
         box("search, count, freq, Format", "The same core as before. View reuses search", "blue")),
    band("Errors and dependencies",
         box("Error::Terminal", "Exit code 1 when there's no terminal to draw on", "acc"),
         box("ratatui 0.30.2", "With only the crossterm backend", "acc"),
         box("thiserror 2.0.21", "Unchanged since Chapter 10", "blue")),
]) + '<div class="lbl" style="margin:16px 0 5px">Still to come</div><div class="row">'
    + later("Project C reuses the screen for live progress", "Chapter 21")
    + '</div><div class="s" style="margin-top:10px">Orange marks what this chapter added or changed. Blue was there already. Dashed boxes are planned.</div>')
