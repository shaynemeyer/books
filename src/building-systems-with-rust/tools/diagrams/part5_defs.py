"""Part V diagrams (Chapters 28 to 34), keyed by figure id."""

from part1_defs import CODE, DOWN, band, box, checks, line_of, marker
from part2_defs import cline, word, word2
from part3_defs import word3

D = {}


# Chapter 28: Concept map (28.0)
D["a281c4e7-10f8"] = "<h1>Chapter 28 at a glance: Security Engineering in Rust</h1>" + DOWN.join([
    band("Threat model and numeric integrity (28.1 and 28.2)",
         box("Safety guarantees &amp; limits", "Memory safety blocks UB, not logic bugs, DoS, or unsafe/FFI flaws; #![forbid(unsafe_code)]", "blue"),
         box("Integer overflow &amp; casts", "Debug panic vs release wrap, silent as truncation, checked/saturating/strict_*", "blue")),
    band("Untrusted memory and filesystem boundaries (28.3 and 28.4)",
         box("Buffer &amp; bounds discipline", "Panic-free split_at_checked / as_chunks, Read::take stream caps against OOM bombs", "acc"),
         box("Path traversal &amp; symlinks", "Path::join trap, component starts_with, lexical + symlink_metadata + O_NOFOLLOW", "acc")),
    band("Supply chain and cryptography (28.5 and 28.6)",
         box("Dependency auditing", "Cargo.lock --locked, build.rs &amp; proc-macro risk, cargo-audit / cargo-deny / cargo-vet", "warm"),
         box("Cryptographic API hygiene", "CRC32 vs HMAC-SHA256, constant-time compare, volatile zeroize, AEAD nonce rules", "warm")),
    band("Put it together (28.7)",
         box("Project B &amp; Project C", "kvstore OpenLimits + audit_log_file; diskmap ConfinedRoot symlink &amp; traversal defense", "green"),
         box("Project F (mcp)", "ValidationPolicy + InputSchema strict allowlist rejecting bad inputs before handlers", "green")),
])


