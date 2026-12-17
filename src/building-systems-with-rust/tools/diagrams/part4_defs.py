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
        later("build.rs Linking Modes", "Bundled C build vs the system's own <b>libzstd</b>, via a <b>pkg-config</b> feature"),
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


# Chapter 26: Concept map (26.0)
D["a261c4e5-10f6"] = "<h1>Chapter 26 at a glance: linking, binary formats, LTO, and procedural macros</h1>" + DOWN.join([
    band("Crate outputs and linking models (26.1 and 26.2)",
         box("Crate types", "bin, rlib, dylib, cdylib, staticlib &amp; proc-macro — metadata vs C ABI", "blue"),
         box("Static vs dynamic linking", "Single binaries vs shared .so/.dylib/.dll, crt-static &amp; build.rs directives", "blue")),
    band("Binary containers and optimization (26.3 and 26.4)",
         box("ELF, Mach-O &amp; PE/COFF", "Code/data sections, PLT/GOT, LC_LOAD_DYLIB, IAT &amp; magic header inspection", "acc"),
         box("Symbols &amp; LTO", "Hidden visibility, dead-code stripping, ThinLocal/Thin/Fat LTO &amp; strip", "acc")),
    band("Exports, compile-time plugins &amp; shipping (26.5 to 26.7)",
         box("Shared C libraries &amp; proc-macros", "C-ABI cdylib facades &amp; syn/quote derive, attribute, and function-like macros", "warm"),
         box("Deployment &amp; distribution", "Linux musl/glibc, macOS @rpath/universal, Windows /MT &amp; split-debuginfo", "warm")),
    band("Put it together (26.8)",
         box("Project E milestone COMPLETE", "Bundled or system libzstd; plugs into Project C (sizing) &amp; Project D (.zst ETL)", "green")),
])


# Chapter 26: Six crate types + real 16.3 KiB cdylib vs 18.1 MiB staticlib (26.1)
D["b262d5f6-21a7"] = """<h1>Rust crate types: compiler metadata artifacts vs C-ABI native library outputs</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + "".join([
    # Left group: Rust-to-Rust artifacts
    '<rect x="2" y="8" width="302" height="218" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(153, 28, "Rust-to-Rust (embeds rustc metadata)", 10.6, "ink", 700),
    word2(14, 40, 278, 54, "rlib (default lib)", "Static Rust archive (.rlib) for cargo crates", "Consumed by rustc for static bins &amp; staticlibs", "box"),
    word2(14, 102, 278, 54, "dylib", "Dynamic Rust library (.so / .dylib / .dll)", "Requires exact same rustc version (unstable ABI)", "box"),
    word2(14, 164, 278, 54, "proc-macro", "Host-platform dynamic compiler plugin", "Loaded by rustc itself during macro expansion!", "acc"),

    # Right group: Foreign / C-ABI artifacts
    '<rect x="324" y="8" width="302" height="218" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(475, 28, "C-ABI Native Outputs (for C/C++/Python)", 10.6, "ink", 700),
    word2(336, 40, 278, 54, "cdylib  (measured: 16.3 KiB!)", "Shared library (.so / .dylib / .dll)", "Dead-strips unused std; exports only C symbols", "box"),
    word2(336, 102, 278, 54, "staticlib  (measured: 18.1 MiB!)", "Native static archive (.a / .lib)", "Bundles std .o files; final C linker dead-strips", "box"),
    word2(336, 164, 278, 54, "bin (default executable)", "Standalone runnable program (ELF/Mach-O/PE)", "Links all rlibs &amp; native libs into one binary", "warm"),

    # Bottom real measurement note
    '<rect x="2" y="238" width="624" height="66" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.3"/>',
    line_of(14, 259, "Real measurement (Rust 1.100.0, macOS Apple silicon, -O on 1 exported extern &quot;C&quot; fn):", 10, "ink", 700),
    line_of(14, 279, "cdylib = 16,736 bytes (1 symbol: _public_add)  |  staticlib = 18,932,216 bytes (unlinked std objects)", 9.6, "ink", 600, CODE),
]) + "</svg>"


# Chapter 26: Static vs dynamic linking side-by-side (26.2)
D["c263e6a7-32b8"] = """<h1>Static vs dynamic linking: compile-time bundling vs runtime shared-library loading</h1>
<svg viewBox="0 0 628 308" width="628" height="308">""" + marker("lk26") + "".join([
    # Left: Static linking
    '<rect x="2" y="8" width="298" height="292" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(151, 28, "Static Linking (.a / .lib / .rlib)", 11, "ink", 700),
    word(16, 42, 128, 44, "app.o", "Your Rust code", "box"),
    word(158, 42, 128, 44, "libzstd.a", "Bundled C objects", "acc"),
    '<path d="M80 86 L136 116" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#lk26)"/>',
    '<path d="M222 86 L166 116" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#lk26)"/>',
    word2(16, 120, 270, 56, "Self-contained executable", "All zstd machine code copied in", "Dead-code stripped + cross-LTO ready", "green"),
    word3(16, 188, 270, 98, "Trade-offs", "+ Zero missing-.so / version skew", "+ Instant startup; 1 file to copy", "- Larger binary; rebuild to patch C lib", "grey"),

    # Right: Dynamic linking
    '<rect x="328" y="8" width="298" height="292" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(477, 28, "Dynamic Linking (.so / .dylib / .dll)", 11, "ink", 700),
    word(342, 42, 128, 44, "app binary", "PLT / IAT stubs", "box"),
    word(484, 42, 128, 44, "libzstd.so.1", "Installed on OS", "acc"),
    '<path d="M406 86 L462 116" fill="none" stroke="var(--warm-border)" stroke-width="1.6" marker-end="url(#lk26)"/>',
    '<path d="M548 86 L492 116" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#lk26)"/>',
    word2(342, 120, 270, 56, "OS Loader (ld.so / dyld / PE)", "Resolves @rpath / $ORIGIN at launch", "Shares read-only code pages in RAM", "blue"),
    word3(342, 188, 270, 98, "Trade-offs", "+ Smaller binary; OS security patches", "+ Shared memory across processes", "- SONAME / DLL-hell runtime failures!", "grey"),
]) + "</svg>"


# Chapter 26: build.rs linking pipeline (26.2)
D["d264f7b8-43c9"] = """<h1>How Cargo build.rs steers rustc and the system linker via cargo:: directives</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("br26") + "".join([
    # Step 1: build.rs
    '<rect x="2" y="10" width="196" height="190" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(100, 30, "1. build.rs (host bin)", 10.6, "ink", 700),
    word2(14, 42, 172, 66, "Detects features/env", "CARGO_FEATURE_*", "cc::Build or pkg-config", "box"),
    word2(14, 118, 172, 70, "Prints to stdout", "cargo::rustc-link-lib", "cargo::rustc-cfg", "acc"),

    '<path d="M198 105 H224" fill="none" stroke="var(--warm-border)" stroke-width="1.7" marker-end="url(#br26)"/>',

    # Step 2: Cargo -> rustc
    '<rect x="228" y="10" width="184" height="190" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(320, 30, "2. Cargo -&gt; rustc", 10.6, "ink", 700),
    word2(240, 42, 160, 66, "Passes compiler flags", "--cfg archive_link_mode", "--check-cfg ...", "box"),
    word2(240, 118, 160, 70, "Passes linker flags", "-L native=OUT_DIR", "-l static=zstd / dylib", "box"),

    '<path d="M412 105 H438" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#br26)"/>',

    # Step 3: System Linker
    '<rect x="442" y="10" width="184" height="190" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(534, 30, "3. System Linker", 10.6, "ink", 700),
    word2(454, 42, 160, 66, "ld / lld / link.exe", "Resolves C + Rust", "symbol tables", "box"),
    word2(454, 118, 160, 70, "Emits final artifact", "Verified executable", "or shared library", "green"),

    # Footer
    '<rect x="2" y="214" width="624" height="64" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 235, "Always emit cargo::rerun-if-changed / cargo::rerun-if-env-changed — otherwise Cargo re-runs build.rs", 9.8, "ink", 700),
    line_of(14, 255, "on every file edit! Modern double-colon cargo:: syntax (Rust 1.77+) also checks cfg typos via rustc-check-cfg.", 9.5, "muted"),
]) + "</svg>"


