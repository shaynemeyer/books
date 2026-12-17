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


# ==============================================================================
# Chapter 21: Message Passing and Channels
# ==============================================================================


# Chapter 21: concept map (21.0)
D["a211c4e2-10b1"] = "<h1>Chapter 21 at a glance: ownership-enforced channels, actors, and bounded pipelines</h1>" + DOWN.join([
    band("Foundations and std::sync::mpsc (21.1 and 21.2)",
         box("Channel semantics", "Ownership moves on send (zero copy, T: Send), FIFO order, disconnection", "blue"),
         box("std::sync::mpsc", "Unbounded channel(), bounded sync_channel(N), drop(tx) EOF &amp; try_iter()", "blue")),
    band("Backpressure and crossbeam-channel (21.3)",
         box("Bounded vs unbounded &amp; crossbeam", "O(cap) memory, rendezvous (cap=0), true MPMC, send_timeout &amp; select!", "acc")),
    band("Higher-level architectures (21.4 and 21.5)",
         box("Actor pattern", "Single thread owns state (0 locks), typed Command enum + oneshot reply", "warm"),
         box("Work distribution", "MPMC worker pools, fan-in aggregation, multi-stage pipelines &amp; cascading EOF", "warm")),
    band("Choosing the right tool (21.6)",
         box("Messages vs shared state", "Channels for handoff/streams; RwLock/Mutex for shared lookup tables; hybrids", "grey")),
    band("Put it together (21.7)",
         box("Project C: live TUI channel", "diskmap streams ScanEvent over bounded mpsc into ratatui", "green"),
         box("Project D: etl pipeline launches", "Extract → Transform → Load across bounded crossbeam channels", "green")),
])


# Chapter 21: Ownership transfer across a channel (21.1)
D["b212d5f3-21c2"] = """<h1>Sending a String moves only the 24-byte header across threads — zero byte copy, zero race</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + marker("mv21") + "".join([
    # Producer stack
    '<rect x="2" y="10" width="186" height="164" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(95, 30, "Producer thread stack", 11.2, "ink", 700),
    '<rect x="16" y="44" width="158" height="46" rx="3" fill="var(--grey-bg)" stroke="var(--svg-red)" stroke-width="1.4" stroke-dasharray="4 3"/>',
    cline(95, 62, "message: String", 10.2, "ink", 650, CODE),
    cline(95, 79, "MOVED! (use -&gt; E0382)", 9.6, "ink", 650),
    word2(16, 102, 158, 58, "tx.send(message)", "T must be Send", "(Rc -&gt; E0277!)", "acc"),

    # Channel queue in middle
    '<path d="M188 68 H228" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#mv21)"/>',
    '<rect x="232" y="34" width="164" height="92" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.6"/>',
    cline(314, 56, "Channel FIFO queue", 11.2, "ink", 700),
    '<rect x="248" y="68" width="132" height="44" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    cline(314, 86, "(ptr, len=9, cap=9)", 9.8, "ink", 700, CODE),
    cline(314, 102, "24 bytes moved", 9.6, "muted"),
    '<path d="M396 68 H436" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#mv21)"/>',

    # Consumer stack
    '<rect x="440" y="10" width="186" height="164" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(533, 30, "Consumer thread stack", 11.2, "ink", 700),
    '<rect x="454" y="44" width="158" height="46" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(533, 62, "let msg = rx.recv()?", 9.8, "ink", 700, CODE),
    cline(533, 79, "sole owner of buffer!", 9.6, "muted"),
    word2(454, 102, 158, 58, "Safe mutation / drop", "Zero locks needed", "on received value", "blue"),

    # Heap allocation below
    '<rect x="176" y="212" width="276" height="52" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    cline(314, 232, "Shared Heap Allocation (never copied!)", 11, "ink", 700),
    cline(314, 252, "\"log entry\"  [b'l', b'o', b'g', ...]", 10.4, "ink", 600, CODE),

    # Pointer from consumer stack bottom down to heap (zero overlap!)
    '<path d="M533 174 V238 H456" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#mv21)"/>',
    # Dashed old pointer from producer stack bottom
    '<path d="M95 174 V238 H172" fill="none" stroke="var(--grey-border)" stroke-width="1.3" stroke-dasharray="4 3"/>',

    line_of(2, 286, "Go's motto enforced by the type system: once sent, the producer cannot touch the buffer again.", 10.6, "muted"),
]) + "</svg>"


# Chapter 21: Channel variants and disconnection semantics (21.1)
D["c213e604-32d3"] = """<h1>Channel cardinality (SPSC, MPSC, MPMC) and both disconnection directions</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + marker("cd21") + "".join([
    line_of(2, 14, "Top: cardinality determines which halves can be cloned across threads", 11.4, "ink", 650),

    # Three variant boxes
    word2(2, 26, 198, 76, "SPSC (1 → 1)", "1 Sender, 1 Receiver", "Fastest lock-free ring buffer", "blue"),
    word2(215, 26, 198, 76, "MPSC (N → 1)", "Cloneable Sender, 1 Receiver", "std::sync::mpsc (Receiver !Sync)", "warm"),
    word2(428, 26, 198, 76, "MPMC (N → M)", "Cloneable Sender &amp; Receiver", "crossbeam-channel (both Sync)", "green"),

    '<path d="M2 120 H626" stroke="var(--divider)" stroke-width="1"/>',

    line_of(2, 140, "Bottom: disconnection is an ordinary Result — never a hidden crash or silent hang", 11.4, "ink", 650),

    # Case A: All senders dropped
    '<rect x="2" y="152" width="302" height="146" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(153, 174, "Case 1: All Senders dropped", 11.2, "ink", 700),
    word(16, 186, 86, 44, "tx1, tx2", "dropped", "grey"),
    '<path d="M102 208 H126" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#cd21)"/>',
    word(130, 186, 72, 44, "Queue", "[10, 20]", "warm"),
    '<path d="M202 208 H222" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#cd21)"/>',
    word(226, 186, 66, 44, "rx", "drains", "green"),
    line_of(16, 252, "1. rx.recv() returns Ok(10), Ok(20)", 9.6, "ink", 600, CODE),
    line_of(16, 270, "2. Then Err(RecvError) -&gt; EOF!", 9.6, "ink", 700, CODE),
    line_of(16, 288, "for msg in rx exits cleanly.", 9.8, "muted"),

    # Case B: Receiver dropped
    '<rect x="324" y="152" width="302" height="146" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(475, 174, "Case 2: Receiver dropped early", 11.2, "ink", 700),
    word(338, 186, 88, 44, "tx.send(v)", "tries send", "blue"),
    '<path d="M426 208 H464" fill="none" stroke="var(--svg-red)" stroke-width="1.6" marker-end="url(#cd21)"/>',
    word(468, 186, 144, 44, "rx dropped", "channel closed!", "grey"),
    line_of(338, 252, "Returns Err(SendError(v))!", 9.8, "ink", 700, CODE),
    line_of(338, 270, "err.0 hands ownership of v back", 9.8, "ink", 600),
    line_of(338, 288, "so producer can log or retry.", 9.8, "muted"),
]) + "</svg>"