# Chapter 28: Safe Rust guarantees vs remaining attack surface (28.1)
D["b282d5f8-21a9"] = """<h1>What safe Rust prevents vs. what attackers can still exploit in production</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + "".join([
    # Left column: Eliminated by safe Rust
    '<rect x="2" y="8" width="298" height="256" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(151, 28, "Blocked by Safe Rust (Compile + Bounds)", 10.6, "ink", 700),
    word(14, 38, 274, 44, "Spatial memory corruption", "Buffer overflows &amp; out-of-bounds reads/writes", "box"),
    word(14, 90, 274, 44, "Temporal memory corruption", "Use-after-free, double-free, dangling pointers", "box"),
    word(14, 142, 274, 44, "Concurrency UB &amp; uninit reads", "Data races (Send/Sync) &amp; uninitialized memory", "box"),
    word2(14, 194, 274, 56, "Default HashDoS &amp; lint enforcement", "SipHash 1-3 RandomState in HashMap", "+ crate-level #![forbid(unsafe_code)]", "green"),

    # Right column: Still your engineering responsibility
    '<rect x="316" y="8" width="310" height="256" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.6"/>',
    cline(471, 28, "Still Exploitable Without Defense in Depth", 10.6, "ink", 700),
    word(328, 38, 286, 44, "Logic, authz &amp; injection bugs", "Missing permission checks, SQL/command injection", "box"),
    word(328, 90, 286, 44, "Denial of Service (DoS) &amp; panics", "OOM bombs, stack recursion, panicking buf[i]", "box"),
    word(328, 142, 286, 44, "Release wrap, path &amp; symlink escapes", "Silent integer wraparound, ../, TOCTOU races", "box"),
    word(328, 194, 286, 56, "Supply chain, crypto &amp; unsafe/FFI", "Malicious build.rs, timing leaks, buggy unsafe/C", "warm"),

    # Footer
    '<rect x="2" y="274" width="624" height="30" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    cline(314, 293, "Memory safety removes ~70% of historical C/C++ CVEs — security engineering covers the remaining 30% + unsafe boundaries.", 9.4, "ink", 650),
]) + "</svg>"


# Chapter 28: Capability tokens & #![forbid(unsafe_code)] boundary (28.1)
D["c283e6a9-32ba"] = """<h1>Encoding security invariants in types: capability tokens and crate-level unsafe bans</h1>
<svg viewBox="0 0 628 282" width="628" height="282">""" + marker("c28") + "".join([
    # Top flow: Capability token
    '<rect x="2" y="8" width="624" height="122" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 28, "1. Type-level authorization: impossible to call delete_tenant() without minting AdminCapability", 10.4, "ink", 700),
    word2(14, 38, 174, 78, "Session { is_admin }", "pub fn authorize_admin()", "-&gt; Option&lt;AdminCapability&gt;", "box"),
    '<path d="M188 77 H222" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#c28)"/>',
    word2(226, 38, 178, 78, "AdminCapability(())", "private unit field (())", "cannot be forged outside mod", "green"),
    '<path d="M404 77 H438" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#c28)"/>',
    word2(442, 38, 172, 78, "delete_tenant(cap, id)", "requires AdminCapability", "missing check = E0308!", "warm"),

    # Bottom: #![forbid(unsafe_code)] vs #[deny(unsafe_code)]
    '<rect x="2" y="142" width="304" height="130" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(14, 162, "2a. #![deny(unsafe_code)] (overridable)", 10.4, "ink", 700),
    word2(14, 172, 280, 88, "Submodule can silently opt out:", "#[allow(unsafe_code)] fn bypass() {", "    unsafe { ... } // compiles!", "box"),

    '<rect x="322" y="142" width="304" height="130" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(334, 162, "2b. #![forbid(unsafe_code)] (unbreakable)", 10.4, "ink", 700),
    word2(334, 172, 280, 88, "Any #[allow(unsafe_code)] fails:", "error[E0453]: allow(unsafe_code)", "incompatible with previous forbid", "acc"),
]) + "</svg>"


# Chapter 28: Integer overflow wraparound & `as` truncation bit grid (28.2)
D["d284f7ba-43cb"] = """<h1>Two silent integer hazards in release builds: two's-complement wraparound and as casts</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + marker("i28") + "".join([
    # Top panel: Release wrapping allocation bomb
    '<rect x="2" y="8" width="624" height="134" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    line_of(14, 28, "Hazard 1: u32 * u32 in --release (overflow-checks = false by default)", 10.4, "ink", 700),
    word2(14, 38, 176, 56, "Untrusted count * size", "0x4000_0001_u32 * 4", "= 0x1_0000_0004 (33 bits)", "box"),
    '<path d="M190 66 H224" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#i28)"/>',
    word2(228, 38, 176, 56, "Debug build (dev)", "PANIC: attempt to", "multiply with overflow", "warm"),
    '<path d="M404 66 H438" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#i28)"/>',
    word2(442, 38, 172, 56, "Release build (--release)", "WRAPS silently to 4 bytes!", "under-allocates buffer!", "acc"),
    line_of(14, 114, "Fix: count.checked_mul(elem_size).and_then(|b| header.checked_add(b)) + cap check (never trust raw * or +).", 9.4, "ink", 650),
    line_of(14, 130, "Optional global safety net in Cargo.toml: [profile.release] overflow-checks = true.", 9.2, "muted"),

    # Bottom panel: Silent `as` casts
    '<rect x="2" y="154" width="624" height="156" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 174, "Hazard 2: as silently truncates upper bits and reinterprets sign bits (never fails at runtime)", 10.4, "ink", 700),

    # Row A: u32 -> u16 truncation
    word(14, 186, 210, 46, "65_537_u32 (0x0001_0001)", "high 16 bits dropped by as u16", "box"),
    '<path d="M224 209 H260" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#i28)"/>',
    word(264, 186, 140, 46, "as u16 -&gt; 1_u16", "0x0001 (silent!)", "acc"),
    '<path d="M404 209 H440" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#i28)"/>',
    word(444, 186, 170, 46, "u16::try_from(65_537)", "Err(TryFromIntError)", "green"),

    # Row B: i64 -> u64 sign flip
    word(14, 244, 210, 46, "-1_i64 (0xFFFF_..._FFFF)", "sign bit reinterpreted by as u64", "box"),
    '<path d="M224 267 H260" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#i28)"/>',
    word(264, 244, 140, 46, "as u64 -&gt; u64::MAX", "18.4 quintillion!", "acc"),
    '<path d="M404 267 H440" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#i28)"/>',
    word(444, 244, 170, 46, "u64::try_from(-1_i64)", "Err(TryFromIntError)", "green"),
]) + "</svg>"


