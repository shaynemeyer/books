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


# ==============================================================================
# CHAPTER 30: PROFILING AND BENCHMARKING
# ==============================================================================

# Figure 30.1: Chapter 30 concept map (30.0)
D["a301c4e9-10fa"] = "<h1>Chapter 30 at a glance: Profiling and Benchmarking</h1>" + DOWN.join([
    band("Statistical benchmarking &amp; CPU profiling (30.1 and 30.2)",
         box("Benchmarking with Criterion", "Warm-up, linear OLS slope, 100k bootstrap 95% CIs, Tukey outliers, baselines", "blue"),
         box("CPU profiling &amp; flame graphs", "Timer/PMU stack sampling, frame pointers/DWARF, folded stacks, width vs. plateau", "blue")),
    band("Memory &amp; hardware visibility (30.3 and 30.4)",
         box("Memory profiling", "Tracking GlobalAlloc &amp; dhat, zero-churn vs. short-lived churn vs. retained growth", "acc"),
         box("Hardware PMU counters", "IPC, branch/L1/LLC misses, Top-Down Microarchitecture Analysis &amp; Roofline model", "acc")),
    band("Silicon truth &amp; measurement discipline (30.5 and 30.6)",
         box("Assembly-level analysis", "rustc --emit=asm &amp; cargo-show-asm: verifying BCE, csel/cmov, and NEON/AVX2", "warm"),
         box("Microbenchmarking pitfalls", "DCE / constant folding (black_box), mutated state (iter_batched), setup leaks", "warm")),
    band("Put it together (30.7)",
         box("Project B Criterion + flame graph", "kvstore_reads across 64/96/1024 B (31x / 28x / 7.5x) &amp; real sample before/after", "green"),
         box("Project D Criterion + flame graph", "etl_suite cache cliff (2.3x -> 12.4x SoA) &amp; real CSV BTreeMap allocation profile", "green")),
])


# Figure 30.2: Criterion.rs 0.8.2 statistical measurement pipeline (30.1)
D["b302d5fa-21ab"] = """<h1>Criterion.rs 0.8.2 statistical measurement pipeline (criterion-0.8.2 defaults)</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + marker("cr30") + "".join([
    # Top row: 4-stage pipeline
    '<rect x="2" y="8" width="624" height="122" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 28, "1. Measurement &amp; statistical estimation stages (per benchmark)", 10.3, "ink", 700),
    word3(14, 38, 136, 80, "Stage 1: Warm-up", "3.0 s default", "Warms CPU clocks,", "caches &amp; allocator", "box"),
    '<path d="M150 78 H168" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#cr30)"/>',
    word3(172, 38, 136, 80, "Stage 2: Sampling", "100 samples / 5.0 s", "Linear iters 1k..Nk", "(amortizes timer)", "warm"),
    '<path d="M308 78 H326" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#cr30)"/>',
    word3(330, 38, 136, 80, "Stage 3: Analysis", "OLS slope + 100k", "bootstrap resamples", "95% CI &amp; Tukey IQR", "acc"),
    '<path d="M466 78 H484" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#cr30)"/>',
    word3(488, 38, 126, 80, "Stage 4: Diff", "Saved baseline", "p &lt; 0.05 &amp; &gt; 1%", "noise threshold", "green"),

    # Bottom panel: Linear sampling OLS slope visualization
    '<rect x="2" y="142" width="624" height="160" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 162, "2. Why linear sampling (1k, 2k, ..., 100k iters) beats single-shot timing for fast functions", 10.1, "ink", 700),

    # Mini scatter plot on left
    '<line x1="48" y1="266" x2="292" y2="266" stroke="var(--ink)" stroke-width="1.3"/>',
    '<line x1="48" y1="266" x2="48" y2="178" stroke="var(--ink)" stroke-width="1.3"/>',
    line_of(220, 281, "Iterations (N)", 8.6, "muted", 600),
    line_of(12, 188, "Total", 8.4, "muted", 600),
    line_of(12, 199, "time", 8.4, "muted", 600),
    # Regression line
    '<line x1="48" y1="266" x2="282" y2="184" stroke="var(--green-border)" stroke-width="2.2"/>',
    # Sample dots
    '<circle cx="72" cy="257" r="3.2" fill="var(--blue-border)"/>',
    '<circle cx="96" cy="249" r="3.2" fill="var(--blue-border)"/>',
    '<circle cx="120" cy="240" r="3.2" fill="var(--blue-border)"/>',
    '<circle cx="144" cy="233" r="3.2" fill="var(--blue-border)"/>',
    '<circle cx="168" cy="224" r="3.2" fill="var(--blue-border)"/>',
    '<circle cx="192" cy="215" r="3.2" fill="var(--blue-border)"/>',
    '<circle cx="216" cy="196" r="3.8" fill="var(--svg-red)"/>',
    '<circle cx="240" cy="199" r="3.2" fill="var(--blue-border)"/>',
    '<circle cx="264" cy="190" r="3.2" fill="var(--blue-border)"/>',
    line_of(224, 193, "OS jitter outlier", 8.2, "ink", 650),
    line_of(132, 255, "slope = ns / iter", 8.8, "ink", 700),

    # Right explanation box
    word3(316, 176, 298, 108, "Statistical rigor built in (0.8.2)", "OLS through origin cancels fixed timer latency", "Tukey fences flag 1.5x (mild) &amp; 3.0x (severe) IQR", "Reports [lo, point, hi] 95% CI + HTML plots", "box"),
]) + "</svg>"


# Figure 30.3: Anatomy of Criterion output & baseline regression checks (30.1)
D["c303e6ab-32bc"] = """<h1>Reading Criterion output: confidence intervals, throughput, outliers, and baselines</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + marker("co30") + "".join([
    # Simulated terminal box with real kvstore_reads output
    '<rect x="2" y="8" width="624" height="120" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4"/>',
    line_of(14, 28, "Real output from `cargo bench -p project-b-kvstore --bench kvstore_reads`:", 9.8, "ink", 700),
    f'<text x="16" y="50" font-family="{CODE}" font-size="9.4" fill="var(--ink)" font-weight="600">kvstore_point_reads/ch29_get_into/96</text>',
    f'<text x="48" y="68" font-family="{CODE}" font-size="9.4" fill="var(--ink)">time:   [485.61 ns  <tspan font-weight="700" fill="var(--svg-acc)">488.41 ns</tspan>  492.12 ns]</text>',
    f'<text x="48" y="86" font-family="{CODE}" font-size="9.4" fill="var(--ink)">thrpt:  [186.04 MiB/s  <tspan font-weight="700" fill="var(--green-border)">187.45 MiB/s</tspan>  188.53 MiB/s]</text>',
    f'<text x="16" y="106" font-family="{CODE}" font-size="9.0" fill="var(--muted)">Found 7 outliers among 60 measurements (11.67%): 4 high mild, 3 high severe</text>',

    # 4 callout cards below
    word2(2, 140, 148, 86, "95% CI Bounds", "[485.61 .. 492.12 ns]", "Tight (+/-0.7%) = low noise", "blue"),
    word2(160, 140, 150, 86, "Point Estimate", "488.41 ns / read", "OLS slope across 60 samples", "acc"),
    word2(320, 140, 150, 86, "Throughput", "187.45 MiB/s", "From Throughput::Bytes(96)", "green"),
    word2(480, 140, 146, 86, "Tukey Outliers", "7 / 60 (11.67%)", "Mostly OS/thermal spikes", "warm"),

    # Baseline comparison bar at bottom
    '<rect x="2" y="238" width="624" height="66" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(14, 258, "Comparing commits safely with named baselines:", 9.8, "ink", 700),
    f'<text x="14" y="276" font-family="{CODE}" font-size="9.0" fill="var(--ink)">1. cargo bench -- --save-baseline before   # saves JSON estimates in target/criterion/</text>',
    f'<text x="14" y="293" font-family="{CODE}" font-size="9.0" fill="var(--ink)">2. cargo bench -- --baseline before        # reports regressed / improved / no change (p &lt; 0.05)</text>',
]) + "</svg>"


# Figure 30.4: How statistical CPU sampling produces a flame graph (30.2)
D["d304f7bc-43cd"] = """<h1>From periodic CPU stack interrupts to folded stacks and a flame graph</h1>
<svg viewBox="0 0 628 354" width="628" height="354">""" + marker("fg30") + "".join([
    # Step 1: Sampling interrupts
    '<rect x="2" y="8" width="192" height="168" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(98, 28, "1. Sample at ~997 Hz", 10.2, "ink", 700),
    word(12, 38, 172, 40, "Kernel / PMU timer", "Interrupts running thread", "box"),
    word(12, 84, 172, 40, "Unwind call stack", "Frame ptrs (-C fp) or DWARF", "warm"),
    word(12, 130, 172, 40, "Symbolicate PCs", "debug = line-tables-only", "box"),

    '<path d="M194 92 H214" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#fg30)"/>',

    # Step 2: Folded stacks
    '<rect x="218" y="8" width="190" height="168" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(313, 28, "2. Folded Stacks", 10.2, "ink", 700),
    '<rect x="228" y="40" width="170" height="124" rx="4" fill="var(--box-bg)" stroke="var(--box-border)" stroke-width="1.1"/>',
    f'<text x="234" y="60" font-family="{CODE}" font-size="8.2" fill="var(--ink)">main;get;pread 890</text>',
    f'<text x="234" y="78" font-family="{CODE}" font-size="8.2" fill="var(--ink)">main;get;decode 441</text>',
    f'<text x="234" y="96" font-family="{CODE}" font-size="8.2" fill="var(--ink)">main;get;hash 111</text>',
    f'<text x="234" y="114" font-family="{CODE}" font-size="8.2" fill="var(--ink)">main;get;memcmp 25</text>',
    f'<text x="234" y="139" font-family="{CODE}" font-size="8.0" fill="var(--muted)">Sort frames alphabetically,</text>',
    f'<text x="234" y="151" font-family="{CODE}" font-size="8.0" fill="var(--muted)">merge identical prefixes</text>',

    '<path d="M408 92 H428" fill="none" stroke="var(--warm-border)" stroke-width="1.8" marker-end="url(#fg30)"/>',

    # Step 3: Flame graph anatomy
    '<rect x="432" y="8" width="194" height="168" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(529, 28, "3. Flame Graph", 10.2, "ink", 700),
    # Mini flame graph rectangles (bottom = root, top = leaf)
    '<rect x="444" y="140" width="170" height="24" rx="2" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.4"/>',
    cline(529, 155, "main (100% inclusive)", 8.5, "ink", 700),
    '<rect x="444" y="112" width="170" height="24" rx="2" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.4"/>',
    cline(529, 127, "KvEngine::get_into", 8.5, "ink", 700),
    '<rect x="444" y="84" width="102" height="24" rx="2" fill="var(--box-bg)" stroke="var(--svg-red)" stroke-width="1.6"/>',
    cline(495, 99, "pread (58%)", 8.3, "ink", 700),
    '<rect x="548" y="84" width="48" height="24" rx="2" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    cline(572, 99, "crc32", 8.0, "ink", 700),
    '<rect x="598" y="84" width="16" height="24" rx="2" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(446, 58, "Wide flat plateau = SELF CPU!", 8.6, "ink", 700),
    '<path d="M495 63 V80" fill="none" stroke="var(--svg-red)" stroke-width="1.6" marker-end="url(#fg30)"/>',

    # Bottom rules bar
    '<rect x="2" y="186" width="624" height="160" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 206, "Four rules for reading every flame graph correctly (Brendan Gregg, ACM Queue 2016):", 10.0, "ink", 700),
    word2(14, 216, 294, 58, "X-axis is NOT wall-clock time!", "Frames are sorted alphabetically to merge", "identical call paths — width = % of samples.", "acc"),
    word2(320, 216, 294, 58, "Y-axis is stack depth (caller -&gt; callee)", "Bottom = entry point (main); top = active leaf.", "Height alone is harmless; WIDE tops are hot!", "blue"),
    word2(14, 280, 294, 58, "Box width = inclusive · Plateau = self", "A wide box covered by callees just delegates.", "Look for wide UNCOVERED plateaus at the top!", "green"),
    word2(320, 280, 294, 58, "Never profile unoptimized dev builds", "Use [profile.profiling] inherits = release", "+ debug = line-tables-only + frame pointers.", "warm"),
]) + "</svg>"


# Figure 30.5: REAL Project B before vs after flame graph from ch30_flame_samples.csv (30.2)
def _ch30_kvstore_flame_figure() -> str:
    rows = _read_csv("ch30_flame_samples.csv")
    before = [r for r in rows if r["profile"] == "kvstore_before"]
    after = [r for r in rows if r["profile"] == "kvstore_after"]

    def draw_flame_strip(items, y_top, total_w, x0, palette):
        parts = []
        x = x0
        for idx, r in enumerate(items):
            pct = float(r["pct"])
            w = max(8.0, (pct / 100.0) * total_w)
            if idx == len(items) - 1:
                w = max(8.0, (x0 + total_w) - x)
            fill, stroke = palette[idx % len(palette)]
            parts.append(f'<rect x="{x:.1f}" y="{y_top}" width="{w - 2.0:.1f}" height="28" rx="3" fill="{fill}" stroke="{stroke}" stroke-width="1.6"/>')
            lbl = r["label"].split(" ")[0]
            if w >= 88:
                parts.append(cline(x + w / 2.0, y_top + 17, f"{lbl} ({pct:.1f}%)", 8.5, "ink", 700))
            elif w >= 42:
                parts.append(cline(x + w / 2.0, y_top + 17, f"{pct:.0f}%", 8.2, "ink", 700))
            x += w
        return "".join(parts)

    x0 = 14
    w_tot = 600.0
    p_before = [
        ("var(--box-bg)", "var(--svg-red)"),
        ("var(--warm-bg)", "var(--warm-border)"),
        ("var(--blue-bg)", "var(--blue-border)"),
        ("var(--green-bg)", "var(--green-border)"),
        ("var(--grey-bg)", "var(--grey-border)"),
        ("var(--grey-bg)", "var(--grey-border)"),
    ]
    p_after = [
        ("var(--blue-bg)", "var(--blue-border)"),
        ("var(--box-bg)", "var(--green-border)"),
        ("var(--warm-bg)", "var(--warm-border)"),
        ("var(--acc-bg)", "var(--svg-acc)"),
        ("var(--grey-bg)", "var(--grey-border)"),
    ]

    return """<h1>Real Project B CPU flame graphs (macOS /usr/bin/sample, 1 ms): before vs. after Ch 29</h1>
<svg viewBox="0 0 628 336" width="628" height="336">""" + "".join([
        # Panel 1: BEFORE (ch18_naive_get/96)
        '<rect x="2" y="8" width="624" height="148" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
        line_of(14, 28, "BEFORE — ch18_naive_get/96 (13.61 us/read · 1,457 samples): 98.0% kernel syscalls!", 9.9, "ink", 700),
        # Top leaves (y=40)
        draw_flame_strip(before, 40, w_tot, x0, p_before),
        # Middle caller (y=70)
        f'<rect x="{x0}" y="70" width="{w_tot - 1.5:.1f}" height="24" rx="2" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.1"/>',
        cline(x0 + w_tot / 2, 85, "kvstore_reads::naive_get (99.4% inclusive · File::open + seek + 2x read + close)", 8.6, "ink", 650),
        # Root (y=96)
        f'<rect x="{x0}" y="96" width="{w_tot - 1.5:.1f}" height="22" rx="2" fill="var(--box-bg)" stroke="var(--box-border)" stroke-width="1.0"/>',
        cline(x0 + w_tot / 2, 110, "main -> criterion::Bencher::iter (100%)", 8.4, "muted", 600),
        line_of(14, 140, "Diagnosis: __open (70.3%) + close (20.9%) + read (4.8%) + lseek (2.0%) leave only 1.0% for actual CRC32!", 8.9, "ink", 650),

        # Panel 2: AFTER (ch29_get_into/96)
        '<rect x="2" y="168" width="624" height="160" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
        line_of(14, 188, "AFTER — ch29_get_into/96 (488 ns/read · 27.9x faster · 1,548 samples): 0% open/close/malloc!", 9.9, "ink", 700),
        # Top leaves (y=200)
        draw_flame_strip(after, 200, w_tot, x0, p_after),
        # Middle caller (y=230)
        f'<rect x="{x0}" y="230" width="{w_tot - 1.5:.1f}" height="24" rx="2" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.1"/>',
        cline(x0 + w_tot / 2, 245, "kvstore::KvEngine::get_into (98.1% inclusive · persistent pread + 512 B stack buf + CRC32)", 8.6, "ink", 650),
        # Root (y=256)
        f'<rect x="{x0}" y="256" width="{w_tot - 1.5:.1f}" height="22" rx="2" fill="var(--box-bg)" stroke="var(--box-border)" stroke-width="1.0"/>',
        cline(x0 + w_tot / 2, 270, "main -> criterion::Bencher::iter (100%)", 8.4, "muted", 600),
        line_of(14, 298, "Next bottleneck exposed: pread (57.5%) &amp; pure-Rust table CRC32 (28.5%) — SipHash is 7.2%, memcmp/copy 4.9%.", 8.9, "ink", 650),
        line_of(14, 314, "Captured on Apple M4 Pro · macOS 27.2.1 · Rust 1.100.0 · CARGO_PROFILE_BENCH_DEBUG=1 · ch30_flame_samples.csv.", 8.4, "muted"),
    ]) + "</svg>"


D["e305a8cd-54de"] = _ch30_kvstore_flame_figure()


