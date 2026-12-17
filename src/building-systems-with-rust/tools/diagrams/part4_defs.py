"""Part IV diagrams (Chapters 25 to 27), keyed by figure id."""

from part1_defs import CODE, DOWN, band, box, checks, later, line_of, marker
from part2_defs import cline, word, word2
from part3_defs import word3

D = {}


# Chapter 25: Concept map (25.0)
D["a251c4e3-10f5"] = "<h1>Chapter 25 at a glance: Foreign Function Interface (FFI) and safe C wrappers</h1>" + DOWN.join([
    band("Declaring and matching the C ABI (25.1 and 25.2)",
         box("unsafe extern &quot;C&quot;", "Edition 2024 unsafe extern blocks, safe fn vs unsafe fn, #[unsafe(no_mangle)]", "blue"),
         box("Calling conventions &amp; #[repr(C)]", "Platform register ABIs (SysV/AAPCS64/Win64) and C-compatible struct/enum layout", "blue")),
    band("Types and memory across the boundary (25.3 and 25.4)",
         box("C types, CStr &amp; opaque handles", "core::ffi primitives, c&quot;...&quot; literals, CString NUL checks, PhantomPinned handles", "acc"),
         box("Allocator-matched ownership", "Borrow vs C-owned malloc/free vs Rust Box::into_raw; never mix allocators", "acc")),
    band("Reverse calls and unwinding discipline (25.5 and 25.6)",
         box("Callback trampolines", "Bridge stateful Rust closures via extern &quot;C&quot; fn + void *user_data", "warm"),
         box("Panics across FFI", "extern &quot;C&quot; aborts; catch_unwind returns error codes; C-unwind bridges C++", "warm")),
    band("Put it together (25.7 and 25.8)",
         box("Safe FFI wrapper design", "NonNull + Drop + Send/!Sync + post-error state resets hiding all unsafe", "grey"),
         box("Project E: archive (zstd)", "Safe Zstandard wrapper over zstd-sys with streaming Read/Write and callbacks", "green")),
])


# Chapter 25: Rust <-> C FFI call sequence & Edition 2024 unsafe extern "C" (25.1)
D["b252d5f4-21a6"] = """<h1>Edition 2024 FFI declarations: unchecked signatures at compile time, resolved by the linker</h1>
<svg viewBox="0 0 628 308" width="628" height="308">""" + marker("e25") + "".join([
    # Left column: Rust crate
    '<rect x="2" y="8" width="268" height="226" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(136, 28, "Rust Crate (Edition 2024)", 11.4, "ink", 700),
    word2(14, 40, 244, 58, "unsafe extern &quot;C&quot; { ... }", "safe fn ffi_add_u32(u32, u32) -&gt; u32;", "unsafe fn ffi_cstr_len(*const c_char);", "acc"),
    word2(14, 108, 244, 54, "Call sites in Rust", "ffi_add_u32(19, 23) // no unsafe!", "unsafe { ffi_cstr_len(s.as_ptr()) }", "box"),
    word2(14, 170, 244, 54, "Rust -&gt; C export", "#[unsafe(no_mangle)]", "pub extern &quot;C&quot; fn rust_mul_u32(...)", "green"),

    # Middle: Linker
    '<rect x="284" y="54" width="68" height="134" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(318, 96, "Linker", 11, "ink", 700),
    cline(318, 114, "matches", 9.6, "muted"),
    cline(318, 128, "symbol", 9.6, "muted"),
    cline(318, 142, "names", 9.6, "muted"),
    cline(318, 160, "NO type", 9.4, "ink", 700),
    cline(318, 174, "check!", 9.4, "ink", 700),

    # Right column: C object / static lib
    '<rect x="366" y="8" width="260" height="226" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    cline(496, 28, "Compiled C Library (libffi_lab.a)", 11.4, "ink", 700),
    word2(378, 40, 236, 58, "c/ffi_lab.h + c/ffi_lab.c", "uint32_t ffi_add_u32(uint32_t, uint32_t);", "size_t ffi_cstr_len(const char *s);", "box"),
    word2(378, 108, 236, 54, "Object symbol table", "T _ffi_add_u32", "T _ffi_cstr_len (unmangled)", "box"),
    word2(378, 170, 236, 54, "C calling into Rust", "extern uint32_t rust_mul_u32(...);", "calls unmangled Rust symbol", "green"),

    # Arrows across linker
    '<path d="M258 68 H282" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#e25)"/>',
    '<path d="M352 68 H376" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#e25)"/>',
    '<path d="M376 196 H354" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#e25)"/>',
    '<path d="M284 196 H260" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#e25)"/>',

    # Bottom warning banner
    '<rect x="2" y="246" width="624" height="54" rx="4" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.4"/>',
    line_of(14, 267, "Why Edition 2024 requires unsafe extern:", 10.6, "ink", 700),
    line_of(250, 267, "the linker checks symbol names, never parameter types or return sizes.", 10.2, "ink"),
    line_of(14, 286, "Declaring a wrong signature (e.g., u32 instead of u64) compiles and links, then corrupts registers at runtime!", 9.8, "muted"),
]) + "</svg>"


