"""Part III diagrams (Chapters 20 to 24), keyed by figure id."""
import csv
from pathlib import Path

from part1_defs import CODE, DOWN, band, box, checks, later, line_of, marker
from part2_defs import cline, word, word2

D = {}


# Chapter 20: concept map (20.0)
D["a201f3b4-10c1"] = "<h1>Chapter 20 at a glance: threads, Send/Sync, and shared-state synchronization</h1>" + DOWN.join([
    band("Spawning and joining threads (20.1 and 20.2)",
         box("OS threads &amp; JoinHandle", "1:1 OS threads, Builder, available_parallelism and panic containment", "blue"),
         box("Scoped threads", "thread::scope borrows stack data safely and joins before returning", "blue")),
    band("Compile-time safety rules (20.3)",
         box("Send and Sync", "Marker traits that ban data races at compile time: T: Sync &lt;=&gt; &amp;T: Send", "acc")),
    band("Shared mutable state (20.4 and 20.5)",
         box("Mutex &amp; MutexGuard", "Locks protect data directly; RAII unlock, poisoning and lock ordering", "warm"),
         box("RwLock, OnceLock &amp; LazyLock", "Concurrent readers or one writer, plus thread-safe one-time init", "warm")),
    band("Coordinating threads (20.6)",
         box("Condvar &amp; Barrier", "Zero-CPU sleep with wait_while predicates and synchronized phase starts", "grey")),
    band("Put it together (20.7)",
         box("Project C: parallel diskmap", "Scoped worker pool + Condvar queue + shared RwLock directory map", "green")),
])


# Chapter 20: Thread lifetimes and join() timeline (20.1)
D["b202e4c5-21d2"] = """<h1>OS thread lifetimes: joining returns results or panics; detached threads die with main</h1>
<svg viewBox="0 0 628 292" width="628" height="292">""" + marker("t20") + "".join([
    line_of(2, 14, "Top: joined thread transfers ownership in and returns Result&lt;T, Box&lt;dyn Any + Send&gt;&gt;", 11.6, "ink", 650),

    # Main lane (joined)
    line_of(2, 54, "main thread", 11, "ink", 650),
    '<rect x="86" y="34" width="108" height="30" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(140, 53, "spawn(move ||)", 10, "ink", 650, CODE),
    '<rect x="194" y="34" width="126" height="30" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(257, 53, "concurrent work", 10, "muted"),
    '<rect x="320" y="34" width="136" height="30" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4" stroke-dasharray="4 3"/>',
    cline(388, 53, "blocked in join()", 10, "muted"),
    '<rect x="456" y="34" width="168" height="30" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(540, 53, "Ok(sum) / Err(panic)", 10, "ink", 650, CODE),

    # Worker lane (joined)
    line_of(2, 114, "worker thread", 11, "ink", 650),
    '<path d="M194 64 L212 94" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#t20)"/>',
    '<rect x="212" y="94" width="232" height="30" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(328, 113, "owns Vec&lt;u64&gt; ('static) -&gt; computes", 10, "ink", 650, CODE),
    '<path d="M444 94 L456 64" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#t20)"/>',

    '<path d="M2 146 H626" stroke="var(--divider)" stroke-width="1"/>',

    # Detached / abrupt exit hazard
    line_of(2, 168, "Bottom: dropping a JoinHandle detaches the thread — exiting main kills it mid-work!", 11.6, "ink", 650),
    line_of(2, 206, "main thread", 11, "ink", 650),
    '<rect x="86" y="186" width="108" height="30" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(140, 205, "spawn(...)", 10, "ink", 650, CODE),
    '<rect x="194" y="186" width="118" height="30" rx="3" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(253, 205, "drop(handle); exit", 10, "ink", 650, CODE),
    '<path d="M312 182 V276" stroke="var(--svg-red)" stroke-width="1.8" stroke-dasharray="4 3"/>',
    line_of(318, 198, "process terminates", 10.4, "ink", 650),

    line_of(2, 260, "detached", 11, "ink", 650),
    '<path d="M194 216 L212 240" fill="none" stroke="var(--warm-border)" stroke-width="1.6" marker-end="url(#t20)"/>',
    '<rect x="212" y="240" width="100" height="30" rx="3" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(262, 259, "still running...", 10, "muted"),
    '<rect x="312" y="240" width="312" height="30" rx="3" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5" stroke-dasharray="4 3"/>',
    cline(468, 259, "abruptly terminated — Drop never runs!", 10.4, "ink", 650),
]) + "</svg>"


