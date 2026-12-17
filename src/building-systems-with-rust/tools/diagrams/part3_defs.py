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


# =============================================================================
# Chapter 23: Asynchronous Programming with Futures
# =============================================================================


def async_scale_bars():
    path = Path(__file__).resolve().parent / "async_scale.csv"
    rows = []
    with path.open() as fh:
        for row in csv.DictReader(fh):
            rows.append((row["kind"], int(row["concurrency"]), float(row["median_ms"]), float(row["us_per_unit"])))
    # Show the key C10K scaling points: 1,000 OS threads vs 1,000 & 10,000 Tokio tasks
    selected = [
        ("1,000 OS threads (2 MiB stacks)", "os_thread", 1000, "var(--acc-bg)", "var(--acc-border)"),
        ("500 OS threads (2 MiB stacks)", "os_thread", 500, "var(--warm-bg)", "var(--warm-border)"),
        ("1,000 Tokio multi_thread tasks", "tokio_multi_thread", 1000, "var(--blue-bg)", "var(--blue-border)"),
        ("1,000 Tokio current_thread tasks", "tokio_current_thread", 1000, "var(--green-bg)", "var(--green-border)"),
        ("10,000 Tokio multi_thread tasks", "tokio_multi_thread", 10000, "var(--blue-bg)", "var(--blue-border)"),
        ("10,000 Tokio current_thread tasks", "tokio_current_thread", 10000, "var(--green-bg)", "var(--green-border)"),
    ]
    lookup = {(k, c): (ms, us) for k, c, ms, us in rows}
    max_ms = max(lookup[(k, c)][0] for _, k, c, _, _ in selected)
    out = []
    y = 40
    bar_x = 248
    max_w = 216
    for label, kind, conc, fill, stroke in selected:
        ms, us = lookup[(kind, conc)]
        w = max(8.0, (ms / max_ms) * max_w)
        out.append(line_of(2, y + 16, label, 9.7, "ink", 650))
        out.append(
            f'<rect x="{bar_x}" y="{y}" width="{w:.1f}" height="24" rx="3" '
            f'fill="{fill}" stroke="{stroke}" stroke-width="1.5"/>'
        )
        out.append(
            line_of(
                bar_x + w + 8,
                y + 16,
                f"{ms + 1e-9:.2f} ms ({us:.2f} us/ea)",
                9.3,
                "ink",
                650,
                CODE,
            )
        )
        y += 34
    return "".join(out)


# Chapter 23: concept map (23.0)
D["a231c5e4-10d3"] = "<h1>Chapter 23 at a glance: futures, async/await, executors, async I/O, channels, and Project F</h1>" + DOWN.join([
    band("Why async and the Future trait (23.1 and 23.2)",
         box("The C10K problem", "10,000+ idle connections without 10,000 2 MiB OS thread stacks", "blue"),
         box("Future::poll &amp; Waker", "Lazy zero-cost state machines polled via Pin&lt;&amp;mut Self&gt; &amp; Context", "blue")),
    band("Compiler lowering and runtimes (23.3 and 23.4)",
         box("async / await &amp; Pin", "Compiler state-machine enums, self-borrows &amp; Send across .await", "acc"),
         box("Executors &amp; scheduling", "MiniExecutor from std::task::Wake; Tokio work-stealing &amp; spawn_blocking", "acc")),
    band("Async I/O, channels, and control flow (23.5, 23.6 and 23.7)",
         box("epoll / kqueue / IOCP", "Nonblocking I/O driver wiring kernel readiness to Waker::wake()", "warm"),
         box("mpsc, oneshot &amp; watch", "Async backpressure, RPC replies &amp; latest-value shutdown broadcasts", "warm"),
         box("Cancel, join! &amp; select!", "Drop-based cancellation, try_join!, and cancel-safety rules", "warm")),
    band("Put it together (23.8)",
         box("Project F launches: mcp", "Hand-rolled async JSON-RPC 2.0 MCP server skeleton over stdio", "green")),
])


# Chapter 23: OS threads vs async tasks memory & scheduling model (23.1)
D["b232d6f5-21e4"] = """<h1>C10K scaling: 10,000 OS threads allocate gigabytes of stacks; 10,000 async tasks fit in megabytes</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("ck23") + "".join([
    # Left panel: 1:1 OS threads
    '<rect x="2" y="8" width="298" height="270" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(151, 30, "1:1 OS Thread per Connection", 11.4, "ink", 700),
    word(16, 44, 270, 44, "Thread #1 (2 MiB default stack)", "blocked in read() — kernel context", "warm"),
    word(16, 96, 270, 44, "Thread #2 (2 MiB default stack)", "blocked in read() — kernel context", "warm"),
    cline(151, 156, "... 9,997 more kernel threads ...", 10.0, "muted", 650),
    word(16, 168, 270, 44, "Thread #10,000 (2 MiB stack)", "blocked in read() — kernel context", "warm"),
    '<rect x="16" y="222" width="270" height="44" rx="4" fill="var(--box-bg)" stroke="var(--svg-red)" stroke-width="1.3"/>',
    cline(151, 240, "~20 GiB virtual stacks + heavy", 9.8, "ink", 700),
    cline(151, 256, "kernel scheduler &amp; TLB thrashing", 9.4, "muted"),

    # Right panel: M:N async tasks
    '<rect x="322" y="8" width="304" height="270" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(474, 30, "M:N Async Tasks on N Worker Threads", 11.4, "ink", 700),
    '<rect x="336" y="44" width="276" height="96" rx="4" fill="var(--box-bg)" stroke="var(--green-border)" stroke-width="1.2"/>',
    cline(474, 62, "10,000 Future state machines (heap)", 10.2, "ink", 700),
    '<rect x="348" y="72" width="58" height="26" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)"/>',
    cline(377, 89, "Task 1", 9.0, "ink", 650),
    '<rect x="412" y="72" width="58" height="26" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)"/>',
    cline(441, 89, "Task 2", 9.0, "ink", 650),
    '<rect x="476" y="72" width="58" height="26" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)"/>',
    cline(505, 89, "Task 3", 9.0, "ink", 650),
    '<rect x="540" y="72" width="60" height="26" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)"/>',
    cline(570, 89, "...10k", 9.0, "ink", 650),
    cline(474, 122, "Only live locals across .await (&lt; 512 B each)", 9.4, "muted"),

    '<path d="M474 140 V164" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#ck23)"/>',
    word2(336, 168, 276, 44, "Tokio Executor + epoll/kqueue/IOCP", "Multiplexes all 10k sockets on CPU cores", "", "blue"),
    '<rect x="336" y="222" width="276" height="44" rx="4" fill="var(--box-bg)" stroke="var(--green-border)" stroke-width="1.3"/>',
    cline(474, 240, "User-space poll() switches in ~300 ns", 9.8, "ink", 700),
    cline(474, 256, "10,000 tasks run cleanly on 1 OS thread!", 9.4, "muted"),
]) + "</svg>"


# Chapter 23: Real scaling benchmark from async_scale.csv (23.1)
D["c233e706-32f5"] = """<h1>Measured spawn + wake + join latency: OS threads vs Tokio tasks (lower ms is faster)</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + "".join([
    line_of(2, 16, "Median of 9 release runs · Apple M4 Pro · macOS 27.2 · Rust 1.100.0 · Tokio 1.54.2 (async_scale.csv)", 9.9, "muted"),
    async_scale_bars(),
    '<rect x="2" y="250" width="624" height="40" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(12, 267, "1,000 Tokio current_thread tasks finish in 0.33 ms (44x faster than 1,000 OS threads at 14.57 ms).", 9.7, "ink", 650),
    line_of(12, 283, "10,000 Tokio tasks finish in 3.12 ms — 4.7x faster than spawning just 1,000 OS threads!", 9.7, "muted"),
]) + "</svg>"


