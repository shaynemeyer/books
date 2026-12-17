"""Part V diagrams (Chapters 28 to 34), keyed by figure id."""

import csv
from pathlib import Path

from part1_defs import CODE, DOWN, band, box, checks, line_of, marker
from part2_defs import cline, word, word2
from part3_defs import word3

HERE = Path(__file__).resolve().parent


def _read_csv(name: str) -> list[dict[str, str]]:
    with (HERE / name).open(newline="") as f:
        return list(csv.DictReader(f))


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


# =============================================================================
# Chapter 29: Performance Engineering
# =============================================================================

# Figure 29.1: Concept map (29.0)
D["a291c4e8-10f9"] = "<h1>Chapter 29 at a glance: Performance Engineering</h1>" + DOWN.join([
    band("Compiler &amp; memory foundations (29.1 and 29.2)",
         box("Optimization pipeline", "MIR -&gt; LLVM IR -&gt; machine code; &amp;mut noalias, inlining, BCE, #[cold], black_box", "blue"),
         box("Cache locality &amp; DoD", "L1/L2/L3 hierarchy, 64 B cache lines, AoS vs. SoA, hot/cold splitting, row-major scan", "blue")),
    band("CPU &amp; allocator bottlenecks (29.3 and 29.4)",
         box("Allocation overhead", "with_capacity, buffer reuse (clear()), Cow / Arc&lt;str&gt;, stack fast paths (InlineBytes)", "acc"),
         box("Branch prediction", "Pipeline flushes on ~50% random branches, select_unpredictable (1.88+), cold_path (1.95+)", "acc")),
    band("Vectorization &amp; build tuning (29.5 and 29.6)",
         box("Vectorization &amp; SIMD", "Loop/SLP auto-vectorizers, float associativity &amp; 4-lane unroll, runtime std::arch dispatch", "warm"),
         box("Release, LTO &amp; PGO", "opt-level, codegen-units=1, thin/fat LTO, target-cpu=native, 3-step instrumentation PGO", "warm")),
    band("Put it together (29.7)",
         box("Project B (kvstore)", "Persistent pread + IndexEntry length + 512 B stack buf + get_into (26.9x faster reads!)", "green"),
         box("Project D (etl)", "Zero-alloc CSV line borrow, run_pipeline_batched(64), ColumnarBatch SoA (13.2x scan!)", "green")),
])


# Figure 29.2: Rust optimization pipeline (29.1)
D["b292d5f9-21aa"] = """<h1>From Rust source to fast machine code: where key optimizations actually happen</h1>
<svg viewBox="0 0 628 308" width="628" height="308">""" + marker("o29") + "".join([
    # 4-stage pipeline across top
    word3(2, 10, 140, 86, "1. Rust Source", "Ownership &amp; &amp;mut", "exclusivity proven", "by borrow checker", "blue"),
    '<path d="M142 53 H160" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#o29)"/>',
    word3(164, 10, 140, 86, "2. MIR Passes", "Drop elaboration,", "MIR inlining &amp;", "const propagation", "box"),
    '<path d="M304 53 H322" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#o29)"/>',
    word3(326, 10, 144, 86, "3. LLVM IR Opts", "noalias, inlining,", "BCE, LICM, DSE,", "Loop &amp; SLP SIMD", "acc"),
    '<path d="M470 53 H488" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#o29)"/>',
    word3(492, 10, 134, 86, "4. Machine Code", "Regalloc, csel/cmov,", "NEON/AVX2, code", "layout (LTO/PGO)", "green"),

    # Bottom panel: 4 enabling mechanisms
    '<rect x="2" y="110" width="624" height="190" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 130, "Why idiomatic Rust often beats equivalent C — and how to avoid blocking LLVM", 10.4, "ink", 700),
    word2(14, 140, 294, 68, "Rust &amp;mut T -&gt; LLVM noalias", "Borrow checker guarantees disjoint slices,", "unlocking vectorization without overlap checks.", "blue"),
    word2(320, 140, 294, 68, "Iterators &amp; slicing upfront -&gt; BCE", "data.iter() or data.get(..n) lets LLVM prove", "bounds once and delete inner-loop panics.", "green"),
    word2(14, 218, 294, 68, "Inlining is the gateway optimization", "#[inline] unlocks cross-crate constant folding;", "#[cold] + #[inline(never)] protects L1 I-cache.", "warm"),
    word2(320, 218, 294, 68, "Dev vs. Release &amp; hint::black_box", "Never benchmark cargo run (opt-level=0);", "wrap inputs/outputs in black_box() to block DCE.", "acc"),
]) + "</svg>"