# Chapter 20: thread::spawn vs thread::scope (20.2)
D["c203d5d6-32e3"] = """<h1>thread::spawn requires 'static; thread::scope borrows stack frames and auto-joins</h1>
<svg viewBox="0 0 628 308" width="628" height="308">""" + marker("sc20") + "".join([
    # Left panel: thread::spawn
    '<rect x="2" y="8" width="298" height="290" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4"/>',
    cline(151, 30, "thread::spawn (unscoped)", 12, "ink", 700, CODE),
    word2(16, 44, 270, 58, "Caller stack frame", "let data = vec![1, 2, 3];", "borrowing &amp;data -&gt; E0373 / E0597!", "warm"),
    '<path d="M151 102 V134" fill="none" stroke="var(--svg-red)" stroke-width="1.6" stroke-dasharray="4 3" marker-end="url(#sc20)"/>',
    word2(16, 138, 270, 62, "Compiler cannot prove join()", "Thread might outlive caller stack", "Must move owned data or Arc&lt;T&gt;", "acc"),
    word2(16, 218, 270, 64, "Bound: F: Send + 'static", "Zero borrowed stack references", "Ideal for long-lived background threads", "blue"),

    # Right panel: thread::scope
    '<rect x="328" y="8" width="298" height="290" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(477, 30, "thread::scope(|s| ...)", 12, "ink", 700, CODE),
    word2(342, 44, 270, 58, "Outer frame ('env)", "let mut data = [1, 2, 3, 4];", "lives longer than the entire scope", "blue"),
    '<path d="M412 102 L412 134" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#sc20)"/>',
    '<path d="M542 102 L542 134" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#sc20)"/>',
    word(342, 138, 128, 56, "s.spawn #1", "&amp;mut data[0..2]", "acc"),
    word(484, 138, 128, 56, "s.spawn #2", "&amp;mut data[2..4]", "acc"),
    '<path d="M412 194 L456 218" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#sc20)"/>',
    '<path d="M542 194 L498 218" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#sc20)"/>',
    word2(342, 222, 270, 62, "Implicit join barrier at '}'", "All threads finish BEFORE scope returns", "Zero Arc, zero clone, zero leaks", "green"),
]) + "</svg>"