# Chapter 21: mpsc fan-in and the dropped-sender shutdown trap (21.2)
D["d214f715-43e4"] = """<h1>The #1 mpsc bug: forgetting drop(tx) on the template sender leaves rx hanging forever</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + marker("mp21") + "".join([
    # Left panel: Bug (hanging)
    '<rect x="2" y="10" width="298" height="276" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(151, 32, "Before: Missing drop(tx) -&gt; DEADLOCK", 11.4, "ink", 700),
    word(18, 48, 122, 42, "Worker 1", "tx1.drop() done", "grey"),
    word(162, 48, 122, 42, "Worker 2", "tx2.drop() done", "grey"),
    word(18, 108, 266, 44, "Main thread STILL holds original tx!", "live sender count == 1 (never reaches 0)", "warm"),
    '<path d="M151 152 V182" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#mp21)"/>',
    word2(18, 186, 266, 60, "for msg in rx { ... }", "Blocks forever waiting for", "main's own unused tx to send!", "acc"),
    cline(151, 270, "Program hangs indefinitely!", 10.4, "ink", 700),

    # Right panel: Fixed
    '<rect x="328" y="10" width="298" height="276" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(477, 32, "After: drop(tx) before iterating rx", 11.4, "ink", 700),
    word(344, 48, 122, 42, "Worker 1", "tx1.send() -&gt; drop", "blue"),
    word(488, 48, 122, 42, "Worker 2", "tx2.send() -&gt; drop", "blue"),
    word(344, 108, 266, 44, "Main calls drop(tx); immediately!", "only worker clones remain alive", "green"),
    '<path d="M477 152 V182" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#mp21)"/>',
    word2(344, 186, 266, 60, "let out: Vec&lt;_&gt; = rx.iter().collect();", "Last worker drops its clone -&gt;", "sender count hits 0 -&gt; loop ends!", "green"),
    cline(477, 270, "Clean EOF without any sentinel message!", 10.4, "ink", 700),
]) + "</svg>"


# Chapter 21: Unbounded OOM vs bounded backpressure vs rendezvous (21.3)
D["e2150826-54f5"] = """<h1>Buffer discipline: unbounded OOM hazard vs bounded backpressure vs rendezvous (cap=0)</h1>
<svg viewBox="0 0 628 320" width="628" height="320">""" + marker("bd21") + "".join([
    # Row 1: Unbounded
    line_of(2, 16, "1. Unbounded channel(): fast producer never blocks -&gt; queue grows until OOM!", 11.2, "ink", 700),
    word(2, 26, 118, 46, "Fast Producer", "100k msg/s", "blue"),
    '<path d="M120 49 H150" fill="none" stroke="var(--svg-red)" stroke-width="1.7" marker-end="url(#bd21)"/>',
    '<rect x="154" y="26" width="318" height="46" rx="4" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.6"/>',
    cline(313, 46, "[m1][m2][m3][m4] ... [m982,410]  (growing heap!)", 10, "ink", 700, CODE),
    cline(313, 62, "Zero backpressure — RAM climbs without limit", 9.6, "muted"),
    '<path d="M472 49 H502" fill="none" stroke="var(--grey-border)" stroke-width="1.5" marker-end="url(#bd21)"/>',
    word(506, 26, 120, 46, "Slow Consumer", "1k msg/s", "warm"),

    '<path d="M2 94 H626" stroke="var(--divider)" stroke-width="1"/>',

    # Row 2: Bounded
    line_of(2, 114, "2. Bounded sync_channel(4) / crossbeam::bounded(4): full queue throttles producer automatically", 11.2, "ink", 700),
    word(2, 126, 118, 50, "Fast Producer", "BLOCKED on full", "warm"),
    '<path d="M120 151 H150" fill="none" stroke="var(--warm-border)" stroke-width="1.7" stroke-dasharray="4 3" marker-end="url(#bd21)"/>',
    '<rect x="154" y="126" width="318" height="50" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    '<rect x="166" y="135" width="66" height="32" rx="2" fill="var(--blue-bg)" stroke="var(--blue-border)"/>',
    cline(199, 155, "slot 0", 9.8, "ink", 650, CODE),
    '<rect x="240" y="135" width="66" height="32" rx="2" fill="var(--blue-bg)" stroke="var(--blue-border)"/>',
    cline(273, 155, "slot 1", 9.8, "ink", 650, CODE),
    '<rect x="314" y="135" width="66" height="32" rx="2" fill="var(--blue-bg)" stroke="var(--blue-border)"/>',
    cline(347, 155, "slot 2", 9.8, "ink", 650, CODE),
    '<rect x="388" y="135" width="72" height="32" rx="2" fill="var(--blue-bg)" stroke="var(--blue-border)"/>',
    cline(424, 155, "slot 3", 9.8, "ink", 650, CODE),
    '<path d="M472 151 H502" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#bd21)"/>',
    word(506, 126, 120, 50, "Slow Consumer", "frees 1 slot -&gt;", "green"),
    line_of(154, 193, "Peak memory stays strictly O(capacity) regardless of stream size!", 10, "muted"),

    '<path d="M2 208 H626" stroke="var(--divider)" stroke-width="1"/>',

    # Row 3: Rendezvous (cap = 0)
    line_of(2, 228, "3. Rendezvous channel (capacity = 0): zero buffer — send() and recv() meet simultaneously", 11.2, "ink", 700),
    word(2, 240, 174, 52, "Sender calls send(42)", "blocks until receiver arrives", "blue"),
    '<path d="M176 266 H254" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#bd21)"/>',
    '<rect x="258" y="242" width="112" height="48" rx="24" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.8"/>',
    cline(314, 263, "Handoff", 10.6, "ink", 700),
    cline(314, 279, "0 slots", 9.6, "muted"),
    '<path d="M452 266 H374" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#bd21)"/>',
    word(456, 240, 170, 52, "Receiver calls recv()", "both resume together!", "green"),
    line_of(2, 310, "Useful for lockstep synchronization; too tight for high-throughput pipelines (see Figure 21.6).", 10.2, "muted"),
]) + "</svg>"


# Chapter 21: Real benchmark chart from channel_bench.csv (21.3)
def channel_bench_rows():
    p = Path(__file__).with_name("channel_bench.csv")
    with p.open() as f:
        return list(csv.DictReader(f))


def channel_bench_bars():
    rows = channel_bench_rows()
    max_rate = max(float(r["mmsg_per_sec"]) for r in rows)
    parts = []
    y = 46
    for r in rows:
        name = r["channel"]
        ms = float(r["median_ms"])
        rate = float(r["mmsg_per_sec"])
        if "sync_channel(1)" in name:
            color = "acc"
        elif "unbounded" in name or "channel()" in name:
            color = "warm"
        elif "crossbeam" in name:
            color = "green"
        else:
            color = "blue"
        w = max(8, int(round((rate / max_rate) * 285)))
        parts.append(line_of(2, y + 16, name, 10.2, "ink", 650, CODE))
        parts.append(
            f'<rect x="196" y="{y}" width="{w}" height="24" rx="3" '
            f'fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
        )
        parts.append(
            line_of(196 + w + 8, y + 16, f"{rate:.2f} M/s ({ms:.1f} ms)", 10, "ink", 650, CODE)
        )
        y += 36
    return "".join(parts)


D["f2161937-6506"] = """<h1>Measured channel throughput for 500,000 u64 messages (higher M msg/s is faster)</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + "".join([
    line_of(2, 16, "Median of 11 release runs · Apple M4 Pro · macOS 27.2 · Rust 1.100.0 · crossbeam-channel 0.5.17 (channel_bench.csv)", 10.2, "muted"),
    channel_bench_bars(),
    '<rect x="2" y="266" width="624" height="38" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(12, 282, "Buffer size dominates: cap=64 beats cap=1 by 54x (fewer kernel wakeups); crossbeam bounded(64) beats std by 2.1x.", 9.9, "muted"),
    line_of(12, 297, "Unbounded (gold) hits &gt;120 M/s only because the producer never waits — a production OOM trap if consumers lag.", 9.9, "muted"),
]) + "</svg>"


# Chapter 21: crossbeam select! vs select_biased! (21.3)
D["02172a48-7617"] = """<h1>Multiplexing channels: crossbeam::select! (unbiased) vs select_biased! (priority order)</h1>
<svg viewBox="0 0 628 262" width="628" height="262">""" + marker("sl21") + "".join([
    # Left inputs
    word(2, 16, 174, 48, "stop_rx (control)", "READY: Ok(())", "acc"),
    word(2, 86, 174, 48, "data_rx (work)", "READY: Ok(10), Ok(20)", "blue"),
    word(2, 156, 174, 48, "after(50 ms)", "deadline timer", "warm"),

    '<path d="M176 40 H238" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#sl21)"/>',
    '<path d="M176 110 H238" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#sl21)"/>',
    '<path d="M176 180 H238" fill="none" stroke="var(--warm-border)" stroke-width="1.5" stroke-dasharray="4 3" marker-end="url(#sl21)"/>',

    # Center selector
    '<rect x="242" y="16" width="134" height="188" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.6"/>',
    cline(309, 44, "1 thread blocks", 10.6, "ink", 700),
    cline(309, 62, "on ALL 3 at once", 10.2, "muted"),
    '<rect x="256" y="82" width="106" height="46" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(309, 102, "select! /", 10.2, "ink", 700, CODE),
    cline(309, 118, "select_biased!", 9.8, "ink", 700, CODE),
    cline(309, 156, "0% CPU sleep", 9.8, "muted"),
    cline(309, 172, "until any ready", 9.8, "muted"),

    # Right outputs contrasting unbiased vs biased
    '<path d="M376 74 H414" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#sl21)"/>',
    '<path d="M376 154 H414" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#sl21)"/>',

    word2(418, 22, 208, 84, "select! (unbiased)", "Random choice among ready", "arms (50% stop / 50% data)", "blue"),
    word2(418, 120, 208, 84, "select_biased! (top-down)", "Checks arm 1 first -&gt;", "ALWAYS honors stop_rx!", "green"),

    line_of(2, 246, "Use select! to prevent starvation across peer queues; use select_biased! so shutdown beats queued work.", 10.4, "muted"),
]) + "</svg>"