# Figure 29.3: noalias + hot/cold I-cache layout (29.1)
D["c293e6aa-32bb"] = """<h1>Two silent optimization multipliers: &amp;mut noalias metadata and #[cold] instruction layout</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + marker("n29") + "".join([
    # Top: C aliasing vs Rust &mut noalias
    '<rect x="2" y="8" width="624" height="138" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 28, "1. Pointer aliasing: add_scaled(dst: &amp;mut [u64], src: &amp;[u64], scale: u64)", 10.4, "ink", 700),
    word2(14, 38, 286, 72, "C without restrict: dst and src MAY overlap", "Compiler must emit runtime pointer-overlap", "guards + scalar fallback loop (extra branches).", "warm"),
    '<path d="M300 74 H322" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#n29)"/>',
    word2(326, 38, 288, 72, "Safe Rust: &amp;mut [u64] + &amp;[u64] -&gt; noalias", "Overlap is impossible by type rules -&gt; LLVM", "vectorizes directly with zero overlap checks!", "green"),
    line_of(14, 130, "Bonus: iter().zip() removes per-element bounds checks too, turning the whole loop into tight vector load/mul/add/store.", 9.2, "ink", 650),

    # Bottom: I-cache before/after #[cold] + #[inline(never)]
    '<rect x="2" y="158" width="624" height="144" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(14, 178, "2. Keeping rare error-formatting paths out of the hot L1 instruction cache (L1i)", 10.4, "ink", 700),
    word2(14, 188, 286, 76, "Inlined error path (bloats hot loop)", "[check] [format! setup + alloc + fmt::Arguments]", "[hot work] -&gt; pollutes L1i cache lines!", "acc"),
    '<path d="M300 226 H322" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#n29)"/>',
    word2(326, 188, 288, 76, "#[cold] #[inline(never)] format_over_limit()", "Hot path: [check] [je cold] [hot work] (tiny!)", "Cold fn placed far away in .text.unlikely.", "green"),
    line_of(14, 286, "Rule: mark small cross-crate helpers #[inline]; mark rare error/panic builders #[cold] #[inline(never)].", 9.3, "ink", 650),
]) + "</svg>"


# Figure 29.4: CPU memory hierarchy & 64-byte cache line (29.2)
D["d294f7bb-43cc"] = """<h1>Why cache locality dominates modern performance: memory hierarchy and 64-byte cache lines</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + "".join([
    # Top: Stepped memory hierarchy bars (order-of-magnitude latency)
    '<rect x="2" y="8" width="624" height="176" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 28, "Typical modern CPU latency hierarchy (orders of magnitude — varies by microarchitecture)", 10.3, "ink", 700),

    line_of(16, 52, "CPU Registers", 9.4, "ink", 650),
    '<rect x="136" y="40" width="24" height="16" rx="2" fill="var(--green-border)"/>',
    line_of(168, 52, "~0.3 ns (~1 cycle) · a few hundred bytes", 9.1, "muted"),

    line_of(16, 76, "L1 Cache (per core)", 9.4, "ink", 650),
    '<rect x="136" y="64" width="52" height="16" rx="2" fill="var(--green-border)"/>',
    line_of(196, 76, "~1 ns (3-5 cycles) · 32-192 KiB", 9.1, "muted"),

    line_of(16, 100, "L2 Cache", 9.4, "ink", 650),
    '<rect x="136" y="88" width="108" height="16" rx="2" fill="var(--blue-border)"/>',
    line_of(252, 100, "~3-5 ns (10-20 cycles) · 512 KiB-16 MiB", 9.1, "muted"),

    line_of(16, 124, "L3 / SLC Cache", 9.4, "ink", 650),
    '<rect x="136" y="112" width="196" height="16" rx="2" fill="var(--warm-border)"/>',
    line_of(340, 124, "~10-20 ns (30-60 cycles) · tens of MiB", 9.1, "muted"),

    line_of(16, 148, "Main RAM (DRAM)", 9.4, "ink", 650),
    '<rect x="136" y="136" width="320" height="16" rx="2" fill="var(--svg-red)"/>',
    line_of(464, 148, "~60-100 ns (~200-300 cycles!)", 9.1, "ink", 650),

    line_of(16, 172, "NVMe SSD read", 9.4, "ink", 650),
    '<rect x="136" y="160" width="468" height="16" rx="2" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.3"/>',
    line_of(144, 172, "~20,000-100,000 ns (1000x slower than DRAM — why OS page cache &amp; syscalls matter!)", 8.8, "ink", 650),

    # Bottom: 64-byte cache line diagram
    '<rect x="2" y="196" width="624" height="114" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 216, "Hardware never fetches a single byte: every cache miss transfers an entire 64 B (or 128 B on Apple silicon) cache line", 9.6, "ink", 700),
    # 8 contiguous u64 slots inside 1 64-byte cache line
    *[
        f'<rect x="{14 + i * 75}" y="226" width="71" height="36" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.2"/>'
        + cline(14 + i * 75 + 35.5, 241, f"u64[{i}]", 9.0, "ink", 650)
        + cline(14 + i * 75 + 35.5, 255, f"+{i*8}..+{i*8+7}", 8.2, "muted")
        for i in range(8)
    ],
    line_of(14, 282, "Sequential Vec&lt;u64&gt; scan: 1 miss pays for 8 values (or 16 on 128 B lines) AND trains the hardware prefetcher.", 9.2, "ink", 650),
    line_of(14, 298, "Pointer chasing (LinkedList / HashMap / bloated structs): every hop risks a 200-cycle stall pulling mostly wasted bytes.", 9.2, "muted"),
]) + "</svg>"