# Chapter 26: Executable formats: ELF vs Mach-O vs PE/COFF (26.3)
D["e265a8c9-54da"] = """<h1>Executable container anatomy: ELF (Linux), Mach-O (macOS), and PE/COFF (Windows)</h1>
<svg viewBox="0 0 628 326" width="628" height="326">""" + "".join([
    # Column 1: ELF (Linux)
    '<rect x="2" y="8" width="198" height="260" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(101, 28, "ELF (Linux / BSD)", 11, "ink", 700),
    word(14, 38, 174, 40, "Magic: 7F 45 4C 46", "\\x7fELF + class 64-bit", "acc"),
    word(14, 84, 174, 40, ".text &amp; .rodata", "RX code + R constants", "box"),
    word(14, 130, 174, 40, ".data &amp; .bss", "RW globals + zero-init", "box"),
    word(14, 176, 174, 40, ".plt / .got / .dynamic", "DT_NEEDED + $ORIGIN", "warm"),
    word(14, 222, 174, 38, "Inspect tools", "readelf · objdump · ldd", "grey"),

    # Column 2: Mach-O (macOS)
    '<rect x="215" y="8" width="198" height="260" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(314, 28, "Mach-O (macOS)", 11, "ink", 700),
    word(227, 38, 174, 40, "Magic: CF FA ED FE", "MH_MAGIC_64 (or FAT)", "acc"),
    word(227, 84, 174, 40, "__TEXT (__text)", "RX code + __unwind_info", "box"),
    word(227, 130, 174, 40, "__DATA / __DATA_CONST", "RW globals + GOT ptrs", "box"),
    word(227, 176, 174, 40, "__LINKEDIT + Load Cmds", "LC_LOAD_DYLIB + @rpath", "warm"),
    word(227, 222, 174, 38, "Inspect tools", "otool -L · nm · lipo", "grey"),

    # Column 3: PE/COFF (Windows)
    '<rect x="428" y="8" width="198" height="260" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(527, 28, "PE/COFF (Windows)", 11, "ink", 700),
    word(440, 38, 174, 40, "Magic: 4D 5A (MZ)", "DOS stub -&gt; PE\\0\\0 hdr", "acc"),
    word(440, 84, 174, 40, ".text &amp; .rdata", "RX code + R constants", "box"),
    word(440, 130, 174, 40, ".data &amp; .pdata", "RW globals + SEH unwind", "box"),
    word(440, 176, 174, 40, ".idata (IAT) &amp; .edata", "DLL imports &amp; exports", "warm"),
    word(440, 222, 174, 38, "Inspect tools", "dumpbin /dependents", "grey"),

    # Footer
    '<rect x="2" y="280" width="624" height="38" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 303, "Live CI check in ch26/formats.rs: opens std::env::current_exe() and verifies Mach-O on macOS, ELF on Linux, PE on Windows!", 9.5, "ink", 650),
]) + "</svg>"


# Chapter 26: Dynamic symbol resolution (PLT / GOT / IAT) (26.3)
D["f266b9da-65eb"] = """<h1>How dynamic calls cross library boundaries: PLT/Stubs and GOT/IAT indirection</h1>
<svg viewBox="0 0 628 268" width="628" height="268">""" + marker("pt26") + "".join([
    # Step 1: Call site in .text
    word2(2, 34, 152, 76, "1. Caller (.text)", "call ZSTD_version@PLT", "(read-only RX code)", "blue"),
    '<path d="M154 72 H184" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#pt26)"/>',

    # Step 2: PLT / Stub
    word2(188, 34, 134, 76, "2. PLT / Stub", "jmp *GOT[slot]", "(tiny jump pad)", "warm"),
    '<path d="M322 72 H352" fill="none" stroke="var(--warm-border)" stroke-width="1.7" marker-end="url(#pt26)"/>',

    # Step 3: GOT / IAT
    word2(356, 34, 124, 76, "3. GOT / IAT", "Patched ptr -&gt;", "0x7f..a400", "acc"),
    '<path d="M480 72 H508" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#pt26)"/>',

    # Step 4: Shared lib
    word2(512, 34, 114, 76, "4. libzstd.so", "Actual C fn", "body runs!", "green"),

    # Dynamic loader arrow patching GOT
    '<rect x="148" y="144" width="372" height="54" rx="4" fill="var(--grey-bg)" stroke="var(--acc-border)" stroke-width="1.4"/>',
    cline(334, 166, "OS Dynamic Loader (ld.so / dyld / Windows Loader)", 10.2, "ink", 700),
    cline(334, 184, "Patches GOT / IAT with ASLR address (then RELRO marks read-only!)", 9.2, "muted"),
    '<path d="M418 144 V114" fill="none" stroke="var(--acc-border)" stroke-width="1.6" stroke-dasharray="4 3" marker-end="url(#pt26)"/>',

    # Footer
    '<rect x="2" y="212" width="624" height="48" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.2"/>',
    line_of(14, 232, "Why indirection? Sharing one read-only .text page across processes requires position-independent code (PIC):", 9.8, "ink", 700),
    line_of(14, 249, "only the tiny per-process GOT/IAT table is patched for each process&#39;s randomized ASLR load address.", 9.4, "muted"),
]) + "</svg>"


# Chapter 26: Symbol visibility & dead-code stripping in cdylib (26.4)
D["0267caeb-76fc"] = """<h1>Symbol visibility in cdylib: only explicit C exports survive dead-code stripping</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + marker("sv26") + "".join([
    # Left: Rust crate source
    '<rect x="2" y="8" width="264" height="232" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(134, 28, "Crate Source (cdylib)", 10.8, "ink", 700),
    word2(12, 40, 244, 58, "#[unsafe(no_mangle)] extern &quot;C&quot;", "fn public_add(a: u32, b: u32)", "Explicit public C ABI root", "green"),
    word2(12, 106, 244, 58, "pub fn rust_helper() / internal()", "Mangled, default hidden visibility", "Inlined or kept internal only", "warm"),
    word2(12, 172, 244, 58, "Unused std &amp; dependency code", "Unreachable from any C root", "Marked dead by linker GC!", "grey"),

    # Arrow through linker GC
    '<path d="M266 124 H356" fill="none" stroke="var(--acc-border)" stroke-width="1.9" marker-end="url(#sv26)"/>',
    cline(311, 102, "-dead_strip", 9.2, "ink", 700, CODE),
    cline(311, 115, "--gc-sections", 8.8, "muted", 600, CODE),

    # Right: Output libmylib.dylib
    '<rect x="360" y="8" width="266" height="232" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(493, 28, "Final libmylib.dylib (16.3 KiB)", 10.8, "ink", 700),
    word2(372, 42, 242, 66, "Exported Symbols (nm -gU)", "0000000000000330 T _public_add", "(ONLY 1 global symbol!)", "acc"),
    word2(372, 122, 242, 102, "Why minimal exports matter", "• Smaller attack &amp; ABI surface", "• Faster dynamic loader startup", "box"),

    # Footer
    '<rect x="2" y="250" width="624" height="38" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 273, "Use #[unsafe(export_name = &quot;...&quot;)] to rename a C symbol cleanly while keeping idiomatic Rust names internally.", 9.6, "muted"),
]) + "</svg>"


# Chapter 26: LTO spectrum (26.4)
D["1268dbfc-870d"] = """<h1>Link-Time Optimization (LTO) spectrum: build speed vs cross-crate inlining</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + "".join([
    # 4 columns across 628px
    '<rect x="2" y="10" width="149" height="232" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.4"/>',
    cline(76, 30, "lto = &quot;off&quot;", 10.6, "ink", 700, CODE),
    word2(10, 42, 133, 58, "Scope", "Each CGU alone", "Zero cross-CGU", "box"),
    word2(10, 108, 133, 58, "Link time", "Fastest", "dev builds", "green"),
    word2(10, 174, 133, 58, "Runtime", "Missed inlines", "largest binary", "warm"),

    '<rect x="161" y="10" width="149" height="232" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(235, 30, "lto = false", 10.6, "ink", 700, CODE),
    word2(169, 42, 133, 58, "Scope (default)", "ThinLocal LTO", "within own crate", "box"),
    word2(169, 108, 133, 58, "Link time", "Fast", "release default", "green"),
    word2(169, 174, 133, 58, "Runtime", "Good local opts", "no dep inlining", "blue"),

    '<rect x="320" y="10" width="149" height="232" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(394, 30, "lto = &quot;thin&quot;", 10.6, "ink", 700, CODE),
    word2(328, 42, 133, 58, "Scope (sweet spot)", "Whole dep graph", "in parallel!", "acc"),
    word2(328, 108, 133, 58, "Link time", "Moderate", "multicore scale", "green"),
    word2(328, 174, 133, 58, "Runtime", "Near-fat speed", "great size drop", "green"),

    '<rect x="479" y="10" width="147" height="232" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(552, 30, "lto = &quot;fat&quot;", 10.6, "ink", 700, CODE),
    word2(487, 42, 131, 58, "Scope (max)", "Single LLVM IR", "module for all", "acc"),
    word2(487, 108, 131, 58, "Link time", "Slowest + high", "RAM at link!", "warm"),
    word2(487, 174, 131, 58, "Runtime", "Max inlining &amp;", "smallest binary", "green"),

    # Footer
    '<rect x="2" y="254" width="624" height="50" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 274, "Production tip: start with lto = &quot;thin&quot; and strip = &quot;symbols&quot; (or split-debuginfo) in [profile.release].", 9.8, "ink", 700),
    line_of(14, 292, "Pair codegen-units = 1 + lto = &quot;fat&quot; only when release-build latency is worth the last few percent.", 9.4, "muted"),
]) + "</svg>"