# Figure 30.6: Memory profiling architecture & three heap signatures (30.3)
D["f306b9de-65ef"] = """<h1>Heap profiling via a tracking #[global_allocator] (or dhat::Alloc) and three signatures</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + marker("mp30") + "".join([
    # Top flow: allocator interposition
    '<rect x="2" y="8" width="624" height="96" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 28, "1. Intercepting every heap call in Rust (TrackingAllocator in tests/ch30_alloc_profile.rs or dhat::Alloc)", 10.0, "ink", 700),
    word(14, 38, 174, 54, "Vec / String / Box / BTree", "alloc / dealloc / realloc", "box"),
    '<path d="M188 65 H214" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#mp30)"/>',
    word2(218, 38, 198, 54, "#[global_allocator] Wrapper", "Atomic counters: calls, total B,", "live B, peak live B (+ stack in dhat)", "acc"),
    '<path d="M416 65 H442" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#mp30)"/>',
    word(446, 38, 168, 54, "std::alloc::System", "Forwards to OS malloc/free", "green"),

    # Bottom: 3 heap-profile signatures
    '<rect x="2" y="116" width="200" height="194" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(102, 136, "A. Zero Churn (Ideal)", 10.0, "ink", 700),
    '<line x1="20" y1="212" x2="184" y2="212" stroke="var(--ink)" stroke-width="1.2"/>',
    '<line x1="20" y1="212" x2="20" y2="150" stroke="var(--ink)" stroke-width="1.2"/>',
    '<line x1="22" y1="204" x2="180" y2="204" stroke="var(--green-border)" stroke-width="2.6"/>',
    line_of(24, 168, "Total allocs = 0", 8.6, "ink", 650),
    line_of(24, 182, "Live bytes = flat", 8.6, "muted"),
    word3(14, 224, 176, 74, "Example: get_into()", "0 heap calls / 0 B churn", "Reused scratch Vec +", "512 B stack fast path", "box"),

    '<rect x="214" y="116" width="200" height="194" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(314, 136, "B. High Short-Lived Churn", 10.0, "ink", 700),
    '<line x1="232" y1="212" x2="396" y2="212" stroke="var(--ink)" stroke-width="1.2"/>',
    '<line x1="232" y1="212" x2="232" y2="150" stroke="var(--ink)" stroke-width="1.2"/>',
    '<polyline points="234,205 248,186 260,205 274,186 286,205 300,186 312,205 326,186 338,205 352,186 364,205 380,186 392,205" fill="none" stroke="var(--warm-border)" stroke-width="2.2"/>',
    line_of(236, 165, "RSS looks flat, but", 8.4, "ink", 650),
    line_of(236, 177, "total allocs = HUGE!", 8.4, "ink", 650),
    word3(226, 224, 176, 74, "Example: naive_get / csv", "Per-row String / BTree", "Fix: hoist clear() buf,", "Cow, stack buf, SoA", "box"),

    '<rect x="426" y="116" width="200" height="194" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    cline(526, 136, "C. Retained Growth / Leak", 10.0, "ink", 700),
    '<line x1="444" y1="212" x2="608" y2="212" stroke="var(--ink)" stroke-width="1.2"/>',
    '<line x1="444" y1="212" x2="444" y2="150" stroke="var(--ink)" stroke-width="1.2"/>',
    '<polyline points="446,206 480,194 514,182 548,169 582,158 604,152" fill="none" stroke="var(--svg-red)" stroke-width="2.5"/>',
    line_of(450, 168, "Live bytes rise", 8.5, "ink", 650),
    line_of(450, 180, "monotonically!", 8.5, "ink", 650),
    word3(438, 224, 176, 74, "Example: unbounded map", "OOM kill in production", "Fix: LRU/ring cap,", "Weak, explicit eviction", "box"),
]) + "</svg>"


# Figure 30.7: Measured allocation counts from tests/ch30_alloc_profile.rs (30.3)
D["0307caef-7600"] = """<h1>Exact allocation counts verified by TrackingAllocator (tests/ch30_alloc_profile.rs)</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + "".join([
    '<rect x="2" y="8" width="624" height="136" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 28, "1. Project B (kvstore) — 200 point reads of 96-byte values (exact #[global_allocator] count)", 10.0, "ink", 700),

    line_of(14, 58, "Ch 18 naive_get", 9.2, "ink", 600),
    '<rect x="172" y="45" width="300" height="18" rx="3" fill="var(--svg-red)"/>',
    line_of(480, 58, ">= 400 allocs (2+/read)", 9.0, "ink", 650),

    line_of(14, 88, "Ch 29 KvEngine::get", 9.2, "ink", 600),
    '<rect x="172" y="75" width="150" height="18" rx="3" fill="var(--blue-border)"/>',
    line_of(330, 88, "200 allocs (1/read · 19,200 B)", 9.0, "ink", 650),

    line_of(14, 118, "Ch 29 KvEngine::get_into", 9.2, "ink", 600),
    '<rect x="172" y="105" width="6" height="18" rx="2" fill="var(--green-border)"/>',
    line_of(186, 118, "0 allocs (0 bytes allocated · verified by assert_eq!(alloc_calls, 0)!)", 9.0, "ink", 700),

    '<rect x="2" y="156" width="624" height="122" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.4"/>',
    line_of(14, 176, "2. Chapter 29 formatting (500 lines) &amp; Project D columnar scan (1,000 rows)", 10.0, "ink", 700),

    line_of(14, 206, "format_lines_naive", 9.2, "ink", 600),
    '<rect x="172" y="193" width="300" height="17" rx="3" fill="var(--warm-border)"/>',
    line_of(480, 206, ">= 500 allocs", 9.0, "ink", 650),

    line_of(14, 232, "format_lines_reused", 9.2, "ink", 600),
    '<rect x="172" y="219" width="8" height="17" rx="2" fill="var(--green-border)"/>',
    line_of(188, 232, "1 alloc (hoisted String::with_capacity(32) + clear())", 9.0, "ink", 650),

    line_of(14, 258, "ColumnarBatch hot scan", 9.2, "ink", 600),
    '<rect x="172" y="245" width="6" height="17" rx="2" fill="var(--green-border)"/>',
    line_of(186, 258, "0 allocs (pure contiguous slice zip — regression-tested in CI!)", 9.0, "ink", 700),
]) + "</svg>"


# Figure 30.8: Top-Down Microarchitecture Analysis (Yasin ISPASS 2014) (30.4)
D["1308dbf0-8711"] = """<h1>Top-Down Microarchitecture Analysis (TMAM): classifying every CPU pipeline slot</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + marker("tm30") + "".join([
    # Root box
    word(176, 8, 276, 40, "100% CPU Pipeline Execution Slots", "Issued each clock cycle on out-of-order core", "blue"),
    # 4 branches
    '<path d="M230 48 V64 H78 V78" fill="none" stroke="var(--blue-border)" stroke-width="1.5" marker-end="url(#tm30)"/>',
    '<path d="M286 48 V64 H235 V78" fill="none" stroke="var(--blue-border)" stroke-width="1.5" marker-end="url(#tm30)"/>',
    '<path d="M342 48 V64 H392 V78" fill="none" stroke="var(--blue-border)" stroke-width="1.5" marker-end="url(#tm30)"/>',
    '<path d="M398 48 V64 H548 V78" fill="none" stroke="var(--blue-border)" stroke-width="1.5" marker-end="url(#tm30)"/>',

    # Level 1 four categories
    word3(4, 82, 148, 86, "1. Retiring", "Useful work done!", "Goal: maximize %", "(SIMD lifts ops/slot)", "green"),
    word3(161, 82, 148, 86, "2. Bad Speculation", "Branch mispredicts", "&amp; pipeline flushes", "Fix: select_unpred", "acc"),
    word3(318, 82, 148, 86, "3. Frontend Bound", "Fetch/decode stalls", "L1i / iTLB misses", "Fix: #[cold], PGO", "warm"),
    word3(475, 82, 149, 86, "4. Backend Bound", "Execution / memory", "stalls (most common!)", "Drill down below:", "blue"),

    # Level 2 drill-down under Backend Bound
    '<path d="M518 168 V186 H430 V198" fill="none" stroke="var(--blue-border)" stroke-width="1.5" marker-end="url(#tm30)"/>',
    '<path d="M580 168 V186 H564 V198" fill="none" stroke="var(--blue-border)" stroke-width="1.5" marker-end="url(#tm30)"/>',
    word2(342, 202, 152, 62, "Memory Bound", "L1/L2/L3/DRAM stalls", "Fix: SoA, batch, prefetch", "acc"),
    word2(502, 202, 122, 62, "Core Bound", "ALU/FPU port full", "Fix: unroll, SIMD", "warm"),

    # Left bottom: PMU tools card
    '<rect x="4" y="182" width="324" height="128" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(16, 202, "Inspecting PMU counters in practice:", 9.8, "ink", 700),
    f'<text x="16" y="222" font-family="{CODE}" font-size="8.7" fill="var(--ink)">Linux:  perf stat -d -- ./target/release/app</text>',
    f'<text x="16" y="239" font-family="{CODE}" font-size="8.7" fill="var(--ink)">Linux:  perf stat --topdown -a -- ./app</text>',
    f'<text x="16" y="256" font-family="{CODE}" font-size="8.7" fill="var(--ink)">macOS:  xctrace record --template "CPU Counters"</text>',
    line_of(16, 278, "Key signals: IPC &lt; 1.0 = stalled; branch-misses &gt; 2%", 8.6, "ink", 650),
    line_of(16, 294, "= Bad Speculation; LLC misses &gt; 5% = Memory Bound.", 8.6, "muted"),

    # Footer note under Level 2
    '<rect x="342" y="274" width="282" height="36" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.2"/>',
    cline(483, 296, "Yasin (ISPASS 2014) · avoids guessing raw PMU events", 8.8, "ink", 650),
]) + "</svg>"


# Figure 30.9: The Roofline Model (Williams, Waterman & Patterson 2009) (30.4)
D["2309ec01-9822"] = """<h1>The Roofline Model: telling memory-bandwidth limits from compute limits</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + marker("rf30") + "".join([
    '<rect x="2" y="8" width="624" height="296" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(16, 28, "Attainable throughput vs. Operational Intensity (ops / byte of memory transferred; log-log)", 9.9, "ink", 700),

    # Axes
    '<line x1="68" y1="244" x2="600" y2="244" stroke="var(--ink)" stroke-width="1.5"/>',
    '<line x1="68" y1="244" x2="68" y2="48" stroke="var(--ink)" stroke-width="1.5"/>',
    cline(334, 266, "Operational Intensity (FLOPs or ops / byte transferred from DRAM)  -->", 9.0, "ink", 650),
    line_of(10, 128, "Perf", 8.8, "ink", 650),
    line_of(10, 141, "(Gops", 8.4, "muted"),
    line_of(10, 153, "/sec)", 8.4, "muted"),

    # Shaded regions
    '<polygon points="68,244 68,220 330,78 330,244" fill="var(--acc-bg)" opacity="0.55"/>',
    '<polygon points="330,244 330,78 594,78 594,244" fill="var(--blue-bg)" opacity="0.55"/>',

    # Ridge vertical dashed line
    '<line x1="330" y1="78" x2="330" y2="244" stroke="var(--muted)" stroke-width="1.3" stroke-dasharray="4 3"/>',
    cline(330, 66, "Ridge Point (Peak Compute / Peak BW)", 8.8, "ink", 700),

    # Roofline ceiling: slanted memory bandwidth + flat compute ceiling
    '<polyline points="68,220 330,78 594,78" fill="none" stroke="var(--svg-acc)" stroke-width="3.0"/>',
    # Lower scalar ceiling
    '<line x1="210" y1="143" x2="594" y2="143" stroke="var(--warm-border)" stroke-width="1.6" stroke-dasharray="5 3"/>',
    line_of(434, 136, "Scalar (no SIMD) ceiling", 8.5, "muted", 600),
    line_of(428, 70, "Peak SIMD Compute Roof", 9.0, "ink", 700),
    line_of(78, 126, "DRAM Bandwidth Roof", 9.0, "ink", 700),

    # Kernel dots
    # 1. AoS scan (low intensity, memory-bound)
    '<circle cx="122" cy="212" r="5.5" fill="var(--svg-red)"/>',
    line_of(132, 224, "AoS MetricRow (0.016 ops/B)", 8.5, "ink", 700),

    # Arrow AoS -> SoA
    '<path d="M130 206 Q175 180 218 156" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#rf30)"/>',
    '<circle cx="226" cy="150" r="5.5" fill="var(--green-border)"/>',
    line_of(236, 166, "SoA ColumnarBatch", 8.5, "ink", 700),
    line_of(236, 178, "(10.7x higher intensity!)", 8.2, "muted"),

    # 3. Dense SIMD kernel (compute-bound)
    '<circle cx="468" cy="100" r="5.5" fill="var(--blue-border)"/>',
    line_of(478, 102, "Dense SIMD / crypto", 8.5, "ink", 700),
    line_of(478, 114, "(Compute-bound)", 8.2, "muted"),

    # Region titles
    cline(196, 236, "MEMORY-BOUND (optimize layout &amp; cache)", 8.7, "ink", 700),
    cline(462, 236, "COMPUTE-BOUND (optimize SIMD &amp; ILP)", 8.7, "ink", 700),
    line_of(16, 290, "Rule: moving right (cutting wasted bytes via SoA) multiplies speed on the slanted roof; SIMD raises the flat roof.", 8.8, "ink", 650),
]) + "</svg>"


# Figure 30.10: Real rustc 1.100.0 AArch64 assembly audit side by side (30.5)
D["330afd12-a933"] = """<h1>Reading real rustc 1.100.0 AArch64 assembly: bounds checks, branches, and SIMD</h1>
<svg viewBox="0 0 628 326" width="628" height="326">""" + "".join([
    # Top row: Bounds check vs Auto-vectorized iterator
    '<rect x="2" y="8" width="306" height="150" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    line_of(12, 26, "1a. sum_gathered_indexed (panic kept!)", 9.6, "ink", 700),
    '<rect x="10" y="34" width="290" height="114" rx="4" fill="var(--box-bg)" stroke="var(--box-border)" stroke-width="1.0"/>',
    f'<text x="16" y="50" font-family="{CODE}" font-size="8.2" fill="var(--ink)">LBB5_2:</text>',
    f'<text x="24" y="64" font-family="{CODE}" font-size="8.2" fill="var(--ink)">ldr   x9, [x2], #8</text>',
    f'<text x="24" y="78" font-family="{CODE}" font-size="8.2" fill="var(--svg-red)" font-weight="700">cmp   x9, x1         ; bounds check!</text>',
    f'<text x="24" y="92" font-family="{CODE}" font-size="8.2" fill="var(--svg-red)" font-weight="700">b.hs  LBB5_6         ; -&gt; panic_bounds</text>',
    f'<text x="24" y="106" font-family="{CODE}" font-size="8.2" fill="var(--ink)">ldr   w9, [x8, x9, lsl #2]</text>',
    f'<text x="24" y="120" font-family="{CODE}" font-size="8.2" fill="var(--ink)">add   x0, x0, x9</text>',
    f'<text x="24" y="136" font-family="{CODE}" font-size="8.0" fill="var(--muted)">LBB5_6: bl panic_bounds_check</text>',

    '<rect x="320" y="8" width="306" height="150" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(330, 26, "1b. sum_slice_iter (BCE + 4-pipe NEON!)", 9.6, "ink", 700),
    '<rect x="328" y="34" width="290" height="114" rx="4" fill="var(--box-bg)" stroke="var(--box-border)" stroke-width="1.0"/>',
    f'<text x="334" y="50" font-family="{CODE}" font-size="8.2" fill="var(--ink)">LBB2_7:              ; 16 u32 / iter!</text>',
    f'<text x="342" y="64" font-family="{CODE}" font-size="8.2" fill="var(--green-border)" font-weight="700">ldp   q16, q17, [x8, #-32]</text>',
    f'<text x="342" y="78" font-family="{CODE}" font-size="8.2" fill="var(--green-border)" font-weight="700">uaddw2.2d v2, v2, v16</text>',
    f'<text x="342" y="92" font-family="{CODE}" font-size="8.2" fill="var(--green-border)" font-weight="700">uaddw.2d  v1, v1, v16</text>',
    f'<text x="342" y="106" font-family="{CODE}" font-size="8.2" fill="var(--ink)">ldp   q16, q18, [x8], #64</text>',
    f'<text x="342" y="120" font-family="{CODE}" font-size="8.2" fill="var(--ink)">subs  x11, x11, #16 ; b.ne LBB2_7</text>',
    f'<text x="342" y="136" font-family="{CODE}" font-size="8.0" fill="var(--muted)">0 stack spills · 0 bounds checks!</text>',

    # Bottom row: Branchy jump vs Branchless SIMD/csel
    '<rect x="2" y="168" width="306" height="150" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(12, 186, "2a. count_and_sum_branchy (jump = flush!)", 9.6, "ink", 700),
    '<rect x="10" y="194" width="290" height="114" rx="4" fill="var(--box-bg)" stroke="var(--box-border)" stroke-width="1.0"/>',
    f'<text x="16" y="210" font-family="{CODE}" font-size="8.2" fill="var(--ink)">LBB3_3:              ; 1 elem / iter</text>',
    f'<text x="24" y="224" font-family="{CODE}" font-size="8.2" fill="var(--ink)">ldr    w11, [x8], #4</text>',
    f'<text x="24" y="238" font-family="{CODE}" font-size="8.2" fill="var(--svg-red)" font-weight="700">cmp    w11, w2</text>',
    f'<text x="24" y="252" font-family="{CODE}" font-size="8.2" fill="var(--svg-red)" font-weight="700">b.lo   LBB3_2        ; 50% mispredict!</text>',
    f'<text x="24" y="266" font-family="{CODE}" font-size="8.2" fill="var(--ink)">umaddl x11, w11, w11, x1</text>',
    f'<text x="24" y="280" font-family="{CODE}" font-size="8.2" fill="var(--ink)">add    x12, x0, #1</text>',
    f'<text x="24" y="296" font-family="{CODE}" font-size="8.0" fill="var(--muted)">x86-64 equivalent: cmp + jb jump</text>',

    '<rect x="320" y="168" width="306" height="150" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(330, 186, "2b. select_unpredictable (branchless!)", 9.6, "ink", 700),
    '<rect x="328" y="194" width="290" height="114" rx="4" fill="var(--box-bg)" stroke="var(--box-border)" stroke-width="1.0"/>',
    f'<text x="334" y="210" font-family="{CODE}" font-size="8.2" fill="var(--ink)">LBB5_14 (tail) / LBB5_7 (NEON):</text>',
    f'<text x="342" y="224" font-family="{CODE}" font-size="8.2" fill="var(--blue-border)" font-weight="700">cmhi.4s  v19, v0, v17 ; vector mask</text>',
    f'<text x="342" y="238" font-family="{CODE}" font-size="8.2" fill="var(--blue-border)" font-weight="700">umull.2d v17, v17, v17</text>',
    f'<text x="342" y="252" font-family="{CODE}" font-size="8.2" fill="var(--blue-border)" font-weight="700">bic.16b  v17, v17, v19 ; zero masked</text>',
    f'<text x="342" y="266" font-family="{CODE}" font-size="8.2" fill="var(--green-border)" font-weight="700">csel     x11, xzr, x12, lo (tail)</text>',
    f'<text x="342" y="280" font-family="{CODE}" font-size="8.2" fill="var(--ink)">0 data-dependent branches!</text>',
    f'<text x="342" y="296" font-family="{CODE}" font-size="8.0" fill="var(--muted)">x86-64 equivalent: cmovae / vpandn</text>',
]) + "</svg>"