# Figure 29.5: AoS vs SoA byte layout comparison (29.2)
D["e295a8cc-54dd"] = """<h1>Array of Structs (AoS) vs. Structure of Arrays (SoA): cache-line utilization</h1>
<svg viewBox="0 0 628 314" width="628" height="314">""" + "".join([
    # Top: AoS (128 bytes per row, 2 cache lines per row!)
    '<rect x="2" y="8" width="624" height="134" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    line_of(14, 28, "BEFORE — AoS: Vec&lt;TelemetryRowAoS&gt; (128 B/row = 2 cache lines per row, 90.6% cold bytes!)", 10.1, "ink", 700),
    # Row 0 (hot 16 B + cold 112 B)
    '<rect x="14" y="40" width="52" height="38" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.3"/>',
    cline(40, 56, "lat+st", 8.6, "ink", 700),
    cline(40, 70, "16 B", 8.0, "muted"),
    '<rect x="68" y="40" width="232" height="38" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    cline(184, 56, "trace_note: [u8; 112] (COLD)", 9.0, "muted", 600),
    cline(184, 70, "pulled into L1/L2 cache &amp; thrown away!", 8.2, "muted"),
    # Row 1
    '<rect x="310" y="40" width="52" height="38" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.3"/>',
    cline(336, 56, "lat+st", 8.6, "ink", 700),
    cline(336, 70, "16 B", 8.0, "muted"),
    '<rect x="364" y="40" width="248" height="38" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    cline(488, 56, "trace_note: [u8; 112] (COLD)", 9.0, "muted", 600),
    cline(488, 70, "1,000,000 rows = 128 MB streamed!", 8.2, "muted"),
    line_of(14, 102, "Scanning status &amp; latency_us across 1M AoS rows streams 128 MB through RAM/cache (measured: 2.622 ms).", 9.3, "ink", 650),
    line_of(14, 122, "Only 12 of every 128 bytes transferred (9.4%) are ever inspected by the loop!", 9.2, "muted"),

    # Bottom: SoA (12 hot bytes per row, 100% cache density!)
    '<rect x="2" y="156" width="624" height="150" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(14, 176, "AFTER — SoA: TelemetrySoA (12 B hot/row: separate contiguous Vecs, 100% cache utilization!)", 10.1, "ink", 700),
    # status column
    line_of(14, 198, "status: Vec&lt;u32&gt;", 9.2, "ink", 650),
    *[
        f'<rect x="{126 + i * 60}" y="185" width="56" height="22" rx="2" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.1"/>'
        + cline(126 + i * 60 + 28, 200, f"st[{i}]", 8.4, "ink", 650)
        for i in range(8)
    ],
    # latency column
    line_of(14, 228, "latency: Vec&lt;u64&gt;", 9.2, "ink", 650),
    *[
        f'<rect x="{126 + i * 60}" y="215" width="56" height="22" rx="2" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.1"/>'
        + cline(126 + i * 60 + 28, 230, f"lat[{i}]", 8.4, "ink", 650)
        for i in range(8)
    ],
    # cold column untouched
    line_of(14, 258, "notes: Vec&lt;[u8;112]&gt;", 8.8, "muted", 600),
    '<rect x="126" y="245" width="476" height="20" rx="2" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-dasharray="4 3"/>',
    cline(364, 259, "NEVER TOUCHED BY THE HOT LOOP — 0 BYTES READ FROM RAM!", 8.6, "muted", 650),
    line_of(14, 290, "Result on Apple M4 Pro (1M rows): 2.622 ms -&gt; 0.144 ms (18.2x speedup, 12 MB hot working set!).", 9.4, "ink", 700),
]) + "</svg>"


# Figure 29.6: Four heap-allocation elimination patterns (29.3)
D["f296b9dd-65ee"] = """<h1>Eliminating heap-allocation overhead: four zero-dependency Rust patterns</h1>
<svg viewBox="0 0 628 248" width="628" height="248">""" + "".join([
    word2(2, 8, 306, 86, "1. Pre-size with Vec::with_capacity(n)", "Avoids log2(n) realloc + memcpy + free cycles", "when length is known or bounded upfront.", "blue"),
    word2(320, 8, 306, 86, "2. Reuse scratch buffers via buf.clear()", "clear() sets len = 0 while KEEPING capacity!", "1 heap alloc instead of N (1.86x faster lines).", "green"),
    word2(2, 106, 306, 86, "3. Borrow with Cow&lt;'_, str&gt; &amp; Arc&lt;str&gt;", "Cow::Borrowed allocates 0 bytes on clean path;", "Arc&lt;str&gt; shares repeated schema names cheaply.", "warm"),
    word2(320, 106, 306, 86, "4. Stack fast path (InlineBytes&lt;N&gt; / SmallVec)", "Store &lt;= N bytes inline on stack; spill to", "Vec only for rare oversized payloads (Project B!).", "acc"),
    '<rect x="2" y="204" width="624" height="36" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    cline(314, 219, "Each malloc/free pays allocator metadata updates, synchronization, and possible syscalls (brk/mmap).", 9.2, "ink", 650),
    cline(314, 234, "When allocations remain unavoidable under heavy concurrency, consider mimalloc or jemalloc via #[global_allocator].", 8.9, "muted"),
]) + "</svg>"