# Chapter 26: Building a C-callable shared library surface (26.5)
D["2269ec0d-981e"] = """<h1>Designing a C-callable Rust shared library: opaque handles, status codes &amp; panic shields</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + marker("sh26") + "".join([
    # Left: C Caller + Header
    '<rect x="2" y="8" width="236" height="218" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    cline(120, 28, "C Caller + book_acc.h", 10.8, "ink", 700),
    word2(14, 42, 212, 56, "Opaque forward decl", "typedef struct Acc Acc;", "C never sees Rust fields", "box"),
    word3(14, 106, 212, 74, "Lifecycle calls", "Acc *a = acc_new();", "acc_push(a, 42); // 0/-1", "acc_free(a); // NULL OK", "blue"),
    line_of(14, 204, "Header generated via cbindgen", 9.2, "muted"),

    '<path d="M238 117 H278" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#sh26)"/>',
    cline(258, 105, "C ABI", 9.2, "ink", 700),

    # Right: Rust cdylib
    '<rect x="282" y="8" width="344" height="218" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(454, 28, "Rust Shared Library (cdylib / staticlib)", 10.8, "ink", 700),
    word2(294, 42, 154, 58, "1. Null checks", "if acc.is_null()", "return -1; (no UB)", "warm"),
    word2(460, 42, 154, 58, "2. Panic shield", "catch_unwind(...)", "never abort host!", "acc"),
    word2(294, 110, 154, 58, "3. Box::into_raw", "Rust allocates", "hands *mut to C", "box"),
    word2(460, 110, 154, 58, "4. Box::from_raw", "acc_free reclaims", "on Rust allocator", "box"),
    line_of(294, 202, "All exports: #[unsafe(no_mangle)] pub extern &quot;C&quot; fn", 9.4, "ink", 650, CODE),

    # Footer
    '<rect x="2" y="238" width="624" height="40" rx="4" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.2"/>',
    line_of(14, 262, "Every C-facing export obeys four rules: validate pointers, catch panics, return integer codes, match allocators.", 9.8, "ink", 650),
]) + "</svg>"


# Chapter 26: Procedural macro expansion pipeline (26.6)
D["326afd1e-a92f"] = """<h1>Procedural macro expansion: a compiled Rust plugin transforming TokenStreams inside rustc</h1>
<svg viewBox="0 0 628 292" width="628" height="292">""" + marker("pm26") + "".join([
    # Step 1: User source
    word3(2, 34, 134, 88, "1. User Source", "#[derive(FieldNames)]", "struct ArchiveHeader", "{ path: String, ... }", "blue"),
    '<path d="M136 78 H164" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#pm26)"/>',

    # Step 2: rustc front end
    word3(168, 34, 112, 88, "2. rustc Lexer", "Tokenizes AST", "Loads compiled", "libbook_macros", "warm"),
    '<path d="M280 78 H308" fill="none" stroke="var(--warm-border)" stroke-width="1.7" marker-end="url(#pm26)"/>',

    # Step 3: proc-macro crate
    '<rect x="312" y="14" width="164" height="128" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(394, 34, "3. book-macros plugin", 10.4, "ink", 700),
    word(322, 44, 144, 40, "syn (parse AST)", "TokenStream -&gt; DeriveInput", "box"),
    word(322, 92, 144, 40, "quote! { impl ... }", "AST -&gt; TokenStream", "box"),

    '<path d="M476 78 H504" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#pm26)"/>',

    # Step 4: Type & borrow check
    word3(508, 34, 118, 88, "4. rustc Checks", "Type-checks &amp;", "borrow-checks", "generated code!", "green"),

    # Bottom error path
    '<rect x="2" y="164" width="624" height="118" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.3"/>',
    line_of(14, 185, "Compile-time error reporting with syn::Error::new_spanned(&amp;input.ident, &quot;...&quot;):", 10.4, "ink", 700),
    word2(14, 198, 290, 72, "Wrong target (enum BadTarget)", "Macro returns err.to_compile_error()", "Expands to compile_error! at exact span!", "warm"),
    '<path d="M304 234 H334" fill="none" stroke="var(--svg-red)" stroke-width="1.6" marker-end="url(#pm26)"/>',
    word2(338, 198, 276, 72, "rustc points straight at user&#39;s enum!", "error: FieldNames can only be derived", "for structs with named fields", "acc"),
]) + "</svg>"


# Chapter 26: Three procedural macro flavors side by side (26.6)
D["426b0e2f-ba40"] = """<h1>The three procedural macro flavors implemented in crates/book-macros</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + "".join([
    # Flavor 1: Derive
    '<rect x="2" y="8" width="198" height="232" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(101, 28, "1. Derive Macro", 11, "ink", 700),
    word2(14, 40, 174, 58, "Invocation", "#[derive(FieldNames)]", "struct ArchiveHeader", "box"),
    word2(14, 106, 174, 58, "Behavior", "Appends new items", "(keeps struct intact)", "green"),
    word2(14, 172, 174, 58, "Helper attributes", "#[field_name(skip)]", "Like serde &amp; thiserror", "acc"),

    # Flavor 2: Attribute
    '<rect x="215" y="8" width="198" height="232" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(314, 28, "2. Attribute Macro", 11, "ink", 700),
    word2(227, 40, 174, 58, "Invocation", "#[audit_tag(&quot;ch26&quot;)]", "pub fn validate(...)", "box"),
    word2(227, 106, 174, 58, "Behavior", "Receives attr + item;", "replaces the item!", "warm"),
    word2(227, 172, 174, 58, "Examples in wild", "#[tokio::main]", "#[tracing::instrument]", "blue"),

    # Flavor 3: Function-like
    '<rect x="428" y="8" width="198" height="232" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(527, 28, "3. Function-Like", 11, "ink", 700),
    word2(440, 40, 174, 58, "Invocation", "make_status_codes!{", "  STATUS_OK = 0, }", "box"),
    word2(440, 106, 174, 58, "Behavior", "Parses custom DSL", "via syn::parse::Parse", "green"),
    word2(440, 172, 174, 58, "Examples in wild", "sqlx::query!(...)", "html!(...)", "blue"),

    # Footer
    '<rect x="2" y="252" width="624" height="36" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 274, "Rule: proc-macro crates must be separate Cargo packages ([lib] proc-macro = true) compiled for the HOST target!", 9.6, "ink", 650),
]) + "</svg>"