# Chapter 23: Future::poll & Waker handshake sequence (23.2)
D["d234f817-4306"] = """<h1>Pull-based Future::poll and Waker handshake: futures do zero work until polled</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + marker("fp23") + "".join([
    # 3 vertical lanes: Executor, Future, Reactor/Timer
    word(8, 8, 174, 38, "Executor", "owns ready queue", "blue"),
    word(226, 8, 176, 38, "Future (pinned)", "impl Future::poll", "acc"),
    word(444, 8, 176, 38, "Reactor / Timer", "OS kqueue or thread", "green"),

    '<path d="M95 46 V264" stroke="var(--blue-border)" stroke-width="1.4" stroke-dasharray="4 3"/>',
    '<path d="M314 46 V264" stroke="var(--acc-border)" stroke-width="1.4" stroke-dasharray="4 3"/>',
    '<path d="M532 46 V264" stroke="var(--green-border)" stroke-width="1.4" stroke-dasharray="4 3"/>',

    # Step 1: poll(Pin<&mut Self>, &mut cx)
    '<path d="M95 72 H308" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#fp23)"/>',
    cline(202, 65, "1. poll(Pin&lt;&amp;mut Self&gt;, &amp;mut cx)", 9.6, "ink", 700, CODE),

    # Step 2: clone waker into shared state
    '<path d="M314 102 H526" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#fp23)"/>',
    cline(423, 95, "2. store waker.clone_from(cx.waker())", 9.3, "ink", 650, CODE),

    # Step 3: return Poll::Pending
    '<path d="M314 134 H101" fill="none" stroke="var(--warm-border)" stroke-width="1.7" stroke-dasharray="5 3" marker-end="url(#fp23)"/>',
    cline(206, 127, "3. return Poll::Pending (task sleeps!)", 9.6, "ink", 700),

    # Step 4: event completes -> waker.wake()
    '<rect x="448" y="152" width="168" height="28" rx="4" fill="var(--green-bg)" stroke="var(--green-border)"/>',
    cline(532, 170, "4. Timer / Socket ready!", 9.8, "ink", 700),
    '<path d="M448 166 H101" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#fp23)"/>',
    cline(274, 159, "5. waker.wake() -&gt; push task back onto ready queue", 9.6, "ink", 700),

    # Step 5: re-poll -> Poll::Ready(val)
    '<path d="M95 206 H308" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#fp23)"/>',
    cline(202, 199, "6. re-poll(Pin&lt;&amp;mut Self&gt;, &amp;mut cx)", 9.0, "ink", 700, CODE),
    '<path d="M314 238 H101" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#fp23)"/>',
    cline(206, 231, "7. return Poll::Ready(output)", 9.8, "ink", 700, CODE),

    '<rect x="2" y="272" width="624" height="32" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    cline(314, 292, "Contract: returning Pending without registering the Waker hangs forever; never poll again after Ready.", 9.8, "ink", 650),
]) + "</svg>"


# Chapter 23: async fn lowering to self-referential enum & Pin (23.3)
D["e2350928-5417"] = """<h1>How rustc lowers async fn: a self-referential state-machine enum that requires Pin</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + marker("sm23") + "".join([
    # Left: async fn source
    '<rect x="2" y="8" width="234" height="248" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(119, 28, "Source: async fn (ch23/async_await)", 10.2, "ink", 700),
    line_of(12, 54, "async fn slice_across_await() {", 9.2, "ink", 650, CODE),
    line_of(12, 74, "  let buf = String::from(...);", 9.2, "ink", 650, CODE),
    line_of(12, 94, "  let word: &amp;str = &amp;buf[..5];", 9.2, "ink", 700, CODE),
    '<rect x="10" y="106" width="218" height="24" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)"/>',
    line_of(14, 122, "  yield_now().await; // suspend", 9.2, "ink", 700, CODE),
    line_of(12, 150, "  word.len()", 9.2, "ink", 650, CODE),
    line_of(12, 170, "}", 9.2, "ink", 650, CODE),
    '<rect x="12" y="190" width="214" height="54" rx="4" fill="var(--box-bg)" stroke="var(--blue-border)"/>',
    cline(119, 209, "`word` borrows `buf` across", 9.4, "ink", 700),
    cline(119, 225, ".await =&gt; Future is !Unpin!", 9.4, "ink", 650, CODE),
    cline(119, 239, "(Keeps Ch 11.5 Pin promise!)", 8.8, "muted"),

    '<path d="M236 132 H268" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#sm23)"/>',

    # Right: lowered state-machine enum
    '<rect x="272" y="8" width="354" height="248" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    cline(449, 28, "Compiler-Generated Anonymous Enum (impl Future)", 10.4, "ink", 700),

    word(286, 42, 326, 42, "State 0: Start", "no locals constructed yet", "grey"),
    '<path d="M449 84 V102" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#sm23)"/>',

    '<rect x="286" y="104" width="326" height="82" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(449, 122, "State 1: SuspendedAtYield (pinned in memory!)", 9.8, "ink", 700),
    '<rect x="298" y="132" width="132" height="44" rx="3" fill="var(--box-bg)" stroke="var(--blue-border)"/>',
    cline(364, 150, "buf: String", 9.4, "ink", 700, CODE),
    cline(364, 166, "addr 0x1000", 8.8, "muted", 600, CODE),
    '<rect x="466" y="132" width="134" height="44" rx="3" fill="var(--box-bg)" stroke="var(--acc-border)"/>',
    cline(533, 150, "word: &amp;str", 9.4, "ink", 700, CODE),
    cline(533, 166, "ptr -&gt; buf[..5]", 8.8, "ink", 650, CODE),
    '<path d="M466 154 H434" fill="none" stroke="var(--svg-red)" stroke-width="1.7" marker-end="url(#sm23)"/>',

    '<path d="M449 186 V204" fill="none" stroke="var(--arrow)" stroke-width="1.5" marker-end="url(#sm23)"/>',
    word(286, 206, 326, 38, "State 2: Done", "returns Poll::Ready(5); drops buf", "green"),

    '<rect x="2" y="268" width="624" height="34" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.2"/>',
    cline(314, 289, "Pin&lt;&amp;mut Self&gt; (via Box::pin or std::pin::pin!) guarantees State 1 never moves while `word` points into `buf`.", 9.6, "ink", 650),
]) + "</svg>"


# Chapter 23: Send across .await points (23.3)
D["f2361a39-6528"] = """<h1>Send across .await: any local alive across a suspension point enters the Future's type</h1>
<svg viewBox="0 0 628 282" width="628" height="282">""" + marker("sd23") + "".join([
    # Left: MutexGuard held across .await (FAILS)
    '<rect x="2" y="8" width="302" height="266" rx="5" fill="var(--warm-bg)" stroke="var(--svg-red)" stroke-width="1.6"/>',
    cline(153, 28, "REJECTED by tokio::spawn (!Send)", 10.6, "ink", 700),
    line_of(14, 52, "let mut g = counter.lock().unwrap();", 9.0, "ink", 700, CODE),
    '<rect x="12" y="64" width="280" height="26" rx="3" fill="var(--acc-bg)" stroke="var(--svg-red)"/>',
    line_of(18, 81, "yield_now().await;  // g still alive!", 9.0, "ink", 700, CODE),
    line_of(14, 108, "*g += 1;", 9.0, "ink", 650, CODE),

    word2(14, 124, 278, 72, "State enum holds MutexGuard&lt;'_, u64&gt;", "MutexGuard is !Send (Ch 20.3)!", "Work-stealing could unlock on wrong OS thread", "acc"),
    '<rect x="14" y="206" width="278" height="56" rx="4" fill="var(--box-bg)" stroke="var(--svg-red)"/>',
    cline(153, 226, "error: future cannot be sent", 9.6, "ink", 700, CODE),
    cline(153, 242, "between threads safely", 9.6, "ink", 700, CODE),
    cline(153, 256, "(same for Rc&lt;T&gt; across .await)", 8.8, "muted"),

    # Right: scoped guard dropped before .await (PASSES)
    '<rect x="322" y="8" width="304" height="266" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(474, 28, "ACCEPTED by tokio::spawn (Send!)", 10.6, "ink", 700),
    '<rect x="334" y="42" width="280" height="52" rx="3" fill="var(--box-bg)" stroke="var(--green-border)"/>',
    line_of(342, 58, "let val = {", 9.0, "ink", 650, CODE),
    line_of(342, 74, "  let mut g = counter.lock().unwrap();", 9.0, "ink", 650, CODE),
    line_of(342, 88, "  *g += 1; *g }; // g dropped here!", 9.0, "ink", 700, CODE),
    '<rect x="334" y="102" width="280" height="24" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)"/>',
    line_of(342, 118, "yield_now().await;  // only u64 alive", 9.0, "ink", 700, CODE),

    word2(334, 138, 280, 62, "State enum holds only `val: u64`", "u64 is Send =&gt; Future is Send!", "Also prevents blocking-lock deadlocks!", "green"),
    '<rect x="334" y="210" width="280" height="52" rx="4" fill="var(--box-bg)" stroke="var(--green-border)"/>',
    cline(474, 230, "Rule: drop std::sync::MutexGuard", 9.6, "ink", 700),
    cline(474, 248, "before .await (or use tokio::sync::Mutex)", 9.2, "muted"),
]) + "</svg>"


# Chapter 23: Executors, Tokio work-stealing & spawn_blocking (23.4)
D["02372b4a-7639"] = """<h1>Tokio multi-thread scheduler: per-worker queues, work stealing, and spawn_blocking pool</h1>
<svg viewBox="0 0 628 326" width="628" height="326">""" + marker("ex23") + "".join([
    # Top: Global injection queue
    word(174, 8, 280, 44, "Global Injection Queue", "Tasks spawned from outside workers", "blue"),
    '<path d="M244 52 L134 86" fill="none" stroke="var(--blue-border)" stroke-width="1.5" marker-end="url(#ex23)"/>',
    '<path d="M384 52 L394 86" fill="none" stroke="var(--blue-border)" stroke-width="1.5" marker-end="url(#ex23)"/>',

    # Worker 0 and Worker 1
    '<rect x="2" y="90" width="234" height="132" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(119, 110, "Async Worker 0 (OS Thread)", 10.4, "ink", 700),
    word(14, 120, 210, 44, "Local Run Queue [T1, T2, T3]", "LIFO slot + 256-slot ring", "box"),
    word(14, 170, 210, 44, "Polls fast nonblocking tasks", "coop budget prevents starvation", "green"),

    '<rect x="278" y="90" width="234" height="132" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(395, 110, "Async Worker 1 (OS Thread)", 10.4, "ink", 700),
    word(290, 120, 210, 44, "Local Run Queue [empty!]", "idle -&gt; steals half of Worker 0", "warm"),
    word(290, 170, 210, 44, "Steals T2, T3 via atomic queue", "balances load across cores", "green"),

    # Work-stealing arrow between Worker 0 and Worker 1
    '<path d="M236 142 H274" fill="none" stroke="var(--acc-border)" stroke-width="1.9" marker-end="url(#ex23)"/>',
    cline(255, 134, "steal", 9.2, "ink", 700),

    # Right: Blocking thread pool
    '<rect x="526" y="90" width="100" height="132" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(576, 112, "Blocking Pool", 9.6, "ink", 700),
    cline(576, 136, "spawn_blocking", 8.6, "ink", 650, CODE),
    cline(576, 158, "CPU hashing,", 8.8, "muted"),
    cline(576, 176, "tokio::fs,", 8.8, "muted", 600, CODE),
    cline(576, 194, "SQLite / FFI", 8.8, "muted"),

    '<path d="M512 192 H524" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#ex23)"/>',

    # Bottom golden rule box
    '<rect x="2" y="236" width="624" height="82" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(14, 256, "Golden rule of async runtimes: NEVER block an async worker thread!", 10.8, "ink", 700),
    line_of(14, 276, "• Calling std::thread::sleep, heavy SHA-256, or blocking fs::read on Worker 0 stalls EVERY task in its queue!", 9.6, "ink"),
    line_of(14, 296, "• Offload blocking/CPU work to tokio::task::spawn_blocking — or choose current_thread for simple stdio CLI tools.", 9.6, "muted"),
]) + "</svg>"