# Figure 30.11: Real Microbenchmarking Pitfalls chart from ch30_criterion_pitfalls.csv (30.6)
def _ch30_pitfalls_figure() -> str:
    rows = _read_csv("ch30_criterion_pitfalls.csv")
    dce_bad = float(rows[0]["mid_ns"])
    dce_ok = float(rows[1]["mid_ns"])
    sort_bad = float(rows[2]["mid_ns"]) / 1000.0
    sort_clone = float(rows[3]["mid_ns"]) / 1000.0
    sort_ok = float(rows[4]["mid_ns"]) / 1000.0

    return """<h1>How silent microbenchmark pitfalls lie by 20x to 65x (Criterion 0.8.2, ch30_pitfalls.rs)</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + "".join([
        # Panel 1: DCE / Constant Folding
        '<rect x="2" y="8" width="624" height="120" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
        line_of(14, 28, "Pitfall 1: Missing std::hint::black_box — LLVM folds checksum_mix(42) to nothing!", 9.9, "ink", 700),

        line_of(14, 58, "Unboxed (constant-folded)", 9.1, "ink", 600),
        f'<rect x="192" y="45" width="{max(6.0, (dce_bad / 16.0) * 280):.1f}" height="18" rx="2" fill="var(--svg-red)"/>',
        line_of(192 + max(6.0, (dce_bad / 16.0) * 280) + 8, 58, f"{dce_bad * 1000:.0f} ps (0.23 ns — 65.2x PHANTOM speedup!)", 9.0, "ink", 700),

        line_of(14, 88, "black_box(in) + black_box(out)", 9.1, "ink", 600),
        f'<rect x="192" y="75" width="{(dce_ok / 16.0) * 280:.1f}" height="18" rx="3" fill="var(--green-border)"/>',
        line_of(192 + (dce_ok / 16.0) * 280 + 8, 88, f"{dce_ok:.2f} ns (real 64-round work)", 9.0, "ink", 650),

        line_of(14, 114, "Red flag: any sub-nanosecond (~200-300 ps) benchmark result almost certainly measured an empty loop.", 8.8, "ink", 650),

        # Panel 2: Mutating state across iterations
        '<rect x="2" y="140" width="624" height="162" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
        line_of(14, 160, "Pitfall 2: Reusing a mutated Vec (sorting 4,096 u64s) vs. Criterion iter_batched", 9.9, "ink", 700),

        line_of(14, 190, "Re-sorting sorted Vec!", 9.1, "ink", 600),
        f'<rect x="192" y="177" width="{max(12.0, (sort_bad / 22.0) * 280):.1f}" height="18" rx="3" fill="var(--svg-red)"/>',
        line_of(192 + max(12.0, (sort_bad / 22.0) * 280) + 8, 190, f"{sort_bad:.3f} us (20.9x FAKE speedup!)", 9.0, "ink", 700),

        line_of(14, 218, "Clone inside b.iter()", 9.1, "ink", 600),
        f'<rect x="192" y="205" width="{(sort_clone / 22.0) * 240:.1f}" height="18" rx="3" fill="var(--warm-border)"/>',
        line_of(192 + (sort_clone / 22.0) * 240 + 8, 218, f"{sort_clone:.2f} us (pollutes with alloc/copy)", 9.0, "ink", 650),

        line_of(14, 246, "Correct iter_batched", 9.1, "ink", 600),
        f'<rect x="192" y="233" width="{(sort_ok / 22.0) * 240:.1f}" height="18" rx="3" fill="var(--green-border)"/>',
        line_of(192 + (sort_ok / 22.0) * 240 + 8, 246, f"{sort_ok:.2f} us (fresh unsorted Vec each iter)", 9.0, "ink", 650),

        line_of(14, 276, "Use Criterion's iter_batched / iter_batched_ref so setup runs outside timing and every iteration sees fresh input.", 8.8, "ink", 650),
        line_of(14, 292, "Criterion 0.8.2 · Apple M4 Pro · macOS 27.2.1 · Rust 1.100.0 · ch30_criterion_pitfalls.csv.", 8.3, "muted"),
    ]) + "</svg>"


D["430b0e23-ba44"] = _ch30_pitfalls_figure()


# Figure 30.12: Project B real Criterion 0.8.2 benchmark suite chart (30.7)
def _ch30_project_b_criterion_figure() -> str:
    rows = _read_csv("ch30_criterion_kvstore.csv")
    by_key = {(r["variant"], int(r["payload_bytes"])): r for r in rows}

    n64 = float(by_key[("ch18_naive_get", 64)]["mid_ns"]) / 1000.0
    g64 = float(by_key[("ch29_get_into", 64)]["mid_ns"]) / 1000.0
    n96 = float(by_key[("ch18_naive_get", 96)]["mid_ns"]) / 1000.0
    g96 = float(by_key[("ch29_get_into", 96)]["mid_ns"]) / 1000.0
    n1k = float(by_key[("ch18_naive_get", 1024)]["mid_ns"]) / 1000.0
    g1k = float(by_key[("ch29_get_into", 1024)]["mid_ns"]) / 1000.0

    enc_heap = float(by_key[("encode_record_heap", 146)]["mid_ns"])
    enc_stk = float(by_key[("encode_record_into_stack", 146)]["mid_ns"])
    dec_crc = float(by_key[("decode_record_crc32", 146)]["mid_ns"])

    return """<h1>Project B (kvstore_reads) Criterion 0.8.2 suite: latency across payload sizes &amp; codec</h1>
<svg viewBox="0 0 628 336" width="628" height="336">""" + "".join([
        # Panel 1: Point reads across 64 B, 96 B, 1024 B (scale max = 17 us)
        '<rect x="2" y="8" width="624" height="194" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
        line_of(14, 28, "1. Point reads (us/read, lower is faster): 64 B &amp; 96 B hit 512 B stack buf; 1,024 B spills + CRC32", 9.7, "ink", 700),

        line_of(14, 54, "64 B naive -> get_into", 9.0, "ink", 600),
        f'<rect x="172" y="42" width="{(n64 / 17.0) * 300:.1f}" height="11" rx="2" fill="var(--svg-red)"/>',
        line_of(172 + (n64 / 17.0) * 300 + 8, 51, f"{n64:.2f} us", 8.5, "ink", 600),
        f'<rect x="172" y="55" width="{max(8.0, (g64 / 17.0) * 300):.1f}" height="11" rx="2" fill="var(--green-border)"/>',
        line_of(172 + max(8.0, (g64 / 17.0) * 300) + 8, 64, f"{g64 * 1000:.0f} ns ({n64 / g64:.1f}x faster! · 142 MiB/s)", 8.6, "ink", 700),

        line_of(14, 96, "96 B naive -> get_into", 9.0, "ink", 600),
        f'<rect x="172" y="84" width="{(n96 / 17.0) * 300:.1f}" height="11" rx="2" fill="var(--svg-red)"/>',
        line_of(172 + (n96 / 17.0) * 300 + 8, 93, f"{n96:.2f} us", 8.5, "ink", 600),
        f'<rect x="172" y="97" width="{max(9.0, (g96 / 17.0) * 300):.1f}" height="11" rx="2" fill="var(--green-border)"/>',
        line_of(172 + max(9.0, (g96 / 17.0) * 300) + 8, 106, f"{g96 * 1000:.0f} ns ({n96 / g96:.1f}x faster! · 187 MiB/s)", 8.6, "ink", 700),

        line_of(14, 138, "1,024 B naive -> get_into", 9.0, "ink", 600),
        f'<rect x="172" y="126" width="{(n1k / 17.0) * 300:.1f}" height="11" rx="2" fill="var(--svg-red)"/>',
        line_of(172 + (n1k / 17.0) * 300 + 8, 135, f"{n1k:.2f} us", 8.5, "ink", 600),
        f'<rect x="172" y="139" width="{(g1k / 17.0) * 300:.1f}" height="11" rx="2" fill="var(--blue-border)"/>',
        line_of(172 + (g1k / 17.0) * 300 + 8, 148, f"{g1k:.2f} us ({n1k / g1k:.1f}x faster · 455 MiB/s)", 8.6, "ink", 700),

        line_of(14, 182, "Parameterizing by size (BenchmarkId) reveals the 512 B stack spill + pure-Rust CRC32 ceiling at 1,024 B!", 8.8, "ink", 650),

        # Panel 2: Record codec (146 B record, scale max = 250 ns)
        '<rect x="2" y="212" width="624" height="116" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.4"/>',
        line_of(14, 232, "2. Record codec microbenchmarks (146 B record, ns/op; lower is faster)", 9.8, "ink", 700),

        line_of(14, 256, "encode_record (heap)", 9.0, "ink", 600),
        f'<rect x="172" y="244" width="{(enc_heap / 250.0) * 280:.1f}" height="15" rx="3" fill="var(--warm-border)"/>',
        line_of(172 + (enc_heap / 250.0) * 280 + 8, 256, f"{enc_heap:.1f} ns (644 MiB/s)", 8.8, "ink", 650),

        line_of(14, 278, "encode_record_into (stack)", 9.0, "ink", 600),
        f'<rect x="172" y="266" width="{(enc_stk / 250.0) * 280:.1f}" height="15" rx="3" fill="var(--green-border)"/>',
        line_of(172 + (enc_stk / 250.0) * 280 + 8, 278, f"{enc_stk:.1f} ns (757 MiB/s · 0 allocs)", 8.8, "ink", 650),

        line_of(14, 300, "decode_record (CRC32)", 9.0, "ink", 600),
        f'<rect x="172" y="288" width="{(dec_crc / 250.0) * 280:.1f}" height="15" rx="3" fill="var(--blue-border)"/>',
        line_of(172 + (dec_crc / 250.0) * 280 + 8, 300, f"{dec_crc:.1f} ns (774 MiB/s · ~37% of get_into!)", 8.8, "ink", 650),
    ]) + "</svg>"


D["530c1f34-cb55"] = _ch30_project_b_criterion_figure()


# Figure 30.13: Project D Criterion cache-cliff scaling + real CSV flame graph (30.7)
def _ch30_project_d_suite_figure() -> str:
    etl_rows = _read_csv("ch30_criterion_etl.csv")
    flame_rows = [r for r in _read_csv("ch30_flame_samples.csv") if r["profile"] == "etl_csv"]
    by_k = {(r["variant"], int(r["rows"])): float(r["thrpt_gelem_s"]) for r in etl_rows}

    a10 = by_k[("aos_metric_row", 10000)]
    s10 = by_k[("soa_columnar_batch", 10000)]
    a100 = by_k[("aos_metric_row", 100000)]
    s100 = by_k[("soa_columnar_batch", 100000)]
    a500 = by_k[("aos_metric_row", 500000)]
    s500 = by_k[("soa_columnar_batch", 500000)]

    # Draw flame strip for etl_csv
    x0 = 14
    w_tot = 600.0
    palette = [
        ("var(--box-bg)", "var(--svg-red)"),
        ("var(--green-bg)", "var(--green-border)"),
        ("var(--warm-bg)", "var(--warm-border)"),
        ("var(--grey-bg)", "var(--grey-border)"),
    ]
    short_lbls = ["BTreeMap::insert + malloc", "CsvLines + memchr", "BTreeMap::drop", "other"]
    flame_svg = []
    x = x0
    for idx, r in enumerate(flame_rows):
        pct = float(r["pct"])
        w = (pct / 100.0) * w_tot
        if idx == len(flame_rows) - 1:
            w = (x0 + w_tot) - x
        fill, stroke = palette[idx]
        flame_svg.append(f'<rect x="{x:.1f}" y="226" width="{w - 2.0:.1f}" height="28" rx="3" fill="{fill}" stroke="{stroke}" stroke-width="1.6"/>')
        flame_svg.append(cline(x + w / 2.0, 243, f"{short_lbls[idx]} ({pct:.1f}%)", 8.3 if w > 110 else 7.8, "ink", 700))
        x += w

    return """<h1>Project D (etl_suite): Criterion cache-cliff proof &amp; real CSV flame graph</h1>
<svg viewBox="0 0 628 336" width="628" height="336">""" + "".join([
        # Panel 1: Throughput scaling across 10k, 100k, 500k rows (higher is better! max = 5.5 Gelem/s)
        '<rect x="2" y="8" width="624" height="178" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
        line_of(14, 28, "1. Throughput (Gelem/s, higher is better): AoS collapses at the cache cliff; SoA stays flat at 5.1 Gelem/s!", 9.5, "ink", 700),

        line_of(14, 54, "10k rows (1.3 MB AoS)", 8.9, "ink", 600),
        f'<rect x="172" y="42" width="{(a10 / 5.5) * 300:.1f}" height="11" rx="2" fill="var(--svg-red)"/>',
        line_of(172 + (a10 / 5.5) * 300 + 8, 51, f"AoS {a10:.2f} Gelem/s (fits L2)", 8.4, "ink", 600),
        f'<rect x="172" y="55" width="{(s10 / 5.5) * 300:.1f}" height="11" rx="2" fill="var(--green-border)"/>',
        line_of(172 + (s10 / 5.5) * 300 + 8, 64, f"SoA {s10:.2f} Gelem/s ({s10 / a10:.1f}x)", 8.5, "ink", 700),

        line_of(14, 96, "100k rows (12.8 MB AoS)", 8.9, "ink", 600),
        f'<rect x="172" y="84" width="{(a100 / 5.5) * 300:.1f}" height="11" rx="2" fill="var(--svg-red)"/>',
        line_of(172 + (a100 / 5.5) * 300 + 8, 93, f"AoS {a100:.2f} Gelem/s (spills L2)", 8.4, "ink", 600),
        f'<rect x="172" y="97" width="{(s100 / 5.5) * 300:.1f}" height="11" rx="2" fill="var(--green-border)"/>',
        line_of(172 + (s100 / 5.5) * 300 + 8, 106, f"SoA {s100:.2f} Gelem/s ({s100 / a100:.1f}x)", 8.5, "ink", 700),

        line_of(14, 138, "500k rows (64 MB AoS)", 8.9, "ink", 600),
        f'<rect x="172" y="126" width="{(a500 / 5.5) * 300:.1f}" height="11" rx="2" fill="var(--svg-red)"/>',
        line_of(172 + (a500 / 5.5) * 300 + 8, 135, f"AoS {a500:.2f} Gelem/s (DRAM wall!)", 8.4, "ink", 700),
        f'<rect x="172" y="139" width="{(s500 / 5.5) * 300:.1f}" height="11" rx="2" fill="var(--green-border)"/>',
        line_of(172 + (s500 / 5.5) * 300 + 8, 148, f"SoA {s500:.2f} Gelem/s ({s500 / a500:.1f}x!)", 8.5, "ink", 700),

        line_of(14, 174, "Pipeline batching (25k rows): 3.12 ms (1/send) -&gt; 2.85 ms (64/send, 1.10x). Why only 1.10x? Flame graph below:", 8.7, "ink", 650),

        # Panel 2: Real Project D CSV flame graph
        '<rect x="2" y="196" width="624" height="132" rx="5" fill="var(--acc-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
        line_of(14, 216, "2. Real Project D CSV flame graph (1,507 samples): 65.1% in BTreeMap insert + drop, only 22.2% CSV!", 9.6, "ink", 700),
        "".join(flame_svg),
        f'<rect x="{x0}" y="256" width="{w_tot - 1.5:.1f}" height="24" rx="2" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.0"/>',
        cline(x0 + w_tot / 2, 271, "etl::CsvLinesSource::next_record + Record::drop (871 us / 5,000 rows · 5.74 Melem/s)", 8.5, "ink", 650),
        line_of(14, 300, "Proof: profiling confirms row-oriented BTreeMap&lt;String, Value&gt; allocation dominates — justifying ColumnarBatch!", 8.8, "ink", 650),
        line_of(14, 316, "Criterion 0.8.2 + macOS /usr/bin/sample · Apple M4 Pro · Rust 1.100.0 · ch30_criterion_etl.csv.", 8.3, "muted"),
    ]) + "</svg>"


D["630d2045-dc66"] = _ch30_project_d_suite_figure()


# Figure 30.14: Chapter 30 Milestone Card (30.7)
D["730e3156-ed77"] = (
    "<h1>Chapter 30 milestone: Criterion suites, flame graphs, and allocation proofs</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Built in Chapter 30 (NEW!)</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">Verified Measurements &amp; Evidence</div></div>'
    + checks(
        box("Project B: benches/kvstore_reads.rs", "Criterion 0.8.2 across <b>64/96/1024 B</b> + codec (<b>encode_record_into</b>, <b>decode_record</b>)", "acc"),
        box("31.0x / 27.9x / 7.5x + Flame Graph", "<b>13.6 us → 488 ns</b> (96 B); <b>/usr/bin/sample</b> confirms 98% syscalls → 57.5% pread + 28.5% CRC32", "green"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("Project D: benches/etl_suite.rs", "Criterion 0.8.2 for <b>pipeline batching</b>, <b>AoS vs SoA</b> (10k/100k/500k), &amp; <b>CsvLinesSource</b>", "acc"),
        box("Cache Cliff (12.4x) + Flame Graph", "AoS drops <b>2.23 → 0.41 Gelem/s</b> while SoA holds <b>5.1 Gelem/s</b>; CSV profile shows 65% BTreeMap", "green"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("Ch 30 Labs (book-examples)", "6 modules + <b>ch30_alloc_profile</b> (GlobalAlloc) + <b>ch30_pitfalls</b> bench + real <b>--emit=asm</b>", "blue"),
        box("11 unit + 1 E0554 doc + 1 alloc test", "Proves <b>0 allocs</b> for <b>get_into</b> &amp; SoA, <b>65.2x</b> DCE &amp; <b>20.9x</b> sort pitfalls, real NEON/csel asm", "green"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="row" style="margin-top:10px">'
    + box("Chapter 30 Complete", "Every Ch 29 speedup is now backed by 95% CIs, flame graphs, alloc tests, &amp; asm · Next: Chapter 31 (Testing &amp; Fuzzing!)", "blue")
    + "</div>"
)


# ==============================================================================
# Chapter 31: Testing, Debugging and Reliability (14 figures)
# ==============================================================================

# Figure 31.1: Chapter 31 Concept Map (31.0)
D["a311c5ea-110b"] = "<h1>Chapter 31 at a glance: Testing, Debugging, and Reliability</h1>" + DOWN.join([
    band("Deterministic and generative tests (31.1 and 31.2)",
         box("Unit, integration &amp; doc tests", "Private #[cfg(test)], black-box tests/*.rs, trait fakes, compile_fail doctests", "blue"),
         box("Property-based testing", "proptest 1.12.0 strategies, ValueTree shrinking, stateful BTreeMap oracles", "blue")),
    band("Automated adversarial &amp; UB verification (31.3 and 31.4)",
         box("Coverage-guided fuzzing", "cargo-fuzz (libFuzzer) + sancov + Arbitrary + dictionaries; AFL++ &amp; Honggfuzz", "acc"),
         box("Miri UB interpreter", "Byte-level init &amp; provenance checks, Stacked Borrows vs Tree Borrows, FFI wall", "acc")),
    band("Native runtime instrumentation &amp; post-mortem diagnostics (31.5 and 31.6)",
         box("Sanitizers: ASan, TSan, MSan", "Shadow memory &amp; redzones (ASan), vector-clock races (TSan), uninit (MSan)", "warm"),
         box("Debugging &amp; core dumps", "dbg!, #[track_caller], rust-lldb + DWARF/.dSYM, ulimit -c, coredumpctl &amp; /cores", "warm")),
    band("Put it together across Projects B, C, and E (31.7)",
         box("Project B (kvstore)", "proptest crash-recovery &amp; WAL oracle + fuzz/ libFuzzer targets (208k exec/s) + Miri", "green"),
         box("Projects E &amp; C", "Project E archive verified with Miri + ASan (8/8); Project C diskmap TSan (23/23)", "green")),
])


# Figure 31.2: Rust's three test compilation targets & deterministic trait fakes (31.1)
D["b312d6fb-221c"] = """<h1>Rust's three test compilation boundaries and trait-based deterministic fakes</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + marker("t31") + "".join([
    # Row 1: Three compilation boundaries
    '<rect x="2" y="8" width="198" height="150" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(101, 28, "1. Unit Tests (#[cfg(test)])", 10.0, "ink", 700),
    word2(12, 38, 178, 52, "Compiled INSIDE crate", "Sees private functions,", "fields &amp; helper modules", "box"),
    word2(12, 96, 178, 52, "Zero release cost", "Stripped completely from", "cargo build --release", "green"),

    '<rect x="215" y="8" width="198" height="150" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(314, 28, "2. Integration (tests/*.rs)", 10.0, "ink", 700),
    word2(225, 38, 178, 52, "Separate external crate", "Public API only — catches", "missing pub / re-exports", "box"),
    word2(225, 96, 178, 52, "Each file = 1 binary", "Share helpers in", "tests/common/mod.rs", "warm"),

    '<rect x="428" y="8" width="198" height="150" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(527, 28, "3. Doc Tests (rustdoc)", 10.0, "ink", 700),
    word2(438, 38, 178, 52, "Docs that cannot rot", "Runs /// examples as", "external callers (merged)", "box"),
    word2(438, 96, 178, 52, "Negative API proofs", "compile_fail,E0277 proves", "misuse fails at compile time", "green"),

    # Row 2: Trait-based fake clock
    '<rect x="2" y="170" width="624" height="140" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4"/>',
    line_of(14, 190, "Replacing flaky wall-clock sleeps with a zero-overhead trait boundary (ch31/test_patterns.rs)", 10.1, "ink", 700),
    word2(14, 202, 184, 62, "Production caller", "RateLimiter&lt;SystemClock&gt;", "calls real Instant / OS clock", "box"),
    '<path d="M198 233 H226" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#t31)"/>',
    word2(230, 202, 168, 62, "trait Clock", "fn now_ms(&amp;self) -&gt; u64", "monomorphized: 0 vtable cost", "blue"),
    '<path d="M430 233 H402" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#t31)"/>',
    word2(434, 202, 180, 62, "Deterministic test", "RateLimiter&lt;FakeClock&gt;", "advance(31) in 0 ns, 0 flakes!", "green"),
    line_of(14, 286, "Rule: inject time, randomness, and I/O via traits — never sleep() in unit tests or depend on external clocks.", 8.9, "muted"),
]) + "</svg>"