# Chapter 20: Send and Sync 2x2 matrix & rules (20.3)
D["d204c6e7-43f4"] = """<h1>Send and Sync: the four quadrants of thread safety checked at compile time</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + "".join([
    line_of(2, 14, "Fundamental law: T: Send = ownership may cross threads · T: Sync &lt;=&gt; &amp;T: Send", 11.6, "ink", 650),

    # Column headers
    cline(248, 42, "Sync (&amp;T can be shared)", 11.4, "ink", 700),
    cline(492, 42, "!Sync (&amp;T stays on 1 thread)", 11.4, "ink", 700),

    # Row headers
    line_of(2, 108, "Send", 12, "ink", 700),
    line_of(2, 124, "(move OK)", 10, "muted"),
    line_of(2, 228, "!Send", 12, "ink", 700),
    line_of(2, 244, "(no move)", 10, "muted"),

    # Q1: Send + Sync
    '<rect x="116" y="54" width="248" height="108" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(128, 76, "Send + Sync (most Rust types)", 11.4, "ink", 700),
    line_of(128, 98, "i32 · String · Vec&lt;T&gt; · PathBuf", 10.6, "ink", 600, CODE),
    line_of(128, 118, "AtomicUsize · Mutex&lt;T&gt; · RwLock&lt;T&gt;", 10.6, "ink", 600, CODE),
    line_of(128, 140, "Safe to move OR share &amp;T freely.", 10.2, "muted"),

    # Q2: Send + !Sync
    '<rect x="376" y="54" width="250" height="108" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.6"/>',
    line_of(388, 76, "Send + !Sync (unsynced interior mut)", 11.4, "ink", 700),
    line_of(388, 98, "Cell&lt;T&gt; · RefCell&lt;T&gt; · mpsc::Receiver", 9.6, "ink", 600, CODE),
    line_of(388, 118, "Safe to transfer whole ownership,", 10.2, "muted"),
    line_of(388, 136, "but &amp;T would data-race if shared!", 10.2, "muted"),

    # Q3: !Send + Sync
    '<rect x="116" y="174" width="248" height="108" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.6"/>',
    line_of(128, 196, "!Send + Sync (thread-bound drop)", 11.4, "ink", 700),
    line_of(128, 218, "MutexGuard&lt;'_, T&gt;", 10.6, "ink", 600, CODE),
    line_of(128, 240, "Must unlock on the locking thread,", 10.2, "muted"),
    line_of(128, 258, "yet &amp;MutexGuard only hands out &amp;T.", 10.2, "muted"),

    # Q4: !Send + !Sync
    '<rect x="376" y="174" width="250" height="108" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    line_of(388, 196, "!Send + !Sync (single-thread only)", 11.4, "ink", 700),
    line_of(388, 218, "Rc&lt;T&gt; · *const T · *mut T", 10.6, "ink", 600, CODE),
    line_of(388, 240, "Non-atomic refcount or raw pointer:", 10.2, "muted"),
    line_of(388, 258, "cannot move or share across threads.", 10.2, "muted"),

    line_of(2, 302, "Both traits are unsafe auto traits: structs inherit them automatically when every field has them.", 10.6, "muted"),
]) + "</svg>"


# Chapter 20: How Arc and Mutex compose Send/Sync (20.3)
D["e205b7f8-54a5"] = """<h1>Wrapper rules: Arc needs T: Send + Sync, while Mutex upgrades any T: Send to Sync</h1>
<svg viewBox="0 0 628 242" width="628" height="242">""" + marker("wr20") + "".join([
    # Top row: rejected Arc<Cell<u32>>
    line_of(2, 16, "Rejected by compiler (E0277):", 11.4, "ink", 700),
    word(2, 28, 140, 52, "Cell&lt;u32&gt;", "Send, but !Sync", "blue"),
    '<path d="M142 54 H182" fill="none" stroke="var(--svg-red)" stroke-width="1.6" marker-end="url(#wr20)"/>',
    word(186, 28, 196, 52, "Arc&lt;Cell&lt;u32&gt;&gt;", "needs T: Send + Sync", "acc"),
    '<path d="M382 54 H422" fill="none" stroke="var(--svg-red)" stroke-width="1.6" marker-end="url(#wr20)"/>',
    word(426, 28, 200, 52, "thread::spawn fails!", "Cell is !Sync =&gt; Arc is !Send", "acc"),

    '<path d="M2 102 H626" stroke="var(--divider)" stroke-width="1"/>',

    # Bottom row: accepted Arc<Mutex<Cell<u32>>>
    line_of(2, 124, "Accepted by compiler (Mutex restores Sync via exclusive locking):", 11.4, "ink", 700),
    word(2, 138, 124, 54, "Cell&lt;u32&gt;", "Send + !Sync", "blue"),
    '<path d="M126 165 H156" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#wr20)"/>',
    word(160, 138, 166, 54, "Mutex&lt;Cell&lt;u32&gt;&gt;", "T: Send =&gt; Sync!", "warm"),
    '<path d="M326 165 H356" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#wr20)"/>',
    word(360, 138, 146, 54, "Arc&lt;Mutex&lt;...&gt;&gt;", "Send + Sync", "green"),
    '<path d="M506 165 H534" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#wr20)"/>',
    word(538, 138, 88, 54, "Spawn OK", "Data-race free", "green"),

    line_of(2, 220, "Contrast RwLock&lt;T&gt;: multiple readers get &amp;T simultaneously, so RwLock&lt;T&gt; requires T: Send + Sync to be Sync.", 10.6, "muted"),
]) + "</svg>"


# Chapter 20: Rust Mutex wraps data vs C/C++ detached mutex (20.4)
D["f206a809-65b6"] = """<h1>In Rust, Mutex&lt;T&gt; owns the data — you cannot touch T without holding the guard</h1>
<svg viewBox="0 0 628 248" width="628" height="248">""" + marker("mx20") + "".join([
    # Left: C / C++ style
    '<rect x="2" y="10" width="296" height="226" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(150, 32, "C / C++: Lock sits BESIDE data", 11.6, "ink", 700),
    word(22, 48, 114, 48, "pthread_mutex", "separate object", "grey"),
    word(164, 48, 114, 48, "shared_map", "always reachable!", "warm"),
    '<path d="M221 134 V100" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#mx20)"/>',
    word2(22, 138, 256, 82, "Easy bug: forget lock()", "Code touches shared_map directly", "Compiles cleanly -&gt; silent data race!", "acc"),

    # Right: Rust Mutex<T>
    '<rect x="330" y="10" width="296" height="226" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(478, 32, "Rust: Mutex&lt;T&gt; WRAPS the data", 11.6, "ink", 700),
    '<rect x="352" y="48" width="252" height="76" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.8"/>',
    cline(478, 68, "Mutex&lt;HashMap&lt;...&gt;&gt;", 11.2, "ink", 700, CODE),
    '<rect x="378" y="78" width="200" height="34" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    cline(478, 99, "T (private inside UnsafeCell)", 10.2, "ink", 600, CODE),
    '<path d="M478 158 V128" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#mx20)"/>',
    word2(352, 162, 252, 60, "lock() -&gt; MutexGuard&lt;'_, T&gt;", "Deref/DerefMut grant &amp;T / &amp;mut T;", "Drop unlocks automatically (even on ?)", "green"),
]) + "</svg>"


# Chapter 20: Mutex contention before vs after shortening critical section (20.4)
D["0207991a-76c7"] = """<h1>Before vs after: shrinking the critical section turns serialized waiting into parallelism</h1>
<svg viewBox="0 0 628 290" width="628" height="290">""" + "".join([
    line_of(2, 14, "Before: holding MutexGuard during slow formatting / I/O serializes every worker", 11.4, "ink", 650),
    line_of(2, 46, "Thread 1", 10.4, "ink", 650),
    '<rect x="68" y="28" width="176" height="24" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(156, 44, "LOCKED: read + format + write", 9.6, "ink", 650),

    line_of(2, 78, "Thread 2", 10.4, "ink", 650),
    '<rect x="68" y="60" width="176" height="24" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="4 3"/>',
    cline(156, 76, "blocked waiting for lock", 9.6, "muted"),
    '<rect x="244" y="60" width="176" height="24" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(332, 76, "LOCKED: read + format + write", 9.6, "ink", 650),

    line_of(2, 110, "Thread 3", 10.4, "ink", 650),
    '<rect x="68" y="92" width="352" height="24" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="4 3"/>',
    cline(244, 108, "blocked waiting for lock (2 cores sitting idle!)", 9.6, "muted"),
    '<rect x="420" y="92" width="176" height="24" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(508, 108, "LOCKED: read + format + write", 9.6, "ink", 650),

    '<path d="M2 132 H626" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 152, "After: clone snapshot, drop(guard) immediately, then run slow work in parallel!", 11.4, "ink", 650),
    line_of(2, 184, "Thread 1", 10.4, "ink", 650),
    '<rect x="68" y="166" width="44" height="24" rx="3" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(90, 182, "snap", 9.4, "ink", 650),
    '<rect x="114" y="166" width="160" height="24" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(194, 182, "format + I/O (unlocked!)", 9.6, "ink", 650),

    line_of(2, 216, "Thread 2", 10.4, "ink", 650),
    '<rect x="68" y="198" width="44" height="24" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="3 2"/>',
    '<rect x="112" y="198" width="44" height="24" rx="3" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(134, 214, "snap", 9.4, "ink", 650),
    '<rect x="158" y="198" width="160" height="24" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(238, 214, "format + I/O (parallel!)", 9.6, "ink", 650),

    line_of(2, 248, "Thread 3", 10.4, "ink", 650),
    '<rect x="68" y="230" width="88" height="24" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="3 2"/>',
    '<rect x="156" y="230" width="44" height="24" rx="3" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(178, 246, "snap", 9.4, "ink", 650),
    '<rect x="202" y="230" width="160" height="24" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(282, 246, "format + I/O (parallel!)", 9.6, "ink", 650),

    line_of(2, 278, "All 3 threads finish in ~1/3 the wall-clock time. Never hold a MutexGuard across blocking I/O!", 10.6, "muted"),
]) + "</svg>"


# Chapter 20: AB-BA deadlock vs total lock ordering (20.4)
D["12088a2b-87d8"] = """<h1>Deadlock is safe Rust: opposite lock orders hang forever; total ordering breaks the cycle</h1>
<svg viewBox="0 0 628 242" width="628" height="242">""" + marker("dl20") + "".join([
    # Left: AB-BA Deadlock
    '<rect x="2" y="10" width="298" height="222" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(151, 32, "Before: AB-BA Deadlock Cycle", 11.6, "ink", 700),
    word(20, 48, 114, 44, "Thread 1", "holds Lock A", "blue"),
    word(168, 48, 114, 44, "Lock B", "held by T2", "warm"),
    word(20, 148, 114, 44, "Lock A", "held by T1", "warm"),
    word(168, 148, 114, 44, "Thread 2", "holds Lock B", "blue"),
    '<path d="M134 70 H164" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#dl20)"/>',
    cline(149, 63, "waits", 9.4, "ink", 650),
    '<path d="M225 92 V144" fill="none" stroke="var(--warm-border)" stroke-width="1.5" marker-end="url(#dl20)"/>',
    '<path d="M168 170 H138" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#dl20)"/>',
    cline(153, 163, "waits", 9.4, "ink", 650),
    '<path d="M77 148 V96" fill="none" stroke="var(--warm-border)" stroke-width="1.5" marker-end="url(#dl20)"/>',
    cline(151, 218, "Cycle: neither thread can ever progress", 10, "ink", 650),

    # Right: Ordered acquisition
    '<rect x="328" y="10" width="298" height="222" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(477, 32, "After: Total Lock Order (addr A &lt; B)", 11.6, "ink", 700),
    word2(346, 48, 262, 54, "Rule: always lock lower address first", "ptr::from_ref(a).addr() &lt; addr(b)", "Both Thread 1 and Thread 2 ask for A first", "blue"),
    '<path d="M477 102 V126" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#dl20)"/>',
    word(346, 130, 118, 48, "1. Lock A", "winner acquires", "green"),
    '<path d="M464 154 H486" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#dl20)"/>',
    word(490, 130, 118, 48, "2. Lock B", "free -&gt; completes!", "green"),
    cline(477, 218, "Or better: never hold two locks at once!", 10.2, "ink", 650),
]) + "</svg>"


# Chapter 20: Mutex poisoning lifecycle (20.4)
D["22097b3c-98e9"] = """<h1>Mutex poisoning: a panic mid-update flags potentially broken invariants for later threads</h1>
<svg viewBox="0 0 628 214" width="628" height="214">""" + marker("ps20") + "".join([
    word2(2, 16, 136, 74, "1. Clean Mutex", "is_poisoned() == false", "T1 calls lock() -&gt; Ok", "blue"),
    '<path d="M138 53 H164" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#ps20)"/>',
    word2(168, 16, 146, 74, "2. T1 panics!", "Unwinds while holding", "MutexGuard -&gt; unlocks", "acc"),
    '<path d="M314 53 H340" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#ps20)"/>',
    word2(344, 16, 134, 74, "3. Poisoned", "Next lock() returns", "Err(PoisonError)", "warm"),
    '<path d="M478 53 H504" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#ps20)"/>',
    word2(508, 16, 118, 74, "4. Recover", "into_inner(), fix,", "clear_poison()", "green"),

    '<rect x="2" y="114" width="624" height="86" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(12, 136, "Poisoning is a safety net, NOT a permanent deadlock:", 11.4, "ink", 700),
    line_of(12, 156, "• Most applications call .lock().expect(\"...\") to propagate the panic instead of reading half-written data.", 10.4),
    line_of(12, 174, "• Servers that must stay up recover the guard with err.into_inner(), restore invariants, and call clear_poison().", 10.4),
    line_of(12, 192, "• Note: RwLock poisons ONLY on a writer panic (never a reader panic); OnceLock never poisons.", 10.4, "muted"),
]) + "</svg>"


# Chapter 20: RwLock concurrency timeline + re-entrancy deadlock warning (20.5)
D["320a6c4d-a9fa"] = """<h1>RwLock overlaps concurrent readers, serializes writers, and is NOT re-entrant</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + "".join([
    line_of(2, 14, "Many threads may hold RwLockReadGuard simultaneously; RwLockWriteGuard is exclusive", 11.4, "ink", 650),

    line_of(2, 46, "Reader 1", 10.4, "ink", 650),
    '<rect x="74" y="28" width="160" height="24" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(154, 44, "read() #1 (shared &amp;T)", 9.6, "ink", 650),

    line_of(2, 78, "Reader 2", 10.4, "ink", 650),
    '<rect x="104" y="60" width="150" height="24" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(179, 76, "read() #2 (parallel!)", 9.6, "ink", 650),

    line_of(2, 110, "Writer", 10.4, "ink", 650),
    '<rect x="164" y="92" width="90" height="24" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="4 3"/>',
    cline(209, 108, "waiting", 9.6, "muted"),
    '<rect x="254" y="92" width="150" height="24" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(329, 108, "write() (exclusive &amp;mut T)", 9.6, "ink", 650),

    line_of(2, 142, "Reader 3", 10.4, "ink", 650),
    '<rect x="280" y="124" width="124" height="24" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="4 3"/>',
    cline(342, 140, "blocked by writer", 9.6, "muted"),
    '<rect x="404" y="124" width="150" height="24" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(479, 140, "read() #3 (sees new data)", 9.6, "ink", 650),

    '<path d="M2 164 H626" stroke="var(--divider)" stroke-width="1"/>',

    # Re-entrant read deadlock warning
    '<rect x="2" y="178" width="624" height="98" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(14, 200, "Watch out: taking read() twice on the SAME thread can deadlock!", 11.4, "ink", 700),
    line_of(14, 222, "1. Thread A calls lock.read() (holds reader guard #1).", 9.4, "ink", 600, CODE),
    line_of(14, 240, "2. Thread B calls lock.write() (blocks for A; writer-preferring OS blocks NEW readers).", 9.4, "ink", 600, CODE),
    line_of(14, 258, "3. Thread A calls lock.read() again before dropping #1 -&gt; A waits for B, B waits for A!", 9.4, "ink", 700, CODE),
]) + "</svg>"