# Chapter 25: Calling conventions & ABI register map (25.2)
D["c253e6a5-32b7"] = """<h1>Platform C calling conventions: why extern &quot;C&quot; agrees on registers while &quot;Rust&quot; does not</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + "".join([
    line_of(2, 16, "Call: ffi_make_event(id: u32, level: i32, latency_ms: f64) -&gt; FfiEvent (16 bytes)", 10.8, "ink", 700, CODE),

    # Row 1: System V AMD64 (Linux / macOS x86-64)
    '<rect x="2" y="28" width="624" height="74" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 47, "System V AMD64 (Linux &amp; macOS x86-64)", 10.8, "ink", 700),
    word(14, 56, 134, 38, "Arg 1 (id)", "edi", "box"),
    word(156, 56, 134, 38, "Arg 2 (level)", "esi", "box"),
    word(298, 56, 146, 38, "Arg 3 (latency)", "xmm0", "box"),
    word(452, 56, 162, 38, "Return (16B)", "rax + xmm0", "green"),

    # Row 2: AAPCS64 (Apple silicon & Linux AArch64)
    '<rect x="2" y="112" width="624" height="74" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(14, 131, "AAPCS64 (macOS Apple silicon &amp; Linux ARM64)", 10.8, "ink", 700),
    word(14, 140, 134, 38, "Arg 1 (id)", "w0", "box"),
    word(156, 140, 134, 38, "Arg 2 (level)", "w1", "box"),
    word(298, 140, 146, 38, "Arg 3 (latency)", "d0", "box"),
    word(452, 140, 162, 38, "Return (16B)", "x0 + x1", "green"),

    # Row 3: Windows x64
    '<rect x="2" y="196" width="624" height="74" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    line_of(14, 215, "Windows x64 (MSVC / MinGW — 32-byte shadow space on stack)", 10.8, "ink", 700),
    word(14, 224, 134, 38, "Arg 1 (id)", "ecx", "box"),
    word(156, 224, 134, 38, "Arg 2 (level)", "edx", "box"),
    word(298, 224, 146, 38, "Arg 3 (latency)", "xmm2 (slot 3!)", "box"),
    word(452, 224, 162, 38, "Return (&gt;8B)", "hidden sret ptr in rcx", "acc"),

    # Footer note
    '<rect x="2" y="280" width="624" height="32" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 300, "extern &quot;C&quot; selects the host C ABI automatically. extern &quot;system&quot; matches Win32 stdcall on 32-bit x86 Windows and &quot;C&quot; elsewhere.", 9.5, "muted"),
]) + "</svg>"


# Chapter 25: Struct layout byte grid: repr(Rust) vs repr(C) (25.2)
D["d254f7b6-43c8"] = """<h1>Struct layout across FFI: #[repr(Rust)] may reorder fields; #[repr(C)] matches C offsetof</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + "".join([
    # Top: repr(Rust)
    line_of(2, 18, "Default #[repr(Rust)] struct RustEvent { tag: u8, latency_ms: f64, id: u32 } (may reorder)", 10, "ink", 700, CODE),
    '<rect x="2" y="28" width="288" height="44" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(146, 48, "latency_ms: f64 (8 B)", 10.4, "ink", 700, CODE),
    cline(146, 63, "bytes 0..8 (moved first!)", 9.2, "muted"),
    '<rect x="290" y="28" width="144" height="44" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(362, 48, "id: u32 (4 B)", 10.4, "ink", 700, CODE),
    cline(362, 63, "bytes 8..12", 9.2, "muted"),
    '<rect x="434" y="28" width="44" height="44" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(456, 48, "tag", 9.8, "ink", 700, CODE),
    cline(456, 63, "12", 8.8, "muted"),
    '<rect x="478" y="28" width="148" height="44" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4" stroke-dasharray="4 3"/>',
    cline(552, 48, "pad (3 B)", 10, "muted", 650),
    cline(552, 63, "total = 16 B (ABI unstable!)", 9.2, "muted"),

    '<path d="M2 94 H626" stroke="var(--divider)" stroke-width="1"/>',

    # Bottom: repr(C) FfiEvent matching C header
    line_of(2, 116, "#[repr(C)] struct FfiEvent { id: u32, level: i32, latency_ms: f64 }  — exact match with c/ffi_lab.h", 10.4, "ink", 700, CODE),
    '<rect x="2" y="128" width="156" height="48" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(80, 149, "id: u32 (4 B)", 10.6, "ink", 700, CODE),
    cline(80, 165, "offset 0..4", 9.2, "muted"),
    '<rect x="158" y="128" width="156" height="48" rx="3" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(236, 149, "level: i32 (4 B)", 10.6, "ink", 700, CODE),
    cline(236, 165, "offset 4..8", 9.2, "muted"),
    '<rect x="314" y="128" width="312" height="48" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(470, 149, "latency_ms: f64 (8 B)", 10.6, "ink", 700, CODE),
    cline(470, 165, "offset 8..16  |  size_of == ffi_event_size() == 16", 9.2, "muted"),

    # Byte ruler
    line_of(4, 192, "0", 9, "muted", 600, CODE),
    line_of(156, 192, "4", 9, "muted", 600, CODE),
    line_of(312, 192, "8", 9, "muted", 600, CODE),
    line_of(610, 192, "16", 9, "muted", 600, CODE),

    # Verification callout
    '<rect x="2" y="206" width="624" height="72" rx="4" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    line_of(14, 226, "Runtime layout assertion in ch25/abi.rs:", 10.6, "ink", 700),
    line_of(14, 246, "assert_eq!(size_of::&lt;FfiEvent&gt;(), ffi_event_size());          // 16 == 16", 10, "ink", 600, CODE),
    line_of(14, 265, "assert_eq!(offset_of!(FfiEvent, latency_ms), ffi_event_latency_offset()); // 8 == 8", 10, "ink", 600, CODE),
]) + "</svg>"