# Figure 31.3: Proptest Strategy -> ValueTree -> simplify()/complicate() shrinking loop (31.2)
D["c313e7ac-332d"] = """<h1>proptest: ValueTree shrinking and model-based oracles</h1>
<svg viewBox="0 0 628 326" width="628" height="326">""" + marker("p31") + "".join([
    # Top panel: Shrinking trace on buggy_average(a, b) = a.wrapping_add(b) / 2
    '<rect x="2" y="8" width="624" height="162" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 28, "1. Illustrative ValueTree shrink of buggy_average(a, b): lower each coordinate until the test would pass", 9.8, "ink", 700),

    word2(14, 38, 126, 56, "Random failure", "(a = 200, b = 150)", "sum 350 wraps -&gt; 47!", "acc"),
    '<path d="M140 66 H166" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#p31)"/>',
    word2(170, 38, 134, 56, "simplify() a -&gt; 100", "(100, 150) = 250", "PASSES (too small!)", "green"),
    '<path d="M304 66 H330" fill="none" stroke="var(--warm-border)" stroke-width="1.6" marker-end="url(#p31)"/>',
    word2(334, 38, 136, 56, "complicate() a -&gt; 106", "(106, 150) = 256", "FAILS (new smallest!)", "warm"),
    '<path d="M470 66 H496" fill="none" stroke="var(--svg-red)" stroke-width="1.6" marker-end="url(#p31)"/>',
    word2(500, 38, 114, 56, "Local minimum", "(106, 150)", "a + b == 256!", "acc"),

    '<rect x="14" y="106" width="600" height="52" rx="4" fill="var(--box-bg)" stroke="var(--grey-border)" stroke-width="1.1"/>',
    line_of(24, 125, "Why ValueTree beats stateless type shrinking (QuickCheck): shrinking stays inside the Strategy's invariants!", 9.0, "ink", 700),
    line_of(24, 145, "If your strategy generates valid ranges (1..=8) or regex paths, simplify()/complicate() never violates those bounds.", 8.6, "muted"),

    # Bottom panel: Model-based / stateful oracle
    '<rect x="2" y="182" width="624" height="136" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(14, 202, "2. Stateful model-based testing: drive System Under Test and reference oracle with identical ops", 9.8, "ink", 700),
    word2(14, 214, 158, 72, "Generated Vec&lt;Op&gt;", "[Put(k1, v), Del(k1),", "Compact, Restart, ...]", "box"),
    '<path d="M172 238 L212 226" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#p31)"/>',
    '<path d="M172 262 L212 274" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#p31)"/>',
    word(216, 208, 174, 40, "KvEngine (on disk + WAL)", "real files, CRC32, compaction", "acc"),
    word(216, 254, 174, 40, "BTreeMap (in memory)", "trivial 10-line reference model", "blue"),
    '<path d="M390 229 L434 246" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#p31)"/>',
    '<path d="M390 273 L434 256" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#p31)"/>',
    word2(438, 214, 176, 72, "prop_assert_eq!", "Compare len, get(),", "and get_into() every step", "green"),
    line_of(14, 306, "Verified in project-b-kvstore/tests/crash_recovery_proptest.rs (plus torn-tail &amp; WAL crash injection!).", 8.5, "muted"),
]) + "</svg>"


# Figure 31.4: Coverage-guided fuzzing feedback loop (31.3)
D["d314f8bd-443e"] = """<h1>Coverage-guided fuzzing loop: libFuzzer + SanitizerCoverage (sancov) + ASan</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + marker("f31") + "".join([
    '<rect x="2" y="8" width="624" height="280" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.3"/>',

    # Top row: Corpus -> Mutator -> Target
    word2(16, 26, 152, 74, "1. Seed Corpus", "fuzz/corpus/&lt;target&gt;/", "+ kvstore.dict tokens", "blue"),
    '<path d="M168 63 H204" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#f31)"/>',
    word2(208, 26, 178, 74, "2. Entropic Mutator", "Bit flip, insert, erase,", "splice, dictionary, CMP", "warm"),
    '<path d="M386 63 H422" fill="none" stroke="var(--warm-border)" stroke-width="1.8" marker-end="url(#f31)"/>',
    word2(426, 26, 186, 74, "3. Fuzz Target (+ ASan)", "fuzz_target!(|data| ...)", "8-bit edge counters + CMP", "acc"),

    # Branch down from Target to Decision
    '<path d="M519 100 V132" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#f31)"/>',

    # Decision row
    word2(426, 136, 186, 68, "4. Run outcome", "crash/panic/ASan: save to", "artifacts/crash-*; else -&gt;", "acc"),
    '<path d="M426 170 H390" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#f31)"/>',
    word2(208, 136, 178, 68, "5. New edge or feature?", "sancov PC table saw a", "new branch or loop count", "green"),
    # Feedback loop back to Corpus!
    '<path d="M208 170 H92 V104" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#f31)"/>',
    line_of(100, 162, "yes: keep it", 8.6, "ink", 700),
    line_of(100, 188, "(REDUCE trims)", 8.2, "muted"),

    # Footer bar: crash -> tmin -> regression unit test
    '<rect x="16" y="220" width="596" height="54" rx="4" fill="var(--box-bg)" stroke="var(--blue-border)" stroke-width="1.2"/>',
    line_of(28, 240, "Production feedback pipeline: crash artifact -&gt; cargo fuzz tmin (minimize bytes) -&gt; permanent #[test] in cargo test!", 9.0, "ink", 700),
    line_of(28, 260, "Why it beats random testing: sancov edge counters + trace-compares steer mutations past magic bytes &amp; length checks.", 8.6, "muted"),
]) + "</svg>"


# Figure 31.5: Data-driven real Project B libFuzzer chart (31.3)
def _ch31_fuzz_runs_figure() -> str:
    rows = _read_csv("ch31_fuzz_runs.csv")

    def median(target: str, column: str) -> int:
        return sorted(int(r[column]) for r in rows if r["target"] == target)[1]

    def total(target: str, column: str) -> int:
        return sum(int(r[column]) for r in rows if r["target"] == target)

    raw, strc = "record_parser", "structured_records"
    raw_eps, strc_eps = median(raw, "exec_per_sec"), median(strc, "exec_per_sec")
    raw_ft, strc_ft = median(raw, "ft"), median(strc, "ft")
    valid, saved = total(raw, "files_with_valid_record"), total(raw, "saved_files")

    def bar(y: int, label: str, width: float, color: str, text: str) -> str:
        return (line_of(14, y + 13, label, 8.9, "ink", 650)
                + f'<rect x="190" y="{y}" width="{width:.1f}" height="18" rx="3" fill="var(--{color}-border)"/>'
                + line_of(198 + width, y + 13, text, 8.6, "ink", 700))

    return """<h1>Real Project B fuzzing runs: raw bytes vs. structured input</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + "".join([
        '<rect x="2" y="8" width="624" height="118" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
        line_of(14, 28, f"1. Speed: raw bytes run {raw_eps / strc_eps:.1f}x faster (median of 3 seeds, 30 s each, release + ASan)", 9.7, "ink", 700),
        bar(45, "record_parser (raw + dict)", raw_eps / 250_000 * 270, "blue", f"{raw_eps:,} exec/s"),
        bar(79, "structured_records (Arbitrary)", strc_eps / 250_000 * 270, "acc", f"{strc_eps:,} exec/s"),
        line_of(14, 116, f"{total(raw, 'runs') + total(strc, 'runs'):,} runs in total, with 0 crashes, 0 parser disagreements, and 0 ASan reports.", 8.5, "muted"),

        '<rect x="2" y="138" width="624" height="164" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
        line_of(14, 158, "2. Coverage features (ft) that libFuzzer counted in each target (median of 3 seeds)", 9.7, "ink", 700),
        bar(175, "record_parser (raw + dict)", raw_ft / 1_400 * 270, "blue", f"{raw_ft:,} ft (cov {median(raw, 'cov')})"),
        bar(209, "structured_records (Arbitrary)", strc_ft / 1_400 * 270, "green", f"{strc_ft:,} ft (cov {median(strc, 'cov')})"),

        '<rect x="14" y="242" width="600" height="48" rx="4" fill="var(--box-bg)" stroke="var(--green-border)" stroke-width="1.1"/>',
        line_of(24, 260, f"Raw bytes do get past the CRC32: {valid} of {saved} saved inputs hold a valid record, because libFuzzer traces compares.", 8.8, "ink", 700),
        line_of(24, 278, "structured_records starts from valid multi-record logs. Its features include its own code, so compare with care.", 8.4, "muted"),
    ]) + "</svg>"


D["e315a9ce-554f"] = _ch31_fuzz_runs_figure()


# Figure 31.6: Comparing Rust's three fuzzers (31.3)
D["f316badf-6650"] = """<h1>Rust fuzzing engines compared: cargo-fuzz (libFuzzer), afl.rs (AFL++), and honggfuzz-rs</h1>
<svg viewBox="0 0 628 280" width="628" height="280">""" + "".join([
    '<rect x="2" y="8" width="200" height="224" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(102, 28, "cargo-fuzz (libFuzzer)", 10.2, "ink", 700),
    word2(12, 38, 180, 52, "In-process loop", "Same process per input;", "200k exec/s on Project B", "box"),
    word2(12, 98, 180, 54, "Toolchain &amp; setup", "Nightly rustc + sancov", "+ built-in ASan/MSan", "warm"),
    word2(12, 160, 180, 62, "Best fit", "Default Rust choice:", "parsers, codecs, OSS-Fuzz", "green"),

    '<rect x="214" y="8" width="200" height="224" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(314, 28, "afl.rs (AFL / AFL++)", 10.2, "ink", 700),
    word2(224, 38, 180, 52, "Forkserver + persistent", "Survives hard crashes;", "CMPLOG &amp; multi-core sync", "box"),
    word2(224, 98, 180, 54, "Toolchain &amp; setup", "cargo afl build/fuzz;", "works on Linux &amp; macOS", "warm"),
    word2(224, 160, 180, 62, "Best fit", "Long multi-core campaigns", "and stateful/C-heavy bins", "blue"),

    '<rect x="426" y="8" width="200" height="224" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(526, 28, "honggfuzz-rs", 10.2, "ink", 700),
    word2(436, 38, 180, 52, "SW + HW feedback", "Persistent mode + Linux", "Intel PT / perf counters", "box"),
    word2(436, 98, 180, 54, "Toolchain &amp; setup", "cargo hfuzz run;", "multi-threaded out of box", "warm"),
    word2(436, 160, 180, 62, "Best fit", "Multi-threaded security", "fuzzing &amp; hardware traces", "green"),

    '<rect x="2" y="242" width="624" height="30" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    cline(314, 261, "All three share the same principle: keep the fuzz harness pure, fast, deterministic, and free of disk/network I/O.", 9.1, "ink", 650),
]) + "</svg>"


# Figure 31.7: How Miri interprets MIR — Stacked Borrows vs. Tree Borrows (31.4)
D["0317cbe0-7761"] = """<h1>Inside Miri: per-byte shadow metadata, Stacked Borrows, and Tree Borrows</h1>
<svg viewBox="0 0 628 326" width="628" height="326">""" + marker("m31") + "".join([
    # Top band: Miri byte model
    '<rect x="2" y="8" width="624" height="92" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 28, "1. Every byte in Miri's abstract machine carries shadow metadata (not just 8 hardware bits)", 9.8, "ink", 700),
    word(14, 38, 138, 48, "Value bits", "0x2A or Uninit!", "box"),
    word(164, 38, 146, 48, "Provenance tag", "allocation + &lt;tag&gt;", "acc"),
    word(322, 38, 144, 48, "Alignment &amp; bounds", "exact allocation size", "warm"),
    word(478, 38, 136, 48, "Aliasing state", "borrow stack or tree", "green"),

    # Left panel: Stacked Borrows
    '<rect x="2" y="112" width="306" height="206" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(14, 132, "2a. Stacked Borrows (default, POPL 2020)", 9.8, "ink", 700),
    word(14, 142, 282, 38, "Top: Unique &lt;r2&gt; (&amp;mut x)", "Pops &lt;p1&gt; off the stack on creation!", "acc"),
    word(14, 186, 282, 36, "Popped: SharedReadWrite &lt;p1&gt;", "Permanently dead — write via *p1 = UB", "grey"),
    word(14, 228, 282, 36, "Base: Unique &lt;x&gt; (owner)", "Original allocation root", "box"),
    line_of(14, 284, "Rejects *p1 = 7 after &amp;mut x was created,", 8.5, "ink", 600),
    line_of(14, 299, "a pattern that Tree Borrows accepts.", 8.5, "muted"),

    # Right panel: Tree Borrows
    '<rect x="320" y="112" width="306" height="206" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(332, 132, "2b. Tree Borrows (-Zmiri-tree-borrows, PLDI 2025)", 9.5, "ink", 700),
    word(392, 140, 162, 40, "Parent &lt;p&gt;", "let p: *mut u32 = &amp;mut x", "box"),
    '<path d="M445 180 L396 198" fill="none" stroke="var(--green-border)" stroke-width="1.5" marker-end="url(#m31)"/>',
    '<path d="M501 180 L550 198" fill="none" stroke="var(--acc-border)" stroke-width="1.5" marker-end="url(#m31)"/>',
    word2(332, 202, 134, 56, "Child &lt;r1&gt;", "Disabled when", "sibling &lt;r2&gt; writes!", "grey"),
    word2(480, 202, 134, 56, "Child &lt;r2&gt;", "Reserved -&gt; Active", "on first write", "green"),
    line_of(332, 274, "Rejects *r1 = 7 after *r2 = 99 (two live &amp;mut).", 8.5, "ink", 600),
    line_of(332, 288, "On 30,000 popular crates, it rejected 54% fewer", 8.5, "ink", 600),
    line_of(332, 302, "test cases than Stacked Borrows did.", 8.5, "muted"),
]) + "</svg>"