# Chapter 23: Async I/O Reactor wiring epoll/kqueue/IOCP to Waker (23.5)
D["12383c5b-874a"] = """<h1>Async I/O under the hood: how Tokio's mio reactor turns OS readiness into Waker::wake()</h1>
<svg viewBox="0 0 628 298" width="628" height="298">""" + marker("io23") + "".join([
    # Top row: Task -> Nonblocking socket -> Kernel I/O Driver
    word2(2, 14, 188, 78, "1. Async Task", "stream.read(&amp;mut buf).await", "syscall returns EAGAIN", "blue"),
    '<path d="M190 53 H216" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#io23)"/>',
    word2(220, 14, 188, 78, "2. Tokio I/O Driver (mio)", "stores cx.waker() by fd Token", "returns Poll::Pending", "acc"),
    '<path d="M408 53 H434" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#io23)"/>',
    word2(438, 14, 188, 78, "3. OS Kernel Readiness", "Linux: epoll · macOS: kqueue", "Windows: AFD / IOCP", "green"),

    # Return path: Packet arrives -> Kernel wakes driver -> Waker -> Executor re-polls
    '<path d="M532 92 V132" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#io23)"/>',
    word2(438, 136, 188, 74, "4. Socket Readable!", "NIC delivers TCP packet", "kernel returns ready Token", "green"),
    '<path d="M438 173 H412" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#io23)"/>',
    word2(220, 136, 188, 74, "5. Driver Calls Waker", "looks up Token -&gt; Waker", "calls waker.wake()!", "acc"),
    '<path d="M220 173 H194" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#io23)"/>',
    word2(2, 136, 188, 74, "6. Task Re-Polled", "read() copies ready bytes", "returns Poll::Ready(Ok(n))", "blue"),

    # Bottom note on tokio::fs vs sockets/pipes
    '<rect x="2" y="226" width="624" height="64" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.3"/>',
    line_of(14, 246, "Why tokio::fs uses spawn_blocking (not epoll/kqueue):", 10.4, "ink", 700),
    line_of(14, 264, "• Regular disk files on POSIX are always reported 'ready' by epoll/kqueue even when disk I/O blocks.", 9.5, "ink"),
    line_of(14, 280, "• Tokio delegates tokio::fs to spawn_blocking (while Linux io_uring async file I/O remains unstable).", 9.5, "muted"),
]) + "</svg>"


# Chapter 23: Async channels side by side (23.6)
D["22394d6c-985b"] = """<h1>Tokio async channels (tokio::sync): mpsc, oneshot, watch, and broadcast compared</h1>
<svg viewBox="0 0 628 330" width="628" height="330">""" + marker("ch23") + "".join([
    # Q1: mpsc
    '<rect x="2" y="8" width="306" height="150" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 28, "1. tokio::sync::mpsc (many -&gt; 1)", 10.6, "ink", 700, CODE),
    word(14, 38, 66, 40, "Tx 1", "Clone", "box"),
    word(14, 84, 66, 40, "Tx 2", "Clone", "box"),
    '<path d="M80 58 L110 76" fill="none" stroke="var(--blue-border)" stroke-width="1.5" marker-end="url(#ch23)"/>',
    '<path d="M80 104 L110 86" fill="none" stroke="var(--blue-border)" stroke-width="1.5" marker-end="url(#ch23)"/>',
    word(114, 58, 92, 46, "bounded(N)", "FIFO queue", "acc"),
    '<path d="M206 81 H230" fill="none" stroke="var(--blue-border)" stroke-width="1.5" marker-end="url(#ch23)"/>',
    word(234, 58, 62, 46, "Rx", "1 owner", "green"),
    line_of(14, 144, "Backpressure via send().await &amp; reserve().await", 9.3, "muted"),

    # Q2: oneshot
    '<rect x="320" y="8" width="306" height="150" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(332, 28, "2. tokio::sync::oneshot (1 -&gt; 1, once)", 10.4, "ink", 700, CODE),
    word(332, 58, 86, 46, "Sender", "send(v) sync!", "box"),
    '<path d="M418 81 H454" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#ch23)"/>',
    word(458, 58, 60, 46, "1 val", "slot", "warm"),
    '<path d="M518 81 H546" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#ch23)"/>',
    word(550, 58, 64, 46, "Rx", ".await", "green"),
    line_of(332, 144, "RPC &amp; async actor replies; consumed on first send", 9.3, "muted"),

    # Q3: watch
    '<rect x="2" y="170" width="306" height="152" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(14, 190, "3. tokio::sync::watch (latest value)", 10.4, "ink", 700, CODE),
    word(14, 220, 82, 46, "Sender", "send_replace", "box"),
    '<path d="M96 243 H114" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#ch23)"/>',
    word(118, 220, 80, 46, "Latest T", "overwrites!", "acc"),
    '<path d="M198 235 L222 220" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#ch23)"/>',
    '<path d="M198 251 L222 266" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#ch23)"/>',
    word(226, 200, 70, 40, "Rx 1", "changed()", "box"),
    word(226, 246, 70, 40, "Rx 2", "changed()", "box"),
    line_of(14, 308, "Shutdown flags &amp; live config; zero unbounded growth", 9.3, "muted"),

    # Q4: broadcast
    '<rect x="320" y="170" width="306" height="152" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(332, 190, "4. tokio::sync::broadcast (many -&gt; all)", 10.3, "ink", 700, CODE),
    word(332, 220, 80, 46, "Tx (Clone)", "send(v)", "box"),
    '<path d="M412 243 H432" fill="none" stroke="var(--warm-border)" stroke-width="1.5" marker-end="url(#ch23)"/>',
    word(436, 220, 80, 46, "Ring(N)", "clones T", "warm"),
    '<path d="M516 235 L540 220" fill="none" stroke="var(--warm-border)" stroke-width="1.5" marker-end="url(#ch23)"/>',
    '<path d="M516 251 L540 266" fill="none" stroke="var(--warm-border)" stroke-width="1.5" marker-end="url(#ch23)"/>',
    word(544, 200, 70, 40, "Rx 1", "all msgs", "box"),
    word(544, 246, 70, 40, "Rx 2", "Lagged?", "box"),
    line_of(332, 308, "Event fan-out (T: Clone); slow readers get RecvError::Lagged", 9.1, "muted"),
]) + "</svg>"


# Chapter 23: Drop-based cancellation, join! and try_join! timeline (23.7)
D["323a5e7d-a96c"] = """<h1>Rust async cancellation is drop-based: compare join!, try_join!, and timeout</h1>
<svg viewBox="0 0 628 292" width="628" height="292">""" + marker("cj23") + "".join([
    # Row 1: tokio::join!(a, b)
    line_of(2, 18, "1. tokio::join!(fut_a, fut_b) — runs both concurrently on one task; waits for BOTH:", 10.6, "ink", 700),
    line_of(2, 48, "fut_a", 9.8, "ink", 650, CODE),
    '<rect x="64" y="32" width="160" height="24" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.4"/>',
    cline(144, 48, "Ready(10)", 9.4, "ink", 650),
    line_of(2, 78, "fut_b", 9.8, "ink", 650, CODE),
    '<rect x="64" y="62" width="330" height="24" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    cline(229, 78, "runs concurrently -&gt; Ready(32)", 9.4, "ink", 650),
    '<path d="M394 30 V88" stroke="var(--green-border)" stroke-width="1.6" stroke-dasharray="4 3"/>',
    line_of(404, 62, "returns (10, 32)", 10.0, "ink", 700, CODE),

    '<path d="M2 102 H626" stroke="var(--divider)" stroke-width="1"/>',

    # Row 2: tokio::try_join!(a, b)
    line_of(2, 122, "2. tokio::try_join!(fut_a, fut_b) — first Err cancels &amp; drops sibling immediately:", 10.6, "ink", 700),
    line_of(2, 152, "fut_a", 9.8, "ink", 650, CODE),
    '<rect x="64" y="136" width="130" height="24" rx="3" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    cline(129, 152, "Ready(Err(...))!", 9.4, "ink", 700),
    line_of(2, 182, "fut_b", 9.8, "ink", 650, CODE),
    '<rect x="64" y="166" width="130" height="24" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.4"/>',
    cline(129, 182, "waiting...", 9.4, "muted"),
    '<rect x="194" y="166" width="230" height="24" rx="3" fill="var(--warm-bg)" stroke="var(--svg-red)" stroke-dasharray="4 3"/>',
    cline(309, 182, "DROPPED at .await (Drop guards run!)", 9.4, "ink", 700),
    '<path d="M194 132 V194" stroke="var(--svg-red)" stroke-width="1.8"/>',
    line_of(434, 162, "returns Err(...)", 10.0, "ink", 700, CODE),

    '<path d="M2 206 H626" stroke="var(--divider)" stroke-width="1"/>',

    # Row 3: timeout / JoinHandle::abort
    '<rect x="2" y="218" width="624" height="66" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.3"/>',
    line_of(14, 238, "3. Dropping a Future or calling JoinHandle::abort() cancels ONLY at .await points:", 10.4, "ink", 700),
    line_of(14, 256, "• Destructors (Drop) of all live locals run automatically (verified in timeout_drop_runs_drop_guards).", 9.5, "ink"),
    line_of(14, 274, "• Note: abort() cancels spawned tasks cleanly, returning Err(JoinError) with err.is_cancelled() == true.", 9.5, "muted"),
]) + "</svg>"