# Chapter 26: Cross-platform deployment matrix (26.7)
D["526c1f40-cb51"] = """<h1>Shipping Rust systems binaries across Linux, macOS, and Windows</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + "".join([
    # Linux
    '<rect x="2" y="8" width="198" height="214" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(101, 28, "Linux Deployment", 11, "ink", 700),
    word2(14, 40, 174, 54, "musl static target", "x86_64/aarch64-musl", "Zero glibc floor (Alpine)", "green"),
    word2(14, 102, 174, 54, "glibc dynamic target", "Build on oldest distro", "glibc is backward-compat", "warm"),
    word(14, 164, 174, 46, "Co-located .so", "-Wl,-rpath,$ORIGIN", "box"),

    # macOS
    '<rect x="215" y="8" width="198" height="214" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(314, 28, "macOS Deployment", 11, "ink", 700),
    word2(227, 40, 174, 54, "Always dynamic libSystem", "Never static syscalls;", "libSystem is the OS ABI", "box"),
    word2(227, 102, 174, 54, "Universal fat binary", "lipo -create arm64 x64", "codesign required on ARM", "acc"),
    word(227, 164, 174, 46, "Bundled .dylib", "@executable_path / @rpath", "box"),

    # Windows
    '<rect x="428" y="8" width="198" height="214" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(527, 28, "Windows Deployment", 11, "ink", 700),
    word2(440, 40, 174, 54, "Default MSVC (/MD)", "Needs VCRUNTIME140.dll", "or Windows UCRT", "warm"),
    word2(440, 102, 174, 54, "+crt-static (/MT)", "Embeds CRT into .exe", "Single-file deploy!", "green"),
    word(440, 164, 174, 46, "Debug symbols", "Separate .pdb file", "box"),

    # Bottom debuginfo strip
    '<rect x="2" y="234" width="624" height="54" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 254, "Release size vs crash diagnostics: use strip = &quot;symbols&quot; for smallest binaries, or split-debuginfo = &quot;packed&quot;", 9.8, "ink", 700),
    line_of(14, 273, "to ship tiny binaries while archiving separate .dSYM / .dwp / .pdb symbol files for production stack traces!", 9.4, "muted"),
]) + "</svg>"


# Chapter 26: Project E plugged into Projects C and D (26.8)
D["626d2051-dc62"] = """<h1>Project E milestone complete: libzstd linking modes plugged into Projects C and D</h1>
<svg viewBox="0 0 628 312" width="628" height="312">""" + marker("ce26") + "".join([
    # Center-left: Project E
    '<rect x="2" y="24" width="234" height="222" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(119, 44, "Project E (project-e-archive)", 10.8, "ink", 700),
    word2(14, 56, 210, 56, "build.rs Linking Modes", "Default: BundledStatic (cc)", "--features system-zstd: pkg-config", "warm"),
    word2(14, 120, 210, 56, "Safe Rust API (zero unsafe)", "inspect_frame_header (18 B!)", "Decoder&lt;R&gt; (Send + Read)", "box"),
    word2(14, 184, 210, 52, "C-ABI Exports (c_api.rs)", "archive_c_version_number", "archive_c_frame_content_size", "green"),

    # Arrows to Project C (top right) and Project D (bottom right)
    '<path d="M236 86 H286" fill="none" stroke="var(--blue-border)" stroke-width="1.8" marker-end="url(#ce26)"/>',
    '<path d="M236 184 H286" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#ce26)"/>',

    # Top right: Project C
    '<rect x="290" y="10" width="336" height="114" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(458, 30, "Project C (project-c-diskmap) — Archive Sizing", 10.6, "ink", 700),
    word3(302, 40, 312, 74, "src/archive.rs (zero new unsafe!)", "inspect_zstd_archive reads ONLY 18 header bytes!", "summarize_zstd_dir reports compressed vs expanded", "size &amp; expansion_ratio() across directory trees", "box"),

    # Bottom right: Project D -> Project B
    '<rect x="290" y="138" width="336" height="114" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(458, 158, "Project D (etl) -&gt; Project B (kvstore)", 10.6, "ink", 700),
    word3(302, 168, 312, 74, "src/zstd_source.rs (#![forbid(unsafe_code)]!)", "ZstdCsvSource &amp; ZstdJsonlSource wrap Decoder&lt;R&gt;", "Streams .csv.zst / .jsonl.zst in constant RAM", "straight into SqliteSink or Project B KvStoreSink!", "box"),

    # Footer
    '<rect x="2" y="264" width="624" height="40" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 288, "All FFI unsafe stays confined inside Project E — Projects C and D consume Zstandard through 100% safe Rust traits!", 9.6, "ink", 650),
]) + "</svg>"


# Chapter 26: Project E Milestone Complete Card (26.8)
D["726e3162-ed73"] = (
    "<h1>Project E COMPLETE (project-e-archive) and integrated across the workspace</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Chapter 25 Core (Existing)</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">Chapter 26 Additions (NEW!)</div></div>'
    + checks(
        box("Safe libzstd Wrapper", "Opaque <b>NonNull</b> handles, <b>Drop</b>, <b>Send + !Sync</b>, auto-reset, <b>Encoder</b>/<b>Decoder</b>, callback trampolines", "blue"),
        box("Linking &amp; C-ABI Exports", "<b>build.rs</b>: bundled or system libzstd (<b>system-zstd</b>), <b>inspect_frame_header</b> (18 B), C-ABI <b>c_api.rs</b>", "acc"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("book-macros (NEW!)", "Real <b>proc-macro</b> crate: <b>#[derive(FieldNames)]</b>, <b>#[audit_tag]</b>, <b>make_status_codes!</b>", "acc"),
        box("Projects C &amp; D Integration (NEW!)", "<b>diskmap::summarize_zstd_dir</b> (Project C) &amp; <b>etl::ZstdJsonlSource</b> -&gt; Project B (Project D)", "acc"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="row" style="margin-top:10px">'
    + box("Project E Milestone: COMPLETE", "7 Project E tests + 1 !Sync doctest · 21 Project C tests · 13 Project D tests · 7 Ch 26 tests + 1 macro doctest", "green")
    + "</div>"
    + '<div class="s" style="margin-top:10px">Orange marks Chapter 26 additions; blue marks existing Chapter 25 code. Part IV concludes next in Chapter 27 (no_std).</div>'
)


# ==============================================================================
# Chapter 27: no_std and Embedded Rust
# ==============================================================================

# Chapter 27: Concept map (27.0)
D["a271c4e6-10f7"] = "<h1>Chapter 27 at a glance: no_std, bare-metal runtimes, and embedded Rust</h1>" + DOWN.join([
    band("Peeling away the OS (27.1 and 27.2)",
         box("core, alloc, and std", "Zero-OS core (including core::error::Error), heap-only alloc, and OS-backed std", "blue"),
         box("Dual-mode #![no_std] setup", "cfg_attr(not(feature = \"std\"), no_std), default-features = false, host tests", "blue")),
    band("Memory and failure without an OS (27.3 and 27.4)",
         box("Custom GlobalAlloc", "Lock-free BumpArena over static SRAM, alignment math, OOM, and pool trade-offs", "acc"),
         box("#[panic_handler] strategies", "Diverging -> ! handlers, halt/abort/RTT/persist, and flash cost of core::fmt", "acc")),
    band("Hardware and bare-metal targets (27.5 and 27.6)",
         box("MMIO &amp; typestate pins", "read_volatile/write_volatile, W1C flags, DMA barriers, zero-cost typestates", "warm"),
         box("Cross-compilation &amp; memory.x", "thumbv7em / riscv32 / wasm32 triples, vector table, .data/.bss boot sequence", "warm")),
    band("Put it together (27.7 — End of Part IV)",
         box("Project B #![no_std] core", "kvstore --no-default-features: pure core CRC32, encode_record_into, BufferView", "green"),
         box("Part IV complete", "FFI (Ch 25), linking &amp; proc-macros (Ch 26), and no_std/embedded (Ch 27)", "grey")),
])


# Chapter 27: core / alloc / std layered architecture (27.1)
D["b272d5f7-21a8"] = """<h1>Rust's three standard-library layers: what each layer adds and what it requires</h1>
<svg viewBox="0 0 628 326" width="628" height="326">""" + "".join([
    # Top layer: std
    '<rect x="2" y="8" width="624" height="88" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.6"/>',
    line_of(14, 28, "std — Full Operating System Abstraction (hosted targets: Linux, macOS, Windows)", 10.6, "ink", 700),
    word(14, 38, 194, 46, "OS I/O &amp; Concurrency", "fs, net, io, thread, process, time", "box"),
    word(216, 38, 196, 46, "OS-Seeded Hash &amp; Sync", "HashMap (CSPRNG), Mutex, println!", "box"),
    word(420, 38, 194, 46, "Runtime &amp; Requirements", "Unwinding, backtraces, OS syscalls", "warm"),

    # Middle layer: alloc
    '<rect x="2" y="108" width="624" height="88" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    line_of(14, 128, "alloc — Heap Collections &amp; Smart Pointers (opt-in via extern crate alloc)", 10.6, "ink", 700),
    word(14, 138, 194, 46, "Owned Heap Types", "Box, Vec, String, format!, Cow", "box"),
    word(216, 138, 196, 46, "No-RNG Collections", "BTreeMap, VecDeque, Rc, Arc", "box"),
    word(420, 138, 194, 46, "Single Requirement", "One #[global_allocator]", "warm"),

    # Bottom layer: core
    '<rect x="2" y="208" width="624" height="88" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(14, 228, "core — Dependency-Free Foundation (always available in #![no_std] on every target)", 10.6, "ink", 700),
    word(14, 238, 194, 46, "Language &amp; Traits", "Option, Result, Iterator, Copy, Pin", "box"),
    word(216, 238, 196, 46, "Formatting, Errors, Ptr", "core::fmt::Write, core::error::Error", "box"),
    word(420, 238, 194, 46, "Low-Level Primitives", "read_volatile, atomics, MaybeUninit", "green"),

    # Footer
    '<rect x="2" y="304" width="624" height="18" rx="3" fill="var(--grey-bg)"/>',
    cline(314, 316, "std re-exports core and alloc: importing core::fmt and core::error::Error works identically in std and no_std!", 9.3, "ink", 650),
]) + "</svg>"


# Chapter 27: Dual-mode no_std feature gating (27.2)
D["c273e6a8-32b9"] = """<h1>Dual-mode crate setup: #![cfg_attr(not(feature = &quot;std&quot;), no_std)] across build modes</h1>
<svg viewBox="0 0 628 334" width="628" height="334">""" + marker("d27") + "".join([
    # Top source crate box
    '<rect x="2" y="6" width="624" height="62" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    cline(314, 25, "Single Library Crate (src/lib.rs + Cargo.toml)", 10.8, "ink", 700),
    cline(314, 43, "#![cfg_attr(not(feature = &quot;std&quot;), no_std)]   ·   #[cfg(feature = &quot;alloc&quot;)] extern crate alloc;", 9.8, "ink", 600, CODE),
    cline(314, 59, "Deps set default-features = false; features: default = [&quot;std&quot;], alloc = [], std = [&quot;alloc&quot;, &quot;dep/std&quot;]", 9.3, "muted"),

    # Three branch arrows
    '<path d="M106 68 V96" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#d27)"/>',
    '<path d="M314 68 V96" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#d27)"/>',
    '<path d="M522 68 V96" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#d27)"/>',

    # Column 1: core-only
    '<rect x="2" y="100" width="198" height="168" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(101, 120, "1. Pure core (no_std)", 10.4, "ink", 700),
    cline(101, 136, "--no-default-features", 9.4, "muted", 600, CODE),
    word2(12, 146, 178, 54, "Available", "Fixed slices &amp; arrays", "core::error::Error", "box"),
    word2(12, 206, 178, 54, "Targets", "Cortex-M, RISC-V, wasm32", "0 heap, 0 OS deps", "box"),

    # Column 2: no_std + alloc
    '<rect x="214" y="100" width="200" height="168" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(314, 120, "2. no_std + alloc", 10.4, "ink", 700),
    cline(314, 136, "--no-default-features -F alloc", 9.0, "muted", 600, CODE),
    word2(224, 146, 180, 54, "Available", "Vec, String, BTreeMap", "Owned encode helpers", "box"),
    word2(224, 206, 180, 54, "Targets", "OS kernels, firmware +", "#[global_allocator]", "box"),

    # Column 3: default std
    '<rect x="428" y="100" width="198" height="168" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(527, 120, "3. Hosted std (default)", 10.4, "ink", 700),
    cline(527, 136, "cargo build / cargo test", 9.4, "muted", 600, CODE),
    word2(438, 146, 178, 54, "Available", "std::io::Read/Write", "Files, sockets, threads", "box"),
    word2(438, 206, 178, 54, "Targets", "macOS, Linux, Windows", "Full workspace apps", "box"),

    # Bottom CI / host-test callout
    '<rect x="2" y="280" width="624" height="46" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.4"/>',
    line_of(14, 299, "Host test trap:", 10.2, "ink", 700),
    line_of(96, 299, "cargo test links std for the test harness! Always verify --no-default-features with", 9.8, "ink"),
    line_of(14, 316, "cargo check --no-default-features --target &lt;bare-target&gt; so accidental std imports or Cargo feature leaks fail fast.", 9.4, "muted"),
]) + "</svg>"


# Chapter 27: no_std library vs #![no_std] #![no_main] binary (27.2)
D["d274f7b9-43ca"] = """<h1>Library vs. bare-metal binary: who supplies the runtime hooks when std is gone?</h1>
<svg viewBox="0 0 628 296" width="628" height="296">""" + "".join([
    # Left panel: no_std library
    '<rect x="2" y="8" width="296" height="236" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(150, 28, "#![no_std] Library Crate", 11, "ink", 700),
    word2(14, 38, 272, 54, "Attributes needed", "#![no_std] (or cfg_attr)", "NO #![no_main]!", "box"),
    word2(14, 100, 272, 56, "Runtime hooks: NEVER define!", "Do NOT add #[panic_handler]", "Do NOT add #[global_allocator]", "warm"),
    word3(14, 164, 272, 70, "Why?", "Downstream binaries own exactly ONE", "panic handler &amp; allocator per link graph.", "Libraries stay composable everywhere.", "box"),

    # Right panel: no_std + no_main binary
    '<rect x="314" y="8" width="312" height="236" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(470, 28, "#![no_std] #![no_main] Binary", 11, "ink", 700),
    word(326, 38, 288, 42, "1. Entry point (replaces crt0 + main)", "#[entry] fn main() -&gt; !  or  _start() -&gt; !", "box"),
    word(326, 88, 288, 42, "2. Exactly one #[panic_handler]", "fn panic(info: &amp;PanicInfo) -&gt; !", "box"),
    word(326, 138, 288, 42, "3. Cargo profile: panic = &quot;abort&quot;", "No libunwind stack-unwinding tables", "box"),
    word(326, 188, 288, 46, "4. Linker script + optional allocator", "-Tlink.x (memory.x) &amp; optional #[global_allocator]", "box"),

    # Footer
    '<rect x="2" y="254" width="624" height="34" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    cline(314, 275, "Missing #[panic_handler] in a bare binary fails: error: `#[panic_handler]` function required, but not found", 9.6, "ink", 650),
]) + "</svg>"


# Chapter 27: BumpArena static SRAM layout (27.3)
D["e275a8ca-54db"] = """<h1>Lock-free BumpArena&lt;N&gt;: O(1) atomic cursor allocation inside static SRAM</h1>
<svg viewBox="0 0 628 292" width="628" height="292">""" + marker("ba27") + "".join([
    line_of(2, 18, "#[repr(C, align(16))] storage: UnsafeCell&lt;[MaybeUninit&lt;u8&gt;; 64]&gt;   +   next: AtomicUsize", 10.2, "ink", 700, CODE),

    # Byte strip container
    '<rect x="2" y="34" width="624" height="62" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    # Alloc 1: 1 byte at offset 0
    '<rect x="2" y="34" width="28" height="62" rx="3" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(16, 62, "p1", 9.6, "ink", 700, CODE),
    cline(16, 77, "1 B", 8.6, "muted"),

    # Alignment padding 1..16
    '<rect x="30" y="34" width="126" height="62" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2" stroke-dasharray="4 3"/>',
    cline(93, 62, "align_up pad", 9.8, "muted", 650),
    cline(93, 77, "15 B (offsets 1..16)", 8.8, "muted"),

    # Alloc 2: 16-byte aligned allocation at 16..32
    '<rect x="156" y="34" width="156" height="62" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(234, 62, "p2 (align 16, 16 B)", 10.2, "ink", 700, CODE),
    cline(234, 77, "offsets 16..32", 9.0, "muted"),

    # Remaining free arena 32..64
    '<rect x="312" y="34" width="314" height="62" rx="3" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(469, 62, "Remaining uninitialized SRAM (32 B free)", 10.2, "ink", 650),
    cline(469, 77, "offsets 32..64 (end_offset &gt; N -&gt; return null_mut())", 9.0, "muted"),

    # Atomic cursor arrow pointing to offset 32
    '<path d="M312 134 V100" fill="none" stroke="var(--acc-border)" stroke-width="2" marker-end="url(#ba27)"/>',
    '<rect x="208" y="136" width="208" height="32" rx="4" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.4"/>',
    cline(312, 156, "next.compare_exchange_weak = 32", 9.6, "ink", 700, CODE),

    # Three operation summary boxes
    word3(2, 184, 198, 96, "alloc(layout) — O(1)", "1. raw = base + current", "2. align_up(raw, align)", "3. CAS(current -&gt; end)", "blue"),
    word3(215, 184, 198, 96, "dealloc(ptr) — No-Op", "Does not reclaim individual", "blocks! Never fragments;", "zero free-list metadata.", "warm"),
    word3(428, 184, 198, 96, "unsafe reset() — Bulk", "next.store(0, Release)", "Reclaims entire arena at", "frame/request boundary.", "green"),
]) + "</svg>"


# Chapter 27: Embedded memory allocation spectrum (27.3)
D["f276b9db-65ec"] = """<h1>Choosing a memory strategy in no_std: determinism vs. flexibility</h1>
<svg viewBox="0 0 628 286" width="628" height="286">""" + "".join([
    # Spectrum arrow at top
    line_of(6, 18, "More deterministic · Hard real-time · Zero fragmentation", 9.8, "ink", 700),
    line_of(386, 18, "More dynamic · General alloc/dealloc", 9.8, "muted", 650),
    '<path d="M4 28 H624" stroke="var(--acc-border)" stroke-width="2.2"/>',
    '<circle cx="78" cy="28" r="5" fill="var(--green-border)"/>',
    '<circle cx="234" cy="28" r="5" fill="var(--blue-border)"/>',
    '<circle cx="390" cy="28" r="5" fill="var(--warm-border)"/>',
    '<circle cx="546" cy="28" r="5" fill="var(--acc-border)"/>',

    # Four cards
    '<rect x="2" y="42" width="148" height="190" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.5"/>',
    cline(76, 62, "1. Static / Stack", 10.4, "ink", 700),
    cline(76, 78, "arrays, heapless", 9.2, "muted", 600, CODE),
    word2(10, 88, 132, 62, "Cost &amp; OOM", "0 heap, O(1)", "Checked at compile", "box"),
    word2(10, 158, 132, 64, "Best for", "Hard real-time", "ISRs, DMA rings", "box"),

    '<rect x="160" y="42" width="148" height="190" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(234, 62, "2. Bump Arena", 10.4, "ink", 700),
    cline(234, 78, "BumpArena&lt;N&gt;", 9.2, "muted", 600, CODE),
    word2(168, 88, 132, 62, "Cost &amp; OOM", "O(1) CAS, no free", "Bulk reset()", "box"),
    word2(168, 158, 132, 64, "Best for", "Boot init, per-", "packet scratch", "box"),

    '<rect x="318" y="42" width="148" height="190" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.5"/>',
    cline(392, 62, "3. Fixed Pool", 10.4, "ink", 700),
    cline(392, 78, "Slab / Free-list", 9.2, "muted", 600, CODE),
    word2(326, 88, 132, 62, "Cost &amp; OOM", "O(1) alloc &amp; free", "Uniform block size", "box"),
    word2(326, 158, 132, 64, "Best for", "Network packets,", "fixed tasks", "box"),

    '<rect x="476" y="42" width="150" height="190" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    cline(551, 62, "4. General Heap", 10.4, "ink", 700),
    cline(551, 78, "TLSF / LinkedList", 9.2, "muted", 600, CODE),
    word2(484, 88, 134, 62, "Cost &amp; OOM", "Variable latency", "Can fragment RAM", "box"),
    word2(484, 158, 134, 64, "Best for", "TLS, parsers,", "variable alloc", "box"),

    # Footer
    '<rect x="2" y="242" width="624" height="36" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 264, "Prefer fallible Vec::try_reserve / Box::try_new when RAM is tight: an unchecked OOM calls handle_alloc_error -&gt; panic!", 9.5, "ink", 650),
]) + "</svg>"


# Chapter 27: #[panic_handler] routing flow (27.4)
D["0277caec-76fd"] = """<h1>Panic handling in no_std: one diverging #[panic_handler] selects device behavior</h1>
<svg viewBox="0 0 628 308" width="628" height="308">""" + marker("ph27") + "".join([
    # Left: Panic trigger
    '<rect x="2" y="88" width="152" height="114" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.6"/>',
    cline(78, 112, "Panic Site", 11, "ink", 700),
    cline(78, 130, "slice[i] OOB", 9.6, "muted", 600, CODE),
    cline(78, 146, "unwrap() on None", 9.6, "muted", 600, CODE),
    cline(78, 162, "OOM alloc error", 9.6, "muted", 600, CODE),
    cline(78, 182, "panic = &quot;abort&quot;", 9.4, "ink", 700, CODE),

    # Middle: #[panic_handler]
    '<path d="M154 145 H188" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#ph27)"/>',
    '<rect x="192" y="80" width="158" height="130" rx="5" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.6"/>',
    cline(271, 102, "#[panic_handler]", 10.6, "ink", 700, CODE),
    cline(271, 122, "fn(&amp;PanicInfo) -&gt; !", 9.6, "ink", 650, CODE),
    word2(202, 134, 138, 64, "PanicInfo API", "info.location()", "info.message() (1.81)", "box"),

    # Four fan-out arrows
    '<path d="M350 102 C372 102 372 38 394 38" fill="none" stroke="var(--blue-border)" stroke-width="1.6" marker-end="url(#ph27)"/>',
    '<path d="M350 130 C372 130 372 108 394 108" fill="none" stroke="var(--acc-border)" stroke-width="1.6" marker-end="url(#ph27)"/>',
    '<path d="M350 160 C372 160 372 178 394 178" fill="none" stroke="var(--green-border)" stroke-width="1.6" marker-end="url(#ph27)"/>',
    '<path d="M350 188 C372 188 372 248 394 248" fill="none" stroke="var(--warm-border)" stroke-width="1.6" marker-end="url(#ph27)"/>',

    # Four strategies on right
    word2(398, 10, 228, 56, "1. panic-halt (dev / tiny)", "loop {} — ~0 B flash", "Attach JTAG/SWD debugger", "blue"),
    word2(398, 80, 228, 56, "2. panic-abort (trap)", "Executes udf / ebreak", "Immediate hardware fault", "acc"),
    word2(398, 150, 228, 56, "3. panic-rtt / defmt (lab)", "Streams binary log over", "debug probe (tiny flash!)", "green"),
    word2(398, 220, 228, 56, "4. panic-persist + reset", "Writes PanicSlot in RAM,", "reboots for field recovery", "warm"),

    # Footer
    '<rect x="2" y="284" width="624" height="20" rx="3" fill="var(--grey-bg)"/>',
    cline(314, 298, "Return type -&gt; ! (never) guarantees the handler cannot resume execution after a violated invariant.", 9.4, "ink", 650),
]) + "</svg>"


# Chapter 27: Real measured wasm32 panic-formatting size chart (27.4)
D["1278dbfd-870e"] = """<h1>Measured flash cost of panic formatting (Rust 1.100.0, wasm32, -C opt-level=z -C lto=fat)</h1>
<svg viewBox="0 0 628 242" width="628" height="242">""" + "".join([
    line_of(2, 16, "Same sum_prefix function compiled with #![no_std] #![no_main] + strip=symbols (smaller is better)", 10, "muted"),

    # Axis baseline
    '<line x1="210" y1="30" x2="210" y2="184" stroke="var(--divider)" stroke-width="1.4"/>',
    '<line x1="210" y1="184" x2="594" y2="184" stroke="var(--divider)" stroke-width="1.4"/>',

    # Row 1: panic_free_get = 128 B
    line_of(4, 58, "1. Panic-free iterator", 10.4, "ink", 700),
    line_of(4, 73, "s.iter().take(n)", 9.2, "muted", 500, CODE),
    '<rect x="210" y="42" width="12" height="34" rx="3" fill="var(--green-border)"/>',
    line_of(230, 63, "128 bytes (1.0x — zero panic branches!)", 10.2, "ink", 700),

    # Row 2: bounds_index_panic = 167 B
    line_of(4, 110, "2. Bounds check + loop {}", 10.4, "ink", 700),
    line_of(4, 125, "s[i], silent panic handler", 9.2, "muted", 500, CODE),
    '<rect x="210" y="94" width="16" height="34" rx="3" fill="var(--blue-border)"/>',
    line_of(234, 115, "167 bytes (1.3x — LTO drops unused core::fmt)", 10.2, "ink", 700),

    # Row 3: panic_with_fmt = 4,066 B
    line_of(4, 162, "3. Bounds check + fmt", 10.4, "ink", 700),
    line_of(4, 177, "write!(sink, \"{}\", info)", 9.2, "muted", 500, CODE),
    '<rect x="210" y="146" width="376" height="34" rx="3" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.8"/>',
    line_of(220, 167, "4,066 bytes (31.8x larger — pulls in core::fmt!)", 10.2, "ink", 700),

    # X ticks
    cline(210, 198, "0 B", 9, "muted"),
    cline(302, 198, "1,000 B", 9, "muted"),
    cline(395, 198, "2,000 B", 9, "muted"),
    cline(487, 198, "3,000 B", 9, "muted"),
    cline(580, 198, "4,000 B", 9, "muted"),

    # Footer note
    '<rect x="2" y="208" width="624" height="28" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.2"/>',
    cline(314, 226, "Formatting PanicInfo with core::fmt adds ~4 KiB even in a 10-line function; use defmt or iterators on tiny MCUs.", 9.3, "ink", 600),
]) + "</svg>"


# Chapter 27: Memory-mapped address space & #[repr(C)] UART registers (27.5)
D["2279ec0e-981f"] = """<h1>Memory-mapped I/O: physical address map and #[repr(C)] UART register layout</h1>
<svg viewBox="0 0 628 358" width="628" height="358">""" + marker("mm27") + "".join([
    # Left column: 32-bit MCU address space
    '<rect x="2" y="8" width="194" height="298" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.5"/>',
    cline(99, 28, "32-bit MCU Address Map", 10.6, "ink", 700),
    word(12, 42, 174, 56, "0x0800_0000 Flash", "Code, .rodata, vectors", "blue"),
    word(12, 108, 174, 56, "0x2000_0000 SRAM", ".data, .bss, heap, stack", "green"),
    word(12, 174, 174, 60, "0x4000_0000 Peripherals", "MMIO (UART, GPIO, SPI)", "acc"),
    word(12, 244, 174, 50, "0xE000_0000 Core", "SysTick, NVIC, SCB", "warm"),

    # Zoom arrow
    '<path d="M186 204 H228" fill="none" stroke="var(--acc-border)" stroke-width="1.8" marker-end="url(#mm27)"/>',

    # Right column: #[repr(C)] UartRegs register table
    '<rect x="232" y="8" width="394" height="298" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(429, 28, "#[repr(C)] struct UartRegs (base 0x4000_C000, 24 B)", 10.6, "ink", 700, CODE),

    word(244, 38, 370, 38, "+0x00  data: MmioReg32 (RW)", "TX/RX FIFO — every read/write has hardware side effect!", "box"),
    word(244, 82, 370, 38, "+0x04  status: MmioReg32 (RO)", "Bit 0: TX_READY · Bit 1: RX_READY (set by hardware)", "box"),
    word(244, 126, 370, 38, "+0x08  control: MmioReg32 (RW)", "Bit 0: ENABLE · Bit 1: IRQ_RX (safe to read-modify-write)", "box"),
    word(244, 170, 370, 38, "+0x0C  irq_status: MmioReg32 (W1C!)", "Write 1 to clear flag — NEVER read-modify-write!", "warm"),
    word(244, 214, 370, 38, "+0x10  _reserved: u32 (hardware gap)", "Explicit padding keeps baud_div at exact offset +0x14", "grey"),
    word(244, 258, 370, 38, "+0x14  baud_div: MmioReg32 (RW)", "Clock divider (verified by const offset_of! asserts)", "box"),

    # Footer
    '<rect x="2" y="316" width="624" height="34" rx="4" fill="var(--warm-bg)" stroke="var(--svg-red)" stroke-width="1.3"/>',
    cline(314, 337, "Rule: NEVER form &amp;mut u32 to MMIO! Always hold raw pointers / UnsafeCell and access via read_volatile / write_volatile.", 9.4, "ink", 700),
]) + "</svg>"


# Chapter 27: Typestate GPIO pin transitions (27.5)
D["327afd1f-a920"] = """<h1>Zero-cost typestate peripherals: impossible pin states become compile errors</h1>
<svg viewBox="0 0 628 248" width="628" height="248">""" + marker("ts27") + "".join([
    # Left: Unconfigured
    '<rect x="2" y="54" width="168" height="106" rx="5" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.6"/>',
    cline(86, 76, "GpioPin&lt;Unconfigured&gt;", 10.2, "ink", 700, CODE),
    cline(86, 96, "index: u8 (1 B)", 9.4, "muted"),
    cline(86, 112, "_mode: PhantomData (0 B)", 9.2, "muted"),
    cline(86, 134, "set_high() -&gt; E0599!", 9.6, "ink", 700, CODE),
    cline(86, 150, "is_high() -&gt; E0599!", 9.6, "ink", 700, CODE),

    # Top-right: Output
    '<rect x="276" y="10" width="186" height="84" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.6"/>',
    cline(369, 32, "GpioPin&lt;Output&gt;", 10.4, "ink", 700, CODE),
    cline(369, 52, "set_high() -&gt; OK", 9.6, "ink", 650, CODE),
    cline(369, 68, "is_high() -&gt; E0599!", 9.4, "muted", 600, CODE),
    cline(369, 84, "size_of == 1 byte", 9.0, "muted"),

    # Bottom-right: Input
    '<rect x="276" y="118" width="186" height="84" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(369, 140, "GpioPin&lt;Input&gt;", 10.4, "ink", 700, CODE),
    cline(369, 160, "is_high(port) -&gt; OK", 9.6, "ink", 650, CODE),
    cline(369, 176, "set_high() -&gt; E0599!", 9.4, "muted", 600, CODE),
    cline(369, 192, "size_of == 1 byte", 9.0, "muted"),

    # Arrows
    '<path d="M170 86 L272 52" fill="none" stroke="var(--acc-border)" stroke-width="1.7" marker-end="url(#ts27)"/>',
    cline(214, 48, "into_output(self)", 9.0, "ink", 650, CODE),

    '<path d="M170 128 L272 160" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#ts27)"/>',
    cline(214, 168, "into_input(self)", 9.0, "ink", 650, CODE),

    '<path d="M369 94 V114" fill="none" stroke="var(--blue-border)" stroke-width="1.7" marker-end="url(#ts27)"/>',
    line_of(376, 108, "into_input(self)", 8.8, "muted", 600, CODE),

    # Right summary card
    '<rect x="478" y="12" width="148" height="190" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    cline(552, 34, "Why Move Semantics", 10, "ink", 700),
    cline(552, 50, "Win in Hardware", 10, "ink", 700),
    word2(486, 62, 132, 60, "Consumes old state", "Old handle moved;", "cannot alias modes!", "box"),
    word2(486, 130, 132, 60, "Zero runtime cost", "PhantomData&lt;Mode&gt;", "erased at compile!", "box"),

    # Footer
    '<rect x="2" y="216" width="624" height="24" rx="4" fill="var(--grey-bg)"/>',
    cline(314, 232, "Singletons (Peripherals::take() -&gt; Option&lt;Peripherals&gt;) ensure only one driver owns each hardware block at a time.", 9.4, "ink", 650),
]) + "</svg>"


# Chapter 27: Volatile MMIO vs DMA ordering barrier (27.5)
D["427b0e20-ba31"] = """<h1>Volatile MMIO vs. DMA memory ordering: why volatile alone is not enough for DMA</h1>
<svg viewBox="0 0 628 274" width="628" height="274">""" + marker("dm27") + "".join([
    # Top: Broken without barrier
    '<rect x="2" y="8" width="624" height="104" rx="5" fill="var(--acc-bg)" stroke="var(--svg-red)" stroke-width="1.5"/>',
    line_of(14, 28, "BUG — Normal RAM write + volatile doorbell with NO barrier", 10.4, "ink", 700),
    word(14, 38, 174, 58, "1. Normal RAM write", "dma_buf[0..64] = payload;", "box"),
    '<path d="M188 67 H218" fill="none" stroke="var(--svg-red)" stroke-width="1.6" stroke-dasharray="4 3" marker-end="url(#dm27)"/>',
    word(222, 38, 184, 58, "2. Volatile MMIO doorbell", "write_volatile(DMA_GO, 1);", "warm"),
    '<path d="M406 67 H436" fill="none" stroke="var(--svg-red)" stroke-width="1.6" marker-end="url(#dm27)"/>',
    word(440, 38, 174, 58, "Hazard: stale DMA!", "Compiler/CPU may reorder", "acc"),

    # Bottom: Fixed with Release fence
    '<rect x="2" y="124" width="624" height="104" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(14, 144, "SAFE — Release barrier orders normal RAM writes strictly before the volatile doorbell", 10.4, "ink", 700),
    word(14, 154, 154, 58, "1. Normal RAM write", "dma_buf = payload;", "box"),
    '<path d="M168 183 H190" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#dm27)"/>',
    word(194, 154, 158, 58, "2. Barrier / DSB", "fence(Release) / dsb", "green"),
    '<path d="M352 183 H374" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#dm27)"/>',
    word(378, 154, 128, 58, "3. MMIO doorbell", "write_volatile(...)", "box"),
    '<path d="M506 183 H524" fill="none" stroke="var(--green-border)" stroke-width="1.7" marker-end="url(#dm27)"/>',
    word(528, 154, 86, 58, "DMA reads", "fresh RAM!", "green"),

    # Footer
    '<rect x="2" y="238" width="624" height="28" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    cline(314, 256, "Volatile orders volatile ops with each other; pair with compiler_fence / fence(Release) / dsb for normal RAM + DMA.", 9.3, "ink", 650),
]) + "</svg>"


# Chapter 27: Linker script memory.x & bare-metal boot sequence (27.6)
D["527c1f31-cb42"] = """<h1>Bare-metal boot &amp; linker script (memory.x): how Flash initializes SRAM before main()</h1>
<svg viewBox="0 0 628 318" width="628" height="318">""" + marker("bt27") + "".join([
    # Left column: FLASH (non-volatile)
    '<rect x="2" y="8" width="246" height="252" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.6"/>',
    cline(125, 28, "FLASH (RX, 0x0800_0000, 256 KiB)", 10.4, "ink", 700),
    word(14, 38, 222, 46, ".vector_table (0x0800_0000)", "Word 0: _stack_start · Word 1: Reset", "warm"),
    word(14, 92, 222, 52, ".text (machine instructions)", "Reset handler + firmware functions", "box"),
    word(14, 152, 222, 44, ".rodata (read-only constants)", "Lookup tables (CRC32_TABLE), strings", "box"),
    word(14, 204, 222, 46, ".data (LMA — initial values)", "Stored in Flash, copied to RAM at boot", "acc"),

    # Middle arrows: boot copy + zero
    '<path d="M236 227 C286 227 286 72 344 72" fill="none" stroke="var(--acc-border)" stroke-width="1.9" marker-end="url(#bt27)"/>',
    '<rect x="256" y="114" width="84" height="58" rx="4" fill="var(--warm-bg)" stroke="var(--warm-border)" stroke-width="1.4"/>',
    cline(298, 134, "Reset()", 10, "ink", 700, CODE),
    cline(298, 149, "1. copy .data", 9.0, "muted"),
    cline(298, 163, "2. zero .bss", 9.0, "muted"),
    '<path d="M340 144 H354" fill="none" stroke="var(--green-border)" stroke-width="1.8" marker-end="url(#bt27)"/>',

    # Right column: SRAM (volatile RW)
    '<rect x="358" y="8" width="268" height="252" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    cline(492, 28, "SRAM (RWX/RW, 0x2000_0000, 64 KiB)", 10.4, "ink", 700),
    word(370, 38, 244, 46, ".data (VMA — live mutable globals)", "Copied from Flash by Reset handler", "acc"),
    word(370, 92, 244, 48, ".bss (zero-initialized statics)", "Zero-filled at boot (BumpArena lives here!)", "box"),
    word(370, 148, 244, 44, "Optional heap / free SRAM", "Grows up (or fixed static arena)", "grey"),
    word(370, 200, 244, 50, "Call stack (grows DOWN from top!)", "Starts at _stack_start = 0x2001_0000", "blue"),

    # Footer
    '<rect x="2" y="270" width="624" height="40" rx="4" fill="var(--grey-bg)" stroke="var(--grey-border)" stroke-width="1.2"/>',
    line_of(14, 288, "Budget rule: Flash usage = .vector_table + .text + .rodata + .data;   RAM usage = .data + .bss + heap + worst-case stack.", 9.6, "ink", 650),
    line_of(14, 303, "Notice .data counts against BOTH Flash and RAM! Keep large buffers in .bss or #[link_section = \".uninit\"].", 9.2, "muted"),
]) + "</svg>"


# Chapter 27: Project B kvstore #![no_std] layered architecture (27.7)
D["627d2042-dc53"] = """<h1>Project B (kvstore) optional no_std upgrade: one crate, three feature tiers</h1>
<svg viewBox="0 0 628 322" width="628" height="322">""" + "".join([
    # Tier 3: std (default)
    '<rect x="2" y="8" width="624" height="82" rx="5" fill="var(--blue-bg)" stroke="var(--blue-border)" stroke-width="1.5"/>',
    line_of(14, 28, "Tier 3: default = [&quot;std&quot;] (hosted OS — adds mio + libc = 3 transitive crates)", 10.4, "ink", 700),
    word(14, 38, 194, 42, "Storage &amp; OS Durability", "KvEngine, WAL, MappedLog, fsync", "box"),
    word(216, 38, 196, 42, "Wire &amp; Network Servers", "protocol, BlockingServer, MioServer", "box"),
    word(420, 38, 194, 42, "Consumers", "Project D KvStoreSink, CLI/tests", "box"),

    # Tier 2: alloc
    '<rect x="2" y="100" width="624" height="82" rx="5" fill="var(--acc-bg)" stroke="var(--acc-border)" stroke-width="1.5"/>',
    line_of(14, 120, "Tier 2: --no-default-features --features alloc (#![no_std] + extern crate alloc · 0 external crates!)", 10.2, "ink", 700),
    word(14, 130, 336, 42, "record::encode_record -&gt; Vec&lt;u8&gt;", "Exact-capacity Vec via any #[global_allocator]", "box"),
    word(358, 130, 256, 42, "Verified live on bare targets", "--target wasm32-unknown-unknown", "green"),

    # Tier 1: pure core
    '<rect x="2" y="192" width="624" height="90" rx="5" fill="var(--green-bg)" stroke="var(--green-border)" stroke-width="1.6"/>',
    line_of(14, 212, "Tier 1: --no-default-features (pure #![no_std] core · 0 heap · 0 external crates!)", 10.4, "ink", 700),
    word(14, 222, 186, 48, "crc (forbid unsafe)", "Crc32, crc32() const table", "box"),
    word(208, 222, 216, 48, "record (core::error::Error)", "Header, encode_record_into, decode", "box"),
    word(432, 222, 182, 48, "view (zero-copy scan)", "BufferView&lt;'a&gt;, RecordIter", "box"),

    # Footer
    '<rect x="2" y="292" width="624" height="22" rx="3" fill="var(--grey-bg)"/>',
    cline(314, 307, "All 9 core unit tests + 2 doctests pass with --no-default-features; all std tests &amp; Project D remain 100% unchanged!", 9.4, "ink", 650),
]) + "</svg>"


# Chapter 27: End of Part IV Milestone Card (27.7)
D["727e3153-ed64"] = (
    "<h1>End of Part IV: Interop and Platforms — ready for Part V (Production Systems)</h1>"
    '<div class="row" style="margin-bottom:5px"><div class="lbl" style="flex:1">Completed in Part IV (Chapters 25–27)</div>'
    '<div class="arrow" style="visibility:hidden">→</div><div class="lbl" style="flex:1">Up Next in Part V (Chapters 28–34)</div></div>'
    + checks(
        box("Ch 25: FFI &amp; Project E Launch", "Edition 2024 <b>unsafe extern</b>, ABIs, <b>#[repr(C)]</b>, callbacks, panic safety, safe <b>zstd</b> wrapper", "blue"),
        box("Ch 28–30: Security &amp; Speed", "Hardening Projects B/C/F, CPU caches &amp; SIMD, Criterion benchmarks &amp; flame graphs", "grey"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("Ch 26: Linking &amp; Project E Done", "Bundled/system <b>build.rs</b> modes, ELF/Mach-O/PE, <b>book-macros</b> proc-macros, E -&gt; C &amp; D integration", "blue"),
        box("Ch 31–32: Reliability &amp; Traces", "Proptest, <b>cargo-fuzz</b>, Miri, ASan/TSan, structured <b>tracing</b> spans &amp; metrics", "grey"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div style="height:6px"></div>'
    + checks(
        box("Ch 27: no_std &amp; Project B Core (NEW!)", "<b>core</b>/<b>alloc</b>, <b>BumpArena</b>, <b>#[panic_handler]</b>, MMIO/typestate, <b>kvstore</b> pure-core build", "acc"),
        box("Ch 33–34: MCP Capstone &amp; Cases", "Expose Projects B, C, and D via <b>project-f-mcp</b> for Claude + real-world Rust systems", "grey"),
    ).replace('<div class="arrow">→</div>', '<div class="arrow" style="visibility:hidden">→</div>')
    + '<div class="row" style="margin-top:10px">'
    + box("Part IV Milestone: COMPLETE", "Projects A–E complete · Project B no_std-ready · 12 Ch 27 tests + 3 doctests + BumpArena global-alloc test", "green")
    + "</div>"
)