# Chapter 25: Strings across the boundary: Rust &str vs C const char* (25.3)
D["e255a8c7-54d9"] = """<h1>Strings across FFI: length-prefixed UTF-8 in Rust vs NUL-terminated bytes in C</h1>
<svg viewBox="0 0 628 308" width="628" height="308">""" + marker("s25") + "".join([
    # Left panel: Rust &str / String
    '<rect x="2" y="8" width="298" height="196" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(151, 28, "Rust &amp;str / String", 11.4, "ink", 700),
    word(16, 40, 126, 44, "Fat pointer", "ptr | len = 6", "box"),
    '<path d="M142 62 H166" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#s25)"/>',
    '<rect x="168" y="42" width="120" height="40" rx="3" fill="var(--box-bg)" stroke="var(--blue-border)" stroke-width="1.3"/>',
    cline(228, 60, "r u s t \\0 !", 10, "ink", 650, CODE),
    cline(228, 74, "interior NUL OK!", 8.8, "muted"),
    line_of(16, 108, "• Guaranteed valid UTF-8", 10, "ink"),
    line_of(16, 128, "• O(1) length stored in header", 10, "ink"),
    line_of(16, 148, "• No trailing NUL terminator", 10, "ink"),
    line_of(16, 168, "• Interior 0x00 bytes are legal", 10, "ink"),
    line_of(16, 190, "Passing &amp;str directly -&gt; improper_ctypes!", 9.4, "ink", 650, CODE),

    # Right panel: C const char* / CStr / CString
    '<rect x="328" y="8" width="298" height="196" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(477, 28, "C const char * / CStr / CString", 11.4, "ink", 700),
    word(342, 40, 100, 44, "Thin ptr", "ptr (8 B)", "box"),
    '<path d="M442 62 H466" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#s25)"/>',
    '<rect x="468" y="42" width="144" height="40" rx="3" fill="var(--box-bg)" stroke="var(--acc-border)" stroke-width="1.3"/>',
    cline(540, 60, "r u s t  0x00", 10, "ink", 650, CODE),
    cline(540, 74, "stops at first NUL", 8.8, "muted"),
    line_of(342, 108, "• Arbitrary non-zero bytes (not UTF-8)", 10, "ink"),
    line_of(342, 128, "• O(n) strlen scan until 0x00 byte", 10, "ink"),
    line_of(342, 148, "• c&quot;ready&quot; -&gt; zero-alloc &amp;&#39;static CStr", 10, "ink"),
    line_of(342, 168, "• CString::new rejects interior \\0!", 10, "ink"),
    line_of(342, 190, "CStr::from_ptr(p).to_string_lossy()", 9.4, "ink", 650, CODE),

    # Bottom conversion table strip
    '<rect x="2" y="218" width="624" height="82" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.3"/>',
    word(14, 230, 190, 58, "Static literal -&gt; C", "c&quot;hello&quot;.as_ptr() (0 alloc)", "green"),
    word(218, 230, 192, 58, "Runtime &amp;str -&gt; C", "CString::new(s)? -&gt; as_ptr()", "blue"),
    word(424, 230, 190, 58, "C *const c_char -&gt; Rust", "check null -&gt; CStr::from_ptr", "warm"),
]) + "</svg>"