# Chapter 21: Actor pattern architecture (21.4)
D["12183b59-8728"] = """<h1>The Actor pattern: one dedicated thread owns the HashMap exclusively — zero Mutexes</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("ac21") + "".join([
    # Left: Client handles (Client B on bottom so reply arc enters cleanly with zero overlap!)
    word(2, 16, 154, 52, "Caller shutdown", "MetricsActor::shutdown", "warm"),
    word(2, 86, 154, 52, "Client A", "MetricsHandle (Clone)", "blue"),
    word(2, 156, 154, 52, "Client B", "MetricsHandle (Clone)", "blue"),

    '<path d="M156 42 L202 96" fill="none" stroke="var(--warm-border)" stroke-width="1.6" marker-end="url(#ac21)"/>',
    '<path d="M156 112 H200" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#ac21)"/>',
    '<path d="M156 182 L202 128" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#ac21)"/>',

    # Middle: Bounded mailbox
    '<rect x="204" y="40" width="160" height="148" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.6"/>',
    cline(284, 62, "Bounded Mailbox", 11, "ink", 700),
    cline(284, 78, "sync_channel(16)", 9.6, "muted", 600, CODE),
    '<rect x="216" y="90" width="136" height="24" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)"/>',
    cline(284, 106, "Increment { k, +1 }", 9.2, "ink", 650, CODE),
    '<rect x="216" y="120" width="136" height="24" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)"/>',
    cline(284, 136, "Get { k, reply_tx }", 9.2, "ink", 650, CODE),
    '<rect x="216" y="150" width="136" height="24" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)"/>',
    cline(284, 166, "Shutdown { reply_tx }", 9.2, "ink", 650, CODE),

    '<path d="M364 114 H402" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#ac21)"/>',

    # Right: Actor thread
    '<rect x="406" y="16" width="220" height="192" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(516, 38, "Actor Thread (metrics-actor)", 11, "ink", 700),
    word2(420, 50, 192, 62, "Private Owned State", "let mut counts: HashMap", "Zero Mutex, zero RwLock!", "blue"),
    word2(420, 126, 192, 66, "while let Ok(cmd) = rx.recv()", "Runs 1 command at a time;", "answers via reply.send(val)", "green"),

    # Oneshot reply arc along bottom directly into Client B
    '<path d="M516 208 V242 H79 V212" fill="none" stroke="var(--acc-border)" stroke-width="1.7" stroke-dasharray="5 3" marker-end="url(#ac21)"/>',
    '<rect x="200" y="226" width="246" height="28" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.4"/>',
    cline(323, 244, "Per-request oneshot SyncSender&lt;i64&gt;", 9.8, "ink", 700, CODE),

    line_of(2, 276, "Callers only see ergonomic methods (handle.get(k)); the command enum and oneshot channel stay private.", 10.3, "muted"),
]) + "</svg>"


# Chapter 21: Actor deadlock hazards (21.4)
D["22194c6a-9839"] = """<h1>Message passing does NOT eliminate deadlocks: watch for self-calls and bounded cycles</h1>
<svg viewBox="0 0 628 242" width="628" height="242">""" + marker("ad21") + "".join([
    # Left: Self-call deadlock
    '<rect x="2" y="10" width="298" height="222" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(151, 32, "Hazard 1: Actor Self-Call", 11.4, "ink", 700),
    word2(22, 48, 258, 62, "Actor A handling Command #1", "Calls handle_to_self.get(k)", "and blocks in reply_rx.recv()!", "blue"),
    '<path d="M151 110 V142" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#ad21)"/>',
    word2(22, 146, 258, 56, "Command #2 sits in A's mailbox", "A can never reach rx.recv() again!", "Fix: call internal helper directly.", "warm"),

    # Right: Two-actor bounded mailbox cycle
    '<rect x="328" y="10" width="298" height="222" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(477, 32, "Hazard 2: Bounded Mailbox Cycle", 11.4, "ink", 700),
    word(344, 52, 116, 54, "Actor A", "mailbox FULL", "blue"),
    word(494, 52, 116, 54, "Actor B", "mailbox FULL", "blue"),
    '<path d="M460 68 H490" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#ad21)"/>',
    cline(475, 60, "send", 9.4, "ink", 650),
    '<path d="M494 92 H464" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#ad21)"/>',
    cline(479, 108, "send", 9.4, "ink", 650),
    word2(344, 134, 266, 70, "Both blocked inside send()!", "Neither can drain its own mailbox.", "Fix: acyclic DAG (upstream -&gt; downstream)", "acc"),
]) + "</svg>"


# Chapter 21: Work distribution topologies & 3-stage pipeline with cascading EOF (21.5)
D["321a5d7b-a94a"] = """<h1>Work distribution: MPMC fan-out, fan-in, and cascading EOF in a 3-stage bounded pipeline</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("wd21") + "".join([
    # Stage 1
    word2(2, 66, 120, 108, "Stage 1", "Parse lines", "drops parsed_tx", "blue"),

    # Bounded queue 1
    '<path d="M122 120 H148" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#wd21)"/>',
    '<rect x="152" y="84" width="76" height="72" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(190, 108, "bounded", 9.8, "ink", 700, CODE),
    cline(190, 124, "(cap=K)", 9.8, "ink", 650, CODE),
    cline(190, 142, "MPMC rx", 9.4, "muted"),

    # Fan-out arrows to 3 workers
    '<path d="M228 104 L268 48" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#wd21)"/>',
    '<path d="M228 120 H268" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#wd21)"/>',
    '<path d="M228 136 L268 192" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#wd21)"/>',

    # Stage 2 workers (MPMC cloned Receiver + cloned Sender)
    word(272, 22, 128, 52, "Worker 1", "rx.clone() -&gt; tx.clone()", "green"),
    word(272, 94, 128, 52, "Worker 2", "rx.clone() -&gt; tx.clone()", "green"),
    word(272, 166, 128, 52, "Worker N", "pulls dynamically", "green"),

    # Fan-in arrows to Queue 2
    '<path d="M400 48 L434 104" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#wd21)"/>',
    '<path d="M400 120 H434" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#wd21)"/>',
    '<path d="M400 192 L434 136" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#wd21)"/>',

    # Bounded queue 2
    '<rect x="438" y="84" width="76" height="72" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(476, 108, "bounded", 9.8, "ink", 700, CODE),
    cline(476, 124, "(cap=K)", 9.8, "ink", 650, CODE),
    cline(476, 142, "fan-in", 9.4, "muted"),

    '<path d="M514 120 H536" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#wd21)"/>',

    # Stage 3
    word2(540, 66, 86, 108, "Stage 3", "Aggregate", "(for s in rx)", "acc"),

    # Bottom cascading EOF bar
    '<rect x="2" y="236" width="624" height="42" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(12, 253, "Cascading EOF: Stage 1 drops parsed_tx -&gt; every Stage 2 worker exits &amp; drops its scored_tx clone -&gt; Stage 3 finishes!", 10, "ink", 650),
    line_of(12, 270, "Dynamic pull (shared MPMC Receiver) balances skewed jobs automatically — one slow item never stalls idle workers.", 9.8, "muted"),
]) + "</svg>"