# Figure 29.7: Branch predictor pipeline flush vs branchless select_unpredictable (29.4)
D["0297caee-76ff"] = """<h1>Why random branches stall modern CPUs — and how select_unpredictable fixes them</h1>
<svg viewBox="0 0 628 314" width="628" height="314">""" + marker("br29") + "".join([
    # Top: Mispredicted branch pipeline flush
    '<rect x="2" y="8" width="624" height="140" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    line_of(14, 28, "1. Branchy loop on unsorted data (~50% taken): pipeline speculates wrong half the time!", 10.3, "ink", 700),
    word(14, 40, 114, 52, "Fetch &amp; Decode", "if x &gt;= 128", "box"),
    '<path d="M128 66 H148" fill="none" stroke="var(--svg-red)" stroke-width="1.7" marker-end="url(#br29)"/>',
    word(152, 40, 152, 52, "Speculative Execute", "Guess TAKEN (15+ ops)", "warm"),
    '<path d="M304 66 H324" fill="none" stroke="var(--svg-red)" stroke-width="1.7" marker-end="url(#br29)"/>',
    word(328, 40, 134, 52, "MISPREDICTION!", "FLUSH entire pipeline", "acc"),
    '<path d="M462 66 H482" fill="none" stroke="var(--svg-red)" stroke-width="1.7" marker-end="url(#br29)"/>',
    word(486, 40, 128, 52, "Restart pipeline", "Lost ~15-20 cyc/miss", "box"),
    line_of(14, 114, "Measured on Apple M4 Pro (2M elements): Branchy unsorted = 4.780 ms vs. Branchy sorted = 0.891 ms (5.4x faster!).", 9.3, "ink", 650),
    line_of(14, 132, "Sorting gave the predictor ~100% accuracy (0..127 not taken, then 128..255 taken) — exact same instructions!", 9.0, "muted"),

    # Bottom: Branchless select_unpredictable (csel / cmov)
    '<rect x="2" y="160" width="624" height="146" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(14, 180, "2. Branchless std::hint::select_unpredictable(keep, v * v, 0) (Rust 1.88+)", 10.3, "ink", 700),
    word(14, 192, 168, 56, "Compute both sides", "cmp x, #128; mul v, v", "box"),
    '<path d="M182 220 H206" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#br29)"/>',
    word(210, 192, 184, 56, "Conditional Select", "csel (ARM) / cmov (x86)", "green"),
    '<path d="M394 220 H418" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#br29)"/>',
    word(422, 192, 192, 56, "ZERO jumps, ZERO flushes!", "0.420 ms (11.4x vs unsorted!)", "blue"),
    line_of(14, 272, "Caution (std::hint docs): branchless can be SLOWER when a branch is highly predictable (~99% taken).", 9.2, "ink", 650),
    line_of(14, 290, "For rare ~0.1% error paths, use std::hint::cold_path() (Rust 1.95+) instead of branchless arithmetic.", 9.1, "muted"),
]) + "</svg>"


# Figure 29.8: Real perf_ch29.csv measured benchmark chart (29.2–29.4)
def _ch29_micro_chart() -> str:
    rows = _read_csv("perf_ch29.csv")
    selected = [r for r in rows if r["group"] in ("cache", "alloc", "branch")]
    # Group by section with own scale so each speedup is crystal clear
    groups = [
        ("1. Cache Locality (1,000,000 rows: AoS 128 B vs. SoA 12 B)", "cache", 3.0),
        ("2. Heap Allocation (500,000 formatted lines)", "alloc", 12.5),
        ("3. Branch Prediction (2,000,000 u32s, threshold = 128)", "branch", 5.2),
    ]
    parts = [
        '<h1>Measured microbenchmarks: cache locality, allocation reuse, and branch prediction</h1>',
        '<svg viewBox="0 0 628 338" width="628" height="338">',
    ]
    y = 12
    bar_x = 178
    bar_w = 342
    for title, gname, max_v in groups:
        grows = [r for r in selected if r["group"] == gname]
        box_h = 26 + len(grows) * 26 + 8
        parts.append(f'<rect x="2" y="{y}" width="624" height="{box_h}" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>')
        parts.append(line_of(14, y + 18, title, 10.0, "ink", 700))
        ry = y + 28
        base_val = float(grows[0]["median_ms"])
        for idx, r in enumerate(grows):
            val = float(r["median_ms"])
            w = max(8.0, (val / max_v) * bar_w)
            fill = "var(--svg-red)" if idx == 0 else ("var(--green-border)" if idx == 1 else "var(--blue-border)")
            speedup = base_val / val
            suffix = "1.0x" if idx == 0 else f"{speedup:.1f}x faster"
            parts.append(line_of(14, ry + 13, r["label"], 9.1, "ink", 600))
            parts.append(f'<rect x="{bar_x}" y="{ry}" width="{w:.1f}" height="17" rx="3" fill="{fill}"/>')
            parts.append(line_of(bar_x + w + 8, ry + 13, f"{val:.3f} ms ({suffix})", 8.9, "ink", 650))
            ry += 26
        y += box_h + 10
    parts.append(line_of(12, y + 8, "Median of 9 --release runs · Apple M4 Pro · macOS 27.2 · Rust 1.100.0 · perf_ch29.rs (lower is faster).", 8.8, "muted"))
    parts.append("</svg>")
    return "".join(parts)