# Chapter 25: Opaque C structs vs c_void (25.3)
D["f256b9d8-65ea"] = """<h1>Opaque C handles: typed zero-sized structs beat raw *mut c_void</h1>
<svg viewBox="0 0 628 264" width="628" height="264">""" + "".join([
    # Left: raw c_void hazard
    '<rect x="2" y="8" width="298" height="248" rx="5" fill="var(--warm-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    cline(151, 28, "Weakly typed: *mut c_void", 11.2, "ink", 700),
    word2(16, 42, 270, 58, "Both handles have identical type!", "let cctx: *mut c_void = create_cctx();", "let dctx: *mut c_void = create_dctx();", "box"),
    word2(16, 112, 270, 60, "Silent catastrophe compiles!", "ZSTD_freeDCtx(cctx); // WRONG TYPE!", "Compiler accepts it -&gt; heap corruption", "acc"),
    word(16, 184, 270, 58, "Zero compiler help", "No distinction between unrelated C structs", "grey"),

    # Right: Nomicon opaque struct pattern
    '<rect x="328" y="8" width="298" height="248" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(477, 28, "Type-safe opaque struct (Nomicon)", 11.2, "ink", 700),
    word3(342, 42, 270, 74, "#[repr(C)] pub struct ZSTD_CCtx", "_data: (),", "_marker: PhantomData&lt;(*mut u8,", "  PhantomPinned)&gt; // !Send !Sync !Unpin", "box"),
    word2(342, 126, 270, 54, "Distinct pointer types", "*mut ZSTD_CCtx  !=  *mut ZSTD_DCtx", "Passing cctx to freeDCtx -&gt; E0308!", "green"),
    word(342, 190, 270, 52, "Never dereferenced in Rust", "Always wrapped in NonNull&lt;T&gt; + Drop", "blue"),
]) + "</svg>"