# Chapter 21: Choosing messages vs shared state (21.6)
D["421b6e8c-ba5b"] = """<h1>Choosing the right concurrency model: message passing, shared state, or a hybrid</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + "".join([
    line_of(2, 14, "Match the primitive to the data-flow shape — production systems routinely combine both:", 11.2, "ink", 650),

    # Quadrant 1: Channels
    '<rect x="2" y="26" width="306" height="106" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(14, 48, "Use Bounded Channels (Ch 21)", 11.4, "ink", 700),
    line_of(14, 68, "• Ownership handoff (producer -&gt; consumer)", 10.2),
    line_of(14, 86, "• Multi-stage pipelines needing backpressure", 10.2),
    line_of(14, 104, "• Background progress events to UI (diskmap)", 10.2),
    line_of(14, 122, "Example: Project D ETL, Project C TUI stream", 9.8, "muted"),

    # Quadrant 2: Actors
    '<rect x="320" y="26" width="306" height="106" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.6"/>',
    line_of(332, 48, "Use an Actor Thread (Ch 21.4)", 11.4, "ink", 700),
    line_of(332, 68, "• Complex private state machine or I/O driver", 10.2),
    line_of(332, 86, "• Sequential invariants without lock ordering", 10.2),
    line_of(332, 104, "• Clear typed Command protocol + graceful close", 10.2),
    line_of(332, 122, "Example: metrics service, serial DB writer", 9.8, "muted"),

    # Quadrant 3: Mutex / RwLock
    '<rect x="2" y="144" width="306" height="106" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.6"/>',
    line_of(14, 166, "Use RwLock / Mutex / Condvar (Ch 20)", 11.4, "ink", 700),
    line_of(14, 186, "• Read-mostly shared map/cache (RwLock)", 10.2),
    line_of(14, 204, "• Dynamic recursive trees (pending + active)", 10.2),
    line_of(14, 222, "• Direct lookup without a request-reply hop", 10.2),
    line_of(14, 240, "Example: Project C WorkQueue + SharedDirMap", 9.8, "muted"),

    # Quadrant 4: Atomics (Ch 22 preview)
    '<rect x="320" y="144" width="306" height="106" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    line_of(332, 166, "Use Atomics (Chapter 22 preview)", 11.4, "ink", 700),
    line_of(332, 186, "• Tiny single-word flags &amp; hot counters", 10.2),
    line_of(332, 204, "• Cooperative cancellation (AtomicBool)", 10.2),
    line_of(332, 222, "• Avoid sending 1-word bumps over a channel!", 10.2),
    line_of(332, 240, "Example: Project C Ch 22 cancel &amp; counters", 9.8, "muted"),

    '<rect x="2" y="262" width="624" height="28" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    cline(314, 280, "Hybrid sweet spot: Project C scans with Mutex/Condvar/RwLock AND streams progress over a bounded channel!", 10.2, "ink", 650),
]) + "</svg>"


# Chapter 21: Project C scanner-to-TUI live progress channel (21.7)
D["521c7f9d-cb6c"] = """<h1>Project C live TUI: parallel scanner streams ScanEvent over bounded mpsc to ratatui</h1>
<svg viewBox="0 0 628 282" width="628" height="282">""" + marker("c21") + "".join([
    # Left: Background scanner
    '<rect x="2" y="10" width="196" height="214" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(100, 32, "Background Thread", 11.2, "ink", 700),
    cline(100, 48, "diskmap-scan (ScanHandle)", 9.6, "muted", 600, CODE),
    word2(14, 62, 172, 66, "walk_dir_parallel_with_hook", "N scoped workers scan dirs", "zero locks held during send!", "green"),
    word2(14, 142, 172, 68, "Emits ScanEvent:", "DirCompleted { path, totals }", "Finished(..) / Failed(..)", "acc"),

    # Middle: Bounded channel
    '<path d="M198 118 H242" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#c21)"/>',
    '<rect x="246" y="72" width="124" height="92" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.6"/>',
    cline(308, 96, "sync_channel", 10.4, "ink", 700, CODE),
    cline(308, 114, "(cap = 256)", 10.2, "ink", 700, CODE),
    cline(308, 134, "Bounded memory", 9.6, "muted"),
    cline(308, 150, "if UI lags", 9.6, "muted"),
    '<path d="M370 118 H414" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#c21)"/>',

    # Right: Main UI thread
    '<rect x="418" y="10" width="208" height="214" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(522, 32, "Main Thread (ratatui TUI)", 11.2, "ink", 700),
    cline(522, 48, "Screen RAII guard (Ch 11.7)", 9.6, "muted"),
    word2(430, 62, 184, 66, "view.drain_events(&amp;rx)", "rx.try_iter() non-blocking!", "Sorts top dirs by dedup bytes", "blue"),
    word2(430, 142, 184, 68, "event::poll(50 ms)", "Draws ~20 FPS + handles", "Up/Down/Quit; drop(rx) -&gt; join", "warm"),

    '<rect x="2" y="238" width="624" height="36" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    cline(314, 260, "On quit: drop(rx) unblocks any waiting tx.send() immediately, then ScanHandle::join() exits cleanly!", 10.2, "ink", 650),
]) + "</svg>"


# Chapter 21: Project D streaming ETL bounded-channel pipeline (21.7)
D["621d80ae-dc7d"] = """<h1>Project D (etl): Extract → Transform → Load over bounded crossbeam channels</h1>
<svg viewBox="0 0 628 292" width="628" height="292">""" + marker("d21") + "".join([
    line_of(2, 14, "Normal flow: backpressure keeps in-flight records O(cap); EOF cascades left-to-right", 11.2, "ink", 650),

    word2(2, 30, 140, 88, "Stage 1: Extract", "impl Source", "CsvLines / VecSource", "blue"),

    '<path d="M142 74 H172" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#d21)"/>',
    '<rect x="176" y="42" width="68" height="64" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(210, 66, "bounded", 9.6, "ink", 700, CODE),
    cline(210, 82, "(cap)", 9.6, "ink", 700, CODE),
    cline(210, 96, "Record", 9.2, "muted"),
    '<path d="M244 74 H270" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#d21)"/>',

    word2(274, 30, 144, 88, "Stage 2: Transform", "Vec&lt;Box&lt;dyn Transform&gt;&gt;", "Filter + Map chain", "acc"),

    '<path d="M418 74 H444" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#d21)"/>',
    '<rect x="448" y="42" width="68" height="64" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(482, 66, "bounded", 9.6, "ink", 700, CODE),
    cline(482, 82, "(cap)", 9.6, "ink", 700, CODE),
    cline(482, 96, "Record", 9.2, "muted"),
    '<path d="M516 74 H542" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#d21)"/>',

    word2(546, 30, 80, 88, "Stage 3", "Load", "Sink + flush", "green"),

    '<path d="M2 142 H626" stroke="var(--divider)" stroke-width="1"/>',

    # Error teardown reverse cascade
    line_of(2, 162, "Zero-deadlock error teardown: if Sink fails while queues are full, drop(rx) cascades right-to-left!", 11.2, "ink", 650),
    word2(2, 178, 174, 68, "1. Extract unblocked", "extract_tx.send() -&gt; Err", "breaks loop &amp; exits", "blue"),
    '<path d="M222 212 H180" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#d21)"/>',
    word2(226, 178, 176, 68, "2. Transform exits", "load_tx.send() -&gt; Err", "drops extract_rx!", "warm"),
    '<path d="M448 212 H406" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#d21)"/>',
    word2(452, 178, 174, 68, "3. Load returns Err", "EtlError::Load(\"...\")", "drops load_rx first!", "acc"),

    line_of(2, 274, "All 3 scoped threads join cleanly; run_pipeline returns the exact causal EtlError.", 10.4, "muted"),
]) + "</svg>"


# Chapter 21: Project C & Project D milestone progress card (21.7)
D["721e91bf-ed8e"] = (
    "<h1>Projects C and D after Chapter 21: live TUI channel in diskmap, and Project D (etl) launched</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Project C (project-c-diskmap)</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">Project D (project-d-etl — NEW!)</div></div>'
    + checks(
        box("Existing core (Ch 16–20)", "macos/portable metadata, APFS clones, walk_dir &amp; parallel scoped worker pool", "blue"),
        box("src/error.rs · src/record.rs", "<b>EtlError</b> (thiserror), <b>Record</b> &amp; <b>Value</b> row model (#![forbid(unsafe_code)])", "acc"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("src/events.rs &amp; src/tui.rs (Ch 21)", "<b>spawn_scan</b> bounded channel (<b>ScanEvent</b>) + <b>DiskmapView</b> &amp; ratatui <b>TestBackend</b>", "acc"),
        box("src/stage.rs &amp; src/pipeline.rs (Ch 21)", "<b>Source</b>/<b>Transform</b>/<b>Sink</b> traits + <b>run_pipeline</b> over bounded crossbeam channels", "acc"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="row" style="margin-top:10px">'
    + later("Project C finish: atomics, cancel, dedup hash &amp; Trash", "Chapter 22")
    + later("Project D finish: CSV/JSONL/Parquet → SQLite &amp; Project B", "Chapter 24")
    + "</div>"
    + '<div class="s" style="margin-top:10px">Orange marks everything Chapter 21 added across both crates (8 new project tests). Blue is existing Ch 16–20 code in diskmap.</div>'
)


# =============================================================================
# Chapter 22: Atomics and Lock-Free Programming
# =============================================================================


def atomic_bench_bars():
    path = Path(__file__).resolve().parent / "atomic_bench.csv"
    rows = []
    with path.open() as fh:
        for row in csv.DictReader(fh):
            rows.append((row["strategy"], float(row["median_ms"]), float(row["mops_per_sec"])))
    max_mops = max(r[2] for r in rows)
    out = []
    y = 42
    bar_x = 244
    max_w = 240
    for label, ms, mops in rows:
        w = max(8.0, (mops / max_mops) * max_w)
        if "CachePadded" in label:
            fill, stroke = "var(--green-bg)", "var(--green-border)"
        elif "false sharing" in label:
            fill, stroke = "var(--warm-bg)", "var(--warm-border)"
        elif "Mutex" in label:
            fill, stroke = "var(--grey-bg)", "var(--grey-border)"
        else:
            fill, stroke = "var(--acc-bg)", "var(--acc-border)"
        out.append(line_of(2, y + 16, label.replace("<", "&lt;").replace(">", "&gt;"), 9.8, "ink", 650))
        out.append(
            f'<rect x="{bar_x}" y="{y}" width="{w:.1f}" height="24" rx="3" '
            f'fill="{fill}" stroke="{stroke}" stroke-width="1.5"/>'
        )
        out.append(
            line_of(
                bar_x + w + 8,
                y + 16,
                f"{mops:,.1f} M/s ({ms:.2f} ms)",
                9.4,
                "ink",
                650,
                CODE,
            )
        )
        y += 38
    return "".join(out)


# Chapter 22: concept map (22.0)
D["a221d4e3-10c2"] = "<h1>Chapter 22 at a glance: atomics, memory ordering, lock-free structures, and Project C complete</h1>" + DOWN.join([
    band("Atomic primitives and cache lines (22.1)",
         box("Atomic types &amp; RMW", "AtomicBool, AtomicU64, AtomicPtr, CAS loops, try_update (1.95+) &amp; spin_loop", "blue"),
         box("Cache-line isolation", "False sharing vs #[repr(align(128))] CachePadded across CPU cores", "blue")),
    band("Memory ordering — full treatment (22.2)",
         box("The 5 Rust / C++20 orderings", "Relaxed, Release, Acquire, AcqRel, SeqCst + happens-before &amp; fence()", "acc")),
    band("Lock-free patterns and hazards (22.3, 22.4 and 22.5)",
         box("SPSC ring &amp; Treiber stack", "Acquire/Release ring buffer and AtomicPtr CAS stack", "warm"),
         box("Double-checked locking", "Acquire/Release fast path vs std::sync::OnceLock", "warm"),
         box("ABA &amp; reclamation", "Tagged (tag, idx) words, hazard pointers &amp; epoch reclamation", "warm")),
    band("Measurement and Project C completion (22.6 and 22.7)",
         box("When lock-free pays off", "Real 4-thread benchmark: Mutex vs shared atomic vs false sharing vs padded", "grey"),
         box("Project C complete: diskmap", "Atomic ScanControl, cancel flag, 3-stage SHA-256 duplicates &amp; safe Trash", "green")),
])


# Chapter 22: Non-atomic lost update vs atomic RMW & CAS loop (22.1)
D["b222e5f4-21d3"] = """<h1>Non-atomic read-modify-write loses updates; atomic RMW and CAS loops preserve every step</h1>
<svg viewBox="0 0 628 304" width="628" height="304">""" + marker("at22") + "".join([
    # Left panel: lost update
    '<rect x="2" y="8" width="296" height="288" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4"/>',
    cline(150, 30, "Plain counter += 1 (data race!)", 11.4, "ink", 700),
    word(16, 46, 124, 48, "Core 0", "load x -&gt; 10", "acc"),
    word(160, 46, 124, 48, "Core 1", "load x -&gt; 10", "blue"),
    '<path d="M78 94 V120" fill="none" stroke="var(--acc-border)" stroke-width="1.5" marker-end="url(#at22)"/>',
    '<path d="M222 94 V120" fill="none" stroke="var(--blue-border)" stroke-width="1.5" marker-end="url(#at22)"/>',
    word(16, 124, 124, 46, "add +1 = 11", "store x = 11", "acc"),
    word(160, 124, 124, 46, "add +1 = 11", "store x = 11", "blue"),
    '<path d="M78 170 L132 204" fill="none" stroke="var(--svg-red)" stroke-width="1.6" marker-end="url(#at22)"/>',
    '<path d="M222 170 L168 204" fill="none" stroke="var(--svg-red)" stroke-width="1.6" marker-end="url(#at22)"/>',
    word2(24, 208, 252, 72, "Result: x == 11 (lost +1!)", "Rust forbids this at compile time:", "E0499 on shared &amp;mut u64", "warm"),

    # Right panel: atomic fetch_add and CAS loop
    '<rect x="316" y="8" width="310" height="288" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(471, 30, "Atomic fetch_add &amp; CAS retry loop", 11.4, "ink", 700),
    word2(330, 46, 282, 74, "1. Indivisible hardware RMW", "x.fetch_add(1, Relaxed)", "Core 0: 10-&gt;11, Core 1: 11-&gt;12 (no loss)", "blue"),
    word2(330, 134, 282, 146, "2. Custom update via compare_exchange_weak", "load cur -&gt; compute next = f(cur)", "CAS(cur, next): Ok(_) -&gt; done!", "acc"),
    '<rect x="346" y="218" width="250" height="48" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.4"/>',
    cline(471, 237, "Err(observed) =&gt; cur = observed; retry", 9.8, "ink", 650, CODE),
    cline(471, 255, "Or call x.try_update(...) (Rust 1.95+)", 9.6, "muted"),
]) + "</svg>"


# Chapter 22: False sharing vs CachePadded 128B isolation (22.1 / 22.6)
D["c223f605-32e4"] = """<h1>False sharing vs cache-line padding: why 4 separate atomics still fight over 1 line</h1>
<svg viewBox="0 0 628 294" width="628" height="294">""" + marker("fs22") + "".join([
    # Top: False sharing
    line_of(2, 16, "Before: [AtomicU64; 4] packs all 4 counters into 32 bytes inside ONE 128-byte cache line", 11.2, "ink", 650),
    '<rect x="2" y="28" width="624" height="72" rx="5" fill="var(--warm-bg)" stroke="var(--svg-red)" stroke-width="1.6"/>',
    line_of(14, 46, "Single shared 128-byte cache line (bounces Exclusive -&gt; Invalid across all 4 L1 caches!)", 10.2, "ink", 650),
    '<rect x="14" y="54" width="112" height="36" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.4"/>',
    cline(70, 76, "c[0] (8B)", 10, "ink", 700, CODE),
    '<rect x="130" y="54" width="112" height="36" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.4"/>',
    cline(186, 76, "c[1] (8B)", 10, "ink", 700, CODE),
    '<rect x="246" y="54" width="112" height="36" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    cline(302, 76, "c[2] (8B)", 10, "ink", 700, CODE),
    '<rect x="362" y="54" width="112" height="36" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4"/>',
    cline(418, 76, "c[3] (8B)", 10, "ink", 700, CODE),
    '<rect x="478" y="54" width="136" height="36" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="4 3"/>',
    cline(546, 76, "other 96 bytes", 9.4, "muted"),

    '<path d="M2 122 H626" stroke="var(--divider)" stroke-width="1"/>',

    # Bottom: Padded 128B
    line_of(2, 144, "After: [CachePadded&lt;AtomicU64&gt;; 4] (#[repr(align(128))]) gives every core its OWN cache line", 11.2, "ink", 650),
    '<rect x="2" y="158" width="148" height="82" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(76, 178, "Line 0 (Core 0)", 10.4, "ink", 700),
    '<rect x="14" y="188" width="54" height="24" rx="3" fill="var(--box-bg)" stroke="var(--acc-border)"/>',
    cline(41, 204, "c[0]", 9.6, "ink", 700, CODE),
    '<rect x="72" y="188" width="66" height="24" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="3 2"/>',
    cline(105, 204, "120B pad", 8.8, "muted"),
    cline(76, 230, "Stays in L1!", 9.4, "muted"),

    '<rect x="160" y="158" width="148" height="82" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(234, 178, "Line 1 (Core 1)", 10.4, "ink", 700),
    '<rect x="172" y="188" width="54" height="24" rx="3" fill="var(--box-bg)" stroke="var(--blue-border)"/>',
    cline(199, 204, "c[1]", 9.6, "ink", 700, CODE),
    '<rect x="230" y="188" width="66" height="24" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="3 2"/>',
    cline(263, 204, "120B pad", 8.8, "muted"),
    cline(234, 230, "Stays in L1!", 9.4, "muted"),

    '<rect x="318" y="158" width="148" height="82" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(392, 178, "Line 2 (Core 2)", 10.4, "ink", 700),
    '<rect x="330" y="188" width="54" height="24" rx="3" fill="var(--box-bg)" stroke="var(--green-border)"/>',
    cline(357, 204, "c[2]", 9.6, "ink", 700, CODE),
    '<rect x="388" y="188" width="66" height="24" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="3 2"/>',
    cline(421, 204, "120B pad", 8.8, "muted"),
    cline(392, 230, "Stays in L1!", 9.4, "muted"),

    '<rect x="476" y="158" width="150" height="82" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(551, 178, "Line 3 (Core 3)", 10.4, "ink", 700),
    '<rect x="488" y="188" width="54" height="24" rx="3" fill="var(--box-bg)" stroke="var(--warm-border)"/>',
    cline(515, 204, "c[3]", 9.6, "ink", 700, CODE),
    '<rect x="546" y="188" width="68" height="24" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="3 2"/>',
    cline(580, 204, "120B pad", 8.8, "muted"),
    cline(551, 230, "Stays in L1!", 9.4, "muted"),

    '<rect x="2" y="254" width="624" height="32" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    cline(314, 274, "Measured on Apple M4 Pro: 128B padding jumps 4-thread throughput 4.7x (456 -&gt; 2,159 M ops/s)!", 10.1, "ink", 650),
]) + "</svg>"


# Chapter 22: Why memory reordering happens (22.2)
D["d2240716-43f5"] = """<h1>Three layers can reorder your reads and writes before another core observes them</h1>
<svg viewBox="0 0 628 274" width="628" height="274">""" + marker("ro22") + "".join([
    word2(2, 16, 132, 112, "1. Rust Source", "data = 42;", "ready = true;", "grey"),
    '<path d="M134 72 H164" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#ro22)"/>',

    word2(168, 16, 140, 112, "2. Compiler (LLVM)", "Hoists loads, fuses &amp;", "reorders independent ops", "warm"),
    '<path d="M308 72 H338" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#ro22)"/>',

    word2(342, 16, 144, 112, "3. CPU &amp; Buffers", "Out-of-order + store buf", "(ARM64 weak; x86 TSO)", "acc"),
    '<path d="M486 72 H516" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#ro22)"/>',

    word2(520, 16, 106, 112, "4. Coherent", "L1/L2/L3 cache", "visible to peers", "blue"),

    # Bottom contrast: volatile vs atomic Ordering
    '<rect x="2" y="164" width="302" height="100" rx="5" fill="var(--warm-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    line_of(14, 186, "read_volatile / write_volatile (Ch 14.5)", 10.8, "ink", 700),
    line_of(14, 206, "• Tells compiler not to elide MMIO access", 10.0),
    line_of(14, 224, "• Still a DATA RACE (UB) across threads!", 10.0, "ink", 650),
    line_of(14, 242, "• Zero happens-before guarantees on CPUs", 10.0, "muted"),

    '<rect x="320" y="164" width="306" height="100" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(332, 186, "std::sync::atomic::Ordering (C++20 model)", 10.8, "ink", 700),
    line_of(332, 206, "• Constrains BOTH LLVM AND hardware CPUs", 10.0),
    line_of(332, 224, "• Emits exact barriers (e.g. stlr / ldar on ARM64)", 10.0),
    line_of(332, 242, "• Establishes formal happens-before edges", 10.0, "muted"),
]) + "</svg>"


# Chapter 22: Five memory orderings & Release-Acquire happens-before (22.2)
D["e2251827-5406"] = """<h1>The five Ordering strengths and how Release → Acquire creates a happens-before edge</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + marker("hb22") + "".join([
    # Top spectrum bar
    line_of(2, 14, "Ordering strength spectrum (weakest / cheapest -&gt; strongest / most constrained):", 11.0, "ink", 650),
    '<rect x="2" y="26" width="114" height="44" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4"/>',
    cline(59, 45, "Relaxed", 10.4, "ink", 700, CODE),
    cline(59, 61, "atomicity only", 9.0, "muted"),

    '<path d="M116 48 H130" fill="none" stroke="var(--arrow)" stroke-width="1.4" marker-end="url(#hb22)"/>',
    '<rect x="132" y="26" width="118" height="44" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.4"/>',
    cline(191, 45, "Release", 10.4, "ink", 700, CODE),
    cline(191, 61, "stores (publish)", 9.0, "muted"),

    '<rect x="256" y="26" width="118" height="44" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    cline(315, 45, "Acquire", 10.4, "ink", 700, CODE),
    cline(315, 61, "loads (observe)", 9.0, "muted"),

    '<path d="M374 48 H388" fill="none" stroke="var(--arrow)" stroke-width="1.4" marker-end="url(#hb22)"/>',
    '<rect x="390" y="26" width="110" height="44" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.4"/>',
    cline(445, 45, "AcqRel", 10.4, "ink", 700, CODE),
    cline(445, 61, "RMW both ways", 9.0, "muted"),

    '<path d="M500 48 H514" fill="none" stroke="var(--arrow)" stroke-width="1.4" marker-end="url(#hb22)"/>',
    '<rect x="516" y="26" width="110" height="44" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(571, 45, "SeqCst", 10.4, "ink", 700, CODE),
    cline(571, 61, "1 global order", 9.0, "muted"),

    '<path d="M2 86 H626" stroke="var(--divider)" stroke-width="1"/>',

    # Bottom Release -> Acquire happens-before diagram
    line_of(2, 106, "Release -&gt; Acquire publication (ReleaseAcquireSlot in ch22/ordering.rs):", 11.2, "ink", 650),

    # Producer lane
    '<rect x="2" y="120" width="252" height="142" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(128, 140, "Producer Thread", 11.2, "ink", 700),
    '<rect x="14" y="152" width="228" height="36" rx="3" fill="var(--box-bg)" stroke="var(--blue-border)"/>',
    cline(128, 174, "1. *data.get() = \"happens-before\"", 9.2, "ink", 650, CODE),
    '<path d="M128 188 V208" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#hb22)"/>',
    '<rect x="14" y="212" width="228" height="38" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(128, 235, "2. ready.store(true, Release)", 9.4, "ink", 700, CODE),

    # Synchronizes-with arrow cleanly in center gap (x=254..374)
    '<path d="M244 231 L380 171" fill="none" stroke="var(--acc-border)" stroke-width="2.2" marker-end="url(#hb22)"/>',
    '<rect x="274" y="182" width="80" height="34" rx="3" fill="var(--bg)" stroke="var(--acc-border)" stroke-width="1.1"/>',
    cline(314, 197, "synchronizes", 8.8, "ink", 700),
    cline(314, 210, "with!", 8.8, "ink", 700),

    # Consumer lane
    '<rect x="374" y="120" width="252" height="142" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(500, 140, "Consumer Thread", 11.2, "ink", 700),
    '<rect x="386" y="152" width="228" height="38" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(500, 175, "3. while !ready.load(Acquire) {}", 9.3, "ink", 700, CODE),
    '<path d="M500 190 V208" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#hb22)"/>',
    '<rect x="386" y="212" width="228" height="38" rx="3" fill="var(--box-bg)" stroke="var(--green-border)"/>',
    cline(500, 235, "4. read *data.get() -&gt; GUARANTEED!", 9.0, "ink", 650, CODE),

    '<rect x="2" y="274" width="624" height="30" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    cline(314, 293, "No prior write may sink below Release; no later read may float above Acquire -&gt; step 1 happens-before step 4.", 9.9, "ink", 650),
]) + "</svg>"