# Chapter 23: select! cancellation safety before & after (23.7)
D["423b6f8e-ba7d"] = """<h1>tokio::select! cancellation safety: losing partial bytes vs keeping buffers outside select!</h1>
<svg viewBox="0 0 628 302" width="628" height="302">""" + marker("cs23") + "".join([
    # Left panel: UNSAFE read_line inside select!
    '<rect x="2" y="8" width="302" height="286" rx="5" fill="var(--warm-bg)" stroke="var(--svg-red)" stroke-width="1.6"/>',
    cline(153, 28, "TRAP: read_line(&amp;mut s) in select!", 10.6, "ink", 700),
    word2(14, 42, 278, 60, "Iter 1: stream sends 'hel' (no '\\n')", "read_line buffers 'hel' internally", "tick.tick() wins select! -&gt; drops future!", "acc"),
    '<path d="M153 102 V124" fill="none" stroke="var(--svg-red)" stroke-width="1.7" marker-end="url(#cs23)"/>',
    word2(14, 128, 278, 56, "Internal byte buffer DROPPED!", "'hel' is SILENTLY LOST forever!", "Tokio docs: read_line is NOT cancel safe", "acc"),
    '<path d="M153 184 V206" fill="none" stroke="var(--svg-red)" stroke-width="1.7" marker-end="url(#cs23)"/>',
    word2(14, 210, 278, 72, "Iter 2: stream sends 'lo\\n'", "Fresh read_line reads only 'lo'!", "Corrupted line: 'lo' instead of 'hello'!", "grey"),

    # Right panel: CANCEL-SAFE Lines::next_line() / caller-owned buffer
    '<rect x="322" y="8" width="304" height="286" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(474, 28, "SAFE: Buffer lives OUTSIDE select!", 10.6, "ink", 700),
    word2(334, 42, 280, 60, "Iter 1: stream sends 'hel' (no '\\n')", "Lines::next_line() / read_bounded_line", "appends 'hel' into outer buf; tick wins", "blue"),
    '<path d="M474 102 V124" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#cs23)"/>',
    word2(334, 128, 280, 56, "Outer buffer survives drop!", "buf still holds b\"hel\" intact", "(Same idea: tokio::pin!(work) outside loop)", "green"),
    '<path d="M474 184 V206" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#cs23)"/>',
    word2(334, 210, 280, 72, "Iter 2: stream sends 'lo\\n'", "Appends 'lo' -&gt; yields complete 'hello'!", "Verified in ch23/cancel_select.rs!", "green"),
]) + "</svg>"


# Chapter 23: Project F stdio transport & JSON-RPC 2.0 stream discipline (23.8)
D["523c709f-cb8e"] = """<h1>Project F (mcp) async stdio transport: strict stream separation &amp; bounded framing</h1>
<svg viewBox="0 0 628 290" width="628" height="290">""" + marker("mc23") + "".join([
    # Left: Host / Claude client
    '<rect x="2" y="34" width="124" height="202" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.6"/>',
    cline(64, 118, "MCP Client", 11.2, "ink", 700),
    cline(64, 136, "(Claude / CLI)", 9.6, "muted"),
    cline(64, 154, "spawns child", 9.2, "muted"),

    # stdin pipe -> transport
    '<path d="M126 74 H212" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#mc23)"/>',
    cline(169, 64, "stdin (UTF-8)", 9.2, "ink", 700),
    cline(169, 88, "1 JSON / line", 8.8, "muted"),

    # stdout pipe <- transport
    '<path d="M216 146 H130" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#mc23)"/>',
    cline(173, 136, "stdout (ONLY)", 9.2, "ink", 700),
    cline(173, 160, "compact JSON+\\n", 8.8, "muted"),

    # stderr pipe <- diagnostics
    '<path d="M216 210 H130" fill="none" stroke="var(--warm-border)" stroke-width="1.6" stroke-dasharray="4 3" marker-end="url(#mc23)"/>',
    cline(173, 200, "stderr", 9.2, "ink", 700),
    cline(173, 224, "logs &amp; stats", 8.8, "muted"),

    # Middle: transport.rs
    '<rect x="216" y="20" width="212" height="226" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(322, 42, "src/transport.rs (async)", 10.6, "ink", 700, CODE),
    word2(228, 54, 188, 56, "tokio::select! { biased; }", "1. watch::Receiver shutdown", "2. read_bounded_line (1 MiB)", "box"),
    word2(228, 120, 188, 52, "src/jsonrpc.rs", "parse_request -&gt; -32700/-32600", "Box&lt;RpcResponse&gt; err", "box"),
    word2(228, 182, 188, 52, "Generic AsyncBufRead/Write", "stdin/stdout in prod;", "tokio::io::duplex in tests!", "green"),

    # Arrows to mcp.rs
    '<path d="M428 110 H456" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#mc23)"/>',
    '<path d="M460 144 H432" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#mc23)"/>',

    # Right: mcp.rs
    '<rect x="460" y="20" width="166" height="226" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(543, 40, "src/mcp.rs", 10.6, "ink", 700, CODE),
    word(472, 50, 142, 41, "initialize / ping", "MCP 2025-11-25", "box"),
    word(472, 97, 142, 41, "tools/list", "ToolDefinition JSON", "box"),
    word(472, 144, 142, 41, "tools/call", "ToolRegistry dispatch", "box"),
    word(472, 191, 142, 44, "Starter Tools", "echo · server_info", "blue"),

    '<rect x="2" y="256" width="624" height="26" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.1"/>',
    cline(314, 273, "Rule: NEVER call println! in an MCP stdio server — any stray stdout byte corrupts JSON-RPC framing!", 9.6, "ink", 700),
]) + "</svg>"


# Chapter 23: Project F MCP handshake & tool-call sequence (23.8)
D["623d81a0-dc9f"] = """<h1>Project F MCP session sequence (pinned revision 2025-11-25 over JSON-RPC 2.0)</h1>
<svg viewBox="0 0 628 302" width="628" height="302">""" + marker("sq23") + "".join([
    word(4, 8, 126, 42, "Client (Host)", "writes stdin", "blue"),
    word(498, 8, 126, 42, "mcp-server", "writes stdout", "green"),
    '<path d="M67 50 V268" stroke="var(--blue-border)" stroke-width="1.5" stroke-dasharray="4 3"/>',
    '<path d="M561 50 V268" stroke="var(--green-border)" stroke-width="1.5" stroke-dasharray="4 3"/>',

    # 1. initialize
    '<path d="M67 74 H555" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#sq23)"/>',
    cline(314, 67, '1. {"jsonrpc":"2.0","id":1,"method":"initialize",...}', 9.2, "ink", 700, CODE),

    # 2. initialize result
    '<path d="M561 108 H73" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#sq23)"/>',
    cline(314, 101, '2. {"id":1,"result":{"protocolVersion":"2025-11-25","capabilities":{...}}}', 8.7, "ink", 650, CODE),

    # 3. notifications/initialized (NO reply!)
    '<path d="M67 142 H555" fill="none" stroke="var(--warm-border)" stroke-width="1.7" stroke-dasharray="5 3" marker-end="url(#sq23)"/>',
    cline(314, 135, '3. {"jsonrpc":"2.0","method":"notifications/initialized"} (no id =&gt; NO reply)', 8.7, "ink", 700, CODE),

    # 4. tools/list
    '<path d="M67 176 H555" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#sq23)"/>',
    cline(314, 169, '4. {"jsonrpc":"2.0","id":2,"method":"tools/list"}', 9.2, "ink", 650, CODE),
    '<path d="M561 204 H73" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#sq23)"/>',
    cline(314, 197, '5. {"id":2,"result":{"tools":[{"name":"echo",...},{"name":"server_info",...}]}}', 8.6, "ink", 650, CODE),

    # 5. tools/call
    '<path d="M67 232 H555" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#sq23)"/>',
    cline(314, 225, '6. {"id":3,"method":"tools/call","params":{"name":"echo","arguments":{...}}}', 8.7, "ink", 700, CODE),
    '<path d="M561 260 H73" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#sq23)"/>',
    cline(314, 253, '7. {"id":3,"result":{"content":[{"type":"text","text":"hi"}]}}', 9.0, "ink", 700, CODE),

    '<rect x="2" y="272" width="624" height="24" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.1"/>',
    cline(314, 288, "Verified end-to-end both in-memory (tokio::io::duplex) and via spawned child process (tests/stdio_cli.rs).", 9.6, "ink", 650),
]) + "</svg>"