# Chapter 28: Five integer arithmetic families in Rust 1.100 (28.2)
D["e285a8cb-54dc"] = """<h1>Choosing explicit integer arithmetic in Rust 1.100: five method families</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + "".join([
    word2(2, 8, 306, 86, "1. checked_add / checked_mul -&gt; Option&lt;T&gt;", "Returns None on overflow in dev AND release.", "Use for: untrusted sizes, offsets, money, quotas.", "green"),
    word2(320, 8, 306, 86, "2. saturating_add / saturating_sub -&gt; T", "Clamps cleanly at MIN or MAX; never wraps.", "Use for: counters, metrics, backoff, rate limits.", "blue"),
    word2(2, 106, 306, 86, "3. strict_add / strict_mul -&gt; T (Rust 1.91+)", "ALWAYS panics on overflow in dev AND release.", "Use for: internal invariants where wrap is a bug.", "warm"),
    word2(320, 106, 306, 86, "4. wrapping_add / Wrapping&lt;T&gt; -&gt; T", "Explicit two's-complement wrap in dev &amp; release.", "Use for: CRC32, SHA-256, hashes, ring indices.", "grey"),
    word2(2, 204, 624, 64, "5. overflowing_add -&gt; (T, bool)   &amp;   TryFrom / try_into -&gt; Result&lt;T, TryFromIntError&gt;", "Returns wrapped result + carry/overflow flag (for multi-word math); TryFrom replaces narrowing as.", "Enable Clippy restriction lints (arithmetic_side_effects, cast_possible_truncation) on parsers!", "acc"),
    '<rect x="2" y="278" width="624" height="24" rx="4" fill="var(--grey-bg)"/>',
    cline(314, 294, "Rule of thumb: untrusted inputs always go through checked_* + TryFrom + explicit business-logic caps.", 9.4, "ink", 650),
]) + "</svg>"


# Chapter 28: Buffer safety & Read::take anti-bomb defense (28.3)
D["f286b9dc-65ed"] = """<h1>Untrusted buffers: turning panic-DoS and OOM bombs into bounded, zero-panic errors</h1>
<svg viewBox="0 0 628 308" width="628" height="308">""" + marker("b28") + "".join([
    # Top: Unsafe-for-availability indexing vs checked slicing
    '<rect x="2" y="8" width="624" height="128" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 28, "1. Memory-safe does not mean availability-safe: replace buf[i..j] with checked slicing", 10.4, "ink", 700),
    word2(14, 38, 184, 84, "FRAGILE: buf[0..len]", "Safe (no UB), BUT panics on", "truncated input -> worker crash!", "acc"),
    '<path d="M198 80 H226" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#b28)"/>',
    word2(230, 38, 186, 84, "SAFE: split_at_checked(n)", "Option&lt;(&amp;[u8], &amp;[u8])&gt; (1.80+)", "Returns Err(Truncated) cleanly", "green"),
    '<path d="M416 80 H444" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#b28)"/>',
    word2(448, 38, 166, 84, "FAST: as_chunks::&lt;4&gt;()", "Yields &amp;[[u8; 4]] + rem", "Zero per-byte bounds checks!", "blue"),

    # Bottom: Bounded Read::take(limit + 1)
    '<rect x="2" y="148" width="624" height="152" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(14, 168, "2. Defeating OOM / decompression bombs with Read::take(limit + 1)", 10.4, "ink", 700),
    word2(14, 178, 174, 80, "Hostile stream / .zst", "Claims 10 GiB (or 10 KB", "unbounded read_to_end)", "acc"),
    '<path d="M188 218 H220" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#b28)"/>',
    word2(224, 178, 184, 80, "reader.take(limit + 1)", "Hard cap at kernel/read loop:", "never allocates &gt; limit + 1 B", "warm"),
    '<path d="M408 218 H440" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#b28)"/>',
    word2(444, 178, 170, 80, "if buf.len() &gt; limit", "Distinguishes exact limit", "from truncated bomb -&gt; Err!", "green"),
    line_of(14, 282, "Why limit + 1 instead of limit? Reading exactly limit bytes cannot tell if EOF was reached or byte limit+1 was silently clipped!", 9.2, "ink", 650),
]) + "</svg>"


# Chapter 28: Two classic Rust path traps (28.4)
D["0287caed-76fe"] = """<h1>Two classic Rust path-security traps: Path::join replacement and string prefix bypass</h1>
<svg viewBox="0 0 628 308" width="628" height="308">""" + marker("p28") + "".join([
    # Trap 1
    '<rect x="2" y="8" width="624" height="138" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    line_of(14, 28, "Trap 1: Path::join() SILENTLY DISCARDS the base when given an absolute path!", 10.4, "ink", 700),
    word2(14, 38, 180, 62, "Base root", "Path::new(&quot;/srv/uploads&quot;)", "trusted directory", "blue"),
    '<path d="M194 69 H226" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#p28)"/>',
    word2(230, 38, 180, 62, ".join(untrusted)", "untrusted = &quot;/etc/passwd&quot;", "(leading / or C:\\)", "warm"),
    '<path d="M410 69 H442" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#p28)"/>',
    word2(446, 38, 168, 62, "Resulting PathBuf", "&quot;/etc/passwd&quot;", "ROOT COMPLETELY GONE!", "acc"),
    line_of(14, 122, "Defense: inspect Path::components() first and reject Component::RootDir and Component::Prefix before joining!", 9.4, "ink", 650),

    # Trap 2
    '<rect x="2" y="158" width="624" height="142" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 178, "Trap 2: Sibling-directory prefix bypass (String::starts_with vs. Path::starts_with)", 10.4, "ink", 700),
    word2(14, 188, 292, 72, "BROKEN: str::starts_with(&quot;/srv/uploads&quot;)", "Target: /srv/uploads-secret/token.txt", "Returns TRUE! (raw character match)", "acc"),
    word2(322, 188, 292, 72, "SAFE: Path::starts_with(&quot;/srv/uploads&quot;)", "Components: [/, srv, uploads-secret, ...]", "Returns FALSE! (whole-component match)", "green"),
    line_of(14, 282, "Always compare canonical paths with Path::starts_with — never stringify paths to compare prefixes!", 9.4, "ink", 650),
]) + "</svg>"


# Chapter 28: Symlink escape & TOCTOU race defense layers (28.4)
D["1288dbfe-870f"] = """<h1>Multi-layer filesystem confinement: blocking .., symlink escapes, and TOCTOU races</h1>
<svg viewBox="0 0 628 320" width="628" height="320">""" + marker("s28") + "".join([
    # Top: Attack scenario (symlink + TOCTOU)
    '<rect x="2" y="8" width="624" height="114" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    line_of(14, 28, "Attack: symlink escape + Time-of-Check to Time-of-Use (TOCTOU) race", 10.4, "ink", 700),
    word(14, 38, 178, 68, "1. Time of Check", "canonicalize(root/sub/f) OK", "box"),
    '<path d="M192 72 H222" fill="none" stroke="var(--svg-red)" stroke-width="1.7" marker-end="url(#s28)"/>',
    word(226, 38, 184, 68, "2. Attacker swaps file!", "unlink(f); symlink(/etc/shadow, f)", "warm"),
    '<path d="M410 72 H440" fill="none" stroke="var(--svg-red)" stroke-width="1.7" marker-end="url(#s28)"/>',
    word(444, 38, 170, 68, "3. Time of Use", "File::open(f) -&gt; /etc/shadow!", "acc"),

    # Bottom: 4-step layered defense
    '<rect x="2" y="134" width="624" height="178" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(14, 154, "Four-layer confinement pipeline (ch28/paths.rs &amp; Project C ConfinedRoot)", 10.4, "ink", 700),
    word2(14, 166, 138, 92, "Layer 1: Lexical", "Reject NUL, Prefix,", "RootDir, escaping ..", "box"),
    '<path d="M152 212 H166" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#s28)"/>',
    word2(170, 166, 140, 92, "Layer 2: Walk", "symlink_metadata()", "on EVERY component", "box"),
    '<path d="M310 212 H324" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#s28)"/>',
    word2(328, 166, 136, 92, "Layer 3: Anchor", "canonicalize() +", "Path::starts_with", "box"),
    '<path d="M464 212 H478" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#s28)"/>',
    word2(482, 166, 132, 92, "Layer 4: Atomic", "O_NOFOLLOW open", "(or openat/cap-std)", "green"),

    line_of(14, 282, "On Unix, OpenOptionsExt::custom_flags(libc::O_NOFOLLOW) makes the kernel reject a swapped leaf symlink with ELOOP.", 9.2, "ink", 650),
    line_of(14, 298, "For full directory-fd race immunity across intermediate components, use openat(2) / cap-std capability handles.", 9.2, "muted"),
]) + "</svg>"


# Chapter 28: Supply chain & compile-time execution surface (28.5)
D["2289ec0f-9810"] = """<h1>Rust dependency supply chain: compile-time execution risks and automated CI gates</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + marker("sc28") + "".join([
    # Top: Attack surface during `cargo check` / `cargo build`
    '<rect x="2" y="8" width="624" height="126" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(14, 28, "Remember: even cargo check executes arbitrary host code from dependencies!", 10.4, "ink", 700),
    word2(14, 38, 184, 78, "Cargo.toml + Cargo.lock", "Direct + transitive crates", "Pin exact hashes with --locked", "blue"),
    '<path d="M198 77 H224" fill="none" stroke="var(--warm-border)" stroke-width="1.8" marker-end="url(#sc28)"/>',
    word2(228, 38, 184, 78, "build.rs &amp; proc-macro", "Runs unsandboxed on dev/CI", "Full host filesystem &amp; network!", "acc"),
    '<path d="M412 77 H438" fill="none" stroke="var(--warm-border)" stroke-width="1.8" marker-end="url(#sc28)"/>',
    word2(442, 38, 172, 78, "Runtime unsafe / C -sys", "Transitive unsafe blocks &amp;", "bundled C libraries (zstd, sqlite)", "box"),

    # Bottom: Four CI gates
    '<rect x="2" y="146" width="624" height="158" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(14, 166, "Defense-in-depth CI gates for production Cargo workspaces", 10.4, "ink", 700),
    word2(14, 178, 144, 86, "cargo --locked", "Fails if Cargo.lock", "drifts or updates", "box"),
    word2(166, 178, 144, 86, "cargo-audit", "Matches Cargo.lock", "vs RustSec DB", "box"),
    word2(318, 178, 144, 86, "cargo-deny", "Enforces licenses,", "bans, sources, CVEs", "green"),
    word2(470, 178, 144, 86, "cargo-vet", "Requires audited", "diff sign-offs", "box"),
    line_of(14, 288, "Check Cargo.lock into Git for binaries &amp; workspaces; restrict registries to crates.io and audit every build.rs / proc-macro.", 9.3, "ink", 650),
]) + "</svg>"