# Chapter 20: Condvar wait_while sequence (20.6)
D["420b5d5e-ba0b"] = """<h1>Condvar::wait_while atomically unlocks, sleeps at 0% CPU, and rechecks spurious wakeups</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + marker("cv20") + "".join([
    word(8, 6, 168, 42, "Consumer thread", "calls queue.pop()", "blue"),
    word(230, 6, 168, 42, "Mutex + Condvar", "WorkQueueState", "acc"),
    word(452, 6, 168, 42, "Producer thread", "calls push / close", "green"),

    '<path d="M92 48 V300" stroke="var(--blue-border)" stroke-width="1.5" stroke-dasharray="4 3"/>',
    '<path d="M314 48 V300" stroke="var(--acc-border)" stroke-width="1.5" stroke-dasharray="4 3"/>',
    '<path d="M536 48 V300" stroke="var(--green-border)" stroke-width="1.5" stroke-dasharray="4 3"/>',

    # Step 1: Consumer locks, sees empty, enters wait_while
    '<path d="M98 76 H306" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#cv20)"/>',
    cline(202, 70, "1. lock() -&gt; empty &amp;&amp; !closed", 9.8, "ink", 650),
    '<rect x="22" y="88" width="140" height="58" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="4 3"/>',
    cline(92, 108, "wait_while sleeps", 10, "ink", 650),
    cline(92, 124, "(Mutex UNLOCKED,", 9.6, "muted"),
    cline(92, 138, "0% CPU burned)", 9.6, "muted"),

    # Step 2: Spurious wakeup check
    '<path d="M306 164 H98" fill="none" stroke="var(--warm-border)" stroke-width="1.4" stroke-dasharray="4 3" marker-end="url(#cv20)"/>',
    cline(202, 158, "spurious wakeup? rechecks -&gt; sleeps", 9.4, "muted"),

    # Step 3: Producer locks, pushes, unlocks, notifies
    '<path d="M530 198 H322" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#cv20)"/>',
    cline(426, 192, "2. lock() -&gt; push -&gt; drop(guard)", 9.6, "ink", 650),
    '<path d="M530 226 H322" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#cv20)"/>',
    cline(426, 220, "3. notify_one() / notify_all()", 9.6, "ink", 650),

    # Step 4: Consumer wakes, re-acquires mutex, pops item
    '<path d="M306 254 H98" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#cv20)"/>',
    cline(202, 248, "4. wakes, re-locks, predicate false!", 9.6, "ink", 700),
    '<rect x="22" y="264" width="140" height="30" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(92, 283, "pop_front() -&gt; Some", 10, "ink", 700, CODE),
]) + "</svg>"


# Chapter 20: Project C parallel directory walker architecture (20.7)
D["520c4e6f-cb1c"] = """<h1>Project C parallel walker: lock-free syscalls, batched merges, zero nested locks</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + marker("pw20") + "".join([
    # Top: WorkQueue
    '<rect x="134" y="8" width="360" height="50" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.6"/>',
    cline(314, 28, "WorkQueue: Mutex&lt;pending + active_workers&gt; + Condvar", 11, "ink", 700, CODE),
    cline(314, 46, "pop() waits while empty &amp;&amp; active &gt; 0 · exits when both hit 0", 10, "muted"),

    # Arrows down to 3 worker lanes
    '<path d="M204 58 L104 88" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#pw20)"/>',
    '<path d="M314 58 V88" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#pw20)"/>',
    '<path d="M424 58 L524 88" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#pw20)"/>',

    # Workers inside thread::scope
    '<rect x="2" y="92" width="624" height="92" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.3" stroke-dasharray="5 3"/>',
    line_of(12, 110, "thread::scope(|s| ...) — N scoped worker threads running syscalls 100% unlocked:", 10.6, "ink", 650),
    word2(14, 118, 190, 56, "Worker 1", "fs::read_dir + inspect_file", "(lstat + APFS getattrlist)", "green"),
    word2(219, 118, 190, 56, "Worker 2", "fs::read_dir + inspect_file", "(zero locks held here!)", "green"),
    word2(424, 118, 190, 56, "Worker N", "fs::read_dir + inspect_file", "(collects LocalDirScan)", "green"),

    # Arrows down to short critical sections
    '<path d="M180 184 V216" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#pw20)"/>',
    '<path d="M448 184 V216" fill="none" stroke="var(--warm-border)" stroke-width="1.6" marker-end="url(#pw20)"/>',

    # Bottom shared state (never locked simultaneously!)
    '<rect x="2" y="220" width="302" height="62" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(153, 240, "Mutex&lt;SharedAccounting&gt;", 11, "ink", 700, CODE),
    cline(153, 258, "1 lock per directory (not per file!): WalkReport,", 10, "muted"),
    cline(153, 273, "seen_inodes &amp; seen_clones dedup sets", 10, "muted"),

    '<rect x="324" y="220" width="302" height="62" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.6"/>',
    cline(475, 240, "SharedDirMap (RwLock&lt;BTreeMap&gt;)", 11, "ink", 700, CODE),
    cline(475, 258, "Per-directory DirSummary results map;", 10, "muted"),
    cline(475, 273, "supports concurrent read() snapshots (Ch 21)", 10, "muted"),

    cline(314, 302, "Strict lock discipline: workers NEVER hold two locks at once -&gt; deadlock impossible!", 10.8, "ink", 650),
]) + "</svg>"