D["1298dbff-8710"] = _ch29_micro_chart()


# Figure 29.9: SIMD vector lanes & float associativity (29.5)
D["2299ec10-9821"] = """<h1>SIMD vector lanes and why IEEE 754 float associativity blocks naive reductions</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + marker("v29") + "".join([
    # Top: Scalar vs 128-bit NEON / 256-bit AVX2 lanes
    '<rect x="2" y="8" width="624" height="132" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 28, "1. Single Instruction, Multiple Data (SIMD): one instruction transforms 4 or 8 lanes simultaneously", 10.2, "ink", 700),
    # 4-lane vector A + B -> C
    line_of(14, 54, "Reg A (128 b):", 9.0, "ink", 650),
    *[
        f'<rect x="{110 + i * 74}" y="40" width="70" height="22" rx="2" fill="var(--warm-bg)" stroke="var(--warm-border)"/>'
        + cline(110 + i * 74 + 35, 55, f"a[{i}] (f32)", 8.4, "ink", 650)
        for i in range(4)
    ],
    line_of(14, 82, "Reg B (128 b):", 9.0, "ink", 650),
    *[
        f'<rect x="{110 + i * 74}" y="68" width="70" height="22" rx="2" fill="var(--blue-bg)" stroke="var(--blue-border)"/>'
        + cline(110 + i * 74 + 35, 83, f"b[{i}] (f32)", 8.4, "ink", 650)
        for i in range(4)
    ],
    '<path d="M412 66 H444" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#v29)"/>',
    word2(448, 38, 166, 60, "1 FMA / Vector Add", "4x f32 on NEON/SSE (128b)", "8x f32 on AVX2 (256b)!", "green"),
    line_of(14, 122, "LLVM has two auto-vectorizers: Loop Vectorizer (across iterations) and SLP Vectorizer (across adjacent lanes).", 9.1, "ink", 650),

    # Bottom: Float associativity trap vs 4-lane as_chunks::<4>() fix
    '<rect x="2" y="152" width="624" height="158" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(14, 172, "2. Why `for (&x, &y) { sum += x * y; }` stays scalar for f32 (unlike wrapping integer sums!)", 10.2, "ink", 700),
    word2(14, 184, 286, 86, "Blocked: ((((0 + p0) + p1) + p2) + p3)", "IEEE 754 float add is NOT associative:", "(a + b) + c != a + (b + c) due to rounding!", "acc"),
    '<path d="M300 227 H322" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#v29)"/>',
    word2(326, 184, 288, 86, "Fix: as_chunks::&lt;4&gt;() + acc = [0.0; 4]", "4 independent lane accumulators let LLVM", "emit parallel vector FMA (2.33x faster, 0 unsafe!)", "green"),
    line_of(14, 294, "You explicitly opt into 4-lane tree summation — safe, deterministic across runs, and portable across ARM &amp; x86.", 9.1, "ink", 650),
]) + "</svg>"


# Figure 29.10: Portable runtime std::arch dispatch + real SIMD measurements (29.5)
def _ch29_simd_figure() -> str:
    rows = _read_csv("perf_ch29.csv")
    f32_rows = [r for r in rows if r["group"] == "simd_f32"]
    u32_rows = [r for r in rows if r["group"] == "simd_u32"]
    f32_s = float(f32_rows[0]["median_ms"])
    f32_v = float(f32_rows[1]["median_ms"])
    u32_auto = float(u32_rows[0]["median_ms"])
    u32_arch = float(u32_rows[1]["median_ms"])

    return """<h1>Portable SIMD dispatch and a crucial lesson: always measure std::arch against LLVM</h1>