# Chapter 28: CRC32 vs HMAC-SHA256 & Timing Side Channel (28.6)
D["328afd10-a921"] = """<h1>Checksums vs. MACs, and why == leaks authentication tags through timing</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + marker("cr28") + "".join([
    # Top: CRC32 vs HMAC-SHA256
    '<rect x="2" y="8" width="298" height="126" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(151, 28, "CRC32 Checksum (Accidental Corruption)", 10.2, "ink", 700),
    word2(14, 38, 274, 84, "No secret key · linear polynomial", "Attacker edits payload AND recomputes", "valid CRC32 in nanoseconds!", "box"),

    '<rect x="316" y="8" width="310" height="126" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(471, 28, "HMAC-SHA256 (Adversarial Integrity)", 10.2, "ink", 700),
    word2(328, 38, 286, 84, "SHA256((K^opad) || SHA256((K^ipad) || M))", "Without secret K, forging a valid 32-byte", "tag is computationally infeasible.", "box"),

    # Bottom: Timing attack on == vs constant-time compare
    '<rect x="2" y="146" width="624" height="164" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 166, "Tag verification: short-circuiting a == b vs. constant-time XOR accumulation", 10.4, "ink", 700),

    # Broken ==
    word2(14, 178, 292, 82, "LEAKY: computed == expected", "Stops at byte 0 if wrong (~1 ns),", "byte 1 if byte 0 matched (~2 ns)...", "acc"),
    # Constant-time
    word2(322, 178, 292, 82, "CONSTANT-TIME: subtle::ConstantTimeEq", "Accumulates diff |= x ^ y across all 32 B", "Same instruction sequence every call!", "green"),

    line_of(14, 282, "Warning from Rust 1.100 core::hint::black_box docs: neither Rust nor LLVM guarantees constant-time codegen natively;", 9.2, "ink", 650),
    line_of(14, 298, "use audited crates (subtle, ring, aws-lc-rs, RustCrypto) rather than hand-rolling crypto primitives in production.", 9.2, "muted"),
]) + "</svg>"


# Chapter 28: Dead-store elimination vs volatile zeroize + AEAD nonce reuse (28.6)
D["428b0e21-ba32"] = """<h1>Two cryptographic implementation pitfalls: dead-store elimination and nonce reuse</h1>
<svg viewBox="0 0 628 314" width="628" height="314">""" + marker("zr28") + "".join([
    # Top: Dead-store elimination vs volatile zeroize
    '<rect x="2" y="8" width="624" height="138" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 28, "1. Wiping secrets on Drop: why buf.fill(0) disappears under --release", 10.4, "ink", 700),
    word2(14, 38, 288, 74, "NAIVE Drop: self.bytes.fill(0);", "LLVM sees buffer freed immediately after -&gt;", "DELETES the store! Key lingers in RAM!", "acc"),
    '<path d="M302 75 H322" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#zr28)"/>',
    word2(326, 38, 288, 74, "ZEROIZE: write_volatile + compiler_fence", "Externally observable volatile writes + SeqCst", "fence force wipe before dealloc (use zeroize).", "green"),
    line_of(14, 132, "Also redact Debug/Display impls so {:?} / tracing logs print [REDACTED] instead of raw API keys or tokens!", 9.3, "ink", 650),

    # Bottom: AEAD nonce reuse
    '<rect x="2" y="158" width="624" height="148" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    line_of(14, 178, "2. Nonce reuse catastrophe in AES-GCM / ChaCha20-Poly1305 (same key + same nonce)", 10.4, "ink", 700),
    word2(14, 188, 174, 72, "Ciphertext 1", "C1 = P1 XOR KS(K, N)", "sent on wire", "box"),
    word2(198, 188, 174, 72, "Ciphertext 2", "C2 = P2 XOR KS(K, N)", "reused nonce N!", "warm"),
    '<path d="M372 224 H402" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#zr28)"/>',
    word2(406, 188, 208, 72, "Attacker computes C1 XOR C2", "KS cancels: C1 ^ C2 == P1 ^ P2!", "Confidentiality &amp; auth broken!", "acc"),
    line_of(14, 286, "Never repeat a (key, nonce) pair: use a monotonic counter or 192-bit random nonces (XChaCha20-Poly1305 / AES-GCM-SIV).", 9.2, "ink", 650),
]) + "</svg>"


# Chapter 28: Project B (kvstore) untrusted data-file hardening (28.7)
D["528c1f32-cb43"] = """<h1>Project B (kvstore) hardening: treating data.log and wal.log as untrusted input</h1>
<svg viewBox="0 0 628 290" width="628" height="290">""" + marker("pb28") + "".join([
    '<rect x="2" y="8" width="624" height="154" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 28, "OpenLimits &amp; streaming audit_log_file() pipeline (crates/project-b-kvstore/src/security.rs)", 10.4, "ink", 700),
    word3(14, 40, 136, 94, "1. Metadata gate", "symlink_metadata()", "Reject symlinks &amp;", "non-regular files", "box"),
    '<path d="M150 87 H166" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#pb28)"/>',
    word3(170, 40, 136, 94, "2. Size cap", "file_len &lt;=", "max_log_bytes", "before allocating!", "warm"),
    '<path d="M306 87 H322" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#pb28)"/>',
    word3(326, 40, 136, 94, "3. Record stream", "MAX_KEY/VALUE,", "CRC32 + max_records", "strict mode errors", "box"),
    '<path d="M462 87 H478" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#pb28)"/>',
    word3(482, 40, 132, 94, "4. Point get()", "Verifies CRC32 AND", "record.key == key", "catches swaps!", "green"),

    # Bottom: Comparison
    '<rect x="2" y="174" width="624" height="108" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 194, "What changed from Chapter 18 to Chapter 28 (zero impact on pure #![no_std] core!)", 10.2, "ink", 700),
    word2(14, 204, 294, 66, "Before (Ch 18)", "Allocated file_len blindly; followed symlinks;", "trusted offset key on point get().", "acc"),
    word2(320, 204, 294, 66, "After (Ch 28)", "Enforces OpenLimits (256 MiB / 1M records),", "blocks symlinks, streams audit, checks key match.", "green"),
]) + "</svg>"


# Chapter 28: Project C (diskmap) ConfinedRoot & Project F (mcp) InputSchema (28.7)
D["628d2043-dc54"] = """<h1>Project C (diskmap) path confinement and Project F (mcp) strict tool input validation</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + marker("cf28") + "".join([
    # Top: Project C ConfinedRoot
    '<rect x="2" y="8" width="624" height="140" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(14, 28, "Project C (diskmap): ConfinedRoot (crates/project-c-diskmap/src/confined.rs)", 10.4, "ink", 700),
    word2(14, 38, 178, 84, "Untrusted relative path", "e.g. ../secret or", "link_dir/file or .", "acc"),
    '<path d="M192 80 H222" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#cf28)"/>',
    word2(226, 38, 186, 84, "ConfinedRoot::resolve", "Lexical check + per-step", "symlink_metadata + starts_with", "warm"),
    '<path d="M412 80 H442" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#cf28)"/>',
    word2(446, 38, 168, 84, "Safe walk / Trash", "Blocks root trash &amp;", "symlinked Trash dir!", "green"),

    # Bottom: Project F MCP validation
    '<rect x="2" y="160" width="624" height="144" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 180, "Project F (mcp): ValidationPolicy + InputSchema (crates/project-f-mcp/src/validate.rs)", 10.4, "ink", 700),
    word2(14, 190, 178, 84, "JSON-RPC tools/call", "name + arguments JSON", "from LLM / external client", "warm"),
    '<path d="M192 232 H222" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#cf28)"/>',
    word2(226, 190, 186, 84, "Policy + InputSchema", "ASCII tool name, iterative depth", "&lt;=16, nodes&lt;=256, no NUL/extras", "blue"),
    '<path d="M412 232 H442" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#cf28)"/>',
    word2(446, 190, 168, 84, "Gate before handler", "Fail -&gt; -32602 Invalid Params", "Pass -&gt; invoke tool safely", "green"),
    line_of(14, 294, "Single source of truth: InputSchema::to_json_schema() generates tools/list metadata AND drives runtime checks.", 9.2, "ink", 650),
]) + "</svg>"