# Chapter 20: Real benchmark chart from parallel_walk.csv (20.7)
def parallel_walk_rows():
    p = Path(__file__).with_name("parallel_walk.csv")
    with p.open() as f:
        return list(csv.DictReader(f))


def parallel_walk_bars():
    rows = parallel_walk_rows()
    max_ms = max(float(r["median_ms"]) for r in rows)
    parts = []
    y = 46
    for r in rows:
        mode = r["mode"]
        workers = int(r["workers"])
        ms = float(r["median_ms"])
        speedup = float(r["speedup"])
        label = "walk_dir (seq)" if mode == "walk_dir" else f"parallel ({workers}w)"
        color = "blue" if mode == "walk_dir" else ("green" if workers >= 4 else "acc")
        w = max(8, int(round((ms / max_ms) * 340)))
        parts.append(line_of(2, y + 17, label, 11, "ink", 650, CODE))
        parts.append(
            f'<rect x="148" y="{y}" width="{w}" height="24" rx="3" '
            f'fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
        )
        parts.append(
            line_of(148 + w + 10, y + 17, f"{ms:.2f} ms ({speedup:.2f}x)", 11, "ink", 650, CODE)
        )
        y += 38
    return "".join(parts)


D["620d3f70-dc2d"] = """<h1>Measured parallel directory walk: 4,000 files across 80 APFS directories (lower is faster)</h1>
<svg viewBox="0 0 628 282" width="628" height="282">""" + "".join([
    line_of(2, 16, "Median of 11 release runs · Apple M4 Pro · macOS 27.2 · APFS · Rust 1.100.0 (parallel_walk.csv)", 10.8, "muted"),
    parallel_walk_bars(),
    '<rect x="2" y="238" width="624" height="36" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(12, 260, "Why 2.57x at 8 workers instead of 8x? Kernel VFS / APFS metadata locks serialize part of lstat+getattrlist (Amdahl's law).", 10.2, "muted"),
]) + "</svg>"