<svg viewBox="0 0 628 328" width="628" height="328">""" + marker("sd29") + "".join([
        # Top: Portable runtime dispatch flow
        '<rect x="2" y="8" width="624" height="122" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
        line_of(14, 28, "1. Safe portable entry point dispatching at runtime to #[target_feature] kernels", 10.2, "ink", 700),
        word2(14, 38, 156, 76, "pub fn sum_u32_simd()", "100% safe public API", "Works on every target!", "blue"),
        '<path d="M170 76 H196" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#sd29)"/>',
        word2(200, 38, 224, 76, "Runtime Feature Check", "is_aarch64_feature_detected!(\"neon\")", "is_x86_feature_detected!(\"avx2\")", "warm"),
        '<path d="M424 58 H446" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#sd29)"/>',
        '<path d="M424 96 H446" fill="none" stroke="var(--grey-border)" stroke-width="1.7" marker-end="url(#sd29)"/>',
        word(450, 38, 164, 36, "NEON / AVX2 kernel", "#[target_feature] + as_chunks", "green"),
        word(450, 80, 164, 36, "Safe scalar fallback", "Handles tails &amp; other CPUs", "box"),

        # Bottom: Real measured SIMD results from perf_ch29.csv
        '<rect x="2" y="142" width="624" height="178" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
        line_of(14, 162, "2. Measured on Apple M4 Pro (Rust 1.100.0, --release, perf_ch29.csv)", 10.1, "ink", 700),

        # f32 dot bars (scale 1.1 ms)
        line_of(14, 186, "f32 dot (2M, scalar)", 9.1, "ink", 600),
        f'<rect x="176" y="173" width="{(f32_s / 1.1) * 320:.1f}" height="17" rx="3" fill="var(--svg-red)"/>',
        line_of(176 + (f32_s / 1.1) * 320 + 8, 186, f"{f32_s:.3f} ms (1.0x)", 9.0, "ink", 650),

        line_of(14, 212, "f32 dot (4-lane safe)", 9.1, "ink", 600),
        f'<rect x="176" y="199" width="{(f32_v / 1.1) * 320:.1f}" height="17" rx="3" fill="var(--green-border)"/>',
        line_of(176 + (f32_v / 1.1) * 320 + 8, 212, f"{f32_v:.3f} ms ({f32_s / f32_v:.2f}x faster!)", 9.0, "ink", 650),

        # u32 sum bars (scale 0.25 ms)
        line_of(14, 246, "u32 sum (4M, auto-vec)", 9.1, "ink", 600),
        f'<rect x="176" y="233" width="{(u32_auto / 0.25) * 280:.1f}" height="17" rx="3" fill="var(--green-border)"/>',
        line_of(176 + (u32_auto / 0.25) * 280 + 8, 246, f"{u32_auto:.3f} ms (LLVM wins!)", 9.0, "ink", 650),

        line_of(14, 272, "u32 sum (4-acc NEON)", 9.1, "ink", 600),
        f'<rect x="176" y="259" width="{(u32_arch / 0.25) * 280:.1f}" height="17" rx="3" fill="var(--blue-border)"/>',
        line_of(176 + (u32_arch / 0.25) * 280 + 8, 272, f"{u32_arch:.3f} ms (1-acc was 0.665 ms!)", 9.0, "ink", 650),

        line_of(14, 304, "Takeaway: help LLVM auto-vectorize in safe Rust first; reach for unsafe std::arch only when profiling proves a real win.", 9.0, "ink", 650),
    ]) + "</svg>"


D["329afd21-a932"] = _ch29_simd_figure()


# Figure 29.11: Release builds, LTO, and 3-step PGO pipeline (29.6)
D["429b0e32-ba43"] = """<h1>Build-time optimization levers: Cargo release profiles, LTO, and 3-step PGO</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + marker("pg29") + "".join([
    # Top: Cargo profile levers
    '<rect x="2" y="8" width="624" height="128" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 28, "1. Cargo [profile.release] &amp; RUSTFLAGS levers (compile time vs. runtime speed)", 10.2, "ink", 700),
    word2(14, 38, 144, 84, "opt-level", "3 = max speed", "\"s\" / \"z\" = min size", "box"),
    word2(166, 38, 144, 84, "lto = \"thin\"|\"fat\"", "Cross-crate inlining", "&amp; dead-code elim", "green"),
    word2(318, 38, 144, 84, "codegen-units = 1", "1 CGU = max LLVM", "visibility (slower build)", "warm"),
    word2(470, 38, 144, 84, "target-cpu=native", "Enables host AVX2/", "NEON (non-portable!)", "acc"),

    # Bottom: 3-step Instrumentation PGO
    '<rect x="2" y="148" width="624" height="162" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(14, 168, "2. Instrumentation Profile-Guided Optimization (PGO) pipeline (rustc Book)", 10.2, "ink", 700),
    word3(14, 180, 178, 86, "Step 1: Instrument", "-Cprofile-generate=dir", "Run binary on real", "production workload", "box"),
    '<path d="M192 223 H216" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#pg29)"/>',
    word3(220, 180, 178, 86, "Step 2: Merge Data", "llvm-profdata merge", "-o merged.profdata", "aggregates .profraw", "warm"),
    '<path d="M398 223 H422" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#pg29)"/>',
    word3(426, 180, 188, 86, "Step 3: Optimize", "-Cprofile-use=merged", "Guides inlining, hot/", "cold layout &amp; branches", "green"),
    line_of(14, 292, "Install llvm-profdata via `rustup component add llvm-tools`; pair PGO with thin/fat LTO for 5-15% real-world gains.", 9.0, "ink", 650),
]) + "</svg>"