# Chapter 25: Ownership across language boundaries (25.4)
D["0257cae9-76fb"] = """<h1>Ownership across allocators: whoever allocates a buffer must be the one to free it</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + marker("o25") + "".join([
    # Pattern 1: Borrowed
    '<rect x="2" y="8" width="198" height="224" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(101, 28, "1. Borrowed Slice", 11, "ink", 700),
    word(14, 40, 174, 48, "Rust owns buffer", "&amp;[u8] / &amp;mut [u8]", "box"),
    '<path d="M101 88 V116" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#o25)"/>',
    word(14, 120, 174, 48, "C reads/writes", "(ptr, len) during call", "box"),
    word(14, 178, 174, 42, "No free in C", "Rust drops normally", "green"),

    # Pattern 2: C owns / allocates
    '<rect x="215" y="8" width="198" height="224" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(314, 28, "2. C Allocates", 11, "ink", 700),
    word(227, 40, 174, 48, "C calls malloc()", "ffi_alloc_greeting()", "box"),
    '<path d="M314 88 V116" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#o25)"/>',
    word(227, 120, 174, 48, "Rust wraps NonNull", "CAllocatedString", "box"),
    word(227, 178, 174, 42, "Drop calls C free()", "ffi_free_string(ptr)", "green"),

    # Pattern 3: Rust owns / allocates
    '<rect x="428" y="8" width="198" height="224" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(527, 28, "3. Rust Allocates", 11, "ink", 700),
    word(440, 40, 174, 48, "Rust boxes value", "Box::into_raw(b)", "box"),
    '<path d="M527 88 V116" fill="none" stroke="var(--warm-border)" stroke-width="1.6" marker-end="url(#o25)"/>',
    word(440, 120, 174, 48, "C holds opaque *", "passes back later", "box"),
    word(440, 178, 174, 42, "Rust reclaims", "Box::from_raw(ptr)", "green"),

    # Bottom golden rule banner
    '<rect x="2" y="244" width="624" height="60" rx="4" fill="var(--grey-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    line_of(14, 265, "NEVER cross allocators!", 10.8, "ink", 700),
    line_of(162, 265, "Freeing a C malloc() pointer with Rust Box::from_raw() — or freeing a Rust Box with C free() —", 9.8, "ink"),
    line_of(14, 285, "corrupts heap metadata (e.g., jemalloc / mimalloc / Windows UCRT Debug vs Release CRT heaps) and causes immediate UB.", 9.6, "muted"),
]) + "</svg>"


# Chapter 25: Callback trampoline sequence with void *user_data (25.5)
D["1258dbfa-870c"] = """<h1>Bridging Rust closures to C callbacks: extern &quot;C&quot; fn trampoline + void *user_data</h1>
<svg viewBox="0 0 628 332" width="628" height="332">""" + marker("cb25") + "".join([
    # Three vertical swimlanes
    cline(98, 22, "Rust Caller", 11.4, "ink", 700),
    cline(314, 22, "C Library (ffi_visit_chunks)", 11.4, "ink", 700),
    cline(530, 22, "extern &quot;C&quot; trampoline&lt;F&gt;", 11.4, "ink", 700),
    '<path d="M98 32 V288" stroke="var(--blue-border)" stroke-width="1.5" stroke-dasharray="4 3"/>',
    '<path d="M314 32 V288" stroke="var(--warm-border)" stroke-width="1.5" stroke-dasharray="4 3"/>',
    '<path d="M530 32 V288" stroke="var(--acc-border)" stroke-width="1.5" stroke-dasharray="4 3"/>',

    # Step 1: Build TrampolineState on stack
    word2(10, 42, 176, 56, "1. Stack TrampolineState", "callback: &amp;mut on_chunk", "error: None", "blue"),

    # Arrow 1 -> 2
    '<path d="M186 70 H222" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#cb25)"/>',
    word2(226, 42, 176, 56, "2. Enter C loop", "cb = trampoline::&lt;F&gt;", "user_data = &amp;raw mut state", "warm"),

    # Arrow 2 -> 3 (from C lifeline cleanly to trampoline box)
    '<path d="M314 134 H438" fill="none" stroke="var(--warm-border)" stroke-width="1.7" marker-end="url(#cb25)"/>',
    cline(376, 124, "3. cb(ptr, len, ctx)", 9.2, "ink", 650, CODE),
    word3(442, 102, 178, 74, "4. Reconstruct &amp; call", "cast user_data -&gt; &amp;mut State", "slice::from_raw_parts", "call (state.callback)(bytes)", "acc"),

    # Arrow 3 -> 2 return 0 or 1
    '<path d="M442 204 H406" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#cb25)"/>',
    word2(226, 176, 176, 56, "5. Check status code", "0 =&gt; next chunk", "!= 0 =&gt; stop early!", "warm"),

    # Arrow 2 -> 1 return to Rust caller
    '<path d="M226 254 H190" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#cb25)"/>',
    word2(10, 226, 176, 56, "6. Return Result&lt;(), E&gt;", "if state.error =&gt; Err(e)", "else =&gt; Ok(())", "green"),

    # Bottom note
    '<rect x="2" y="294" width="624" height="30" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 313, "Why a trampoline? Capturing closures are structs with environment fields — they cannot coerce to bare C function pointers!", 9.6, "muted"),
]) + "</svg>"


# Chapter 25: Panic unwinding across FFI (25.6)
D["2259ec0b-981d"] = """<h1>Panics at the FFI boundary: extern &quot;C&quot; aborts, catch_unwind shields, C-unwind bridges C++</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + marker("p25") + "".join([
    # Column 1: Bare extern "C"
    '<rect x="2" y="8" width="198" height="232" rx="5" fill="var(--warm-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    cline(101, 28, "1. Bare extern &quot;C&quot;", 10.8, "ink", 700),
    word(14, 42, 174, 44, "Rust callback panics!", "panic!(&quot;boom&quot;)", "acc"),
    '<path d="M101 86 V114" fill="none" stroke="var(--svg-red)" stroke-width="1.7" marker-end="url(#p25)"/>',
    word(14, 118, 174, 48, "Hits extern &quot;C&quot;", "Non-unwinding ABI", "box"),
    '<path d="M101 166 V186" fill="none" stroke="var(--svg-red)" stroke-width="1.7" marker-end="url(#p25)"/>',
    word(14, 190, 174, 40, "PROCESS ABORTS", "Rust 1.81+: no UB, fatal!", "acc"),

    # Column 2: catch_unwind shield (RECOMMENDED for C)
    '<rect x="215" y="8" width="198" height="232" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(314, 28, "2. catch_unwind Shield", 10.8, "ink", 700),
    word(227, 42, 174, 44, "Rust callback panics!", "inside closure", "acc"),
    '<path d="M314 86 V114" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#p25)"/>',
    word(227, 118, 174, 48, "catch_unwind()", "Saves msg; returns -1", "green"),
    '<path d="M314 166 V186" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#p25)"/>',
    word(227, 190, 174, 40, "C sees error -1", "Host stays alive cleanly!", "blue"),

    # Column 3: extern "C-unwind"
    '<rect x="428" y="8" width="198" height="232" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(527, 28, "3. extern &quot;C-unwind&quot;", 10.8, "ink", 700),
    word(440, 42, 174, 44, "Rust panic or C++ throw", "Unwinding ABI", "box"),
    '<path d="M527 86 V114" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#p25)"/>',
    word(440, 118, 174, 48, "Unwinds foreign stack", "Runs C++ &amp; Rust Drop", "box"),
    '<path d="M527 166 V186" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#p25)"/>',
    word(440, 190, 174, 40, "Needs unwind tables", "C++ interop / longjmp UB!", "warm"),

    # Footer
    '<rect x="2" y="252" width="624" height="52" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 272, "Rust 1.100 Reference rule: Rust panic -&gt; extern &quot;C&quot; aborts cleanly; C++ throw -&gt; extern &quot;C&quot; is still UB!", 10, "ink", 700),
    line_of(14, 291, "Forced unwinding (Windows longjmp, glibc pthread_exit) across Rust frames with Drop is always UB.", 9.6, "muted"),
]) + "</svg>"