# Chapter 23: Project F (mcp) launch milestone card (23.8)
D["723e92b1-ed0a"] = (
    "<h1>Project F launches (mcp): hand-rolled async JSON-RPC 2.0 MCP server over stdio</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Chapter 23 Skeleton (NEW!)</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">Planned Extensions (Ch 24–33)</div></div>'
    + checks(
        box("src/jsonrpc.rs · src/mcp.rs (Ch 23)", "JSON-RPC 2.0 wire types, <b>-32700..-32603</b> codes, MCP <b>2025-11-25</b> handshake &amp; <b>ToolRegistry</b>", "acc"),
        later("Ch 24: Backpressure &amp; Limits", "Concurrency semaphore, request queue caps &amp; timeouts"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("src/transport.rs · src/main.rs (Ch 23)", "Cancel-safe <b>read_bounded_line</b> (1 MiB), <b>select!</b> + <b>watch</b> shutdown, <b>mcp-server</b> binary", "acc"),
        later("Ch 28, 32 &amp; 33: Capstone", "Input validation, tracing spans &amp; exposing Projects B, C and D as MCP tools"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="row" style="margin-top:10px">'
    + box("Project F Status: LAUNCHED", "4 modules · 6 unit tests + 1 child-process stdio test · #![forbid(unsafe_code)] · Tokio 1.54.2 portable", "green")
    + "</div>"
    + '<div class="s" style="margin-top:10px">Orange marks Chapter 23 additions; dashed boxes show how Project F grows into the Chapter 33 capstone.</div>'
)


def word3(x, y, w, h, top, sub1, sub2, sub3, color):
    return (
        f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="4" '
        f'fill="var(--{color}-bg)" stroke="var(--{color}-border)" stroke-width="1.5"/>'
        + f'<text x="{x + w / 2}" y="{y + 17}" text-anchor="middle" font-size="10.8" font-weight="650" font-family="{CODE}" fill="var(--svg-ink)">{top}</text>'
        + f'<text x="{x + w / 2}" y="{y + 33}" text-anchor="middle" font-size="9.6" fill="var(--svg-muted)">{sub1}</text>'
        + f'<text x="{x + w / 2}" y="{y + 47}" text-anchor="middle" font-size="9.6" fill="var(--svg-muted)">{sub2}</text>'
        + f'<text x="{x + w / 2}" y="{y + 61}" text-anchor="middle" font-size="9.6" fill="var(--svg-muted)">{sub3}</text>'
    )


def sqlite_batch_bars():
    import math

    rows = []
    with (Path(__file__).resolve().parent / "sqlite_batch.csv").open() as f:
        for row in csv.DictReader(f):
            rows.append((row["id"], row["label"], float(row["median_ms"]), float(row["rows_per_sec"])))

    baseline_ms = rows[0][2]
    colors = {
        "delete_autocommit": ("var(--acc-bg)", "var(--svg-red)"),
        "wal_autocommit": ("var(--warm-bg)", "var(--warm-border)"),
        "wal_batch_10": ("var(--blue-bg)", "var(--blue-border)"),
        "wal_batch_100": ("var(--green-bg)", "var(--green-border)"),
        "wal_batch_500": ("var(--green-bg)", "var(--green-border)"),
    }

    # Log10 scale from 0.05 ms to 250 ms
    min_log = math.log10(0.05)
    max_log = math.log10(250.0)
    bar_x = 208
    max_w = 224

    def x_for_ms(ms: float) -> float:
        frac = (math.log10(max(ms, 0.05)) - min_log) / (max_log - min_log)
        return bar_x + max(6.0, min(max_w, frac * max_w))

    out = []
    # Vertical grid ticks at 0.1, 1, 10, 100 ms
    for tick_ms, tick_lbl in [(0.1, "0.1 ms"), (1.0, "1 ms"), (10.0, "10 ms"), (100.0, "100 ms")]:
        tx = x_for_ms(tick_ms)
        out.append(
            f'<path d="M{tx:.1f} 32 V214" stroke="var(--divider)" stroke-width="1" stroke-dasharray="3 3"/>'
        )
        out.append(cline(tx, 228, tick_lbl, 8.8, "muted", 600, CODE))

    y = 40
    for mode_id, label, ms, rps in rows:
        fill, stroke = colors[mode_id]
        w = x_for_ms(ms) - bar_x
        speedup = baseline_ms / ms
        speed_txt = "1x" if mode_id == "delete_autocommit" else f"{speedup:.0f}x"
        out.append(line_of(2, y + 16, label, 9.4, "ink", 650))
        out.append(
            f'<rect x="{bar_x}" y="{y}" width="{w:.1f}" height="24" rx="3" '
            f'fill="{fill}" stroke="{stroke}" stroke-width="1.5"/>'
        )
        out.append(
            line_of(
                bar_x + w + 7,
                y + 16,
                f"{ms:.2f} ms · {rps / 1000.0:,.1f}k/s ({speed_txt})",
                8.9,
                "ink",
                650,
                CODE,
            )
        )
        y += 35
    return "".join(out)


# Chapter 24: concept map (24.0)
D["a241d5f4-10e4"] = "<h1>Chapter 24 at a glance: concurrent architectures, backpressure, databases, and liveness</h1>" + DOWN.join([
    band("Execution engines &amp; bridging (24.1, 24.2 and 24.3)",
         box("Thread pools &amp; work stealing", "Fixed bounded queues vs Rayon Chase-Lev deques", "blue"),
         box("Event loops &amp; reactors", "Single-threaded readiness/timer loops vs proactors", "blue"),
         box("Hybrid sync/async", "spawn_blocking, dedicated !Sync actors &amp; Rayon oneshots", "blue")),
    band("Stability &amp; durable writes (24.4 and 24.5)",
         box("Backpressure &amp; flow control", "Little's Law, bounded queues, semaphores, load shedding &amp; tokens", "acc"),
         box("Writing to a database", "SQLite ?1 params, WAL batched tx &amp; PostgreSQL pools/retries", "acc")),
    band("Failure modes &amp; architecture choice (24.6 and 24.7)",
         box("Deadlock, livelock &amp; starvation", "Coffman rules, MutexGuard across .await &amp; yield_now", "warm"),
         box("Choosing a model", "Matching single-thread, pools, channels, mio, Tokio &amp; hybrid", "warm")),
    band("Finish Part III (24.8)",
         box("Project D COMPLETE (etl)", "CSV / JSONL / Parquet -&gt; SQLite &amp; Project B kvstore", "green"),
         box("Project F hardened (mcp)", "Semaphore limits, load shedding, timeouts &amp; bounded replies", "green")),
])


# Chapter 24: Fixed thread pool vs Rayon work-stealing deques (24.1)
D["b242e605-21f5"] = """<h1>Thread pools: central bounded FIFO queue vs Rayon's per-worker work-stealing deques</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + marker("tp24") + "".join([
    # Left panel: Fixed bounded queue
    '<rect x="2" y="8" width="298" height="294" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(151, 29, "Fixed Thread Pool (Central Queue)", 11.0, "ink", 700),
    word2(18, 42, 266, 56, "Submitters -&gt; bounded(cap) MPMC", "submit() blocks (backpressure)", "try_submit() sheds load if full", "box"),
    '<path d="M90 98 V126" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#tp24)"/>',
    '<path d="M151 98 V126" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#tp24)"/>',
    '<path d="M212 98 V126" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#tp24)"/>',
    word(18, 130, 82, 46, "Worker 0", "pulls FIFO", "warm"),
    word(110, 130, 82, 46, "Worker 1", "pulls FIFO", "warm"),
    word(202, 130, 82, 46, "Worker 2", "pulls FIFO", "warm"),
    word3(18, 190, 266, 96, "Trade-offs &amp; sizing", "• Simple, predictable FIFO fairness", "• One shared queue = contention on tiny jobs", "• Drop closes tx -&gt; joins every worker cleanly", "grey"),

    # Right panel: Rayon work-stealing
    '<rect x="322" y="8" width="304" height="294" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(474, 29, "Rayon Work-Stealing Pool (Chase-Lev)", 11.0, "ink", 700),
    word3(332, 42, 126, 78, "Worker 0 (busy)", "Local deque:", "push/pop LIFO (hot)", "[J4][J3][J2][J1]", "box"),
    word3(490, 42, 126, 78, "Worker 1 (idle)", "Local deque empty!", "Steals FIFO from", "opposite end: [J1]", "acc"),
    '<path d="M458 92 H486" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#tp24)"/>',
    cline(474, 84, "steal", 8.6, "ink", 700),
    word2(332, 132, 284, 58, "par_iter() recursive fork-join", "Splits slices in half -&gt; pushes right half", "Zero lock on local fast path!", "blue"),
    word3(332, 202, 284, 84, "When to use Rayon", "• CPU-bound data parallelism (sized = cores)", "• Avoid blocking I/O inside Rayon workers!", "• ThreadPoolBuilder isolates custom pools", "box"),
]) + "</svg>"


# Chapter 24: Event loop / Reactor pattern vs Proactor (24.2)
D["c243f716-3206"] = """<h1>Event loop &amp; Reactor pattern: multiplexing readiness and timers on one thread</h1>
<svg viewBox="0 0 628 308" width="628" height="308">""" + marker("re24") + "".join([
    # Left: Event sources
    word(2, 20, 152, 48, "Sockets / Pipes", "epoll / kqueue / AFD", "blue"),
    word(2, 88, 152, 48, "Timer Heap", "BinaryHeap&lt;Reverse&gt;", "warm"),
    word(2, 156, 152, 48, "Command Channel", "mio::Waker / wakeup", "acc"),

    '<path d="M154 44 H208" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#re24)"/>',
    '<path d="M154 112 H208" fill="none" stroke="var(--warm-border)" stroke-width="1.7" marker-end="url(#re24)"/>',
    '<path d="M154 180 H208" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#re24)"/>',

    # Center: Single-threaded reactor loop
    '<rect x="212" y="14" width="212" height="204" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(318, 36, "Reactor Event Loop", 11.2, "ink", 700),
    word(226, 48, 184, 42, "1. Sleep until next event", "timeout = next_timer - now", "box"),
    '<path d="M318 90 V104" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#re24)"/>',
    word(226, 106, 184, 42, "2. Fire due timers", "pop all deadline &lt;= now", "box"),
    '<path d="M318 148 V162" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#re24)"/>',
    word(226, 164, 184, 44, "3. Dispatch nonblocking", "never sleep/block here!", "acc"),

    # Right: Reactor vs Proactor comparison
    '<rect x="444" y="14" width="182" height="204" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4"/>',
    cline(535, 36, "Reactor vs Proactor", 10.6, "ink", 700),
    word3(454, 48, 162, 74, "Reactor (Readiness)", "OS says: 'fd is ready'", "App calls read()/write()", "epoll · kqueue · mio", "blue"),
    word3(454, 134, 162, 74, "Proactor (Completion)", "OS copies bytes directly", "Notifies 'op finished'", "io_uring · Windows IOCP", "warm"),

    # Bottom golden rule
    '<rect x="2" y="232" width="624" height="66" rx="5" fill="var(--warm-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    line_of(14, 252, "Golden rule of every event loop (mio, Tokio, or custom TimerReactor):", 10.6, "ink", 700),
    line_of(14, 270, "• A 200 ms synchronous disk read or SQLite query inside a handler stalls EVERY connection &amp; timer on that loop.", 9.5, "ink"),
    line_of(14, 288, "• Offload blocking I/O and heavy CPU work across a hybrid boundary (Section 24.3) so handlers finish in microseconds.", 9.5, "muted"),
]) + "</svg>"


# Chapter 24: Hybrid sync/async architectures (24.3)
D["d2440827-4317"] = """<h1>Hybrid sync/async architectures: four safe bridges (and one fatal panic)</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + marker("hy24") + "".join([
    # Left column: Async Tokio Runtime
    '<rect x="2" y="8" width="186" height="232" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.6"/>',
    cline(95, 29, "Async Tokio Tasks", 11.0, "ink", 700),
    word(14, 42, 162, 42, "1. Short blocking I/O", "tokio::task::spawn_blocking", "box"),
    word(14, 92, 162, 42, "2. !Sync DB / KvEngine", "mpsc::Sender + oneshot", "box"),
    word(14, 142, 162, 42, "3. Heavy CPU compute", "rayon::spawn + oneshot", "box"),
    word(14, 192, 162, 38, "4. Sync -&gt; Async call", "Handle::block_on (outside!)", "box"),

    # Arrows across the async/sync boundary
    '<path d="M188 63 H262" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#hy24)"/>',
    '<path d="M188 113 H262" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#hy24)"/>',
    '<path d="M188 163 H262" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#hy24)"/>',
    '<path d="M264 211 H190" fill="none" stroke="var(--warm-border)" stroke-width="1.7" marker-end="url(#hy24)"/>',

    # Right column: Synchronous worlds
    '<rect x="266" y="8" width="360" height="232" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(446, 29, "Synchronous / Blocking / CPU Worlds", 11.0, "ink", 700),
    word(278, 42, 336, 42, "Tokio Blocking Pool (default max 512 threads)", "Great for fs calls &amp; short sync tools (Project F)", "box"),
    word(278, 92, 336, 42, "Dedicated OS Actor Thread (rx.blocking_recv())", "Owns !Sync rusqlite::Connection or KvEngine — zero locks!", "green"),
    word(278, 142, 336, 42, "Dedicated Rayon Pool (sized = CPU cores)", "Isolates CPU crunch from Tokio's blocking pool", "acc"),
    word(278, 192, 336, 38, "External Plain OS Thread (NOT a Tokio worker)", "Holds cloned runtime Handle -&gt; calls handle.block_on(fut)", "warm"),

    # Bottom trap box
    '<rect x="2" y="252" width="624" height="52" rx="5" fill="var(--warm-bg)" stroke="var(--svg-red)" stroke-width="1.6"/>',
    line_of(14, 272, "FATAL TRAP: Calling Handle::current().block_on(...) INSIDE a Tokio worker thread panics immediately:", 10.2, "ink", 700),
    line_of(14, 291, 'panic: "Cannot start a runtime from within a runtime" — verified by test in ch24/hybrid.rs!', 9.5, "ink", 650, CODE),
]) + "</svg>"


# Chapter 24: Backpressure & flow control mechanisms (24.4)
D["e2451938-5428"] = """<h1>Backpressure &amp; flow control: four defenses against unbounded queues and OOM</h1>
<svg viewBox="0 0 628 326" width="628" height="326">""" + marker("bp24") + "".join([
    # Top row: Little's Law & unbounded trap
    '<rect x="2" y="6" width="624" height="46" rx="4" fill="var(--warm-bg)" stroke="var(--svg-red)" stroke-width="1.4"/>',
    line_of(14, 25, "Little's Law: L = lambda * W  (in-flight items = arrival rate x latency)", 10.5, "ink", 700, CODE),
    line_of(14, 43, "When arrivals exceed capacity in an unbounded queue, queue depth L and wait time W grow without bound -&gt; OOM!", 9.5, "ink"),

    # 2x2 grid of four defenses
    # 1. Bounded channels
    '<rect x="2" y="64" width="306" height="122" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 84, "1. Bounded Channels (Push Backpressure)", 10.6, "ink", 700),
    word(14, 94, 84, 44, "Producer", "blocks/awaits", "box"),
    '<path d="M98 116 H116" fill="none" stroke="var(--blue-border)" stroke-width="1.5" marker-end="url(#bp24)"/>',
    word(120, 94, 80, 44, "[cap = 64]", "FULL!", "acc"),
    '<path d="M200 116 H216" fill="none" stroke="var(--blue-border)" stroke-width="1.5" marker-end="url(#bp24)"/>',
    word(220, 94, 78, 44, "Consumer", "slow sink", "box"),
    line_of(14, 156, "Project D (crossbeam) &amp; Project F (tokio::mpsc)", 9.2, "ink", 650),
    line_of(14, 174, "Memory strictly O(cap); slows upstream naturally.", 9.1, "muted"),

    # 2. Semaphore permits
    '<rect x="320" y="64" width="306" height="122" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(332, 84, "2. Semaphore Permits (Bounded Concurrency)", 10.6, "ink", 700),
    word(332, 94, 134, 44, "acquire_owned()", "awaits free permit", "box"),
    '<path d="M466 116 H476" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#bp24)"/>',
    word(480, 94, 134, 44, "Permit (RAII)", "drop releases slot!", "green"),
    line_of(332, 156, "Caps simultaneous in-flight tasks &amp; DB sockets.", 9.2, "ink", 650),
    line_of(332, 174, "Zero leaks even when a task cancels or panics.", 9.1, "muted"),

    # 3. Load shedding
    '<rect x="2" y="196" width="306" height="122" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(14, 216, "3. Load Shedding (Fail Fast Under Overload)", 10.6, "ink", 700),
    word(14, 226, 136, 44, "try_acquire()", "Err if saturated", "box"),
    '<path d="M150 248 H168" fill="none" stroke="var(--svg-red)" stroke-width="1.6" marker-end="url(#bp24)"/>',
    word(172, 226, 124, 44, "-32001 Busy", "or HTTP 429 / 503", "warm"),
    line_of(14, 288, "Protects healthy in-flight work from collapsing", 9.2, "ink", 650),
    line_of(14, 306, "when clients send more traffic than hardware fits.", 9.1, "muted"),

    # 4. Token bucket
    '<rect x="320" y="196" width="306" height="122" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    line_of(332, 216, "4. Token Bucket (Rate Limiting &amp; Bursts)", 10.6, "ink", 700),
    word(332, 226, 134, 44, "Refill: R / sec", "capped at burst B", "box"),
    '<path d="M466 248 H484" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#bp24)"/>',
    word(488, 226, 126, 44, "try_take(cost)", "allow or throttle", "blue"),
    line_of(332, 288, "Absorbs short bursts up to B while enforcing", 9.2, "ink", 650),
    line_of(332, 306, "steady average rate R (ch24/backpressure.rs).", 9.1, "muted"),
]) + "</svg>"


# Chapter 24: SQL Injection vs Parameterized Queries (24.5)
D["f2462a49-6539"] = """<h1>SQL injection vs parameterized queries: separating SQL grammar from untrusted bytes</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("sq24") + "".join([
    # Top: UNSAFE string formatting
    '<rect x="2" y="6" width="624" height="128" rx="5" fill="var(--warm-bg)" stroke="var(--svg-red)" stroke-width="1.6"/>',
    line_of(14, 26, "BROKEN: String interpolation mixes untrusted data into the SQL parser", 10.6, "ink", 700),
    '<rect x="14" y="36" width="600" height="32" rx="3" fill="var(--box-bg)" stroke="var(--svg-red)" stroke-width="1.2"/>',
    line_of(22, 56, 'format!("INSERT INTO events VALUES (\'{}\')", input)  // input = "\'); DROP TABLE events; --"', 8.8, "ink", 650, CODE),
    '<path d="M314 68 V86" fill="none" stroke="var(--svg-red)" stroke-width="1.7" marker-end="url(#sq24)"/>',
    '<rect x="14" y="90" width="290" height="34" rx="3" fill="var(--acc-bg)" stroke="var(--svg-red)"/>',
    cline(159, 111, "Statement 1: INSERT INTO events VALUES ('')", 9.0, "ink", 650, CODE),
    '<rect x="314" y="90" width="300" height="34" rx="3" fill="var(--acc-bg)" stroke="var(--svg-red)"/>',
    cline(464, 111, "Statement 2: DROP TABLE events; -- (EXECUTED!)", 9.0, "ink", 700, CODE),

    # Bottom: SAFE parameterized query
    '<rect x="2" y="148" width="624" height="132" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(14, 168, "SAFE: Prepared statement compiles SQL grammar BEFORE binding ?1, ?2, ?3 values", 10.6, "ink", 700),
    word2(14, 180, 286, 56, "1. Compile SQL template once", "INSERT INTO events (id, service, note)", "VALUES (?1, ?2, ?3)  -&gt; fixed AST", "box"),
    '<path d="M300 208 H326" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#sq24)"/>',
    word2(330, 180, 284, 56, "2. Bind bytes via sqlite3_bind_text", "?3 = \"'); DROP TABLE events; --\"", "Stored verbatim as TEXT — never parsed!", "blue"),
    line_of(14, 258, "Reminder: ?1 binds VALUES only! Table/column names from config MUST be allow-listed (validate_identifier).", 9.4, "ink", 700),
    line_of(14, 272, "Verified by unit tests in ch24/database.rs and project-d-etl/src/sqlite_sink.rs.", 9.1, "muted"),
]) + "</svg>"


# Chapter 24: One tx per row vs Batched Transactions + Backpressure (24.5)
D["02473b5a-764a"] = """<h1>SQLite batching &amp; backpressure: amortizing fsync cost while bounding memory</h1>
<svg viewBox="0 0 628 294" width="628" height="294">""" + marker("tx24") + "".join([
    # Top panel: 1 tx per row
    '<rect x="2" y="6" width="624" height="106" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    line_of(14, 26, "Autocommit (1 transaction per row): 500 rows = 500 BEGIN / COMMIT / fsync barriers!", 10.5, "ink", 700),
    word(14, 38, 108, 36, "Row 1", "BEGIN+fsync", "warm"),
    '<path d="M122 56 H138" fill="none" stroke="var(--svg-red)" stroke-width="1.5" marker-end="url(#tx24)"/>',
    word(142, 38, 108, 36, "Row 2", "BEGIN+fsync", "warm"),
    '<path d="M250 56 H266" fill="none" stroke="var(--svg-red)" stroke-width="1.5" marker-end="url(#tx24)"/>',
    word(270, 38, 108, 36, "Row 3", "BEGIN+fsync", "warm"),
    cline(408, 60, "... x 500 ...", 10.2, "ink", 700),
    word(444, 38, 170, 36, "109.82 ms (4.6k rows/s)", "disk-barrier bound!", "box"),
    line_of(14, 96, "Every row waits for journal creation, page write, fsync, and journal deletion before the next row starts.", 9.3, "ink"),

    # Bottom panel: Batched transactions + bounded ETL backpressure
    '<rect x="2" y="126" width="624" height="162" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(14, 146, "WAL + NORMAL + Batched Transactions (batch_size = B): 1 commit per B rows!", 10.5, "ink", 700),

    word(14, 158, 114, 44, "Extract/Xform", "pauses if full", "blue"),
    '<path d="M128 180 H148" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#tx24)"/>',
    word(152, 158, 118, 44, "bounded(cap)", "max cap rows", "box"),
    '<path d="M270 180 H290" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#tx24)"/>',
    word(294, 158, 152, 44, "SqliteSink::pending", "buffers B rows (O(B))", "acc"),
    '<path d="M446 180 H466" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#tx24)"/>',
    word(470, 158, 144, 44, "1 TX + COMMIT", "prepare_cached", "green"),

    '<rect x="14" y="214" width="600" height="62" rx="4" fill="var(--box-bg)" stroke="var(--green-border)" stroke-width="1.2"/>',
    line_of(24, 234, "• Peak RAM across the entire ETL pipeline is strictly O(channel_capacity + batch_size).", 9.5, "ink", 650),
    line_of(24, 251, "• While SqliteSink commits a batch, bounded channels pause Extract &amp; Transform automatically.", 9.5, "ink"),
    line_of(24, 268, "• On any row error inside a batch, dropping rusqlite::Transaction rolls back all B rows atomically!", 9.5, "muted"),
]) + "</svg>"


# Chapter 24: Real SQLite batching benchmark chart from sqlite_batch.csv (24.5)
D["12484c6b-875b"] = """<h1>Measured on-disk SQLite insert time for 500 rows (log scale; lower ms is faster)</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + "".join([
    line_of(2, 16, "Median of 7 release runs · Apple M4 Pro · macOS 27.2 · APFS · Rust 1.100.0 · rusqlite 0.44.0 (sqlite_batch.csv)", 9.5, "muted"),
    sqlite_batch_bars(),
    '<rect x="2" y="242" width="624" height="48" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(12, 260, "Switching DELETE+autocommit (109.82 ms) to WAL+NORMAL with 100-row batches (0.19 ms) is 581x faster!", 9.6, "ink", 650),
    line_of(12, 278, "A single 500-row batch hits 0.11 ms (4.44M rows/s, 972x) while batch_size=100 keeps RAM tiny &amp; commits frequent.", 9.4, "muted"),
]) + "</svg>"


# Chapter 24: Embedded SQLite vs Networked PostgreSQL (24.5)
D["22495d7c-986c"] = """<h1>Embedded SQLite vs networked PostgreSQL: what changes once the database crosses a socket</h1>
<svg viewBox="0 0 628 290" width="628" height="290">""" + marker("db24") + "".join([
    # Left panel: Embedded SQLite
    '<rect x="2" y="8" width="298" height="274" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(151, 29, "Embedded SQLite (In-Process)", 11.0, "ink", 700),
    word2(16, 42, 270, 56, "Same OS process (rusqlite)", "Direct file syscalls (pread/pwrite)", "Zero network hops, zero TLS overhead", "box"),
    '<path d="M151 98 V116" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#db24)"/>',
    word2(16, 120, 270, 56, "Concurrency model", "WAL: many readers + 1 writer at a time", "Sync API -&gt; single writer actor in async", "blue"),
    word3(16, 188, 270, 82, "SQL &amp; ETL ergonomics", "• Placeholders: ?1, ?2, ?3", "• Batched INSERT in explicit TX", "• Ideal for CLI, desktop &amp; local ETL", "box"),

    # Right panel: Networked PostgreSQL
    '<rect x="322" y="8" width="304" height="274" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(474, 29, "Networked PostgreSQL (Over TCP/TLS)", 11.0, "ink", 700),
    word2(336, 42, 276, 56, "Async client + Connection Pool", "tokio-postgres / sqlx::PgPool", "Semaphore bounds active server sockets!", "box"),
    '<path d="M474 98 V116" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#db24)"/>',
    word2(336, 120, 276, 56, "Network failure boundary", "Lost TCP connections, timeouts &amp; retries", "Needs statement_timeout &amp; idempotent keys", "warm"),
    word3(336, 188, 276, 82, "SQL &amp; ETL ergonomics", "• Placeholders: $1, $2, $3 (server-prepared)", "• Bulk loads: COPY FROM STDIN (not N INSERTs)", "• MVCC supports many concurrent writers", "box"),
]) + "</svg>"


# Chapter 24: Deadlock, Livelock and Starvation (24.6)
D["324a6e8d-a97d"] = """<h1>Three liveness failures: deadlock, livelock, and cooperative/lock starvation</h1>
<svg viewBox="0 0 628 338" width="628" height="338">""" + marker("lv24") + "".join([
    # Column 1: Deadlock
    '<rect x="2" y="8" width="200" height="322" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.6"/>',
    cline(102, 29, "1. Deadlock", 11.0, "ink", 700),
    cline(102, 45, "(zero progress forever)", 9.2, "muted"),
    word(14, 56, 176, 44, "Thread A holds L1", "waits for L2", "box"),
    word(14, 114, 176, 44, "Thread B holds L2", "waits for L1", "box"),
    '<path d="M102 100 V112" fill="none" stroke="var(--svg-red)" stroke-width="1.6" marker-end="url(#lv24)"/>',
    '<path d="M180 136 C196 136 196 78 184 78" fill="none" stroke="var(--svg-red)" stroke-width="1.5" marker-end="url(#lv24)"/>',
    word3(14, 170, 176, 70, "Rust async variant", "std::MutexGuard across", ".await -&gt; !Send error", "or single-thread freeze!", "warm"),
    word3(14, 248, 176, 70, "Fix (break cycle)", "Canonical lock order", "(a.id &lt; b.id) or drop", "guard before .await", "green"),

    # Column 2: Livelock
    '<rect x="214" y="8" width="200" height="322" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.6"/>',
    cline(314, 29, "2. Livelock", 11.0, "ink", 700),
    cline(314, 45, "(100% CPU, zero progress)", 9.2, "muted"),
    word(226, 56, 176, 44, "Worker A: try_lock L2", "fails -&gt; drops L1", "box"),
    word(226, 114, 176, 44, "Worker B: try_lock L1", "fails -&gt; drops L2", "box"),
    '<path d="M314 100 V112" fill="none" stroke="var(--warm-border)" stroke-width="1.5" stroke-dasharray="3 2" marker-end="url(#lv24)"/>',
    word3(226, 170, 176, 70, "Why it happens", "Both workers retry in", "perfect lockstep like two", "people in a hallway!", "acc"),
    word3(226, 248, 176, 70, "Fix", "Use ordered blocking", "locks OR add jittered", "exponential backoff", "green"),

    # Column 3: Starvation
    '<rect x="426" y="8" width="200" height="322" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.6"/>',
    cline(526, 29, "3. Starvation", 11.0, "ink", 700),
    cline(526, 45, "(some tasks never run)", 9.2, "muted"),
    word(438, 56, 176, 44, "Greedy Task / Readers", "monopolizes CPU or lock", "box"),
    word(438, 114, 176, 44, "Victim Task / Writer", "ready, never scheduled!", "warm"),
    '<path d="M526 100 V112" fill="none" stroke="var(--blue-border)" stroke-width="1.5" stroke-dasharray="4 3"/>',
    word3(438, 170, 176, 70, "Common Rust causes", "CPU loop without .await,", "unfair RwLock readers,", "always-ready biased select!", "acc"),
    word3(438, 248, 176, 70, "Fix", "yield_now().await, move", "CPU to Rayon, or remove", "biased; on peer arms", "green"),
]) + "</svg>"


# Chapter 24: Concurrency Model Decision Tree (24.7)
D["424b7f9e-ba8e"] = """<h1>Choosing a concurrency model: start simple and add only the machinery the workload demands</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + marker("ch24") + "".join([
    # Root question
    word(194, 6, 240, 38, "Does single-threaded meet latency?", "Default baseline (Project A: textkit)", "green"),
    '<path d="M194 25 H88 V54" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#ch24)"/>',
    '<path d="M434 25 H528 V54" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#ch24)"/>',
    line_of(112, 20, "YES", 9.2, "ink", 700),
    line_of(462, 20, "NO", 9.2, "ink", 700),

    word(12, 58, 152, 42, "Stay Single-Threaded", "Zero sync overhead!", "green"),

    # Second question: High network concurrency?
    word(392, 58, 232, 42, "1,000s of concurrent network I/O?", "Sockets, timers, RPC cancellation", "blue"),
    '<path d="M392 79 H280 V120" fill="none" stroke="var(--warm-border)" stroke-width="1.6" marker-end="url(#ch24)"/>',
    '<path d="M508 100 V120" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#ch24)"/>',
    line_of(312, 74, "NO (CPU / Disk)", 9.0, "ink", 700),
    line_of(516, 114, "YES (Network)", 9.0, "ink", 700),

    # Left branch: CPU / Disk models (3 leaves)
    '<rect x="2" y="124" width="340" height="178" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4"/>',
    cline(172, 144, "Synchronous Multi-Threading Models", 10.4, "ink", 700),
    word3(12, 154, 102, 138, "Data-Parallel", "Rayon par_iter()", "or thread::scope", "Batch CPU work", "blue"),
    word3(122, 154, 102, 138, "Pipeline ETL", "Bounded crossbeam", "channels (O(cap))", "Project D: etl", "acc"),
    word3(232, 154, 100, 138, "Shared Index", "RwLock + Atomics", "fast cancel/stats", "Project C: diskmap", "warm"),

    # Right branch: Network / Async models (3 leaves)
    '<rect x="356" y="124" width="270" height="178" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(491, 144, "Nonblocking &amp; Async Models", 10.4, "ink", 700),
    word(366, 154, 250, 40, "Minimal deps / 1 core? -&gt; mio Reactor", "Project B: MioServer (Ch 19)", "box"),
    word(366, 202, 250, 42, "Pure async network I/O? -&gt; Tokio", "select!, timeouts, async channels (Ch 23)", "box"),
    word(366, 252, 250, 42, "Network + SQLite/CPU? -&gt; Hybrid Tokio", "spawn_blocking / sync actor (Project F!)", "green"),
]) + "</svg>"


# Chapter 24: Completed Project D (etl) Architecture (24.8)
D["524c80af-cb9f"] = """<h1>Project D COMPLETE (etl): constant-memory CSV, JSONL &amp; Parquet to SQLite or Project B</h1>
<svg viewBox="0 0 628 294" width="628" height="294">""" + marker("pd24") + "".join([
    # Stage 1: Sources
    '<rect x="2" y="10" width="166" height="206" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.6"/>',
    cline(85, 30, "Stage 1: Extract", 10.6, "ink", 700),
    word(12, 42, 146, 46, "CsvLinesSource", "line-by-line BufRead", "box"),
    word(12, 98, 146, 46, "JsonlSource (Ch 24)", "reusable line_buf", "acc"),
    word(12, 154, 146, 52, "ParquetSource (Ch 24)", "1 row group at a time", "acc"),

    # Channel 1
    '<path d="M168 113 H204" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#pd24)"/>',
    cline(186, 102, "bounded", 8.4, "ink", 700),
    cline(186, 126, "O(cap)", 8.4, "muted"),

    # Stage 2: Transform
    '<rect x="208" y="48" width="156" height="130" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.6"/>',
    cline(286, 68, "Stage 2: Transform", 10.4, "ink", 700),
    word(218, 80, 136, 40, "FilterTransform", "drops Ok(None)", "box"),
    word(218, 128, 136, 40, "MapTransform", "mutates Record", "box"),

    # Channel 2
    '<path d="M364 113 H400" fill="none" stroke="var(--warm-border)" stroke-width="1.8" marker-end="url(#pd24)"/>',
    cline(382, 102, "bounded", 8.4, "ink", 700),
    cline(382, 126, "O(cap)", 8.4, "muted"),

    # Stage 3: Sinks
    '<rect x="404" y="10" width="222" height="206" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(515, 30, "Stage 3: Load (Sinks)", 10.6, "ink", 700),
    word3(414, 42, 202, 74, "SqliteSink (Ch 24 NEW!)", "rusqlite 0.44 bundled · WAL", "?1 params · batched TX (B)", "allow-listed SQL identifiers", "acc"),
    word3(414, 126, 202, 80, "KvStoreSink (Ch 24 NEW!)", "Writes directly to Project B", "kvstore::KvEngine + CRC32!", "explicit close() surfaces fsync", "acc"),

    # Footer
    '<rect x="2" y="230" width="624" height="56" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 249, "Total memory: O(channel_capacity + batch_size + 1 row group) — processes gigabytes with flat RAM!", 9.8, "ink", 700),
    line_of(14, 269, "#![forbid(unsafe_code)] · 11 unit tests · runs identically on macOS, Linux, and Windows.", 9.4, "muted"),
]) + "</svg>"


# Chapter 24: Hardened Project F (mcp) Concurrent Request Limits & Backpressure (24.8)
D["624d91b0-dca0"] = """<h1>Project F hardened (mcp): Semaphore limits, load shedding, timeouts &amp; bounded replies</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + marker("pf24") + "".join([
    # Reader loop
    word3(2, 46, 146, 78, "1. Reader Loop", "select! { biased; }", "shutdown_rx vs", "read_bounded_line", "blue"),
    '<path d="M148 85 H178" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#pf24)"/>',

    # Semaphore Gate
    '<rect x="182" y="10" width="166" height="164" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(265, 30, "2. Semaphore Gate", 10.4, "ink", 700),
    cline(265, 45, "(max_in_flight)", 9.2, "muted", 650, CODE),
    word(192, 54, 146, 48, "Backpressure mode", "acquire_owned().await", "green"),
    word(192, 112, 146, 52, "ShedLoad mode", "try_acquire -&gt; -32001", "warm"),

    # Arrow to worker JoinSet
    '<path d="M348 78 H378" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#pf24)"/>',

    # Worker tasks
    '<rect x="382" y="10" width="244" height="164" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(504, 30, "3. JoinSet Worker Tasks", 10.4, "ink", 700),
    word2(394, 42, 220, 56, "spawn_blocking(Arc&lt;McpServer&gt;)", "Sync tool handlers never stall Tokio;", "AtomicBool initialized =&gt; &amp;self!", "box"),
    word2(394, 106, 220, 56, "tokio::time::timeout(deadline)", "Runaway tool -&gt; -32002 timeout;", "Permit drops via RAII on exit!", "warm"),

    # Bounded reply channel + writer task (placed at y=216 so y=174..216 is a clean routing lane)
    '<rect x="2" y="216" width="624" height="84" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4"/>',
    word(14, 228, 240, 60, "4. Bounded reply_tx / reply_rx", "mpsc::channel(reply_queue_capacity)", "blue"),
    '<path d="M254 258 H292" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#pf24)"/>',
    word2(296, 228, 318, 60, "5. Dedicated Stdout Writer Task", "Serializes every JSON line atomically (no interleaving!)", "Drains all in-flight tasks cleanly on EOF / watch shutdown", "green"),

    # Arrows drawn on top in the clean y=174..216 lane
    '<path d="M236 174 V212" fill="none" stroke="var(--svg-red)" stroke-width="1.6" stroke-dasharray="4 3" marker-end="url(#pf24)"/>',
    line_of(12, 198, "fast -32001 reject bypasses workers", 8.9, "ink", 650),
    '<path d="M504 174 V212" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#pf24)"/>',
    line_of(342, 198, "completed &amp; timed-out replies", 8.9, "ink", 650),
]) + "</svg>"


# Chapter 24: Part III Milestone Card — Project D Complete & Project F Hardened (24.8)
D["724ea2c1-edb1"] = (
    "<h1>End of Part III: Project D (etl) COMPLETE and Project F (mcp) hardened</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Project D: Streaming ETL (DONE!)</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">Project F: MCP Server (Hardened)</div></div>'
    + checks(
        box("Ch 21 Core (Existing)", "Typed <b>Record</b>/<b>Value</b>, <b>CsvLinesSource</b>, <b>Filter</b>/<b>Map</b>, 3-stage bounded <b>run_pipeline</b>", "blue"),
        box("Ch 23 Skeleton (Existing)", "JSON-RPC 2.0 <b>parse_request</b>, MCP <b>2025-11-25</b>, cancel-safe <b>read_bounded_line</b>", "blue"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("Ch 24 Sources &amp; Sinks (NEW!)", "<b>JsonlSource</b>, <b>ParquetSource</b> (Snappy row groups), batched <b>SqliteSink</b> &amp; Project B <b>KvStoreSink</b>", "acc"),
        box("Ch 24 Limits &amp; Backpressure (NEW!)", "<b>ServerLimits</b>, <b>Semaphore</b> Backpressure/ShedLoad (<b>-32001</b>), <b>timeout</b> (<b>-32002</b>), bounded replies", "acc"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="row" style="margin-top:10px">'
    + box("Part III Milestone: COMPLETE (Ch 20–24)", "Projects C (diskmap) &amp; D (etl) finished · Project F ready for Part IV–V · All #![forbid(unsafe_code)] · Portable", "green")
    + "</div>"
    + '<div class="s" style="margin-top:10px">Orange marks Chapter 24 additions; blue marks existing Part III code. Part IV begins next with FFI (Chapter 25).</div>'
)