# Chapter 22: Dekker's SeqCst litmus test & fence pairing (22.2)
D["f2262938-6517"] = """<h1>When Release/Acquire is not enough: Dekker's store-load pattern requires SeqCst</h1>
<svg viewBox="0 0 628 294" width="628" height="294">""" + marker("dk22") + "".join([
    # Left: Release/Acquire allows (false, false)
    '<rect x="2" y="8" width="304" height="190" rx="5" fill="var(--warm-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    cline(154, 28, "With Release / Acquire (x=false, y=false)", 10.6, "ink", 700),
    word2(14, 42, 134, 62, "Thread 1", "x.store(true, Rel)", "r1 = y.load(Acq)", "blue"),
    word2(160, 42, 134, 62, "Thread 2", "y.store(true, Rel)", "r2 = x.load(Acq)", "acc"),
    '<rect x="14" y="114" width="280" height="72" rx="4" fill="var(--box-bg)" stroke="var(--svg-red)" stroke-dasharray="4 3"/>',
    cline(154, 134, "Both loads can pass each store buffer!", 10.0, "ink", 700),
    cline(154, 152, "r1 == false AND r2 == false is LEGAL!", 10.0, "ink", 650, CODE),
    cline(154, 172, "Neither thread reads the other's store.", 9.4, "muted"),

    # Right: SeqCst forbids (false, false)
    '<rect x="322" y="8" width="304" height="190" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(474, 28, "With SeqCst (single global total order)", 10.6, "ink", 700),
    word2(334, 42, 134, 62, "Thread 1", "x.store(true, SeqCst)", "r1 = y.load(SeqCst)", "blue"),
    word2(480, 42, 134, 62, "Thread 2", "y.store(true, SeqCst)", "r2 = x.load(SeqCst)", "acc"),
    '<rect x="334" y="114" width="280" height="72" rx="4" fill="var(--box-bg)" stroke="var(--green-border)"/>',
    cline(474, 134, "One store MUST come first globally:", 10.0, "ink", 700),
    cline(474, 152, "r1 || r2 is ALWAYS true!", 10.2, "ink", 700, CODE),
    cline(474, 172, "Verified 500x in dekker_seq_cst_round.", 9.4, "muted"),

    # Bottom: fence(Release) + fence(Acquire)
    '<rect x="2" y="212" width="624" height="74" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.3"/>',
    line_of(14, 232, "Standalone fences (std::sync::atomic::fence) decouple ordering from the atomic access:", 10.4, "ink", 700),
    line_of(14, 252, "Producer: write data -&gt; fence(Release) -&gt; ready.store(true, Relaxed)", 9.8, "ink", 650, CODE),
    line_of(14, 272, "Consumer: if ready.load(Relaxed) { fence(Acquire); read data }   (fast path skips fence when false!)", 9.8, "ink", 650, CODE),
]) + "</svg>"