# Figure 29.12: Project B (kvstore) point-read before/after + real benchmark chart (29.7)
def _ch29_project_b_figure() -> str:
    rows = _read_csv("kvstore_read_bench.csv")
    naive_ms = float(rows[0]["median_ms"])
    get_ms = float(rows[1]["median_ms"])
    into_ms = float(rows[2]["median_ms"])
    naive_k = float(rows[0]["kops_per_sec"])
    get_k = float(rows[1]["kops_per_sec"])
    into_k = float(rows[2]["kops_per_sec"])

    return """<h1>Project B (kvstore) read optimization: 5 syscalls + 2 allocs down to 1 pread + 0 allocs</h1>
<svg viewBox="0 0 628 326" width="628" height="326">""" + marker("kb29") + "".join([
        # Top: Before vs After mechanics
        '<rect x="2" y="8" width="298" height="128" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
        cline(151, 28, "Before (Ch 18/28): KvEngine::get", 10.2, "ink", 700),
        word3(14, 38, 274, 86, "5 syscalls + 2 heap allocations / read", "open() -&gt; seek() -&gt; read(24 B hdr) -&gt;", "vec![0; total] -&gt; read(body) -&gt;", "value.to_vec() -&gt; close()", "box"),

        '<path d="M300 72 H316" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#kb29)"/>',

        '<rect x="320" y="8" width="306" height="128" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
        cline(473, 28, "After (Ch 29): Persistent pread + get_into", 10.2, "ink", 700),
        word3(332, 38, 282, 86, "1 syscall + 0 heap allocations / read", "IndexEntry { offset, total_len } +", "persistent File::read_exact_at() into", "[u8; 512] stack buf -&gt; reused out Vec!", "box"),

        # Bottom: Real measured bar chart from kvstore_read_bench.csv
        '<rect x="2" y="148" width="624" height="170" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
        line_of(14, 168, "Measured: 50,000 point reads (1,000 keys, 96 B values, CRC32 + key check on every read)", 9.9, "ink", 700),

        # Throughput bars (higher is better! max = 2200 kops/s)
        line_of(14, 198, "Ch 18/28 naive get", 9.1, "ink", 600),
        f'<rect x="172" y="185" width="{max(10.0, (naive_k / 2300.0) * 320):.1f}" height="18" rx="3" fill="var(--svg-red)"/>',
        line_of(172 + max(10.0, (naive_k / 2300.0) * 320) + 8, 198, f"{naive_k:.1f} kops/s ({naive_ms:.1f} ms · 1.0x)", 9.0, "ink", 650),

        line_of(14, 230, "Ch 29 KvEngine::get", 9.1, "ink", 600),
        f'<rect x="172" y="217" width="{(get_k / 2300.0) * 320:.1f}" height="18" rx="3" fill="var(--blue-border)"/>',
        line_of(172 + (get_k / 2300.0) * 320 + 8, 230, f"{get_k:.0f} kops/s ({get_ms:.1f} ms · {naive_ms/get_ms:.1f}x!)", 9.0, "ink", 650),

        line_of(14, 262, "Ch 29 get_into (0 alloc)", 9.1, "ink", 600),
        f'<rect x="172" y="249" width="{(into_k / 2300.0) * 320:.1f}" height="18" rx="3" fill="var(--green-border)"/>',
        line_of(172 + (into_k / 2300.0) * 320 + 8, 262, f"{into_k:.0f} kops/s ({into_ms:.1f} ms · {naive_ms/into_ms:.1f}x!)", 9.0, "ink", 650),

        line_of(14, 298, "Median of 9 --release runs · Apple M4 Pro · macOS 27.2 · Rust 1.100.0 · read_bench.rs (#![forbid(unsafe_code)]).", 8.8, "muted"),
    ]) + "</svg>"


D["529c1f43-cb54"] = _ch29_project_b_figure()