# Chapter 28: Security Hardening Milestone Card (28.7)
D["728e3154-ed65"] = (
    "<h1>Chapter 28 milestone: Projects B, C, and F hardened for untrusted production inputs</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Hardened in Chapter 28 (NEW!)</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">Verified Controls &amp; Tests</div></div>'
    + checks(
        box("Project B: kvstore/src/security.rs", "<b>OpenLimits</b> (256 MiB / 1M records), streaming <b>audit_log_file</b>, symlink ban, key-match verify", "acc"),
        box("Untrusted data-file tests", "3 new <b>security</b> tests (oversize, record cap, bit-flip, strict mode, symlink) + <b>no_std</b> intact", "green"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("Project C: diskmap/src/confined.rs", "<b>ConfinedRoot</b> blocking <b>..</b>, absolute paths, NULs, intermediate &amp; leaf symlinks, root Trash", "acc"),
        box("Traversal &amp; symlink tests", "23 total <b>diskmap</b> tests passing (traversal, sibling-prefix, symlink dir/file escapes)", "green"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("Project F: mcp/src/validate.rs", "<b>ValidationPolicy</b> + <b>InputSchema</b> (depth, nodes, NUL/control chars, unknown-field allowlist)", "acc"),
        box("MCP input-validation tests", "12 unit + 1 stdio test rejecting injected fields, NULs, bad tool names with <b>-32602</b>", "green"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="row" style="margin-top:10px">'
    + box("Chapter 28 Complete", "#![forbid(unsafe_code)] across all 3 hardening modules · 18 Ch 28 tests (dev + release) + E0453 doctest", "blue")
    + "</div>"
)