# Chapter 22: Bounded lock-free SpscRing (22.3)
D["02273a49-7628"] = """<h1>Lock-free SpscRing&lt;T, N&gt;: cache-padded head and tail indices with Acquire/Release handshakes</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + marker("sp22") + "".join([
    line_of(2, 16, "Circular buffer of N = 8 UnsafeCell&lt;MaybeUninit&lt;T&gt;&gt; slots (capacity = N - 1 = 7; 1 sentinel slot)", 10.8, "ink", 650),

    # 8 ring slots
    '<rect x="18" y="78" width="70" height="52" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="4 3"/>',
    cline(53, 100, "[0]", 9.4, "muted", 600, CODE),
    cline(53, 116, "uninit", 9.0, "muted"),

    '<rect x="92" y="78" width="70" height="52" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(127, 100, "[1]", 9.4, "ink", 700, CODE),
    cline(127, 116, "item A", 9.4, "ink", 650),

    '<rect x="166" y="78" width="70" height="52" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(201, 100, "[2]", 9.4, "ink", 700, CODE),
    cline(201, 116, "item B", 9.4, "ink", 650),

    '<rect x="240" y="78" width="70" height="52" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(275, 100, "[3]", 9.4, "ink", 700, CODE),
    cline(275, 116, "item C", 9.4, "ink", 650),

    '<rect x="314" y="78" width="70" height="52" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(349, 100, "[4]", 9.4, "ink", 700, CODE),
    cline(349, 116, "item D", 9.4, "ink", 650),

    '<rect x="388" y="78" width="70" height="52" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.6"/>',
    cline(423, 100, "[5]", 9.4, "ink", 700, CODE),
    cline(423, 116, "write next", 9.0, "ink", 650),

    '<rect x="462" y="78" width="70" height="52" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="4 3"/>',
    cline(497, 100, "[6]", 9.4, "muted", 600, CODE),
    cline(497, 116, "uninit", 9.0, "muted"),

    '<rect x="536" y="78" width="70" height="52" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="4 3"/>',
    cline(571, 100, "[7]", 9.4, "muted", 600, CODE),
    cline(571, 116, "uninit", 9.0, "muted"),

    # Head and Tail pointers
    '<path d="M127 50 V74" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#sp22)"/>',
    cline(127, 45, "head = 1 (Consumer)", 10.2, "ink", 700),

    '<path d="M423 50 V74" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#sp22)"/>',
    cline(423, 45, "tail = 5 (Producer)", 10.2, "ink", 700),

    # Producer & Consumer protocol boxes
    word2(2, 152, 304, 110, "Producer::push(&amp;mut self, val) — Cache Line A", "1. tail = load(Relaxed); check next != head.load(Acquire)", "2. write val into buf[tail] -&gt; tail.store(next, Release)", "blue"),
    word2(322, 152, 304, 110, "Consumer::pop(&amp;mut self) — Cache Line B", "1. head = load(Relaxed); check head != tail.load(Acquire)", "2. read val from buf[head] -&gt; head.store(next, Release)", "green"),

    '<rect x="2" y="274" width="624" height="30" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.2"/>',
    cline(314, 293, "split(&amp;mut self) enforces single Producer (!Clone) + single Consumer (!Clone) at compile time (E0599 on clone)!", 9.8, "ink", 650),
]) + "</svg>"


# Chapter 22: TreiberStack CAS retry diagram (22.3)
D["12284b5a-8739"] = """<h1>Lock-free TreiberStack::push: racing pushers link onto head via compare_exchange_weak</h1>
<svg viewBox="0 0 628 280" width="628" height="280">""" + marker("tr22") + "".join([
    # Initial head -> N1 -> null
    line_of(2, 16, "Two threads push concurrently onto shared head: AtomicPtr&lt;Node&lt;T&gt;&gt;:", 11.0, "ink", 650),

    word(2, 36, 98, 44, "head", "AtomicPtr", "acc"),
    '<path d="M100 58 H142" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#tr22)"/>',
    word(146, 36, 98, 44, "Node A", "next: null", "grey"),

    # Thread 1 wins CAS
    '<rect x="2" y="102" width="302" height="128" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(14, 122, "Thread 1 pushes Node X (WINS CAS)", 10.6, "ink", 700),
    line_of(14, 142, "1. cur = head.load(Relaxed) -&gt; Node A", 9.6, "ink", 650, CODE),
    line_of(14, 162, "2. X.next = Node A", 9.6, "ink", 650, CODE),
    line_of(14, 182, "3. CAS(A -&gt; X, Release) =&gt; Ok(A)!", 9.6, "ink", 700, CODE),
    line_of(14, 208, "head now points: X -&gt; A -&gt; null", 9.6, "muted"),

    # Thread 2 retries CAS
    '<rect x="322" y="102" width="304" height="128" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(334, 122, "Thread 2 pushes Node Y (RETRIES CAS)", 10.6, "ink", 700),
    line_of(334, 142, "1. cur = A; Y.next = A", 9.6, "ink", 650, CODE),
    line_of(334, 162, "2. CAS(A -&gt; Y) =&gt; Err(X)  (re-point!)", 9.6, "ink", 650, CODE),
    line_of(334, 182, "3. Y.next = X; CAS(X -&gt; Y) =&gt; Ok(X)!", 9.6, "ink", 700, CODE),
    line_of(334, 208, "head now points: Y -&gt; X -&gt; A -&gt; null", 9.6, "muted"),

    '<rect x="2" y="242" width="624" height="32" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.2"/>',
    cline(314, 262, "Why pop_quiescent takes &amp;mut self here: freeing popped nodes concurrently hits UAF + ABA (Section 22.5)!", 9.9, "ink", 650),
]) + "</svg>"


# Chapter 22: Double-checked locking vs OnceLock (22.4)
D["22295c6b-984a"] = """<h1>Double-checked locking: lock-free Acquire fast path + Mutex slow path (what OnceLock builds in)</h1>
<svg viewBox="0 0 628 292" width="628" height="292">""" + marker("dc22") + "".join([
    # Entry diamond / box
    word(2, 24, 198, 56, "1. Fast check (no lock)", "initialized.load(Acquire)", "blue"),

    # True branch -> fast return
    '<path d="M200 52 H390" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#dc22)"/>',
    cline(295, 44, "true (99.99% of calls)", 9.8, "ink", 700),
    word2(394, 18, 232, 68, "Fast Return (&amp;T)", "Zero mutex, zero syscall!", "Synchronizes with Release store", "green"),

    # False branch -> slow path
    '<path d="M101 80 V120" fill="none" stroke="var(--warm-border)" stroke-width="1.8" marker-end="url(#dc22)"/>',
    line_of(110, 105, "false (cold init)", 9.6, "muted", 650),

    '<rect x="2" y="124" width="624" height="104" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(14, 144, "Slow path (serialized by init_lock: Mutex&lt;()&gt;):", 10.6, "ink", 700),
    word(14, 156, 174, 58, "2. Lock Mutex", "guard = init_lock.lock()", "grey"),
    '<path d="M188 185 H214" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#dc22)"/>',
    word(218, 156, 188, 58, "3. Second check!", "if !initialized.load(Relaxed)", "acc"),
    '<path d="M406 185 H432" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#dc22)"/>',
    word(436, 156, 178, 58, "4. Write + Release", "write(val); store(true, Rel)", "green"),

    # Bottom takeaway
    '<rect x="2" y="242" width="624" height="42" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    cline(314, 260, "Production rule: use std::sync::OnceLock / LazyLock — identical Acquire fast path, zero unsafe!", 10.3, "ink", 700),
    cline(314, 276, "Naive DCL with Relaxed load or plain bool is UB (readers can observe partially constructed T).", 9.5, "muted"),
]) + "</svg>"


# Chapter 22: The ABA problem vs TaggedHead (22.5)
D["322a6d7c-a95b"] = """<h1>The ABA problem: equality of an address is not identity — solved by monotonic tags</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + marker("ab22") + "".join([
    # Top: Naive ABA failure
    line_of(2, 16, "Top: NaiveHead(AtomicU32) — Thread 1 sees A again and corrupts head to freed B!", 11.0, "ink", 650),

    word2(2, 28, 144, 86, "1. Thread 1 reads", "head = A (idx 10)", "stale next = B (paused)", "blue"),
    '<path d="M146 71 H166" fill="none" stroke="var(--arrow)" stroke-width="1.6" marker-end="url(#ab22)"/>',
    word2(170, 28, 148, 86, "2. Thread 2 pops A, B", "pops A -&gt; head = B", "pops &amp; frees B -&gt; C", "warm"),
    '<path d="M318 71 H338" fill="none" stroke="var(--arrow)" stroke-width="1.6" marker-end="url(#ab22)"/>',
    word2(342, 28, 134, 86, "3. Thread 2 pushes A", "reuses slot A (10)", "A.next = C; head = A", "warm"),
    '<path d="M476 71 H496" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#ab22)"/>',
    '<rect x="500" y="28" width="126" height="86" rx="4" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.7"/>',
    cline(563, 48, "4. T1 resumes!", 10.2, "ink", 700),
    cline(563, 66, "CAS(10 -&gt; 20)", 9.6, "ink", 700, CODE),
    cline(563, 84, "SUCCEEDS!", 10.0, "ink", 700),
    cline(563, 102, "head = freed B!", 9.4, "ink", 650),

    '<path d="M2 132 H626" stroke="var(--divider)" stroke-width="1"/>',

    # Bottom: TaggedHead fix
    line_of(2, 152, "Bottom: TaggedHead(AtomicU64) packs (tag: u32, index: u32) — tag increments on every CAS", 11.0, "ink", 650),

    # 64-bit word diagram
    '<rect x="2" y="166" width="240" height="40" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(122, 184, "bits 63..32: monotonic tag (u32)", 9.8, "ink", 700, CODE),
    cline(122, 199, "0 -&gt; 1 -&gt; 2 -&gt; 3 on each update", 9.0, "muted"),
    '<rect x="242" y="166" width="224" height="40" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(354, 184, "bits 31..0: slot index (u32)", 9.8, "ink", 700, CODE),
    cline(354, 199, "10 -&gt; 20 -&gt; 30 -&gt; 10", 9.0, "muted"),
    '<rect x="478" y="166" width="148" height="40" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(552, 184, "1 atomic 64-bit CAS", 9.8, "ink", 700),
    cline(552, 199, "#![forbid(unsafe_code)]", 8.8, "muted", 600, CODE),

    # Result comparison
    '<rect x="2" y="220" width="624" height="90" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(14, 240, "Thread 1 saw (tag=0, idx=10). After Thread 2's 3 updates, head is (tag=3, idx=10).", 10.2, "ink", 650),
    line_of(14, 260, "Thread 1 runs cas((0, 10), 20)  ==&gt;  Err((3, 10))!   Stale update cleanly rejected.", 10.0, "ink", 700, CODE),
    line_of(14, 282, "For arbitrary heap pointers (*mut Node), pair with Hazard Pointers or Epoch Reclamation (crossbeam-epoch).", 9.6, "muted"),
]) + "</svg>"