# Figure 29.13: Project D (etl) throughput optimizations + real benchmark chart (29.7)
def _ch29_project_d_figure() -> str:
    rows = _read_csv("etl_perf_bench.csv")
    unbatched = float(rows[0]["median_ms"])
    batched = float(rows[1]["median_ms"])
    aos = float(rows[2]["median_ms"])
    soa = float(rows[3]["median_ms"])
    soa_speedup = float(rows[3]["speedup"])

    return """<h1>Project D (etl) throughput: zero-alloc CSV borrow, channel batching, and columnar SoA</h1>
<svg viewBox="0 0 628 326" width="628" height="326">""" + "".join([
        # Top: Three optimizations
        '<rect x="2" y="8" width="624" height="106" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
        line_of(14, 28, "Three safe (#![forbid(unsafe_code)]) Project D optimizations in Chapter 29", 10.2, "ink", 700),
        word2(14, 38, 194, 66, "1. CsvLinesSource", "Borrows line_buf in place;", "0 line String &amp; 0 Vec&lt;&amp;str&gt;", "box"),
        word2(216, 38, 196, 66, "2. run_pipeline_batched", "Sends Vec&lt;Record&gt; (64/msg);", "64x fewer channel atomics", "warm"),
        word2(420, 38, 194, 66, "3. ColumnarBatch (SoA)", "Contiguous status+latency", "Vecs + select_unpredictable", "green"),

        # Bottom: Real measured bars from etl_perf_bench.csv
        '<rect x="2" y="126" width="624" height="192" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
        line_of(14, 146, "Measured on Apple M4 Pro (Rust 1.100.0, --release, etl_perf_bench.csv; lower is faster)", 9.8, "ink", 700),

        # Pipeline (100k Records, scale 14 ms)
        line_of(14, 174, "Pipeline 100k (1/send)", 9.1, "ink", 600),
        f'<rect x="182" y="161" width="{(unbatched / 14.0) * 300:.1f}" height="17" rx="3" fill="var(--warm-border)"/>',
        line_of(182 + (unbatched / 14.0) * 300 + 8, 174, f"{unbatched:.3f} ms (1.00x)", 9.0, "ink", 650),

        line_of(14, 200, "Pipeline 100k (64/send)", 9.1, "ink", 600),
        f'<rect x="182" y="187" width="{(batched / 14.0) * 300:.1f}" height="17" rx="3" fill="var(--blue-border)"/>',
        line_of(182 + (batched / 14.0) * 300 + 8, 200, f"{batched:.3f} ms ({unbatched / batched:.2f}x faster)", 9.0, "ink", 650),

        # Columnar (500k MetricRows, scale 1.4 ms)
        line_of(14, 240, "500k AoS MetricRow", 9.1, "ink", 600),
        f'<rect x="182" y="227" width="{(aos / 1.4) * 300:.1f}" height="17" rx="3" fill="var(--svg-red)"/>',
        line_of(182 + (aos / 1.4) * 300 + 8, 240, f"{aos:.3f} ms (1.00x)", 9.0, "ink", 650),

        line_of(14, 266, "500k SoA ColumnarBatch", 9.1, "ink", 600),
        f'<rect x="182" y="253" width="{max(10.0, (soa / 1.4) * 300):.1f}" height="17" rx="3" fill="var(--green-border)"/>',
        line_of(182 + max(10.0, (soa / 1.4) * 300) + 8, 266, f"{soa:.3f} ms ({soa_speedup:.1f}x faster!)", 9.0, "ink", 650),

        line_of(14, 300, "Lesson: batching trims synchronization overhead (1.20x), while switching hot scans from AoS to SoA wins 13.2x!", 9.0, "ink", 650),
    ]) + "</svg>"


D["629d2054-dc65"] = _ch29_project_d_figure()


# Figure 29.14: Chapter 29 Milestone Card (29.7)
D["729e3165-ed76"] = (
    "<h1>Chapter 29 milestone: measurable, safe performance wins in Projects B and D</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Optimized in Chapter 29 (NEW!)</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">Measured Speedup &amp; Verification</div></div>'
    + checks(
        box("Project B: kvstore/src/engine.rs", "Persistent read <b>File</b>, <b>IndexEntry { offset, total_len }</b>, single <b>pread</b>, 512 B stack buf, <b>get_into</b>", "acc"),
        box("26.9x faster point reads", "<b>77.7 -> 2,090.8 kops/s</b> (643.3 -> 23.9 ms / 50k reads) · <b>0 allocs</b> · <b>no_std</b> intact", "green"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("Project D: etl/stage, pipeline, columnar", "Zero-alloc CSV borrow, <b>run_pipeline_batched(64)</b>, and SoA <b>ColumnarBatch</b>", "acc"),
        box("1.20x pipeline · 13.2x columnar", "<b>12.51 → 10.46 ms</b> (100k batched) · <b>1.21 → 0.09 ms</b> (500k SoA scan) · 15 tests", "green"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("Ch 29 Microbenchmarks (book-examples)", "6 modules: <b>pipeline</b>, <b>cache</b>, <b>allocation</b>, <b>branches</b>, <b>simd</b> (NEON/AVX2), <b>builds</b>", "blue"),
        box("13 unit tests + 1 compile_fail", "18.2x SoA · 1.86x buf reuse · 11.4x branchless · 2.33x 4-lane f32 · auto-vec vs std::arch", "green"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="row" style="margin-top:10px">'
    + box("Chapter 29 Complete", "#![forbid(unsafe_code)] preserved in Projects B &amp; D · Next: Chapter 30 (Criterion &amp; Flame Graphs!)", "blue")
    + "</div>"
)