# Chapter 25: Before vs After: Raw C calls vs Layered Safe Wrapper (25.7)
D["325afd1c-a92e"] = """<h1>Safe FFI wrapper design: confining every C invariant behind one audited Rust type</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + "".join([
    # Left: Before (Raw C API scattered)
    '<rect x="2" y="8" width="298" height="296" rx="5" fill="var(--warm-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    cline(151, 28, "Before: Raw C API in app code", 11.2, "ink", 700),
    word2(16, 42, 270, 56, "Forget NULL check?", "ZSTD_createDCtx() -&gt; NULL -&gt; UB!", "Every caller must check", "acc"),
    word2(16, 106, 270, 56, "Early ? return leaks handle!", "ZSTD_freeDCtx() skipped on Err", "or called twice -&gt; double-free!", "acc"),
    word2(16, 170, 270, 56, "Reuse after C error?", "zstd.h documents UB unless reset!", "Nothing stops app from retrying", "acc"),
    word2(16, 234, 270, 56, "Shared across two threads?", "*mut ZSTD_DCtx data race!", "No Send/!Sync guardrails", "acc"),

    # Right: After (Safe RAII wrapper)
    '<rect x="328" y="8" width="298" height="296" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(477, 28, "After: Safe Rust Wrapper (Decompressor)", 11.2, "ink", 700),
    word2(342, 42, 270, 56, "NonNull&lt;ZSTD_DCtx&gt; in new()", "NULL -&gt; Err(AllocationFailed)", "Never null once constructed", "box"),
    word2(342, 106, 270, 56, "RAII Drop impl", "ZSTD_freeDCtx runs exactly once", "Even on ? return or panic unwind", "box"),
    word2(342, 170, 270, 56, "Auto-reset on C error", "Calls ZSTD_DCtx_reset before Err", "Errored C state never escapes!", "box"),
    word2(342, 234, 270, 56, "unsafe impl Send + !Sync", "&amp;mut self enforces exclusivity", "Zero unsafe in caller crates!", "blue"),
]) + "</svg>"


# Chapter 25: ZSTD_inBuffer / ZSTD_outBuffer cursor handshake (25.8)
D["425b0e2d-ba3f"] = """<h1>Streaming Zstandard across FFI: ZSTD_inBuffer and ZSTD_outBuffer cursor updates</h1>
<svg viewBox="0 0 628 292" width="628" height="292">""" + marker("zb25") + "".join([
    # Left: Input slice + ZSTD_inBuffer
    '<rect x="2" y="8" width="212" height="196" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(108, 28, "ZSTD_inBuffer (#[repr(C)])", 10.6, "ink", 700),
    word2(14, 40, 188, 56, "Borrowed &amp;[u8] input", "src: input.as_ptr()", "size: input.len() | pos: 0", "box"),
    '<rect x="14" y="108" width="112" height="34" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.4"/>',
    cline(70, 129, "consumed (0..pos)", 9.2, "ink", 650),
    '<rect x="126" y="108" width="76" height="34" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4"/>',
    cline(164, 129, "unread", 9.2, "muted"),
    line_of(14, 162, "C advances pos &lt;= size", 9.6, "ink", 650),
    line_of(14, 180, "Rust slices &amp;input[pos..]", 9.4, "muted", 600, CODE),

    # Center: ZSTD_decompressStream
    '<path d="M214 96 H244" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#zb25)"/>',
    '<rect x="248" y="34" width="132" height="144" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(314, 60, "ZSTD_decompress", 10.4, "ink", 700, CODE),
    cline(314, 75, "Stream()", 10.4, "ink", 700, CODE),
    line_of(258, 102, "Mutates &amp;mut out", 9.4, "ink"),
    line_of(258, 118, "and &amp;mut in_buf", 9.4, "ink"),
    line_of(258, 142, "Returns usize:", 9.4, "ink", 650),
    line_of(258, 158, "0=done, &gt;0=hint", 9.2, "muted"),
    '<path d="M380 96 H410" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#zb25)"/>',

    # Right: Output slice + ZSTD_outBuffer
    '<rect x="414" y="8" width="212" height="196" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(520, 28, "ZSTD_outBuffer (#[repr(C)])", 10.6, "ink", 700),
    word2(426, 40, 188, 56, "Borrowed &amp;mut [u8] output", "dst: out.as_mut_ptr()", "size: out.len() | pos: 0", "box"),
    '<rect x="426" y="108" width="128" height="34" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.4"/>',
    cline(490, 129, "written (0..pos)", 9.2, "ink", 650),
    '<rect x="554" y="108" width="60" height="34" rx="3" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4"/>',
    cline(584, 129, "free", 9.2, "muted"),
    line_of(426, 162, "C advances pos &lt;= size", 9.6, "ink", 650),
    line_of(426, 180, "Valid bytes: &amp;out[..pos]", 9.4, "muted", 600, CODE),

    # Footer
    '<rect x="2" y="218" width="624" height="66" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 239, "Error check: if ZSTD_isError(rc) != 0 -&gt; decode ZSTD_getErrorName(rc) via CStr::from_ptr &amp; reset DCtx!", 9.8, "ink", 700),
    line_of(14, 260, "Zero copies across FFI: Rust lends stack/heap slice pointers strictly for the duration of one C call.", 9.6, "muted"),
]) + "</svg>"


# Chapter 25: Project E layered FFI architecture (25.8)
D["525c1f3e-cb40"] = """<h1>Project E (project-e-archive): layered safe FFI crate wrapping libzstd 1.5.7</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + marker("pe25") + "".join([
    # Layer 1: Safe Rust Public Facade
    '<rect x="2" y="8" width="624" height="72" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(14, 26, "Layer 3 — Safe Public Rust Facade (src/lib.rs) — Zero unsafe in callers!", 10.6, "ink", 700),
    word(14, 34, 144, 38, "One-shot API", "compress &amp; inspect_frame", "box"),
    word(168, 34, 144, 38, "Encoder / Decoder", "std::io::Write &amp; Read", "box"),
    word(322, 34, 144, 38, "Callback API", "panic-safe closures", "box"),
    word(476, 34, 138, 38, "ArchiveError", "thiserror + Zstd CStr", "box"),

    '<path d="M314 80 V102" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#pe25)"/>',

    # Layer 2: Audited FFI Modules
    '<rect x="2" y="106" width="624" height="92" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    line_of(14, 124, "Layer 2 — Audited Internal Unsafe Boundary (crates/project-e-archive/src/)", 10.6, "ink", 700),
    word2(14, 132, 144, 56, "error.rs", "ZSTD_isError()", "CStr::from_ptr()", "box"),
    word2(168, 132, 144, 56, "frame.rs", "getFrameContentSize", "findFrameCompressed", "box"),
    word2(322, 132, 144, 56, "stream.rs", "NonNull CCtx/DCtx", "Drop + auto-reset", "box"),
    word2(476, 132, 138, 56, "callback.rs", "extern &quot;C&quot; fn +", "catch_unwind()", "box"),

    '<path d="M314 198 V220" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#pe25)"/>',

    # Layer 1: zstd-sys + C lib
    '<rect x="2" y="224" width="624" height="78" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 243, "Layer 1 — Raw FFI Bindings &amp; Compiled C Library (zstd-sys 2.0.16, default-features = false)", 10.6, "ink", 700),
    word(14, 252, 290, 40, "Pre-generated bindings_zstd.rs", "No libclang / bindgen needed in CI", "box"),
    word(320, 252, 294, 40, "Bundled Zstandard 1.5.7 C99 source", "Compiled by cc on macOS, Linux &amp; Windows", "box"),
]) + "</svg>"