# Figure 31.8: Real Miri diagnostic anatomy & FFI boundary wall (31.4)
D["1318dcf1-8872"] = """<h1>Reading a real Miri UB trace and navigating Miri's C FFI boundary</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + marker("u31") + "".join([
    # Panel 1: Real Miri Stacked Borrows trace from ch31/miri_lab.rs
    '<rect x="2" y="8" width="624" height="156" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    line_of(14, 28, "1. Real Miri output on ch31::miri_lab::intentional_aliasing_ub (nightly 1.102.0-nightly)", 9.6, "ink", 700),
    word2(14, 38, 184, 72, "Step 1: Tag created", "let p1 = &amp;raw mut x;", "&lt;1610146&gt; SharedReadWrite", "blue"),
    '<path d="M198 74 H222" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#u31)"/>',
    word2(226, 38, 184, 72, "Step 2: Tag invalidated", "let r2 = &amp;mut x;", "Unique retag pops &lt;1610146&gt;", "warm"),
    '<path d="M410 74 H434" fill="none" stroke="var(--svg-red)" stroke-width="1.8" marker-end="url(#u31)"/>',
    word2(438, 38, 176, 72, "Step 3: Faulting write", "unsafe { *p1 = 7; }", "UB: tag missing from stack!", "acc"),
    '<rect x="14" y="120" width="600" height="32" rx="4" fill="var(--box-bg)" stroke="var(--grey-border)" stroke-width="1.0"/>',
    line_of(24, 140, "Miri points to all three source spans: creation (line 77), invalidation (line 78), and use (line 82).", 8.8, "ink", 650),

    # Panel 2: Miri's FFI wall on Project E (`archive`)
    '<rect x="2" y="176" width="624" height="128" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.3"/>',
    line_of(14, 196, "2. Miri's FFI limit on Project E (archive): split pure-Rust Miri tests from native ASan runs", 9.6, "ink", 700),
    word2(14, 208, 288, 82, "Pure-Rust FFI guards (miri_safe test)", "archive_c_frame_content_size(null, ...)", "PASSES Miri (0.23 s) — Rust pointers verified!", "green"),
    word2(326, 208, 288, 82, "Compiled C call (ZSTD_versionString)", "error: unsupported operation: can't call", "foreign function on macOS -&gt; hand off to ASan!", "warm"),
]) + "</svg>"


# Figure 31.9: AddressSanitizer shadow memory & redzones (31.5)
D["2319ed02-9983"] = """<h1>AddressSanitizer (ASan): 8:1 shadow memory and poisoned heap redzones</h1>
<svg viewBox="0 0 628 298" width="628" height="298">""" + marker("a31") + "".join([
    # Top: Application Heap Layout
    '<rect x="2" y="8" width="624" height="114" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.3"/>',
    line_of(14, 28, "1. Application heap layout under -Zsanitizer=address (each slot = 8 bytes)", 9.8, "ink", 700),

    '<rect x="16" y="42" width="112" height="44" rx="3" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    cline(72, 60, "Left Redzone", 8.8, "ink", 700),
    cline(72, 75, "poisoned", 8.0, "muted"),

    '<rect x="132" y="42" width="212" height="44" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(238, 60, "Live Allocation (e.g. 20 bytes)", 8.8, "ink", 700),
    cline(238, 75, "8 B + 8 B + 4 B valid | 4 B pad", 8.0, "muted"),

    '<rect x="348" y="42" width="120" height="44" rx="3" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    cline(408, 60, "Right Redzone", 8.8, "ink", 700),
    cline(408, 75, "catches OOB +1!", 8.0, "muted"),

    '<rect x="472" y="42" width="140" height="44" rx="3" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(542, 60, "Quarantine (freed)", 8.8, "ink", 700),
    cline(542, 75, "catches UAF!", 8.0, "muted"),

    line_of(16, 108, "ASan replaces malloc and free for Rust and C alike, and puts poisoned guard bands around every heap object.", 8.5, "muted"),

    # Mapping arrow
    '<path d="M314 122 V148" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#a31)"/>',
    line_of(326, 140, "shadow_addr = (addr &gt;&gt; 3) + ShadowOffset", 9.0, "ink", 700),

    # Bottom: Shadow Memory bytes
    '<rect x="2" y="152" width="624" height="136" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 172, "2. Shadow memory (1 byte encodes accessibility of 8 application bytes)", 9.8, "ink", 700),

    word(16, 184, 112, 50, "0xFA", "Heap left redzone", "acc"),
    word(132, 184, 68, 50, "0x00", "8 B valid", "green"),
    word(204, 184, 68, 50, "0x00", "8 B valid", "green"),
    word(276, 184, 68, 50, "0x04", "4 B valid", "green"),
    word(348, 184, 120, 50, "0xFA", "Heap right redzone", "acc"),
    word(472, 184, 140, 50, "0xFD", "Freed heap (UAF)", "warm"),

    line_of(16, 256, "Every instrumented load and store checks its shadow byte first. The typical slowdown is about 2x.", 8.7, "ink", 650),
    line_of(16, 274, "C code is only checked if it is instrumented too: build it with upstream Clang, not Apple Clang, on macOS.", 8.4, "muted"),
]) + "</svg>"


# Figure 31.10: ThreadSanitizer happens-before & data race detection + MSan note (31.5)
D["331afe13-aa94"] = """<h1>ThreadSanitizer: happens-before edges vs. a real data race</h1>
<svg viewBox="0 0 628 320" width="628" height="320">""" + marker("ts31") + "".join([
    # Left: Synchronized (Project C diskmap)
    '<rect x="2" y="8" width="304" height="224" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(14, 28, "1. Synchronized (Project C diskmap: 23/23 clean)", 9.5, "ink", 700),
    line_of(14, 54, "Worker 1", 8.8, "ink", 700),
    '<line x1="78" y1="50" x2="290" y2="50" stroke="var(--green-border)" stroke-width="2"/>',
    word(82, 62, 92, 42, "lock(Mutex)", "write batch", "box"),
    word(184, 62, 102, 42, "unlock(Mutex)", "Release clock", "green"),

    '<path d="M235 104 L165 144" fill="none" stroke="var(--green-border)" stroke-width="2" marker-end="url(#ts31)"/>',
    line_of(205, 134, "happens-before", 8.2, "ink", 700),

    line_of(14, 166, "Worker 2", 8.8, "ink", 700),
    '<line x1="78" y1="162" x2="290" y2="162" stroke="var(--green-border)" stroke-width="2"/>',
    word(116, 174, 168, 42, "lock(Mutex) -&gt; read", "Acquire merges vector clock!", "green"),

    # Right: Unsynchronized data race (ch31/sanitizers.rs:69)
    '<rect x="322" y="8" width="304" height="224" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    line_of(334, 28, "2. Real TSan catch (sanitizers.rs:69, SIGABRT)", 9.5, "ink", 700),
    line_of(334, 54, "Thread T2", 8.8, "ink", 700),
    '<line x1="402" y1="50" x2="612" y2="50" stroke="var(--svg-red)" stroke-width="2"/>',
    word(412, 62, 192, 42, "Previous write (8 B)", "*s.ptr() += 1 at 0x16f60d4b8", "acc"),

    cline(474, 132, "NO synchronization edge! (concurrent clocks)", 8.6, "ink", 700),

    line_of(334, 166, "Thread T3", 8.8, "ink", 700),
    '<line x1="402" y1="162" x2="612" y2="162" stroke="var(--svg-red)" stroke-width="2"/>',
    word(412, 174, 192, 42, "Read of size 8 (RACE!)", "TSan aborts with both stacks!", "acc"),

    # Bottom bar: TSan/MSan trade-offs
    '<rect x="2" y="244" width="624" height="68" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 264, "TSan overhead: 5-15x CPU, 5-10x RAM; always pair with -Zbuild-std so std::sync internals are instrumented.", 8.8, "ink", 700),
    line_of(14, 283, "MemorySanitizer (-Zsanitizer=memory, ~3x CPU): catches uninitialized reads on Linux/FreeBSD (not macOS);", 8.6, "muted"),
    line_of(14, 299, "requires EVERY crate + C dependency + std to be MSan-instrumented, or uninstrumented writes trigger false positives.", 8.6, "muted"),
]) + "</svg>"


# Figure 31.11: Debugging & Post-Mortem Core Dump Pipeline (31.6)
D["431b0f24-bba5"] = """<h1>Debugging and post-mortem core dumps: from live panic to rust-lldb inspection</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + marker("d31") + "".join([
    # Top: Fast in-process diagnostics
    '<rect x="2" y="8" width="624" height="114" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 28, "1. Fast everyday Rust debugging before reaching for an interactive debugger", 9.8, "ink", 700),
    word2(14, 38, 188, 70, "dbg!(expr)", "Prints file:line + Debug", "to stderr &amp; returns value", "box"),
    word2(218, 38, 192, 70, "#[track_caller]", "Location::caller() points", "to call site, not helper!", "green"),
    word2(426, 38, 188, 70, "RUST_BACKTRACE=1", "Full stack frames via", "DWARF / .dSYM / .pdb", "warm"),

    # Bottom: Core dump post-mortem workflow
    '<rect x="2" y="134" width="624" height="154" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.3"/>',
    line_of(14, 154, "2. Post-mortem crash analysis with rust-lldb / rust-gdb and split debuginfo", 9.8, "ink", 700),

    word2(14, 166, 146, 74, "Release crash", "panic = \"abort\" or", "SIGSEGV / SIGABRT", "acc"),
    '<path d="M160 203 H184" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#d31)"/>',
    word2(188, 166, 204, 74, "OS Core Capture", "Linux: systemd-coredump", "macOS: /cores, once signed", "warm"),
    '<path d="M392 203 H416" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#d31)"/>',
    word2(420, 166, 194, 74, "rust-lldb -c core -f bin", "lldb_lookup.py formats", "String, Vec, enums + bt", "blue"),

    line_of(14, 260, "Production tip: ship stripped binaries + archive matching split debuginfo (.dSYM / .dwp / .pdb) per release commit!", 8.8, "ink", 700),
    line_of(14, 276, "macOS writes no core unless ulimit -c allows it and the binary is signed with get-task-allow.", 8.4, "muted"),
]) + "</svg>"


# Figure 31.12: Project B (kvstore) Three-Layer Reliability Architecture (31.7)
D["531c1035-ccb6"] = """<h1>Project B (kvstore): three-layer reliability architecture built in Chapter 31</h1>
<svg viewBox="0 0 628 310" width="628" height="310">""" + marker("b31") + "".join([
    '<rect x="2" y="8" width="624" height="294" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.3"/>',

    # Layer 1: Proptest
    '<rect x="14" y="20" width="600" height="80" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(26, 40, "Layer 1: Property-Based Crash Recovery (tests/crash_recovery_proptest.rs · proptest 1.12.0)", 9.6, "ink", 700),
    word(26, 48, 184, 42, "128x Record &amp; Bit-Flip", "Round-trip + 1-bit CRC32", "box"),
    word(222, 48, 184, 42, "16x Stateful Model", "Put/Del/Compact/Restart", "box"),
    word(418, 48, 184, 42, "16x Torn-Tail + WAL", "Injected crash == BTreeMap", "green"),

    # Layer 2: Fuzzing
    '<rect x="14" y="112" width="600" height="80" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(26, 132, "Layer 2: Coverage-Guided Fuzzing (code/fuzz/ · libfuzzer-sys 0.4.13 + arbitrary 1.5.0 + ASan)", 9.6, "ink", 700),
    word(26, 140, 278, 42, "record_parser (208,317/s · 19.9M runs)", "Raw bytes + kvstore.dict: safe vs BufferView", "box"),
    word(316, 140, 286, 42, "structured_records (68,865/s · 6.1M runs)", "Arbitrary valid logs + corruption + truncation", "green"),

    # Layer 3: Miri
    '<rect x="14" y="204" width="600" height="84" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    line_of(26, 224, "Layer 3: Miri Undefined Behavior Audit (cargo +nightly miri test · 0 UB)", 9.6, "ink", 700),
    word(26, 232, 278, 44, "--no-default-features (9/9 tests · 1.28 s)", "BufferView raw pointers, unaligned reads, CRC", "box"),
    word(316, 232, 286, 44, "buffer:: ReadBuffer (4/4 tests · 0.69 s)", "MaybeUninit spare_capacity &amp; advance()", "green"),
]) + "</svg>"