# Chapter 22: Real benchmark chart from atomic_bench.csv (22.6)
D["422b7e8d-ba6c"] = """<h1>Measured 4-thread counter throughput (4,000,000 increments; higher M ops/s is faster)</h1>
<svg viewBox="0 0 628 292" width="628" height="292">""" + "".join([
    line_of(2, 16, "Median of 11 release runs · Apple M4 Pro · macOS 27.2 · Rust 1.100.0 (atomic_bench.csv)", 10.2, "muted"),
    atomic_bench_bars(),
    '<rect x="2" y="238" width="624" height="46" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(12, 256, "Key lesson: Relaxed is NOT faster than SeqCst on a single contended cache line — cache coherency dominates!", 9.8, "ink", 650),
    line_of(12, 274, "Eliminating contention + false sharing with 128B CachePadded shards yields 2,159 M ops/s (34x over Mutex!).", 9.8, "muted"),
]) + "</svg>"


# Chapter 22: Project C ScanControl atomic progress & instant cancellation (22.7)
D["522c8f9e-cb7d"] = """<h1>Project C ScanControl: lock-free Relaxed telemetry + Release/Acquire instant cancellation</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("sc22") + "".join([
    # Top: Shared Arc<ScanControl>
    '<rect x="134" y="10" width="360" height="86" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.7"/>',
    cline(314, 30, "Arc&lt;ScanControl&gt; (#![forbid(unsafe_code)])", 11.2, "ink", 700),
    '<rect x="148" y="42" width="154" height="42" rx="3" fill="var(--box-bg)" stroke="var(--acc-border)"/>',
    cline(225, 59, "cancelled: AtomicBool", 9.4, "ink", 700, CODE),
    cline(225, 75, "Release / Acquire", 9.0, "muted"),
    '<rect x="314" y="42" width="166" height="42" rx="3" fill="var(--box-bg)" stroke="var(--blue-border)"/>',
    cline(397, 59, "4x AtomicU64 counters", 9.4, "ink", 700, CODE),
    cline(397, 75, "dirs, files, bytes, errors (Relaxed)", 8.6, "muted"),

    # Arrows down
    '<path d="M210 96 L146 138" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#sc22)"/>',
    '<path d="M418 96 L482 138" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#sc22)"/>',

    # Left: Worker pool & Hasher threads
    '<rect x="2" y="142" width="298" height="106" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(151, 162, "Scanner &amp; Duplicate Hash Workers", 10.8, "ink", 700),
    line_of(14, 184, "• Poll is_cancelled() every entry &amp; 64 KiB chunk", 9.8),
    line_of(14, 204, "• Call record_file/dir/error outside every lock", 9.8),
    line_of(14, 224, "• WorkQueue wakes within &lt;= 5 ms on cancel", 9.8),

    # Right: Main TUI thread
    '<rect x="328" y="142" width="298" height="106" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(477, 162, "Main Thread (ratatui TUI / Caller)", 10.8, "ink", 700),
    line_of(340, 184, "• Reads control.snapshot() lock-free each frame", 9.8),
    line_of(340, 204, "• On q/Esc/Ctrl+C: calls handle.cancel() first!", 9.8),
    line_of(340, 224, "• Drop for ScanHandle auto-cancels before join", 9.8),

    '<rect x="2" y="258" width="624" height="24" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.1"/>',
    cline(314, 274, "Zero lock contention during live file counting; mid-directory abort completes in microseconds.", 9.8, "ink", 650),
]) + "</svg>"


# Chapter 22: Project C 3-stage duplicate pipeline & safe Trash move (22.7)
D["622d90af-dc8e"] = """<h1>Project C duplicate detection &amp; safe Trash: 3-stage filter avoids hashing unique files</h1>
<svg viewBox="0 0 628 282" width="628" height="282">""" + marker("dp22") + "".join([
    word2(2, 16, 138, 118, "Stage 1: Size", "Group by logical size", "Skip hard links &amp; clones", "blue"),
    '<path d="M140 75 H164" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#dp22)"/>',

    word2(168, 16, 142, 118, "Stage 2: 4 KiB Prefix", "Parallel SHA-256 prefix", "Drops 99%+ misses", "warm"),
    '<path d="M310 75 H334" fill="none" stroke="var(--warm-border)" stroke-width="1.7" marker-end="url(#dp22)"/>',

    word2(338, 16, 142, 118, "Stage 3: Full SHA-256", "FIPS 180-4 64 KiB chunks", "+ atomic cancel check", "acc"),
    '<path d="M480 75 H504" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#dp22)"/>',

    word2(508, 16, 118, 118, "Safe Trash", "move_to_trash", "Keep 1; disambiguate", "green"),

    # Bottom detail box on non-clobbering Trash
    '<rect x="2" y="164" width="624" height="108" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4"/>',
    line_of(14, 186, "Non-clobbering Trash move (src/trash.rs — #![forbid(unsafe_code)]):", 10.8, "ink", 700),
    line_of(14, 206, "1. Inspect via fs::symlink_metadata (never follows symlinks to trash targets).", 9.9),
    line_of(14, 226, "2. Try report.txt -&gt; report (2).txt -&gt; report (3).txt using atomic fs::hard_link + remove_file (never clobbers!).", 9.9),
    line_of(14, 246, "3. Cross-device fallback (EXDEV): create_new(true) + io::copy + sync_all + remove_file; macOS ~/.Trash &amp; Linux XDG.", 9.9),
]) + "</svg>"


# Chapter 22: Project C (diskmap) COMPLETE milestone card (22.7)
D["722ea1b0-ed9f"] = (
    "<h1>Project C complete (diskmap): macOS storage manager with parallel scan, TUI, atomics, dedup &amp; Trash</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Platform, Walk &amp; TUI (Ch 16–21)</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">Chapter 22 Completion (NEW!)</div></div>'
    + checks(
        box("src/macos.rs · src/portable.rs · src/walk.rs", "<b>statfs</b>, BSD flags, APFS <b>getattrlist</b> clones &amp; iterative walker (Ch 16–17)", "blue"),
        box("src/progress.rs (Ch 22)", "<b>ScanControl</b>: lock-free <b>AtomicU64</b> counters (<b>Relaxed</b>) + <b>AtomicBool</b> cancel (<b>Rel/Acq</b>)", "acc"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("src/parallel.rs · src/events.rs · src/tui.rs", "Scoped worker pool, <b>RwLock</b> map, bounded <b>mpsc</b> events + live <b>ratatui</b> TUI (Ch 20–21, upgraded with cancel!)", "blue"),
        box("src/duplicates.rs · src/trash.rs (Ch 22)", "Pure-Rust FIPS 180-4 <b>Sha256</b> 3-stage parallel dedup + non-clobbering <b>move_to_trash</b>", "acc"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="row" style="margin-top:10px">'
    + box("Project C Milestone: COMPLETE", "10 modules · 20 unit tests · #![forbid(unsafe_code)] everywhere outside macos.rs · ready for Project F MCP tools (Ch 33)", "green")
    + "</div>"
    + '<div class="s" style="margin-top:10px">Orange marks Chapter 22 additions; blue is existing Ch 16–21 code (now wired to atomic ScanControl).</div>'
)