# Chapter 25: Project E callback decompression pipeline (25.8)
D["625d204f-dc51"] = """<h1>Project E callback pipeline: pull compressed bytes and push decompressed chunks safely</h1>
<svg viewBox="0 0 628 274" width="628" height="274">""" + marker("pc25") + "".join([
    # Left: Read closure + trampoline
    '<rect x="2" y="10" width="184" height="176" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(94, 30, "1. Read Side", 10.8, "ink", 700),
    word2(14, 42, 160, 56, "read_trampoline&lt;R&gt;", "extern &quot;C&quot; fn", "catch_unwind(on_read)", "box"),
    word2(14, 108, 160, 66, "Return contract", "&gt;0: bytes read | 0: EOF", "-2: io_err | -1: panic!", "warm"),

    # Arrow 1 -> 2
    '<path d="M186 98 H216" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#pc25)"/>',

    # Middle: Decompressor loop
    '<rect x="220" y="10" width="188" height="176" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(314, 30, "2. Streaming Loop", 10.8, "ink", 700),
    word3(232, 42, 164, 72, "decompress_via_callbacks", "Fixed in_buf + out_buf", "Decompressor::", "decompress_chunk()", "box"),
    word(232, 124, 164, 50, "Truncated check", "EOF mid-frame =&gt; Err!", "warm"),

    # Arrow 2 -> 3
    '<path d="M408 98 H438" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#pc25)"/>',

    # Right: Write closure + trampoline
    '<rect x="442" y="10" width="184" height="176" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(534, 30, "3. Write Side", 10.8, "ink", 700),
    word2(454, 42, 160, 56, "write_trampoline&lt;W&gt;", "extern &quot;C&quot; fn", "catch_unwind(on_write)", "box"),
    word2(454, 108, 160, 66, "Return contract", "0: continue", "2: io_err | -1: panic!", "warm"),

    # Bottom recovery strip
    '<rect x="2" y="202" width="624" height="62" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 223, "After the loop exits, decompress_with_closures inspects ReadState &amp; WriteState:", 10, "ink", 700),
    line_of(14, 243, "panic_msg -&gt; Err(CallbackPanicked(msg))  |  io_err -&gt; Err(Io(e))  |  otherwise Ok(total_bytes)", 9.6, "ink", 600, CODE),
]) + "</svg>"