# Figure 31.13: Cross-Project Verification Matrix — Projects E & C (31.7)
D["631d2146-ddc7"] = """<h1>Project E (archive) and Project C (diskmap): Miri, ASan, and TSan audit results</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + "".join([
    # Left: Project E (archive)
    '<rect x="2" y="8" width="306" height="278" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(155, 28, "Project E: archive (C FFI Wrapper)", 10.2, "ink", 700),
    word2(14, 40, 282, 66, "Miri (pure-Rust guard slice)", "miri_safe_c_api_null_guards_and_error_paths", "1/1 PASS (0.23 s) · C calls stop at FFI wall", "green"),
    word2(14, 116, 282, 72, "AddressSanitizer (-Zsanitizer=address)", "All 8 tests: compress, stream, panic trampoline,", "Send across threads, C ABI exports: 8/8 PASS!", "green"),
    word2(14, 198, 282, 76, "C code instrumented with upstream Clang", "CC=.../llvm/bin/clang CFLAGS=-fsanitize=address;", "Apple Clang's ASan fails to link with rustc's", "warm"),

    # Right: Project C (diskmap)
    '<rect x="320" y="8" width="306" height="278" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(473, 28, "Project C: diskmap (Parallel Scanner)", 10.2, "ink", 700),
    word2(332, 40, 282, 66, "ThreadSanitizer (-Zsanitizer=thread)", "Rebuilt std with -Zbuild-std on arm64;", "parallel walk, RwLock, Atomics, duplicates", "blue"),
    word2(332, 116, 282, 72, "Clean verification result", "23/23 tests PASS in 0.06 s with ZERO data", "races reported in the parallel scanner", "green"),
    word2(332, 198, 282, 76, "False positive: errno of a finished thread", "macOS reuses its memory for a new thread, so", "parallel runs may warn; --test-threads=1 is clean", "warm"),
]) + "</svg>"


# Figure 31.14: Chapter 31 Milestone Card (31.7)
D["731e3257-eed8"] = (
    "<h1>Chapter 31 milestone: proptest, libFuzzer, Miri, ASan, and TSan across Projects B, C, and E</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Built &amp; Audited in Chapter 31 (NEW!)</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">Verified Outcomes</div></div>'
    + checks(
        box("Project B: proptest + code/fuzz/", "<b>crash_recovery_proptest.rs</b> (128+16+16 cases) + standalone <b>fuzz/</b> (2 libFuzzer targets + dict)", "acc"),
        box("25.9M Fuzz Runs + Miri Clean", "<b>19.9M</b> raw + <b>6.1M</b> structured runs, 0 crashes; <b>Miri 13/13</b> on BufferView &amp; ReadBuffer", "green"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("Project E: Miri + ASan Audit", "Added <b>miri_safe</b> pure-Rust FFI guard test + <b>-Zsanitizer=address</b> for the Rust and C code", "acc"),
        box("Miri 1/1 + ASan 8/8 Clean", "No ASan reports with libzstd's C code instrumented too; Miri stops at the first C call", "green"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("Project C: TSan + Ch 31 Labs", "<b>-Zsanitizer=thread -Zbuild-std</b> on diskmap + 6 <b>ch31</b> modules (fakes, proptest, Miri, TSan, LLDB)", "blue"),
        box("TSan 23/23 + 14 Unit + 2 Doc", "No data races in the parallel scanner; real Miri, TSan, E0277 &amp; rust-lldb output", "green"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="row" style="margin-top:10px">'
    + box("Chapter 31 Complete", "Core projects are property-tested, fuzzed, Miri-checked, &amp; sanitized · Next: Chapter 32 (Logging &amp; Tracing!)", "blue")
    + "</div>"
)


# =============================================================================
# Chapter 32: Logging, Tracing and Observability
# =============================================================================

# Chapter 32: concept map (32.0)
D["a321c0de-0001"] = "<h1>Chapter 32 at a glance: programs that explain themselves</h1>" + DOWN.join([
    band("Write down what happened (32.1 and 32.2)",
         box("The log facade", "Libraries describe events, and the program decides where they go", "blue"),
         box("Structured events", "Named, typed fields that a tool can search, and that a client can't forge", "blue")),
    band("Know which work it belongs to (32.3 and 32.4)",
         box("Spans and events", "tracing records periods of time, nested like the calls that made them", "acc"),
         box("Async and threads", "Carry the span across .await and spawn_blocking, or lose the context", "acc")),
    band("Measure it, and run it for real (32.5 and 32.6)",
         box("Metrics", "Counters, gauges and histograms, with labels from a fixed set", "warm"),
         box("Production", "Distributed traces, sampling, secrets, cost, and logs nobody reads", "warm")),
    band("Put it together (32.7)",
         box("Project F", "One span, one log event and one measurement for every request", "green")),
])


def _panel(x, y, w, h, color):
    return (f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="6" fill="var(--{color}-bg)" '
            f'stroke="var(--{color}-border)" stroke-width="1.5"/>')


def _go(path, tip, color="arrow", dash=""):
    extra = f' stroke-dasharray="{dash}"' if dash else ""
    return f'<path d="{path}" fill="none" stroke="var(--{color})" stroke-width="1.6" marker-end="url(#{tip})"{extra}/>'


def _svg(title, height, tip, parts):
    return (f'<h1>{title}</h1><svg viewBox="0 0 628 {height}" width="628" height="{height}">'
            + marker(tip) + "".join(parts) + "</svg>")


# Figure 32.2: the log facade (32.1)
D["a321c0de-0002"] = _svg("A facade separates the message from its destination", 236, "lf32", [
    line_of(2, 16, "Libraries: what happened", 12.5, "muted", 650),
    word(2, 28, 168, 46, "your parser", "warn!(&quot;bad port&quot;)", "blue"),
    word(2, 88, 168, 46, "an HTTP crate", "debug!(&quot;connected&quot;)", "blue"),
    word(2, 148, 168, 46, "a database crate", "trace!(&quot;page 12&quot;)", "blue"),
    _go("M170 51 H236", "lf32"), _go("M170 111 H236", "lf32"), _go("M170 171 H236", "lf32"),
    line_of(242, 16, "The log crate", 12.5, "muted", 650),
    _panel(242, 28, 148, 166, "grey"),
    cline(316, 58, "Is the level on?", 12.5, "ink", 650),
    cline(316, 80, "error  warn  info", 11.5, "ink", 650),
    cline(316, 98, "debug  trace", 11.5, "muted"),
    cline(316, 134, "No logger installed,", 11.5), cline(316, 150, "or the level is off:", 11.5),
    cline(316, 166, "nothing happens", 11.5, "ink", 650),
    _go("M390 111 H452", "lf32"),
    line_of(458, 16, "The program: where it goes", 12.5, "muted", 650),
    word(458, 28, 168, 46, "env_logger", "a terminal", "grey"),
    word(458, 88, 168, 46, "your own Log", "a Vec, in a test", "acc"),
    word(458, 148, 168, 46, "a syslog logger", "the system log", "grey"),
    line_of(2, 224, "Only the program may install a logger, and it can do so only once."),
])


# Figure 32.3: prose and fields (32.2)
D["a321c0de-0003"] = _svg("The same event as a sentence and as fields", 262, "sf32", [
    line_of(2, 16, "As a sentence", 12.5, "muted", 650),
    _panel(2, 26, 624, 40, "grey"),
    line_of(16, 51, "cache miss for user:42 on shard 3 after 180 us", 12.5, "ink", 400, CODE),
    line_of(2, 88, "To find slow misses on shard 3, a tool has to take the sentence apart again.", 12),
    line_of(2, 128, "As fields", 12.5, "muted", 650),
    word(2, 138, 168, 46, "message", "&quot;cache miss&quot;", "blue"),
    word(182, 138, 160, 46, "key", "&quot;user:42&quot; (text)", "acc"),
    word(354, 138, 130, 46, "shard", "3 (number)", "acc"),
    word(496, 138, 130, 46, "took_us", "180 (number)", "acc"),
    _go("M419 184 V212", "sf32"), _go("M561 184 V212", "sf32"),
    _panel(236, 216, 390, 38, "green"),
    cline(431, 240, "shard == 3 and took_us &gt; 100", 12.5, "ink", 650, CODE),
    line_of(2, 240, "A query is now a comparison:", 12),
])


# Figure 32.4: a forged log line (32.2)
D["a321c0de-0004"] = _svg("One client name, written into the message and into a field", 290, "fg32", [
    line_of(2, 16, "The name a client sent", 12.5, "muted", 650),
    _panel(2, 26, 400, 38, "warm"),
    line_of(16, 50, "eve\\n INFO login ok for admin", 12.5, "ink", 650, CODE),
    line_of(2, 98, 'warn!("login failed for {name}")', 12.5, "ink", 650, CODE),
    _panel(2, 108, 624, 62, "acc"),
    line_of(16, 132, "WARN login failed for eve", 12.5, "ink", 400, CODE),
    line_of(16, 154, "INFO login ok for admin", 12.5, "red", 650, CODE),
    f'<text x="612" y="154" text-anchor="end" font-size="12" font-weight="650" fill="var(--svg-red)">Forged: this never happened</text>',
    line_of(2, 206, 'warn!(name, "login failed")', 12.5, "ink", 650, CODE),
    _panel(2, 216, 624, 40, "green"),
    line_of(16, 241, 'WARN login failed name="eve\\n INFO login ok for admin"', 12.5, "ink", 400, CODE),
    line_of(2, 280, "The field is quoted and its newline is escaped, so one event stays on one line."),
])


# Figure 32.5: spans and events on a time line (32.3)
D["a321c0de-0005"] = _svg("A span lasts, and an event happens at one moment", 250, "se32", [
    line_of(2, 16, "Spans: from start to end", 12.5, "muted", 650),
    _panel(110, 28, 500, 34, "blue"),
    line_of(122, 50, 'store  key="a.txt"  bytes=2', 12.5, "ink", 650, CODE),
    line_of(2, 50, "Parent"),
    _panel(170, 74, 220, 34, "acc"),
    line_of(182, 96, "checksum", 12.5, "ink", 650, CODE),
    line_of(2, 96, "Child"),
    line_of(2, 150, "Events"),
    '<circle cx="270" cy="146" r="7" fill="var(--acc-border)"/>',
    '<circle cx="510" cy="146" r="7" fill="var(--blue-border)"/>',
    '<path d="M270 138 V110" stroke="var(--acc-border)" stroke-width="1.4" stroke-dasharray="3 3"/>',
    '<path d="M510 138 V64" stroke="var(--blue-border)" stroke-width="1.4" stroke-dasharray="3 3"/>',
    cline(270, 172, "summing", 12.5, "ink", 650, CODE), cline(270, 188, "in store and checksum", 11.5),
    cline(510, 172, "stored", 12.5, "ink", 650, CODE), cline(510, 188, "in store", 11.5),
    _go("M110 214 H614", "se32"), line_of(2, 218, "Time"),
    line_of(110, 240, "Each event is recorded together with every span that is open around it."),
])


# Figure 32.6: registry, layers and filters (32.3)
D["a321c0de-0006"] = _svg("One stream of spans and events, with a layer for each use", 250, "ly32", [
    word(2, 92, 128, 52, "Your code", "info!, info_span!", "blue"),
    _go("M130 118 H168", "ly32"),
    _panel(174, 66, 136, 104, "grey"),
    cline(242, 92, "Registry", 13, "ink", 650), cline(242, 114, "Remembers which", 11.5),
    cline(242, 130, "spans are open and", 11.5), cline(242, 146, "what they contain", 11.5),
    _go("M310 92 L356 48", "ly32"), _go("M310 118 H356", "ly32"), _go("M310 144 L356 188", "ly32"),
    word(362, 20, 104, 46, "info", "filter", "warm"), _go("M466 43 H498", "ly32"),
    word(504, 20, 122, 46, "fmt", "text for people", "acc"),
    word(362, 95, 104, 46, "mcp=debug", "filter", "warm"), _go("M466 118 H498", "ly32"),
    word(504, 95, 122, 46, "fmt().json()", "lines for tools", "acc"),
    word(362, 170, 104, 46, "info", "filter", "warm"), _go("M466 193 H498", "ly32"),
    word(504, 170, 122, 46, "OpenTelemetry", "spans for a trace", "acc"),
    line_of(2, 242, "Your code doesn't change when you add a layer. If no layer wants an event, it's never built."),
])


# Figure 32.7: a guard across .await (32.4)
def _ch32_await_figure() -> str:
    def lane(y, label, blocks):
        out = [line_of(2, y + 21, label, 12, "ink", 650)]
        for x, width, text, color in blocks:
            out.append(_panel(x, y, width, 32, color))
            out.append(cline(x + width / 2, y + 21, text, 11.5, "ink", 650))
        return "".join(out)

    xs = [88, 222, 356, 490]
    return _svg("Two jobs on one thread: what the log says about each poll", 342, "aw32", [
        line_of(88, 16, "Job 1 starts", 12), line_of(222, 16, "Job 2 starts", 12),
        line_of(356, 16, "Job 2 ends", 12), line_of(490, 16, "Job 1 ends", 12),
        line_of(2, 48, "Wrong: a guard held across .await", 12.5, "ink", 650),
        lane(60, "Runs", [(xs[0], 126, "job 1", "blue"), (xs[1], 126, "job 2", "acc"),
                          (xs[2], 126, "job 2", "acc"), (xs[3], 126, "job 1", "blue")]),
        lane(104, "Log says", [(xs[0], 126, "job 1", "green"), (xs[1], 126, "job 1 : job 2", "warm"),
                               (xs[2], 126, "job 1 : job 2", "warm"), (xs[3], 126, "job 1", "green")]),
        line_of(88, 158, "Job 1 is waiting, but its span was never left, so job 2 appears to be part of it."),
        '<path d="M2 180 H626" stroke="var(--divider)" stroke-width="1"/>',
        line_of(2, 208, "Right: .instrument(span)", 12.5, "ink", 650),
        lane(220, "Runs", [(xs[0], 126, "job 1", "blue"), (xs[1], 126, "job 2", "acc"),
                           (xs[2], 126, "job 2", "acc"), (xs[3], 126, "job 1", "blue")]),
        lane(264, "Log says", [(xs[0], 126, "job 1", "green"), (xs[1], 126, "job 2", "green"),
                               (xs[2], 126, "job 2", "green"), (xs[3], 126, "job 1", "green")]),
        _go("M88 310 H620", "aw32"), line_of(2, 314, "Time"),
        line_of(88, 334, "The span is entered when a poll begins, and left when it ends."),
    ])


D["a321c0de-0007"] = _ch32_await_figure()


# Figure 32.8: spawn_blocking and the current span (32.4)
D["a321c0de-0008"] = _svg("The current span belongs to a thread", 246, "sb32", [
    line_of(2, 16, "Async worker thread", 12.5, "muted", 650), line_of(330, 16, "Blocking thread", 12.5, "muted", 650),
    _panel(2, 28, 226, 74, "blue"),
    line_of(16, 52, "Current span: request{id=7}", 12, "ink", 650),
    line_of(16, 82, "spawn_blocking(work)", 12, "ink", 400, CODE),
    _go("M228 78 H324", "sb32"), cline(276, 68, "closure", 11.5),
    _panel(330, 28, 296, 74, "acc"),
    line_of(344, 52, "Current span: none", 12, "ink", 650),
    line_of(344, 82, "INFO hashing", 12, "ink", 400, CODE),
    _panel(2, 126, 226, 92, "blue"),
    line_of(16, 150, "Current span: request{id=7}", 12, "ink", 650),
    line_of(16, 176, "let span = Span::current();", 12, "ink", 400, CODE),
    line_of(16, 198, "spawn_blocking(move || ..)", 12, "ink", 400, CODE),
    _go("M228 174 H324", "sb32"), cline(276, 154, "closure", 11.5), cline(276, 168, "and span", 11.5, "acc", 650),
    _panel(330, 126, 296, 92, "green"),
    line_of(344, 150, "span.in_scope(|| ..)", 12, "ink", 400, CODE),
    line_of(344, 172, "Current span: request{id=7}", 12, "ink", 650),
    line_of(344, 200, "INFO request{id=7}: hashing", 12, "ink", 400, CODE),
    line_of(2, 240, "The same is true of std::thread::spawn, and of any thread pool."),
])


# Figure 32.9: three signals from one request (32.5)
D["a321c0de-0009"] = _svg("Three views of the same requests", 268, "sg32", [
    _panel(2, 8, 200, 252, "blue"), cline(102, 32, "Logs", 14, "ink", 700),
    cline(102, 52, "What happened?", 12, "muted"),
    *[f'<rect x="20" y="{y}" width="{w}" height="11" rx="3" fill="var(--{c}-border)"/>'
      for y, w, c in [(74, 150, "grey"), (94, 130, "grey"), (114, 160, "acc"), (134, 140, "grey"), (154, 152, "grey")]],
    cline(102, 194, "One line for each event", 12, "ink", 650),
    cline(102, 214, "Full detail, and the size", 11.5), cline(102, 230, "grows with traffic", 11.5),
    _panel(214, 8, 200, 252, "acc"), cline(314, 32, "Traces", 14, "ink", 700),
    cline(314, 52, "Where did the time go?", 12, "muted"),
    '<rect x="232" y="74" width="164" height="18" rx="3" fill="var(--blue-border)"/>',
    '<rect x="244" y="100" width="40" height="18" rx="3" fill="var(--grey-border)"/>',
    '<rect x="288" y="126" width="102" height="18" rx="3" fill="var(--acc-border)"/>',
    '<rect x="300" y="152" width="82" height="18" rx="3" fill="var(--acc-border)"/>',
    cline(314, 194, "One tree for each request", 12, "ink", 650),
    cline(314, 214, "Often only a sample", 11.5), cline(314, 230, "is kept", 11.5),
    _panel(426, 8, 200, 252, "warm"), cline(526, 32, "Metrics", 14, "ink", 700),
    cline(526, 52, "How often, and how slow?", 12, "muted"),
    *[f'<rect x="{446 + 27 * i}" y="{170 - h}" width="21" height="{h}" rx="2" fill="var(--warm-border)"/>'
      for i, h in enumerate([34, 92, 60, 26, 10, 14])],
    cline(526, 194, "One number for many requests", 12, "ink", 650),
    cline(526, 214, "Always on, and the size", 11.5), cline(526, 230, "stays the same", 11.5),
])


# Figure 32.10: the mean and the histogram (32.5)
def _ch32_histogram_figure() -> str:
    bounds = ["1", "5", "10", "50", "100", "500", "1,000", "5,000", "more"]
    counts = [0, 980, 0, 0, 0, 0, 0, 20, 0]
    base, left, step = 196, 46, 64
    bars = []
    for i, (bound, count) in enumerate(zip(bounds, counts)):
        x = left + i * step
        height = count / 980 * 136
        bars.append(f'<rect x="{x}" y="{base - height:.1f}" width="52" height="{height:.1f}" rx="2" fill="var(--{"acc" if i == 7 else "blue"}-border)"/>')
        bars.append(cline(x + 26, base + 18, bound, 11.5))
        if count:
            bars.append(cline(x + 26, base - height - 8, str(count), 12.5, "ink", 700))
    mean_x = left + 3 * step + 26
    return _svg("980 fast requests, 20 slow ones, and an average that describes neither", 266, "hi32", [
        line_of(2, 16, "Requests in each bucket", 12.5, "muted", 650),
        *bars,
        f'<path d="M{left - 6} {base} H622" stroke="var(--svg-stroke)" stroke-width="1.3"/>',
        f'<path d="M{mean_x} 74 V{base}" stroke="var(--svg-red)" stroke-width="1.6" stroke-dasharray="5 4"/>',
        cline(mean_x, 64, "Mean: 42 ms", 12.5, "red", 700),
        line_of(left, base + 40, "Upper bound of the bucket, in milliseconds"),
        line_of(left, base + 60, "Median: in the bucket from 1 to 5 ms.  99th percentile: in the bucket from 1 to 5 seconds.", 12, "ink", 600),
    ])


D["a321c0de-0010"] = _ch32_histogram_figure()


# Figure 32.11: traceparent and a trace across processes (32.6)
D["a321c0de-0011"] = _svg("How a trace crosses from one process to another", 300, "tp32", [
    line_of(2, 16, "traceparent", 12.5, "ink", 650, CODE),
    word(2, 28, 52, 46, "00", "version", "grey"),
    word(62, 28, 318, 46, "0af7651916cd43dd8448eb211c80319c", "trace id: the same everywhere", "acc"),
    word(388, 28, 168, 46, "00f067aa0ba902b7", "the caller's span", "blue"),
    word(564, 28, 62, 46, "01", "sampled", "warm"),
    line_of(2, 112, "Client", 12.5, "muted", 650),
    _panel(84, 94, 542, 32, "blue"), line_of(98, 115, "call tool  (span 00f067aa0ba902b7)", 12, "ink", 650),
    '<path d="M2 146 H626" stroke="var(--divider)" stroke-width="1" stroke-dasharray="5 4"/>',
    line_of(2, 184, "Server", 12.5, "muted", 650),
    _go("M130 126 V162", "tp32"), line_of(140, 142, "traceparent in the request", 11.5),
    _panel(130, 166, 440, 32, "acc"), line_of(144, 187, "request", 12, "ink", 650),
    _panel(200, 208, 320, 32, "acc"), line_of(214, 229, "query", 12, "ink", 650),
    _go("M84 262 H620", "tp32"), line_of(2, 266, "Time"),
    line_of(84, 290, "The server's spans use the client's trace id, so a tool can draw all three as one tree."),
])


# Figure 32.12: the cost of each signal (32.6)
def _ch32_costs_figure() -> str:
    rows = _read_csv("ch32_costs.csv")
    colors = ["grey", "warm", "blue", "blue", "acc", "acc"]
    parts = [line_of(2, 16, "Nanoseconds for each call", 12.5, "muted", 650)]
    for i, (row, color) in enumerate(zip(rows, colors)):
        y, ns = 30 + i * 34, float(row["ns"])
        width = max(1.5, ns / 1133.7 * 330)
        label = f"{ns:.1f}" if ns < 10 else f"{ns:,.0f}"
        parts += [line_of(2, y + 16, row["case"], 12, "ink", 600),
                  f'<rect x="196" y="{y}" width="{width:.1f}" height="23" rx="3" fill="var(--{color}-border)"/>',
                  line_of(204 + width, y + 16, f"{label} ns", 12, "ink", 700)]
    return _svg("What one measurement costs", 244, "co32", parts)


D["a321c0de-0012"] = _ch32_costs_figure()


# Figure 32.13: nobody reads stderr (32.6)
D["a321c0de-0013"] = _svg("What happens when the client never reads stderr", 322, "pi32", [
    line_of(2, 16, "Writing to stderr directly", 12.5, "ink", 650),
    word(2, 30, 130, 48, "Request", "writes its log line", "blue"), _go("M132 54 H206", "pi32", "svg-red"),
    cline(169, 46, "waits", 11.5, "red", 650),
    _panel(212, 30, 220, 48, "acc"), cline(322, 50, "Pipe: full", 12.5, "ink", 650), cline(322, 67, "about 64 KB, or 465 lines", 11.5),
    '<path d="M432 54 H496" fill="none" stroke="var(--svg-stroke)" stroke-width="1.4" stroke-dasharray="4 4"/>',
    word(502, 30, 124, 48, "Client", "not reading", "grey"),
    line_of(2, 104, "The server stops after 419 of 2,000 replies, and never recovers.", 12, "red", 650),
    '<path d="M2 128 H626" stroke="var(--divider)" stroke-width="1"/>',
    line_of(2, 156, "Writing through a queue", 12.5, "ink", 650),
    word(2, 170, 130, 48, "Request", "never waits", "blue"), _go("M132 194 H150", "pi32"),
    _panel(156, 170, 150, 48, "green"), cline(231, 190, "Queue", 12.5, "ink", 650), cline(231, 207, "10,000 lines", 11.5),
    _go("M306 194 H324", "pi32"),
    word(330, 170, 104, 48, "Log thread", "waits", "warm"), _go("M434 194 H452", "pi32", "svg-red"),
    _panel(458, 170, 70, 48, "acc"), cline(493, 198, "Pipe: full", 11.5, "ink", 650),
    '<path d="M528 194 H548" fill="none" stroke="var(--svg-stroke)" stroke-width="1.4" stroke-dasharray="4 4"/>',
    word(552, 170, 74, 48, "Client", "not reading", "grey"),
    _go("M231 218 V250", "pi32", "arrow", "4 4"),
    line_of(242, 244, "When the queue is full, new lines are dropped"),
    line_of(2, 282, "The client gets all 2,000 replies, and the server exits normally.", 12, "ink", 650),
    line_of(2, 304, "Losing log lines is bad. Losing the service because of its log lines is worse."),
])


# Figure 32.14: a request that timed out (32.7)
D["a321c0de-0014"] = _svg("Inside Project F: a tool call that times out", 330, "to32", [
    line_of(2, 16, "Client", 12, "muted", 650),
    _panel(116, 4, 250, 18, "grey"), line_of(376, 17, "gets error -32002", 11.5, "ink", 650),
    line_of(2, 54, "mcp.server", 12, "ink", 650, CODE), _panel(116, 38, 494, 26, "blue"),
    line_of(128, 55, "gen_ai.tool.name=&quot;stuck&quot;", 11, "ink", 400, CODE),
    line_of(2, 90, "execute_tool", 12, "ink", 650, CODE), _panel(136, 74, 462, 26, "acc"),
    line_of(148, 91, "the handler, on a blocking thread", 11.5),
    '<path d="M366 4 V296" stroke="var(--svg-red)" stroke-width="1.4" stroke-dasharray="5 4"/>',
    line_of(2, 140, "Events", 12, "muted", 650),
    '<circle cx="160" cy="136" r="6" fill="var(--acc-border)"/>', cline(176, 158, "inside the tool", 11.5),
    '<circle cx="366" cy="136" r="6" fill="var(--svg-red)"/>', line_of(376, 140, "request failed", 11.5, "red", 650),
    '<circle cx="598" cy="136" r="6" fill="var(--warm-border)"/>',
    '<text x="626" y="158" text-anchor="end" font-size="11.5" fill="var(--svg-muted)">handler finished after its request timed out</text>',
    line_of(2, 206, "In flight", 12, "ink", 650),
    '<path d="M116 210 V192 H366 V210 H610" fill="none" stroke="var(--blue-border)" stroke-width="2.4"/>',
    line_of(230, 208, "1", 12, "ink", 650), line_of(480, 206, "0", 12, "ink", 650),
    line_of(2, 250, "Handlers", 12, "ink", 650), line_of(2, 266, "running", 12, "ink", 650),
    '<path d="M116 262 V244 H598 V262 H610" fill="none" stroke="var(--acc-border)" stroke-width="2.4"/>',
    line_of(230, 260, "1", 12, "ink", 650), line_of(480, 260, "still 1", 12, "ink", 650),
    _go("M116 296 H612", "to32"), line_of(2, 300, "Time"),
    line_of(116, 322, "After the timeout, only the second gauge shows that a thread is still busy."),
])


# Figure 32.15: Project F after Chapter 32 (32.7)
D["a321c0de-0015"] = ("<h1>Project F after Chapter 32: every request is followed from start to finish</h1>"
    + band("From stdin",
           box("transport.rs", "Reads one line at a time, up to 1 MiB", "blue"),
           box("jsonrpc.rs", "Parses the request; a bad line is counted and logged", "blue"))
    + DOWN + band("For every request",
           box("observe.rs", "<b>RequestObserver</b> opens the <b>mcp.server</b> span, starts the timer and reads <b>traceparent</b>", "acc"))
    + DOWN + band("The work",
           box("limits.rs", "Permit, timeout and blocking thread, which now carries the span", "blue"),
           box("mcp.rs and validate.rs", "Checks the arguments, then runs the tool in an <b>execute_tool</b> span", "blue"))
    + DOWN + band("When the reply is ready",
           box("A log event on stderr", "main.rs: text or JSON, through a queue that never blocks", "acc"),
           box("metrics.rs", "A histogram entry, read with the new <b>server_metrics</b> tool", "acc"),
           box("The reply on stdout", "Only JSON-RPC messages, as before", "blue"))
    + '<div class="s" style="margin-top:10px">Orange marks what this chapter added.</div>')


# =============================================================================
# Chapter 33: Capstone: Building an MCP Server
# =============================================================================

# Figure 33.1: concept map (33.0)
D["a331c0de-0001"] = "<h1>Chapter 33 at a glance: six projects become one server</h1>" + DOWN.join([
    band("Decide what to build (33.1 to 33.3)",
         box("Requirements", "Tools for one directory and one store, for a client we don't control", "blue"),
         box("Two eras of MCP", "With a handshake, or with a version in every request", "blue"),
         box("Transports", "stdio for a local program, HTTP for a shared one", "blue")),
    band("Build the engine (33.4 and 33.5)",
         box("From line to reply", "Quick answers in the loop, tools on their own threads", "acc"),
         box("Cancel, limit, refuse", "A flag, a permit and a queue, all of which hold under pressure", "acc")),
    band("Give it work, and check it (33.6 to 33.9)",
         box("Projects B, C and D", "The store, the scanner and the pipeline as tools", "warm"),
         box("Our protocol or the SDK?", "What each one costs", "warm"),
         box("Speed and deployment", "One sync for 256 rows, and a server that survives a kill", "warm")),
    band("Put it together (33.10)", box("Project F", "The capstone is complete", "green")),
])


# Figure 33.2: capstone architecture (33.1)
D["a331c0de-0002"] = _svg("The finished server, from Claude down to the disk", 398, "ar33", [
    word(2, 8, 624, 44, "Claude Code, Claude Desktop, or any other MCP client", "starts the server as a child process", "grey"),
    _go("M180 52 V78", "ar33"), line_of(190, 70, "stdin: requests", 11.5),
    _go("M430 78 V54", "ar33"), line_of(440, 70, "stdout: replies", 11.5),
    _panel(2, 82, 624, 150, "blue"),
    line_of(16, 102, "mcp: the protocol and the engine", 12.5, "ink", 650),
    word(16, 114, 142, 46, "transport, jsonrpc", "lines and messages", "box"),
    word(168, 114, 142, 46, "era, mcp", "both protocols", "box"),
    word(320, 114, 142, 46, "limits, cancel", "threads and flags", "box"),
    word(472, 114, 142, 46, "observe, metrics", "log and numbers", "box"),
    word(16, 172, 598, 46, "validate", "every argument is checked before a tool sees it", "box"),
    _go("M110 232 V258", "ar33"), _go("M314 232 V258", "ar33"), _go("M518 232 V258", "ar33"),
    word(2, 262, 216, 46, "tools/store", "kv_get, kv_list, kv_put", "acc"),
    word(228, 262, 172, 46, "tools/import", "import_file", "acc"),
    word(410, 262, 216, 46, "tools/disk", "disk_usage", "acc"),
    _go("M110 308 V338", "ar33"), _go("M314 308 V338", "ar33"), _go("M518 308 V338", "ar33"),
    _go("M228 290 L194 338", "ar33"),
    word(2, 342, 216, 46, "Project B: kvstore", "--data DIR", "green"),
    word(228, 342, 172, 46, "Project D: etl", "a file in --root", "green"),
    word(410, 342, 216, 46, "Project C: diskmap", "--root DIR", "green"),
])


# Figure 33.3: two eras (33.2)
def _ch33_eras_figure() -> str:
    def column(x, title, rows, color):
        out = [line_of(x, 16, title, 12.5, "ink", 650), line_of(x, 42, "Client", 11.5),
               f'<text x="{x + 296}" y="42" text-anchor="end" font-size="11.5" fill="var(--svg-muted)">Server</text>',
               f'<path d="M{x + 6} 50 V310 M{x + 290} 50 V310" stroke="var(--divider)" stroke-width="2"/>']
        for y, text, right, strong in rows:
            path = f"M{x + 8} {y} H{x + 286}" if right else f"M{x + 288} {y} H{x + 10}"
            out.append(_go(path, "er33", f"{color}-border" if strong else "arrow"))
            out.append(cline(x + 148, y - 7, text, 11.5, "ink", 650 if strong else 400))
        return "".join(out)
    return _svg("The same tool call in both eras of MCP", 344, "er33", [
        column(2, "Until 2025-11-25: a handshake first", [
            (78, "initialize: version, capabilities", True, True), (112, "version, capabilities, instructions", False, False),
            (146, "notifications/initialized", True, True), (194, "tools/list", True, False), (222, "8 tools", False, False),
            (262, "tools/call", True, False), (290, "result", False, False)], "blue"),
        column(328, "Since 2026-07-28: no handshake", [
            (78, "server/discover + version", True, False), (112, "versions, instructions", False, False),
            (194, "tools/list + version", True, True), (222, "8 tools, good for an hour", False, False),
            (262, "tools/call + version", True, True), (290, "result, complete", False, False)], "acc"),
        line_of(2, 336, "On the left, the connection remembers the version."),
        line_of(328, 336, "On the right, every request says it again."),
    ])


D["a331c0de-0003"] = _ch33_eras_figure()


# Figure 33.4: transports (33.3)
D["a331c0de-0004"] = _svg("Two ways to reach a server", 280, "tr33", [
    line_of(2, 16, "stdio: each client starts its own server", 12.5, "ink", 650),
    word(2, 30, 130, 44, "Client 1", "", "grey"), word(2, 86, 130, 44, "Client 2", "", "grey"),
    _go("M132 48 H226", "tr33"), _go("M230 60 H136", "tr33"), _go("M132 104 H226", "tr33"), _go("M230 116 H136", "tr33"),
    cline(181, 42, "pipes", 11.5), cline(181, 98, "pipes", 11.5),
    word(232, 30, 150, 44, "Server process", "your user account", "blue"),
    word(232, 86, 150, 44, "Server process", "your user account", "blue"),
    line_of(400, 50, "Cancel: send a notification", 12), line_of(400, 70, "The end: close stdin", 12),
    line_of(400, 106, "No port is open, so nobody", 12), line_of(400, 124, "else can connect", 12),
    '<path d="M2 150 H626" stroke="var(--divider)" stroke-width="1"/>',
    line_of(2, 176, "Streamable HTTP: many clients share one server", 12.5, "ink", 650),
    word(2, 190, 130, 34, "Client 1", "", "grey"), word(2, 236, 130, 34, "Client 2", "", "grey"),
    _go("M132 207 H226", "tr33"), _go("M132 253 H226", "tr33"),
    cline(181, 200, "POST", 11.5), cline(181, 246, "POST", 11.5),
    _panel(232, 190, 150, 80, "acc"), cline(307, 220, "One server", 12.5, "ink", 650), cline(307, 240, "POST /mcp", 11.5, "ink", 400, CODE),
    line_of(400, 206, "Cancel: close the response", 12),
    line_of(400, 230, "Check Origin, ask for a login,", 12), line_of(400, 248, "and listen on 127.0.0.1 only,", 12),
    line_of(400, 266, "or any website could call it", 12),
])


# Figure 33.5: from line to reply (33.4)
D["a331c0de-0005"] = _svg("What happens to one line from stdin", 340, "li33", [
    word(2, 10, 148, 46, "read a line", "at most 1 MiB", "blue"), _go("M150 33 H178", "li33"),
    word(184, 10, 148, 46, "parse it", "bad JSON: -32700", "blue"), _go("M332 33 H360", "li33"),
    _panel(366, 10, 260, 46, "warm"), cline(496, 38, "What kind of message is it?", 12.5, "ink", 650),
    _go("M400 56 L110 92", "li33"), _go("M470 56 L322 92", "li33"), _go("M530 56 V92", "li33"),
    _panel(2, 98, 196, 150, "grey"), cline(100, 120, "A notification", 12.5, "ink", 650),
    cline(100, 144, "a cancel: set the flag", 11.5), cline(100, 162, "of that call", 11.5),
    cline(100, 198, "No reply, ever", 11.5, "ink", 650),
    _panel(212, 98, 196, 150, "green"), cline(310, 120, "A quick request", 12.5, "ink", 650),
    cline(310, 144, "ping, tools/list,", 11.5), cline(310, 162, "initialize, discover", 11.5),
    cline(310, 198, "Answered in the loop", 11.5, "ink", 650),
    _panel(422, 98, 204, 150, "acc"), cline(524, 120, "tools/call", 12.5, "ink", 650, CODE),
    cline(524, 144, "wait for a permit", 11.5), cline(524, 162, "run on a blocking thread", 11.5),
    cline(524, 180, "stop after 30 seconds", 11.5), cline(524, 214, "Runs in its own task", 11.5, "ink", 650),
    _go("M310 248 V280", "li33"), _go("M524 248 L420 280", "li33"),
    word(212, 284, 240, 46, "reply queue, 32 places", "one task writes to stdout", "blue"),
    line_of(2, 306, "The loop goes back to", 12), line_of(2, 324, "reading right away.", 12),
])


# Figure 33.6: a full server (33.5)
D["a331c0de-0006"] = _svg("Every permit is taken, and then the user presses Esc", 338, "fu33", [
    line_of(2, 16, "Chapter 24: the reader waits for a permit", 12.5, "ink", 650),
    _panel(2, 28, 270, 92, "grey"), line_of(14, 48, "stdin", 12, "muted", 650),
    word(14, 58, 78, 46, "call 18", "unread", "box"), word(98, 58, 78, 46, "cancel 1", "unread", "warm"), word(182, 58, 78, 46, "call 17", "next", "box"),
    _go("M272 80 H310", "fu33", "svg-red", "4 4"),
    word(316, 56, 120, 48, "Reader", "stopped", "acc"), _go("M436 80 H474", "fu33", "svg-red", "4 4"),
    _panel(480, 28, 146, 92, "blue"), cline(553, 62, "16 tools running", 12.5, "ink", 650), cline(553, 82, "16 of 16 permits", 11.5),
    line_of(2, 144, "The message that would free a permit is stuck behind the call that waits for one.", 12, "red", 650),
    '<path d="M2 164 H626" stroke="var(--divider)" stroke-width="1"/>',
    line_of(2, 192, "Now: the calls wait, and the reader doesn't", 12.5, "ink", 650),
    _panel(2, 204, 98, 92, "grey"), line_of(14, 224, "stdin", 12, "muted", 650), cline(51, 258, "empty", 12, "ink", 650),
    _go("M100 250 H124", "fu33"), word(130, 226, 112, 48, "Reader", "always reading", "green"),
    _go("M242 250 H272", "fu33"),
    _panel(278, 204, 166, 92, "warm"), cline(361, 224, "Queue: 64 places", 12.5, "ink", 650),
    word(290, 236, 68, 46, "call 17", "waits", "box"), word(364, 236, 68, 46, "call 18", "waits", "box"),
    _go("M444 250 H474", "fu33"),
    _panel(480, 204, 146, 92, "blue"), cline(553, 238, "16 tools running", 12.5, "ink", 650), cline(553, 258, "call 1: stop!", 12, "red", 650),
    _go("M186 274 V316 H553 V298", "fu33", "svg-red"), cline(370, 310, "cancel 1", 12, "red", 650),
    line_of(2, 334, "A 65th waiting call is refused at once."),
])


# Figure 33.7: how long a permit lasts (33.5)
D["a331c0de-0007"] = _svg("How long does a timed-out call count?", 276, "pe33", [
    '<path d="M250 26 V236" stroke="var(--svg-red)" stroke-width="1.4" stroke-dasharray="5 4"/>', cline(250, 18, "timeout", 12, "red", 650),
    line_of(2, 48, "Before", 12.5, "ink", 650), line_of(2, 72, "Tool"), line_of(2, 106, "Permit"),
    _panel(90, 56, 520, 24, "acc"), cline(430, 72, "still running, and nobody counts it", 11.5, "ink", 650),
    _panel(90, 90, 160, 24, "blue"), cline(170, 106, "held", 11.5, "ink", 650),
    _panel(256, 90, 354, 24, "grey"), cline(433, 106, "already used by another call", 11.5),
    '<path d="M2 132 H626" stroke="var(--divider)" stroke-width="1"/>',
    line_of(2, 158, "Now", 12.5, "ink", 650), line_of(2, 182, "Tool"), line_of(2, 216, "Permit"),
    _panel(90, 166, 186, 24, "acc"), cline(170, 182, "running", 11.5, "ink", 650),
    _panel(90, 200, 186, 24, "blue"), cline(170, 216, "held", 11.5, "ink", 650),
    line_of(288, 182, "sees the flag and stops", 11.5), line_of(288, 216, "given back when the tool has really stopped", 11.5),
    _go("M90 250 H616", "pe33"), line_of(2, 254, "Time"),
])


# Figure 33.8: three projects as tools (33.6)
D["a331c0de-0008"] = _svg("You choose what to share, and that decides which tools exist", 268, "pl33", [
    line_of(2, 16, "You start it with", 12.5, "muted", 650), line_of(222, 16, "Claude sees", 12.5, "muted", 650), line_of(462, 16, "It can reach", 12.5, "muted", 650),
    _panel(2, 28, 160, 34, "grey"), cline(82, 50, "no options", 12, "ink", 650),
    _panel(222, 28, 188, 34, "grey"), cline(316, 50, "echo, server_info, metrics", 11.5, "ink", 650), line_of(462, 50, "Nothing"),
    _go("M162 45 H216", "pl33"),
    _panel(2, 80, 160, 46, "blue"), cline(82, 108, "--data DIR", 12.5, "ink", 650, CODE),
    word(222, 80, 188, 46, "kv_get, kv_list", "kv_put changes data", "blue"), line_of(462, 108, "One store"), _go("M162 103 H216", "pl33"), _go("M410 103 H456", "pl33"),
    _panel(2, 144, 160, 46, "acc"), cline(82, 172, "--root DIR", 12.5, "ink", 650, CODE),
    word(222, 144, 188, 46, "disk_usage", "only reads", "acc"), line_of(462, 164, "One directory, and"), line_of(462, 180, "nothing outside it"), _go("M162 167 H216", "pl33"), _go("M410 167 H456", "pl33"),
    _panel(2, 208, 160, 46, "green"), cline(82, 236, "both", 12.5, "ink", 650),
    word(222, 208, 188, 46, "import_file", "changes data", "green"), line_of(462, 228, "From that directory"), line_of(462, 244, "into that store"), _go("M162 231 H216", "pl33"), _go("M410 231 H456", "pl33"),
])


# Figure 33.9: inside import_file (33.6)
D["a331c0de-0009"] = _svg("Inside import_file: one flag at the start, one short lock at the end", 250, "im33", [
    word(2, 20, 112, 46, "cancel flag", "from the client", "warm"), _go("M58 66 V92", "im33"),
    word(2, 98, 112, 52, "Source", "reads rows", "acc"), _go("M114 124 H148", "im33"),
    _panel(152, 104, 76, 40, "grey"), cline(190, 129, "256 rows", 11.5, "ink", 650), _go("M228 124 H258", "im33"),
    word(264, 98, 92, 52, "Transform", "nothing yet", "blue"), _go("M356 124 H386", "im33"),
    _panel(390, 104, 76, 40, "grey"), cline(428, 129, "256 rows", 11.5, "ink", 650), _go("M466 124 H496", "im33"),
    word(502, 98, 124, 52, "StoreSink", "put_batch", "acc"),
    _go("M564 150 V184", "im33"),
    word(392, 188, 234, 46, "Mutex&lt;Option&lt;KvEngine&gt;&gt;", "locked for one batch at a time", "green"),
    word(264, 20, 362, 46, "kv_get from another call", "gets its turn between two batches", "blue"), 
    '<path d="M480 66 V94 M480 154 V184" fill="none" stroke="var(--blue-border)" stroke-width="1.6" stroke-dasharray="4 4"/>',
    line_of(2, 198, "When the flag is set, the source returns", 12), line_of(2, 216, "an error. The channels close, and every", 12), line_of(2, 234, "thread ends by itself.", 12),
])


# Figure 33.10: hand-rolled or SDK (33.7)
D["a331c0de-0010"] = _svg("Who writes which part?", 256, "sd33", [
    line_of(160, 16, "Our server", 12.5, "ink", 650), line_of(400, 16, "With the official SDK", 12.5, "ink", 650),
    *[line_of(2, 50 + 40 * i, name, 12, "ink", 600) for i, name in enumerate(
        ["The tools", "Schemas", "Both eras", "Cancellation", "Limits, timeouts"])],
    *[_panel(160, 30 + 40 * i, 226, 30, "acc") for i in range(5)],
    *[cline(273, 50 + 40 * i, text, 11.5, "ink", 650) for i, text in enumerate(
        ["you", "you: validate.rs", "you: era.rs, mcp.rs", "you: cancel.rs", "you: limits.rs"])],
    *[_panel(400, 30 + 40 * i, 226, 30, c) for i, c in enumerate(["acc", "green", "green", "warm", "acc"])],
    *[cline(513, 50 + 40 * i, text, 11.5, "ink", 650) for i, text in enumerate(
        ["you", "from your struct", "the SDK", "the SDK sends it, you check it", "you"])],
    line_of(2, 248, "Orange: your code.  Green: done for you.  Gold: shared."),
])


# Figure 33.11: measurements (33.8)
def _ch33_bench_figure() -> str:
    rows = {row["case"]: float(row["micros"]) for row in _read_csv("ch33_bench.csv")}
    parts = [line_of(2, 16, "Importing one row, in microseconds", 12.5, "ink", 650)]
    for i, (case, label) in enumerate([("import batch 1", "1 row per sync"), ("import batch 16", "16 rows per sync"),
                                       ("import batch 256", "256 rows per sync")]):
        y, value = 28 + i * 32, rows[case]
        width = max(2, value / rows["import batch 1"] * 370)
        parts += [line_of(2, y + 16, label, 12),
                  f'<rect x="140" y="{y}" width="{width:.1f}" height="23" rx="3" fill="var(--{"acc" if i == 2 else "grey"}-border)"/>',
                  line_of(148 + width, y + 16, f"{value:,.0f}", 12, "ink", 700)]
    parts += ['<path d="M2 136 H626" stroke="var(--divider)" stroke-width="1"/>',
              line_of(2, 162, "One call and its reply, in microseconds", 12.5, "ink", 650)]
    for i, (case, label, color) in enumerate([("ours echo", "echo, our server", "acc"), ("sdk echo", "echo, the SDK", "blue"),
                                              ("ours kv_get", "kv_get, our server", "acc"), ("sdk kv_get", "kv_get, the SDK", "blue")]):
        y, value = 174 + i * 30, rows[case]
        width = value / 40 * 370
        parts += [line_of(2, y + 16, label, 12),
                  f'<rect x="140" y="{y}" width="{width:.1f}" height="22" rx="3" fill="var(--{color}-border)"/>',
                  line_of(148 + width, y + 16, f"{value:.1f}", 12, "ink", 700)]
    return _svg("The disk decides how fast an import is", 298, "be33", parts)


D["a331c0de-0011"] = _ch33_bench_figure()


# Figure 33.13: a lock that outlives its owner (33.9)
D["a331c0de-0012"] = _svg("What a killed server leaves behind", 282, "lk33", [
    line_of(2, 16, "Until now: the file is the lock", 12.5, "ink", 650),
    word(2, 28, 150, 48, "Server 1", "creates kvstore.lock", "blue"), _go("M152 52 H196", "lk33"),
    _panel(202, 28, 90, 48, "acc"), cline(247, 56, "SIGKILL", 12.5, "red", 700), _go("M292 52 H334", "lk33"),
    word(340, 28, 120, 48, "the file", "is still there", "warm"), _go("M460 52 H492", "lk33"),
    word(498, 28, 128, 48, "Server 2", "File exists", "acc"),
    line_of(2, 102, "No server can ever open the store again, until somebody deletes the file.", 12, "red", 650),
    '<path d="M2 124 H626" stroke="var(--divider)" stroke-width="1"/>',
    line_of(2, 152, "Now: the operating system holds the lock", 12.5, "ink", 650),
    word(2, 164, 150, 48, "Server 1", "file.try_lock()", "blue"), _go("M152 188 H196", "lk33"),
    _panel(202, 164, 90, 48, "acc"), cline(247, 192, "SIGKILL", 12.5, "red", 700), _go("M292 188 H334", "lk33"),
    word(340, 164, 120, 48, "the file", "no longer locked", "green"), _go("M460 188 H492", "lk33"),
    word(498, 164, 128, 48, "Server 2", "replays the log", "green"),
    line_of(2, 240, "The process is gone, so its files are closed, and a closed file has no lock.", 12, "ink", 650),
    line_of(2, 264, "The write-ahead log from Chapter 17 already kept every value the server had confirmed."),
])


# Figure 33.12: how Claude Code stops a server (33.9)
D["a331c0de-0013"] = _svg("The last half second of a server's life, on macOS and Linux", 218, "st33", [
    _go("M30 90 H620", "st33"),
    '<circle cx="60" cy="90" r="7" fill="var(--blue-border)"/>', cline(60, 60, "SIGINT", 12.5, "ink", 700), cline(60, 114, "0 ms", 11.5),
    '<circle cx="162" cy="90" r="7" fill="var(--warm-border)"/>', cline(162, 60, "SIGTERM", 12.5, "ink", 700), cline(162, 114, "100 ms", 11.5),
    '<circle cx="570" cy="90" r="7" fill="var(--svg-red)"/>', cline(570, 60, "SIGKILL", 12.5, "red", 700), cline(570, 114, "500 ms", 11.5),
    line_of(60, 28, "Each signal is sent only if the process is still running.", 12),
    _panel(2, 140, 306, 66, "grey"), line_of(14, 162, "A server with a lot to clean up", 12.5, "ink", 650), line_of(14, 184, "has to handle the signal and hurry.", 12),
    _panel(320, 140, 306, 66, "green"), line_of(332, 162, "Project F", 12.5, "ink", 650), line_of(332, 184, "ends at the first signal. Confirmed writes are safe.", 12),
])


# Figure 33.14: the capstone is complete (33.10)
D["a331c0de-0014"] = ("<h1>Project F is complete, and every project has found its place</h1>"
    + band("What Claude can now do",
           box("Remember", "<b>kv_put</b>, <b>kv_get</b> and <b>kv_list</b>, in Project B's crash-safe store", "acc"),
           box("Measure", "<b>disk_usage</b>, with Project C's parallel scanner", "acc"),
           box("Load", "<b>import_file</b>, with Project D's pipeline, into Project B", "acc"))
    + DOWN + band("What keeps it safe",
           box("Bounds", "Only the directories you name, with checked arguments", "blue"),
           box("Limits", "16 tools at once, 64 waiting, 30 seconds each", "blue"),
           box("Control", "A scan or an import can be canceled, and it really stops", "acc"))
    + DOWN + band("What proves it",
           box("39 tests", "One kills the server; others use a client we didn't write", "acc"),
           box("Logs and metrics", "Every call leaves a record, as in Chapter 32", "blue"),
           box("Claude Code", "Connects with the newest protocol", "acc"))
    + '<div class="s" style="margin-top:10px">Orange marks what this chapter added. Projects A and E are here too: A taught us the shape, and E reads the archives for C and D.</div>')


# =============================================================================
# Chapter 34: Real-World Rust Systems and Case Studies
# =============================================================================

_LINE = '<path d="M2 {} H626" stroke="var(--divider)" stroke-width="1"/>'

# Figure 34.1: concept map (34.0)
D["a341c0de-0001"] = "<h1>Chapter 34 at a glance: what others built, and what you can learn from it</h1>" + DOWN.join([
    band("Four systems (34.1 to 34.4)",
         box("Linux", "New Rust drivers in an old C kernel", "blue"),
         box("Firecracker", "Small virtual machines for strangers", "blue"),
         box("Cloudflare", "Replacing a proxy while it runs", "blue"),
         box("Discord", "A cache without pauses", "blue")),
    band("The same three questions for each",
         box("The problem", "What didn't work before?", "acc"),
         box("What Rust did", "And what the design did", "acc"),
         box("What Rust didn't do", "Every system had a bad day", "acc")),
    band("Back to your own code (34.5 to 34.7)",
         box("Dependencies", "What you get with each crate", "warm"),
         box("Mistakes", "Eight to avoid, and 56 places we checked", "warm"),
         box("Supply chain", "An attack, a cooldown and an audit", "warm")),
    band("And then (34.8)", box("Where to go from here", "Work, community, and a first step for each interest", "green")),
])


# Figure 34.2: Rust in the kernel (34.1)
D["a341c0de-0002"] = _svg("A Rust driver never touches C directly", 292, "ke34", [
    word(2, 60, 120, 60, "Driver", "safe Rust", "green"),
    _go("M122 90 H162", "ke34"), cline(142, 80, "safe", 11.5),
    word(168, 60, 150, 60, "Abstractions", "reviewed by hand", "acc"),
    _go("M318 90 H368", "ke34"), cline(343, 80, "unsafe", 11.5, "red", 650),
    word(374, 60, 110, 60, "Bindings", "from bindgen", "warm"),
    _go("M484 90 H514", "ke34"), word(520, 60, 106, 60, "C kernel", "mutex, ...", "grey"),
    _go("M62 60 V24 H429 V54", "ke34", "svg-red", "5 4"), cline(246, 16, "forbidden", 12.5, "red", 700),
    _LINE.format(150),
    line_of(2, 178, "The same layers in Project E (Chapter 25)", 12.5, "ink", 650),
    word(2, 194, 120, 60, "Projects C, D", "safe Rust", "green"), _go("M122 224 H162", "ke34"),
    word(168, 194, 150, 60, "archive", "Compressor, Drop", "acc"), _go("M318 224 H368", "ke34"),
    word(374, 194, 110, 60, "zstd-sys", "from bindgen", "warm"), _go("M484 224 H514", "ke34"),
    word(520, 194, 106, 60, "libzstd", "C", "grey"),
    line_of(2, 282, "If the orange layer is right, safe code above it can't cause undefined behavior."),
])


# Figure 34.3: the Binder race (34.1)
D["a341c0de-0003"] = _svg("Where can the item be?", 306, "bi34", [
    line_of(2, 16, "The comment's two cases", 12.5, "ink", 650),
    _panel(2, 28, 250, 54, "green"), line_of(14, 50, "1. In the owner's list", 12, "ink", 650), line_of(14, 68, "We hold its lock, so nobody interferes"),
    _panel(268, 28, 250, 54, "green"), line_of(280, 50, "2. In no list", 12, "ink", 650), line_of(280, 68, "Nothing to remove, so nothing to break"),
    _LINE.format(104),
    line_of(2, 130, "The third case", 12.5, "red", 650),
    line_of(2, 164, "Thread A", 12, "ink", 650), line_of(2, 228, "Thread B", 12, "ink", 650),
    word(76, 142, 96, 44, "lock", "", "blue"), word(180, 142, 130, 44, "move items", "to a local list", "blue"),
    word(318, 142, 96, 44, "unlock", "", "warm"), word(422, 142, 204, 44, "work through local list", "without the lock", "acc"),
    word(422, 206, 96, 44, "lock", "still works", "blue"), word(526, 206, 100, 44, "remove(item)", "unsafe", "acc"),
    _go("M576 206 V190", "bi34", "svg-red"),
    line_of(76, 232, "Both threads now change the same pointers", 12, "red", 650),
    line_of(2, 278, "The fix: take the items straight off the original list, always under its lock.", 12, "ink", 650),
    line_of(2, 298, "Then the third case can't happen, and the comment is true again."),
])


# Figure 34.4: VMM memory overhead (34.2), values from the NSDI 2020 paper
def _ch34_overhead_figure() -> str:
    parts = []
    for i, (name, note, value, color) in enumerate([
            ("Firecracker", "Rust", 3, "acc"), ("Cloud Hypervisor", "Rust", 13, "blue"), ("QEMU", "C", 131, "grey")]):
        y, width = 8 + i * 48, value / 131 * 400
        parts += [line_of(2, y + 15, name, 12.5, "ink", 650), line_of(2, y + 31, note),
                  f'<rect x="140" y="{y}" width="{width:.1f}" height="32" rx="3" fill="var(--{color}-border)"/>',
                  line_of(150 + width, y + 21, f"{value} MB", 12.5, "ink", 700)]
    parts.append(line_of(2, 172, "With 1,000 virtual machines on one host, that's about 3 GB, 13 GB or 131 GB."))
    return _svg("What each virtual machine costs before it does anything", 182, "ov34", parts)


D["a341c0de-0004"] = _ch34_overhead_figure()


# Figure 34.5: Firecracker's walls (34.2)
D["a341c0de-0005"] = _svg("Each wall expects the one before it to fail", 290, "wa34", [
    _panel(2, 4, 400, 280, "grey"), line_of(16, 26, "The host's Linux kernel", 12.5, "ink", 650),
    _panel(26, 40, 352, 222, "blue"), line_of(40, 62, "The jailer: its own directory, no privileges", 12.5, "ink", 650),
    _panel(50, 76, 304, 164, "acc"), line_of(64, 98, "Firecracker: one process for each guest", 12.5, "ink", 650),
    _panel(74, 112, 256, 106, "warm"), line_of(88, 134, "KVM: the processor keeps it apart", 12.5, "ink", 650),
    _panel(98, 148, 208, 52, "box"), cline(202, 170, "The guest", 12.5, "ink", 650), cline(202, 188, "its own kernel, and unknown code", 11.5),
    line_of(420, 100, "If a guest gets out of here,", 12, "ink", 650), line_of(420, 118, "it's inside one small process"),
    line_of(420, 134, "that serves only this guest."),
    line_of(420, 176, "If it controls that process,", 12, "ink", 650), line_of(420, 194, "it may make only a few system"),
    line_of(420, 210, "calls, as a user without rights."),
    line_of(420, 252, "Then it still has to break", 12, "ink", 650), line_of(420, 270, "the host's kernel."),
])


# Figure 34.6: connection pools (34.3)
def _ch34_pool_figure() -> str:
    parts = [line_of(2, 16, "Processes: every worker has its own pool", 12.5, "ink", 650)]
    for i, (note, color) in enumerate([("connected", "green"), ("must connect", "acc"), ("must connect", "acc")]):
        y = 28 + i * 46
        parts += [word(2, y, 100, 38, f"Worker {i + 1}", "", "blue"), _go(f"M102 {y + 19} H132", "po34"),
                  word(138, y, 118, 38, f"pool {i + 1}", "", color), cline(197, y + 32, note, 11),
                  _go(f"M256 {y + 19} L300 {84 + i * 8}", "po34", "svg-acc" if i else "arrow", "4 4" if i else "")]
    parts += [word(306, 66, 96, 52, "Website", "", "grey"),
              line_of(420, 80, "Three connections,", 12, "ink", 650), line_of(420, 98, "and three handshakes"),
              _LINE.format(176), line_of(2, 204, "Threads: one pool for all", 12.5, "ink", 650)]
    for i in range(3):
        y = 216 + i * 34
        parts += [word(2, y, 100, 28, f"Thread {i + 1}", "", "blue"), _go(f"M102 {y + 14} L132 {256 + i * 8}", "po34")]
    parts += [word(138, 238, 118, 52, "one pool", "shared, Send + Sync", "green"), _go("M256 264 H300", "po34"),
              word(306, 238, 96, 52, "Website", "", "grey"),
              line_of(420, 256, "One connection,", 12, "ink", 650), line_of(420, 274, "used again and again")]
    return _svg("Three requests for the same website, one after another", 320, "po34", parts)


D["a341c0de-0006"] = _ch34_pool_figure()


# Figure 34.7: FL1 to FL2 (34.3)
D["a341c0de-0007"] = _svg("How a system changes while it runs", 262, "mi34", [
    line_of(2, 16, "Step 1: new modules in the old system", 12.5, "ink", 650),
    word(2, 30, 90, 46, "Request", "", "grey"), _go("M92 53 H126", "mi34"),
    _panel(132, 28, 290, 50, "grey"), line_of(146, 58, "FL1", 13, "ink", 700),
    word(190, 34, 104, 38, "Lua modules", "", "grey"), word(304, 34, 108, 38, "Rust modules", "", "acc"),
    line_of(440, 50, "Every module is written", 12), line_of(440, 68, "once, and used at once", 12),
    _LINE.format(102),
    line_of(2, 130, "Step 2: the new system first, the old one as a fallback", 12.5, "ink", 650),
    word(2, 146, 90, 46, "Request", "", "grey"), _go("M92 169 H126", "mi34"),
    _panel(132, 144, 200, 50, "acc"), cline(232, 166, "FL2", 13, "ink", 700), cline(232, 184, "Can I handle this?", 11.5),
    _go("M332 169 H396", "mi34"), cline(362, 160, "yes", 12, "ink", 650), word(402, 146, 100, 46, "Answer", "", "green"),
    _go("M232 194 V222", "mi34", "arrow", "4 4"), line_of(242, 214, "no: pass it on unchanged", 12, "ink", 650),
    _panel(132, 226, 200, 32, "grey"), cline(232, 247, "FL1", 13, "ink", 700), _go("M332 242 H452 V198", "mi34", "arrow", "4 4"),
    line_of(466, 226, "This path gets", 12), line_of(466, 244, "quieter every month", 12),
])


# Figure 34.8: unwrap or keep the last good one (34.3)
D["a341c0de-0008"] = _svg("A file with 201 features, and a limit of 200", 288, "lg34", [
    word(2, 96, 124, 50, "features", "201 lines", "warm"), _go("M126 121 H156", "lg34"),
    word(162, 96, 124, 50, "parse(text)", "Err(TooMany)", "blue"),
    _go("M286 110 L330 58", "lg34"), _go("M286 134 L330 190", "lg34"),
    line_of(336, 16, "With unwrap()", 12.5, "red", 700),
    word(336, 32, 130, 50, "panic", "the thread ends", "acc"), _go("M466 57 H490", "lg34"),
    word(496, 32, 130, 50, "no answers", "until it's repaired", "acc"),
    line_of(336, 106, "One bad file stops all requests", 12, "red", 650),
    line_of(336, 152, "With ?", 12.5, "ink", 700),
    word(336, 168, 130, 50, "keep 60", "the last good file", "green"), _go("M466 193 H490", "lg34"),
    word(496, 168, 130, 50, "answers", "slightly out of date", "green"),
    line_of(336, 242, "And an error in the log, for a person to read", 12, "ink", 650),
    line_of(2, 276, "Both notice the problem. Only the second one has decided what to do about it."),
])


# Figure 34.9: collector and ownership (34.4), a sketch without measured values
def _ch34_latency(base: int, spikes: bool) -> str:
    path = f"M90 {base}"
    for i in range(4):
        x = 90 + i * 130
        path += f" L{x + 104} {base}" + (f" L{x + 114} {base - 58} L{x + 124} {base}" if spikes else "")
    return path + " H616"


D["a341c0de-0009"] = _svg("How long does a request take?", 262, "gc34", [
    line_of(2, 16, "Go: a collector looks for unused memory", 12.5, "ink", 650),
    f'<path d="{_ch34_latency(98, True)}" fill="none" stroke="var(--svg-acc)" stroke-width="2.4"/>',
    line_of(2, 102, "Latency"),
    *[cline(204 + i * 130, 118, f"{2 * (i + 1)} min", 11.5) for i in range(4)],
    line_of(220, 34, "each time, it looks through the whole cache", 12),
    _LINE.format(138),
    line_of(2, 166, "Rust: memory goes when its owner goes", 12.5, "ink", 650),
    f'<path d="{_ch34_latency(204, False)}" fill="none" stroke="var(--green-border)" stroke-width="2.4"/>',
    line_of(2, 208, "Latency"),
    *[f'<path d="M{100 + i * 24} 212 V219" stroke="var(--svg-blue)" stroke-width="2"/>' for i in range(22)],
    line_of(90, 244, "Each mark: one entry leaves the cache, and its memory is free at once"),
])


# Figure 34.10: request coalescing (34.4)
D["a341c0de-0010"] = _svg("Many callers, one query", 300, "co34", [
    cline(60, 16, "Caller 1", 12.5, "ink", 650), cline(170, 16, "Caller 2", 12.5, "ink", 650),
    cline(280, 16, "Caller 3", 12.5, "ink", 650), cline(424, 16, "Coalescer", 12.5, "ink", 650), cline(574, 16, "Database", 12.5, "ink", 650),
    *[f'<path d="M{x} 26 V292" stroke="var(--svg-stroke)" stroke-width="1" stroke-dasharray="3 4"/>' for x in (60, 170, 280, 424, 574)],
    _panel(412, 44, 24, 178, "acc"),
    _go("M60 52 H408", "co34"), line_of(296, 46, "row 7, please", 11.5, "ink", 650),
    _go("M436 74 H558", "co34", "svg-acc"), cline(499, 66, "load row 7", 11.5, "ink", 650),
    _go("M170 100 H408", "co34"), line_of(296, 94, "row 7, please", 11.5),
    _go("M280 130 H408", "co34"), line_of(296, 124, "row 7, please", 11.5),
    _panel(562, 66, 24, 112, "blue"),
    line_of(446, 118, "2 and 3 wait", 11.5), line_of(446, 134, "for the same cell", 11.5),
    _go("M562 176 H440", "co34", "svg-acc"), cline(505, 170, "the row", 11.5, "ink", 650),
    _go("M412 196 H64", "co34"), _go("M412 206 H174", "co34"), _go("M412 216 H284", "co34"),
    line_of(66, 188, "one shared row", 11.5, "ink", 650),
    line_of(436, 250, "The last caller is", 11.5, "ink", 650), line_of(436, 266, "done: no cell left", 11.5),
])


# Figure 34.11: outside crates per project (34.5)
def _ch34_dependency_figure() -> str:
    rows = sorted(_read_csv("ch34_dependencies.csv"), key=lambda row: row["project"])
    parts = [line_of(150, 14, "Crates from outside"), line_of(438, 14, "Build scripts"), line_of(538, 14, "Proc macros")]
    for i, row in enumerate(rows):
        letter, name = row["project"].split("-")
        y, count = 24 + i * 34, int(row["crates"])
        width = count / 125 * 230
        parts += [line_of(2, y + 17, f"{letter.upper()}: {name}", 12.5, "ink", 650),
                  f'<rect x="150" y="{y}" width="{width:.1f}" height="24" rx="3" fill="var(--{"acc" if letter == "f" else "blue"}-border)"/>',
                  line_of(158 + width, y + 17, str(count), 12.5, "ink", 700),
                  cline(474, y + 17, row["build_scripts"], 12.5, "ink", 650), cline(574, y + 17, row["proc_macros"], 12.5, "ink", 650)]
    parts.append(line_of(2, 252, "Build scripts and procedural macros run on your computer while you compile (28.5)."))
    return _svg("How much code do you get from other people?", 262, "de34", parts)


D["a341c0de-0011"] = _ch34_dependency_figure()


# Figure 34.12: unwrap and expect in the six projects (34.6)
def _ch34_panic_figure() -> str:
    groups = [("A lock is poisoned", 21, "Another thread panicked first", "acc"),
              ("A value is missing", 14, "It's set before this code can run", "blue"),
              ("A slice has the wrong size", 9, "The size is written next to it: [0..4]", "blue"),
              ("A String refuses text", 5, "It never does", "blue"),
              ("A worker thread panicked", 4, "There's no result to use", "acc"),
              ("Something else", 3, "Each with its reason in the message", "grey")]
    parts = []
    for i, (name, count, why, color) in enumerate(groups):
        y = 4 + i * 36
        parts += [line_of(2, y + 17, name, 12.5, "ink", 650),
                  f'<rect x="188" y="{y}" width="{count * 8}" height="24" rx="3" fill="var(--{color}-border)"/>',
                  line_of(196 + count * 8, y + 17, str(count), 12.5, "ink", 700), line_of(392, y + 17, why)]
    parts.append(line_of(2, 240, "Orange: only after another panic. Blue: only if our own code has a bug."))
    return _svg("What would have to happen for our projects to panic?", 250, "pa34", parts)


D["a341c0de-0012"] = _ch34_panic_figure()


# Figure 34.13: the arrayref attack and a cooldown (34.7)
D["a341c0de-0013"] = _svg("August 20, 2026: the attack on arrayref", 268, "ar34", [
    line_of(2, 16, "Without a cooldown", 12.5, "ink", 650),
    _go("M60 92 H616", "ar34"),
    '<rect x="90" y="62" width="344" height="30" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(262, 82, "cargo update may choose 0.3.10", 12, "ink", 650),
    cline(90, 110, "7:15", 12, "ink", 650), cline(90, 126, "published", 11.5),
    cline(434, 110, "8:41", 12, "ink", 650), cline(434, 126, "deleted, after 86 minutes", 11.5),
    line_of(2, 88, "UTC"),
    _LINE.format(148),
    line_of(2, 176, "With global-min-publish-age = &quot;3 days&quot;", 12.5, "ink", 650),
    _go("M60 226 H616", "ar34"),
    '<rect x="90" y="196" width="470" height="30" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    '<rect x="90" y="196" width="9" height="30" fill="var(--acc-border)"/>',
    cline(325, 216, "Cargo ignores 0.3.10", 12, "ink", 650),
    line_of(80, 244, "Aug 20", 12, "ink", 650), cline(560, 244, "Aug 23", 12, "ink", 650),
    line_of(80, 260, "the whole attack fits into the orange line", 11.5), cline(560, 260, "long gone", 11.5),
])


# Figure C.1: the whole book (Conclusion)
D["a341c0de-0014"] = ("<h1>The whole way</h1>" + DOWN.join([
    band("Part I: Foundations", box("Ownership, types, traits, errors", "The rules, and why they exist", "blue"),
         box("Project A: textkit", "A library with a thin program on top", "acc")),
    band("Part II: Memory and the operating system", box("Layout, unsafe, files, sockets", "What's under the rules", "blue"),
         box("Project B: kvstore", "Keeps your data through a crash", "acc")),
    band("Part III: Concurrency", box("Threads, channels, atomics, async", "Many things at once", "blue"),
         box("Projects C and D", "A parallel scanner and a pipeline", "acc")),
    band("Part IV: Interop and platforms", box("C, linking, no_std", "Beyond Rust and beyond the operating system", "blue"),
         box("Project E: archive", "A safe wrapper around C code", "acc")),
    band("Part V: Production systems", box("Security, speed, tests, traces", "Ready for the bad day", "blue"),
         box("Project F: the MCP server", "B, C and D, in the hands of Claude", "green")),
]))