# Chapter 20: Project C progress card (20.7)
D["720e2081-ed3e"] = (
    "<h1>Project C (diskmap) after Chapter 20: parallel worker-pool scanner and shared results map</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Tests</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">The code they check</div></div>'
    + checks(
        box("Platform metadata &amp; clone tests (Ch 16–17)", "lstat, BSD flags, statfs volume info, APFS clonefile &amp; single-threaded walk_dir", "blue"),
        box("src/macos.rs · src/portable.rs · src/walk.rs", "<b>inspect_file</b>, <b>inspect_volume</b>, <b>ApfsCloneInfo</b> &amp; iterative <b>walk_dir</b>", "blue"),
    )
    + '<div style="height:6px"></div>'
    + checks(
        box("Parallel parity &amp; concurrency tests (Ch 20)", "Matches walk_dir identically (hard links + APFS clones), missing root &amp; SharedDirMap", "acc"),
        box("src/parallel.rs (#![forbid(unsafe_code)])", "<b>walk_dir_parallel</b> (scoped workers + Condvar queue), <b>DirSummary</b> &amp; <b>SharedDirMap</b> (RwLock)", "acc"),
    )
    + '<div class="row" style="margin:5px 0"><div style="flex:1"></div><div class="arrow" style="visibility:hidden">→</div><div class="c arrow" style="flex:1">↑ re-exports</div></div>'
    + checks(
        '<div class="box" style="flex:1;visibility:hidden"></div>',
        box("src/lib.rs", "Exports single-threaded and parallel walkers plus portable/macOS metadata types", "green"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="row" style="margin-top:10px">'
    + later("Scanner → TUI event channel", "Chapter 21")
    + later("Atomic progress, cancellation, hashing &amp; Trash", "Chapter 22")
    + "</div>"
    + '<div class="s" style="margin-top:10px">Orange marks what Chapter 20 added. Blue is existing Ch 16–17 code. Dashed boxes show what Chapters 21 and 22 will add to finish Project C.</div>'
)