# Chapter 25: Project E launch milestone card (25.8)
D["725e3150-ed62"] = (
    "<h1>Project E launched (project-e-archive): safe Zstandard FFI crate</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Built in Chapter 25 (NEW!)</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">Planned for Chapter 26</div></div>'
    + checks(
        box("Opaque Handles &amp; RAII", "<b>Compressor</b> (<b>ZSTD_CCtx</b>) &amp; <b>Decompressor</b> (<b>ZSTD_DCtx</b>) with <b>NonNull</b>, <b>Drop</b>, <b>Send + !Sync</b>, auto-reset", "acc"),
        later("build.rs Linking Modes", "Static bundled C build vs dynamic system <b>libzstd</b> via <b>pkg-config</b> feature"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("Frame Sizing &amp; Streaming", "<b>inspect_frame</b> (<b>ZSTD_getFrameContentSize</b>), <b>Encoder&lt;W&gt;</b>, <b>Decoder&lt;R&gt;</b>, panic-safe <b>callback</b> trampolines", "acc"),
        later("Plugs Into Projects C &amp; D", "Archive sizing in <b>diskmap</b> (Project C) + streaming <b>.zst</b> ETL source in <b>etl</b> (Project D)"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="row" style="margin-top:10px">'
    + box("Chapter 25 Verification", "6 unit tests + 1 !Sync compile_fail doctest · libzstd 1.5.7 · Builds cleanly on macOS, Linux &amp; Windows", "green")
    + "</div>"
    + '<div class="s" style="margin-top:10px">Orange marks Chapter 25 additions; dashed marks Chapter 26 linking and integration work.</div>'
)
