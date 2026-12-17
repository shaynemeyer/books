# Building Systems with Rust — Revised Outline

A comprehensive guide to building reliable, secure and efficient systems software with Rust

> Status: planning draft (2026-12-13). This file has: **the plan** (what changed and why, plus the visual and citation standards), **the revised outline** (34 chapters in 5 Parts, with project work marked on each chapter), **an implementation checklist**, a **diagram plan** (Appendix C) and **primary sources by chapter** (Appendix D).

---

## 1. The Plan

### 1.1 Summary of changes

| # | Change | Why |
|---|---|---|
| 1 | **New Ch 5: Structs, Enums and Pattern Matching** | Ch 4 covered tuples and arrays but not structs, enums or `impl` blocks. Every project needs them, and readers need them before ownership has anything to act on. |
| 2 | **New Ch 10: Error Handling** | Project A is built around `Result`-based error handling, and the old outline had no chapter for it. It goes after Generics and Traits because custom error types need traits. |
| 3 | **Iterators folded into Collections (Ch 9)** | Iterators are central to the ETL project and to idiomatic Rust. Folding them in keeps the chapter count down. |
| 4 | **Binary Formats moved from old Ch 23 to new Ch 18** | Placed right after Filesystem and File I/O so the storage engine (Project B) can be finished within Part II. |
| 5 | **Duplicates removed** | Atomics now live only in Ch 22 and locks only in Ch 20. Oneshot and watch channels (Tokio concepts) moved to the async chapter. |
| 6 | **Writing procedural macros moved out of Ch 3** | Ch 3 now only *uses* derive macros. Writing them moves to Ch 26 as a crate type (`proc-macro`). |
| 7 | **Basic testing introduced in Ch 2** | Testing habits start with Project A. The deep testing chapter (Ch 31) covers advanced techniques. |
| 8 | **Projects E and F swapped** | The letters now follow the order projects are finished in. The MCP server becomes the capstone in Ch 33 (formerly "Building a High-Performance Network Service"). |
| 9 | **Chapters grouped into five Parts** | Each Part ends on a project milestone, so readers always know which project they're working toward. |
| 10 | **Project A is "CLI first, TUI second"** | The core logic is a library crate with a thin CLI. The ratatui front end is added at the end of Part I. Everything stays synchronous. |
| 11 | **Generics and Traits (Ch 8) now comes before Collections and Iterators (Ch 9)** | `Iterator` is a trait with an associated type, so readers need traits first. |
| 12 | **Closure capture moved from Ch 4 to Ch 6** | Capturing by reference or by move only makes sense after ownership. Ch 4 keeps the syntax. |
| 13 | **Project B's mmap reader lives only in Ch 17** | Ch 13 builds the unsafe wrapper over a plain byte buffer, before memory-mapped files are taught. |
| 14 | **Project B syncs through an explicit `close()`, not `Drop`** | `Drop` can't return an error, so a failed fsync would go unreported. |
| 15 | **cargo-fuzz is the main fuzzer in Ch 31** | It matches the planned `fuzz/` folder and How PDF Works. |
| 16 | **The projects run on Windows too, except Project C's macOS parts** | Rust and the main libraries support Windows, and portable code is easier to write from the start than to add later. The OS chapters stay centered on macOS and Linux. |
| 17 | **"Writing to a Database" added to Ch 24** (2026-12-14) | Project D writes to SQLite, but no section explained how. It's one section, not a chapter, to keep the focus on systems programming. |

**Net result:** 32 chapters become 34. Every chapter either moves a project forward or uses one.

### 1.2 The six projects

| Project | What it is | Starts | Finishes |
|---|---|---|---|
| **A** | `textkit`: log and text analyzer (CLI, then TUI) | Ch 2 | Ch 11 |
| **B** | Embedded key-value storage engine | Ch 12 | Ch 19 |
| **C** | macOS storage manager | Ch 16 | Ch 22 |
| **D** | Streaming ETL pipeline | Ch 21 | Ch 24 |
| **E** | C interoperability library | Ch 25 | Ch 26 |
| **F** | MCP server for Claude (capstone) | Ch 23 | Ch 33 |

#### Project A spec: `textkit`

`textkit` reads text files, such as logs, and reports what's in them. It's a small mix of `wc`, `grep` and `sort | uniq -c`, so readers already know the problem and can focus on Rust.

| Command | What it does | Built in |
|---|---|---|
| `textkit stats <file>` | Counts lines, words, characters and bytes | Ch 4-7 |
| `textkit search <text> <file>` | Shows matching lines with their positions (plain text, no regex) | Ch 7 |
| `textkit freq <file> --top <n>` | Ranks the most common words | Ch 9 |
| `textkit tui <file>` | Scrolls and filters the file with live counts | Ch 11 |

- **Input:** a file, or stdin when no file is given (except `tui`, which needs a file).
- **Output:** text by default, or JSON or CSV with `--format` (Ch 8).
- **Errors:** missing files, invalid UTF-8 and bad arguments each get a clear message and a nonzero exit code (Ch 10).
- **Out of scope:** regular expressions, async and following a file as it grows.

### 1.3 How the projects connect

```mermaid
flowchart LR
    A["A: CLI + TUI"] -->|"TUI front end"| C["C: macOS storage manager"]
    B["B: KV storage engine"] -->|"sink"| D["D: Streaming ETL"]
    E["E: C interop library"] -->|"archive source"| D
    E -->|"archive sizing"| C
    B -->|"exposed as tools"| F["F: MCP server"]
    C -->|"exposed as tools"| F
    D -->|"exposed as tools"| F
    F --> Claude["Claude via MCP"]
```

### 1.4 Book structure at a glance

```mermaid
flowchart TB
    P1["Part I: Foundations (Ch 1-11)"] --> MA["Milestone: Project A done"]
    MA --> P2["Part II: Memory and the OS (Ch 12-19)"]
    P2 --> MB["Milestone: Project B done"]
    MB --> P3["Part III: Concurrency (Ch 20-24)"]
    P3 --> MCD["Milestone: Projects C and D done"]
    MCD --> P4["Part IV: Interop and Platforms (Ch 25-27)"]
    P4 --> ME["Milestone: Project E done"]
    ME --> P5["Part V: Production Systems (Ch 28-34)"]
    P5 --> MF["Milestone: Project F capstone done"]
```

### 1.5 Book standards: visuals and citations

These two rules apply to every chapter. They're as much part of the book's identity as the projects are. Both follow the conventions already used in `~/github/books` (see §1.6).

#### Visual standard: show it, then explain it

- **Every chapter opens with a concept map:** one diagram that shows how the chapter's ideas relate, before any prose.
- **At least one diagram per major section.** If a section explains a mechanism (a move, a borrow, a poll, a syscall), it gets a picture of that mechanism.
- **Every chapter that does project work ends with a project diagram** showing the project's architecture *as of that chapter*, with the newly added parts highlighted. Readers can watch each project grow.
- **Before-and-after pairs** for every refactor or optimization (e.g., a lock-based design vs. a channel-based one, or memory layout before and after reordering fields).
- **Use the house diagram renderer.** The other books draw diagrams in HTML/CSS and inline SVG and render them with headless Chrome into a light `<id>.png` and a dark `<id>-dark.png` (see `src/how-pdf-rendering-works/tools/diagrams/common.py`: 672 px layout rendered at 2x, light/dark CSS variables, shared box/step/arrow classes). Copy that renderer into this book's `tools/diagrams/` so the figures match the rest of the site.
- **Diagram types to reach for:**

| Concept | Diagram form |
|---|---|
| Ownership, moves, borrows | Stack/heap box-and-arrow panels |
| Memory layout, padding, byte formats | Byte/bit-field grids (SVG) |
| Request flows, protocols, FFI calls | Sequence lanes with numbered steps |
| State machines (TUI, futures, connections) | State boxes with labeled transitions |
| Type and trait relationships | Box diagrams grouped by trait |
| Pipelines, architectures, module layout | Flow and layered-stack diagrams |
| Thread and task timelines | Horizontal timeline lanes (SVG) |
| Benchmarks and profiling results | Charts and flame graphs from real runs in the repo |

- **Mermaid is for planning only.** Mermaid diagrams are fine in planning files like this one (GitHub renders them), but book figures go through the house renderer. Mermaid rules when it is used: never use `\n` in node labels (use real newlines inside quotes or rephrase), and never use `1.` / `2.` list syntax in edge labels (use `(1)` `(2)`).
- **Every figure gets a number and caption** in the house style: `<figure data-embed="node/<id>"><figcaption>Figure 6.3. A mutable reborrow ends before the original borrow is used again.</figcaption></figure>`. Reference every figure in the text.
- **Charts come from real data.** Benchmark charts and flame graphs are generated from runs of the book's code, in light and dark versions, and the caption states the machine, Rust version and commit used.

#### Citation standard: every fact has a source

- **Every factual claim is cited.** This includes language behavior, standard library guarantees, OS and syscall behavior, version numbers and release dates, performance figures, history and every case-study claim.
- **Prefer primary sources,** in this order:
  1. Official specs and reference docs (The Rust Reference, std API docs, the Rustonomicon, RFCs, the MCP specification, POSIX, Apple developer docs, man pages)
  2. Official project docs and source code (Tokio, crate docs on docs.rs, the rust-lang/rust repository)
  3. Papers, conference talks and engineering blogs by the organizations involved (for case studies)
  4. Well-regarded secondary sources, only when no primary source exists
- **Pin to versions.** Cite the Rust version, crate version or spec revision the claim applies to, because behavior and APIs change.
- **Use the house citation format:** write `[n]` (or `[n, m]`) in the prose, and keep one numbered list under a `References` heading (`id="references"`) at the end of the book. `tools/build.py` turns each number into a link to `#ref-n` with the source shown on hover. It warns about a number with no matching reference, but not about a reference that is never cited, so check for those separately. Numbering is global across the book, not per chapter.
- **Code behavior can be cited to a test.** Claims like "this doesn't compile" or "this prints X" are backed by a compile-fail test or runnable example in the book's code, and the text points to it. Readers can check the claim themselves.
- **Benchmarks cite their own data:** the benchmark file, the commit and the machine spec.
- **No source, no claim.** If a fact can't be sourced, it's reworded as opinion or experience ("In my experience…") or removed.
- **Verify every reference before publishing,** the way the PDF books did ("verified references" in their handoffs): open each link, confirm it says what the text claims, and fix any that have moved.

### 1.6 Publishing target

The book will be published as a free, open-source online book in HTML on the books site, next to the existing titles, using the existing pipeline in `~/github/books`.

| What | Where (in `~/github/books`) |
|---|---|
| Book source (HTML, edited directly) | `src/building-systems-with-rust/export.html` |
| Metadata, theme and cover stack | `src/building-systems-with-rust/book.json` (copy the macOS Internals one) |
| Plans (this file) and handoff notes | `src/building-systems-with-rust/plans/master-plan.md`, `src/building-systems-with-rust/HANDOFF.md` |
| Diagram scripts | `src/building-systems-with-rust/tools/diagrams/` (`common.py` copied from How PDF Rendering Works) |
| Diagrams (PNG) | `building-systems-with-rust/img/<id>.png` and `<id>-dark.png` |
| Companion code (Cargo workspace) | `src/building-systems-with-rust/code/`, following the How PDF Works precedent (`src/how-pdf-works/code/`) |
| Built page | `building-systems-with-rust/index.html`, via `python3 tools/build.py` |
| Live URL | `https://shaynemeyer.github.io/books/building-systems-with-rust/` |

- **Structure in the export:** each Part is an `h1` ("Part I: Foundations") and each chapter an `h2` ("Chapter 5: Structs, Enums and Pattern Matching"). The build turns these into the table of contents and the cover's clickable parts map, so the five Parts in this outline map directly.
- **Draft until ready:** set `"draft": true` in `book.json` so the book stays off the library page until a milestone is published.
- **Milestones match Parts:** like the PDF books, deliver the book in milestones (one per Part), each with its chapters, figures, verified references and the code for that Part's project, and update `HANDOFF.md` after each.
- **Cover stack idea for `book.json` `theme.stack`:** "Your program" / "std · Tokio" / "core · alloc" / "Syscalls · Threads · Files" (kernel). Adjust to taste.
- **Credit:** set `written_with` in `book.json` to the model(s) used. No AI attribution lines in git commits (per `AGENTS.md`).
- **Style:** US English everywhere, in prose, headings, diagram labels and code identifiers (per `AGENTS.md`).
- **Glossary:** the PDF books include a sorted glossary; plan one here too (ownership, borrow, lifetime, `Send`, `Sync`, future, executor, ABI and so on).
- **Scale:** at 34 chapters with a diagram for every major section, this will likely be the largest book on the site, roughly 200+ figures (How PDF Works, the largest so far, has 149). Plan diagram scripts per Part, as How PDF Rendering Works did (`part1_2_defs.py`, `build1.py`, …).
- **Code CI:** `.github/workflows/building-systems-with-rust-ci.yml` tests the workspace on macOS, Linux and Windows, plus the minimum Rust version. Add a `fuzz/` folder beside the workspace for Project B, as How PDF Works does.

---

## 2. Revised Outline

Legend: 🆕 new · 🔀 moved · ✏️ revised · 🛠 project work for this chapter

### Introduction
- Book Organization ✏️ (describe the five Parts and the project milestones)
- Toolchain and Edition
- How to Read This Book ✏️ (add a "project track" reading path)

---

## Part I: Foundations

### Chapter 1: Why Rust for Systems Programming
- What Systems Programming Demands
- The Rust Value Proposition
- Historical Context: From C to Rust
- When Rust Is the Right Choice
- When Rust Is Not
- The Book's Approach and Projects ✏️ (see draft text in Appendix A)

🛠 Introduce all six projects and how they connect.

### Chapter 2: The Rust Toolchain and Build System
- Installing and Configuring the Toolchain
- Understanding rustc and the Compilation Pipeline
- Cargo Projects and Directory Layout
- Dependency Management and Version Resolution
- Features, Profiles and Build Scripts
- Cross-Compilation and Target Management
- `cargo test` and the Testing Workflow 🆕
- Summary

🛠 **A:** Create the Cargo workspace for the whole book. Scaffold Project A as a library crate plus a binary crate.

### Chapter 3: Modules, Crates and Visibility
- Crates vs Modules vs Packages
- The Module System and File Structure
- Visibility Rules and pub Paths
- Use Statements and Paths
- Using Derive Macros ✏️ (a short preview: what `#[derive(...)]` generates, with forward references to structs in Ch 5 and traits in Ch 8; writing procedural macros moved to Ch 26)
- Conditional Compilation with cfg
- Summary

🛠 **A:** Lay out Project A's modules (core library, CLI front end, config).

### Chapter 4: Types, Expressions and Control Flow
- Primitive Types and Their Sizes
- Type Inference and Annotations
- Compound Types: Tuples and Arrays
- Functions, Parameters and Return Values
- Control Flow: Match, If, Loops
- Closures: Syntax and Basic Use ✏️ (capture semantics moved to Ch 6)
- Summary

🛠 **A:** Argument parsing, the main control flow and a first `stats` that counts lines and bytes.

### Chapter 5: Structs, Enums and Pattern Matching 🆕
- Defining Structs and Tuple Structs
- Methods and Associated Functions with impl
- Enums as Algebraic Data Types
- Option: Representing Absence
- Exhaustive Pattern Matching and Destructuring
- Modeling State with Enums
- Summary

🛠 **A:** Model the `Command` enum (`stats`, `search`, `freq`) and the result types.

### Chapter 6: Ownership, Borrowing and Lifetimes 🔀 (was Ch 5)
- The Ownership Rules
- Move Semantics and Transfer of Ownership
- Borrowing and References
- Reborrowing and Mutable Borrowing
- Lifetimes and Lifetime Elision
- Non-Lexical Lifetimes (NLL)
- Closure Capture: By Reference, By Mutable Reference and By Move 🔀 (from Ch 4)
- Summary

🛠 **A:** Pass data through the processing pipeline by reference; explain the ownership decisions.

### Chapter 7: The String and Slice Types 🔀 (was Ch 6)
- str vs String vs String Literal
- UTF-8 Encoding and Character Boundaries
- Slices and Borrowed Views
- Performance of String Operations
- Working with Bytes and Encodings
- Custom String-Like Types
- Summary

🛠 **A:** Text-processing core: word and character counts for `stats`, and `search` returning borrowed slices of the input.

### Chapter 8: Generics, Traits and Trait Objects
- Generic Functions and Types
- Trait Definition and Implementation
- Trait Bounds and Where Clauses
- Associated Types and Type Aliases
- Trait Objects and Dynamic Dispatch
- Const Generics and Advanced Patterns
- Summary

🛠 **A:** Pluggable input sources (file, stdin) and output formatters (text, JSON, CSV) defined by traits.

### Chapter 9: Collections, Iterators and Data Structures ✏️ (was Ch 7, iterators added)
- Vec: The Dynamic Array
- VecDeque and LinkedList
- HashMap and HashSet
- BinaryHeap and BTreeMap
- The Iterator Trait and Lazy Evaluation 🆕
- Iterator Adapters and Consumers 🆕
- IntoIterator, iter and iter_mut 🆕
- Custom Collection Implementations
- Choosing the Right Collection
- Summary

🛠 **A:** `freq`: word counts in a `HashMap`, ranked and reported using iterator chains.

### Chapter 10: Error Handling 🆕
- Recoverable vs Unrecoverable Errors
- Result, the ? Operator and Error Propagation
- Designing Custom Error Types
- The Error Trait, Sources and Context
- thiserror vs anyhow: Libraries vs Applications
- When to Panic
- Summary

🛠 **A milestone — CLI complete:** a structured error model, user-friendly messages and exit codes.

### Chapter 11: Smart Pointers and Interior Mutability ✏️ (was Ch 9)
- Box and Heap Allocation
- Rc and Arc for Shared Ownership
- Interior Mutability: Cell and RefCell
- Weak References and Reference Cycles ✏️ (replaces "Mutex Guards and RwLock", which moved to Ch 20)
- Pin and Self-Referential Types
- Designing Custom Smart Pointers
- Summary

🛠 **A milestone — TUI complete:** add `textkit tui`, a ratatui front end over the same library: a synchronous event loop, app state and clean terminal restore. **End of Part I.**

---

## Part II: Memory and the Operating System

### Chapter 12: Stack, Heap and Data Layout 🔀 (was Ch 10)
- Stack Allocation and Call Frames
- Heap Allocation and the Global Allocator
- Data Layout, Alignment and Padding
- Repr Attributes and ABI Control
- Sized vs Dynamically Sized Types
- Measuring and Optimizing Layout
- Summary

🛠 **B:** Design the on-disk record layout for the storage engine.

### Chapter 13: Raw Pointers and Unsafe Rust 🔀 (was Ch 11)
- When Unsafe Is Necessary
- Raw Pointer Operations
- Unsafe Functions and Blocks
- Soundness and Undefined Behavior
- Pointer Provenance and Validity
- Establishing and Maintaining Invariants
- Summary

🛠 **B:** A safe wrapper for reading record headers from a byte buffer through raw pointers, with documented invariants. Ch 17 reuses it over a memory map.

### Chapter 14: Initialization, MaybeUninit and Volatile ✏️ (was Ch 12)
- Uninitialized Memory and ZSTs
- MaybeUninit: Safe Uninitialized Buffers
- Partial Initialization and Cleanup
- Volatile Operations
- Volatile Is Not Atomic ✏️ (short forward reference; full treatment in Ch 22)
- FFI-Safe Initialization
- Summary

🛠 **B:** Uninitialized read buffers for the engine's I/O path.

### Chapter 15: The Drop Trait and RAII 🔀 (was Ch 13)
- The Drop Trait and Destruction Order
- RAII Pattern in Rust
- Drop Guards and Scoped Resources
- Interaction with Move and Clone
- Leak and Forget Semantics
- Designing Resource-Safe APIs
- Summary

🛠 **B:** File-handle and lock-file guards. An explicit `close()` flushes, syncs and returns a `Result`; `Drop` is only a best-effort fallback, because it can't report errors.

### Chapter 16: System Calls and OS Interfaces 🔀 (was Ch 14)
- The Role of libc and syscalls
- Platform Abstraction Strategies
- Processes and Subprocess Management
- Environment Variables and Command-Line Arguments
- Signals and Interrupt Handling
- Cross-Platform System Programming
- Summary

🛠 **B:** fsync semantics and signal-safe shutdown. **C starts:** macOS-specific metadata calls (`std::os::macos`, libc).

### Chapter 17: Filesystem and File I/O 🔀 (was Ch 15)
- Path Types and Cross-Platform Paths
- File Handles and Descriptors
- Buffered and Raw I/O
- Directory Operations and Traversal
- Memory-Mapped Files
- Permissions, Ownership and Metadata
- Summary

🛠 **B:** Append-only data file, write-ahead log and mmap reader (applying the Ch 13 wrapper, plus the invariants specific to mapped files). **C:** Single-threaded directory walk; logical vs physical size and APFS clones.

### Chapter 18: Binary Formats and Serialization 🔀 (was Ch 23)
- Endianness and Byte Order
- Manual Binary Parsing
- Serde and Serialization Frameworks
- Compact Binary Formats
- Parsing Untrusted Binary Input
- Memory-Efficient Deserialization
- Summary

🛠 **B milestone — engine core complete:** record encoding and decoding, checksums, crash recovery and compaction.

### Chapter 19: Networking and Sockets 🔀 (was Ch 16)
- Socket Types and Address Families
- TCP Client and Server Programming
- UDP and Connectionless Communication
- Nonblocking I/O and Polling
- Protocol Implementation Strategies
- Network Error Handling
- Summary

🛠 **B milestone — complete:** a small blocking TCP protocol (a "mini Redis") in front of the engine, then a nonblocking version with mio. **End of Part II.**

---

## Part III: Concurrency

### Chapter 20: Threads and Shared-State Concurrency 🔀 (was Ch 17)
- Thread Creation and Lifetime Management
- Scoped Threads
- Send and Sync Traits
- Mutex, Mutex Guards and Shared Mutable State ✏️ (absorbs guard material from old Ch 9)
- RwLock for Read-Mostly Data
- Condition Variables and Synchronization
- Summary

🛠 **C:** Parallel directory walk with a worker pool; shared results map.

### Chapter 21: Message Passing and Channels ✏️ (was Ch 18)
- Channel Semantics and Variants
- mpsc: Multiple Producer, Single Consumer
- Bounded vs Unbounded Channels and crossbeam ✏️ (replaces "Watch and Oneshot Channels", which moved to Ch 23)
- Actor Pattern Implementation
- Work Distribution with Channels
- When to Choose Messages Over State
- Summary

🛠 **C:** Scanner-to-TUI event channel (reusing Project A's TUI). **D starts:** pipeline stages connected by bounded channels.

### Chapter 22: Atomics and Lock-Free Programming 🔀 (was Ch 19)
- Atomic Types and Operations
- Memory Ordering Explained (the single full treatment in the book)
- Building Lock-Free Data Structures
- Double-Checked Locking
- ABA Problem and Solutions
- When Lock-Free Is Worth It
- Summary

🛠 **C milestone — complete:** atomic progress counters, cancellation flag, duplicate detection by hashing, and moving files to the Trash.

### Chapter 23: Asynchronous Programming with Futures ✏️ (was Ch 20)
- Why Async: The C10K Problem
- Futures and Poll Semantics
- Async and Await Syntax
- Executors and Task Scheduling
- Async I/O and Epoll/Kqueue/IOCP
- Async Channels: mpsc, oneshot and watch 🔀 (from old Ch 18)
- Task Cancellation, Join and Select
- Summary

🛠 **F starts:** MCP server skeleton with JSON-RPC over stdio, written by hand.

### Chapter 24: Concurrent Architecture Patterns 🔀 (was Ch 21)
- Thread Pools and Work Scheduling
- Event Loops and Reactor Pattern
- Hybrid Sync/Async Architectures
- Backpressure and Flow Control
- Writing to a Database 🆕 (Project D's SQLite output: parameterized queries and SQL injection, transactions, and batched inserts as part of backpressure; ends with a short look at what changes with a networked database such as PostgreSQL: async clients, connection pools and lost connections)
- Deadlock, Livelock and Starvation
- Choosing Between Concurrency Models
- Summary

🛠 **D milestone — complete:** streaming ETL with constant memory, backpressure, and CSV/JSONL/Parquet → SQLite or Project B. **F:** request limits and backpressure in the MCP server. **End of Part III.**

---

## Part IV: Interop and Platforms

### Chapter 25: Foreign Function Interface 🔀 (was Ch 22)
- FFI Basics and extern Blocks
- Calling Conventions and ABI Compatibility
- Representing C Types in Rust
- Ownership Across Language Boundaries
- Callbacks and Function Pointers
- Panics Across the Boundary
- Building Safe FFI Wrappers
- Summary

🛠 **E:** Safe wrapper around libarchive (or zstd): opaque handles, read callbacks and Drop.

### Chapter 26: Dynamic and Static Linking ✏️ (was Ch 25)
- Library Types: lib, dylib, cdylib, staticlib, proc-macro ✏️
- Linking Models and Trade-Offs
- Executable Formats: ELF, Mach-O, PE
- Symbol Visibility and Link-Time Optimization
- Building Shared Libraries
- Writing Procedural Macros 🔀 (from old Ch 3)
- Deployment and Distribution
- Summary

🛠 **E milestone — complete:** build.rs with static vs dynamic linking of the C library. Plug it in as an ETL source (Project D) and an archive sizer (Project C).

### Chapter 27: No Std and Embedded Rust 🔀 (was Ch 24)
- The Difference Between std and core
- Setting Up no_std Projects
- Custom Allocators
- Panic Strategies in no_std
- Hardware Registers and Memory-Mapped I/O
- Cross-Compilation for Embedded Targets
- Summary

🛠 Optional exercise: a `no_std` build of Project B's record-encoding module. **End of Part IV.**

---

## Part V: Production Systems

### Chapter 28: Security Engineering in Rust 🔀 (was Ch 26)
- Rust's Safety Guarantees (and Their Limits)
- Integer Overflow and Wrapping Arithmetic
- Buffer Safety and Bounds Checking
- Path Traversal and Filesystem Security
- Dependency Supply Chain and Auditing
- Cryptographic API Usage and Best Practices
- Summary

🛠 **C:** Path-traversal and symlink hardening. **B:** Treat data files as untrusted input. **F:** Validate tool inputs.

### Chapter 29: Performance Engineering 🔀 (was Ch 27)
- Understanding Rust's Optimization Pipeline
- Cache Locality and Data-Oriented Design
- Memory Allocation Overhead
- Branch Prediction and Control Flow
- Vectorization and SIMD
- Release Builds, LTO and PGO
- Summary

🛠 **B / D:** Optimize engine reads and ETL throughput.

### Chapter 30: Profiling and Benchmarking 🔀 (was Ch 28)
- Benchmarking with Criterion
- CPU Profiling and Flame Graphs
- Memory Profiling
- Hardware Performance Counters
- Assembly-Level Analysis
- Microbenchmarking Pitfalls
- Summary

🛠 **B / D:** Criterion suites and flame graphs that back up the Ch 29 optimizations.

### Chapter 31: Testing, Debugging and Reliability 🔀 (was Ch 29)
- Unit, Integration and Doc Tests (builds on Ch 2)
- Property-Based Testing with Proptest
- Fuzzing with cargo-fuzz (libFuzzer) ✏️ (AFL and Honggfuzz as alternatives)
- Miri for Undefined Behavior Detection
- Sanitizers: ASan, TSan, MSan
- Debugging and Core Dumps
- Summary

🛠 **B:** Fuzz the record parser and property-test crash recovery. **E:** Run Miri and ASan on the FFI wrapper. **C:** Run TSan on the scanner.

### Chapter 32: Logging, Tracing and Observability 🔀 (was Ch 30)
- Logging with the log Crate
- Structured Logging
- Tracing with the tracing Crate
- Span-Based Instrumentation
- Metrics and Telemetry
- Observability in Production
- Summary

🛠 **F:** A span for each tool call, plus request metrics.

### Chapter 33: Capstone: Building an MCP Server ✏️ (was Ch 31, "Building a High-Performance Network Service")
- Requirements and Architecture Design
- The Model Context Protocol: Tools, Resources and Transports 🆕
- Async Server Implementation (stdio, with Streamable HTTP as an optional section)
- Connection Handling and Protocol
- Concurrency, Cancellation and Backpressure
- Exposing Projects B, C and D as Tools 🆕
- Hand-Rolled Protocol vs the Official Rust SDK (rmcp) 🆕
- Performance Optimization
- Testing and Deployment (registering with Claude Desktop and Claude Code)
- Summary

🛠 **F milestone — capstone complete.**

### Chapter 34: Real-World Rust Systems and Case Studies 🔀 (was Ch 32)
- Rust in the Linux Kernel
- Firecracker: Lightweight VM Management
- Cloudflare's Rust Migration
- Discord's Performance Improvements
- The Rust Ecosystem for Systems Programming
- Common Mistakes and Anti-Patterns
- Supply Chain and Security
- Career and Community
- Summary

---

## 3. Implementation Checklist

### Outline and structure
- [x] Create the manuscript with Part dividers (I–V) and the 34 chapter headings
- [ ] Check cross-references and "see Chapter N" mentions against the outline each milestone
- [x] Write "Book Organization" and "How to Read This Book" in the Introduction

### New and changed content
- [ ] Write Ch 5: Structs, Enums and Pattern Matching
- [ ] Write Ch 10: Error Handling
- [ ] Write the iterator sections in Ch 9
- [ ] Write "`cargo test` and the Testing Workflow" in Ch 2
- [ ] Keep Ch 3 to "Using Derive Macros"; write "Writing Procedural Macros" in Ch 26
- [ ] Cover closure syntax in Ch 4 and capture semantics in Ch 6
- [ ] Keep atomics out of Ch 14 (forward reference to Ch 22 only)
- [ ] Cover Mutex guards and RwLock in Ch 20, not Ch 11
- [ ] Cover oneshot and watch channels in Ch 23, not Ch 21
- [ ] Write "Writing to a Database" in Ch 24; keep PostgreSQL to prose, with no server needed for the code or CI
- [x] Write Ch 33 as the MCP capstone
- [x] Write Ch 34, the case studies
- [x] Write Ch 1, including "The Book's Approach and Projects" from the Appendix A text

### Book setup in `~/github/books`
- [x] Create `src/building-systems-with-rust/` with a draft `book.json` (`"draft": true`, rust-colored cover theme, Bricolage Grotesque, stack: Your program / std · Tokio / core · alloc / Syscalls · Threads · Files) and `plans/`
- [x] Add `tools/diagrams/` and `code/`
- [ ] Add a `showcase` block to `book.json` before publishing (it was left out of the draft because it points at a real figure and citation)
- [x] Save this file as `src/building-systems-with-rust/plans/master-plan.md`
- [x] Start `src/building-systems-with-rust/HANDOFF.md` (where things are, progress per milestone, conventions), modeled on the PDF books' handoffs
- [x] Add a "Book-Specific Handoffs" line for this book to `AGENTS.md`
- [x] Start `src/building-systems-with-rust/export.html` with Parts as `h1` and chapters as `h2` (edited directly, with no Claude Doc)
- [ ] Review the draft cover theme and stack in `book.json`
- [ ] Add the book to the README table when it's published

### Code (`src/building-systems-with-rust/code/`)
- [x] Create the Cargo workspace with `project-a-textkit`
- [ ] Add each later project's crate when its project starts
- [x] State the Rust edition and minimum supported Rust version (MSRV) in the Introduction, as How PDF Works does
- [ ] Tag a checkpoint per chapter (`rust-ch05-end`, `rust-ch10-end`, …) so readers can jump in anywhere
- [x] Add a CI workflow (format, Clippy and tests on macOS, Linux and Windows; Project C's macOS module is tested on macOS only)
- [x] Add a `fuzz/` folder for Project B
- [ ] Decide on the SQLite library for Project D
- [ ] Decide on the C library for Project E (libarchive recommended, zstd as a simpler fallback)

### Visuals and citations
- [x] Copy `common.py` from `src/how-pdf-rendering-works/tools/diagrams/` into this book's `tools/diagrams/`
- [ ] Add per-Part `defs`/`build` scripts as the book grows
- [x] Use the cover's rust color as the diagram accent (`#b7410e` light, `#F2A27A` dark)
- [ ] Write every figure as `<figure data-embed="node/<id>"><figcaption>Figure N.M. …</figcaption></figure>` and render `<id>.png` + `<id>-dark.png` into `building-systems-with-rust/img/`
- [ ] Cite with `[n]` in the prose and one global `References` list; check for numbers without a reference (`tools/build.py` doesn't report them)
- [ ] Add compile-fail tests (`compile_fail` doctests in `book-examples`) for every "this doesn't compile" claim
- [ ] Confirm Rust code blocks look right in the built page (fonts and highlighting in `assets/book.css`)
- [ ] Verify every reference per milestone; consider a link checker (e.g., lychee) over the built page
- [ ] Review pass per chapter: every paragraph with a factual claim has a numbered citation
- [ ] Draw each chapter's concept map before writing its prose (see Appendix C)
- [ ] Grow the glossary each milestone (started in Ch 1)

### Decisions (2026-12-13)
- **Manuscript:** written fresh from this plan. Any older draft is raw material only.
- **Crate names:** `project-a-textkit`, `project-b-kvstore`, `project-c-diskmap`, `project-d-etl`, `project-e-archive`, `project-f-mcp`, all with `publish = false`. Binaries use short names, such as `textkit`. Each crate is added when its project starts.
- **Project C:** macOS-only, with the platform code in one module. The portable core (scanner, channels, atomics) is also built and tested on Linux and Windows.
- **Windows:** Projects A, B, D, E and F run on Windows, and so does Project C's portable core. Ch 2 includes Windows setup. Ch 16, 17 and 19 teach through macOS and Linux, with short notes where Windows differs (file locking, syncing, shutdown, sockets); they don't teach the Windows API. Choose Project E's C library with its Windows build in mind, because that is the biggest risk.
- **Project F:** stdio is the required transport. Streamable HTTP is an optional section in Ch 33.
- **`no_std` exercise:** stays in Ch 27, marked optional.
- **Rust version:** edition 2024, `rust-version = "1.100"`, the version the code is tested on.

---

## Appendix A: Draft text for "The Book's Approach and Projects" (Ch 1)

This book is structured as a progressive curriculum in five Parts. Each chapter teaches concepts that build on the chapters before it, and each Part ends on a working project milestone. The material moves from Rust fundamentals, through memory and the operating system, to concurrency, interoperability and production engineering. The approach is technical and thorough: code examples are complete, mechanisms are explained in detail and trade-offs are analyzed explicitly.

Six projects are integrated throughout the book, and later projects build on earlier ones:

1. **Project A: `textkit`, a log and text analyzer, CLI first and TUI second.** It counts, searches and ranks the words in text files. A text-processing library sits behind a thin command-line front end that handles argument parsing, configuration, file I/O and comprehensive error handling. At the end of Part I it gains an interactive terminal UI built with ratatui over the same library. This project introduces the Rust toolchain, module organization, enums and pattern matching, and the Result-based error handling model. It also teaches the discipline of keeping logic out of the UI.
2. **Project B: Embedded key-value storage engine.** A log-structured store with an append-only data file, a write-ahead log, checksummed records, memory-mapped reads, crash recovery and compaction, later served over a small TCP protocol. This project covers data layout, byte order, repr attributes, manual binary encoding and decoding, unsafe code with documented invariants, RAII and socket programming.
3. **Project C: macOS storage manager.** A disk-usage analyzer that scans directories in parallel, handles APFS clones and sparse files, finds duplicates and reuses Project A's TUI for live progress. This project demonstrates thread-based concurrency, Send and Sync, channels, atomics and cooperative cancellation.
4. **Project D: Streaming ETL pipeline.** A pipeline engine that reads CSV, JSON Lines and Parquet, applies trait-based transform stages and writes to SQLite or Project B in constant memory. This project explores generics vs trait objects, iterators, serde and backpressure across sync and async boundaries.
5. **Project E: C interoperability library.** A safe Rust wrapper around a real C library, plugged back into Projects C and D. This project demonstrates FFI, repr(C), callbacks, ownership across language boundaries, linking models and building safe abstractions on top of unsafe code.
6. **Project F: MCP server for Claude (capstone).** An asynchronous Tokio service that speaks the Model Context Protocol and exposes Projects B, C and D as tools Claude can call. This project brings together async/await, cancellation safety, structured concurrency, backpressure, security hardening and observability.

These projects are not toy examples. They are realistic implementations that demonstrate production patterns, handle errors properly and can be extended for real use. The code for each project is a crate in a single Cargo workspace published alongside the book, with all dependencies, tests, build instructions and per-chapter checkpoints included.

---

## Appendix B: Old to new chapter mapping

| Old | New | Title |
|---|---|---|
| 1 | 1 | Why Rust for Systems Programming |
| 2 | 2 | The Rust Toolchain and Build System |
| 3 | 3 | Modules, Crates and Visibility |
| 4 | 4 | Types, Expressions and Control Flow |
| — | **5** | Structs, Enums and Pattern Matching 🆕 |
| 5 | 6 | Ownership, Borrowing and Lifetimes |
| 6 | 7 | The String and Slice Types |
| 8 | 8 | Generics, Traits and Trait Objects |
| 7 | **9** | Collections, Iterators and Data Structures 🔀 |
| — | **10** | Error Handling 🆕 |
| 9 | 11 | Smart Pointers and Interior Mutability |
| 10 | 12 | Stack, Heap and Data Layout |
| 11 | 13 | Raw Pointers and Unsafe Rust |
| 12 | 14 | Initialization, MaybeUninit and Volatile |
| 13 | 15 | The Drop Trait and RAII |
| 14 | 16 | System Calls and OS Interfaces |
| 15 | 17 | Filesystem and File I/O |
| 23 | **18** | Binary Formats and Serialization 🔀 |
| 16 | 19 | Networking and Sockets |
| 17 | 20 | Threads and Shared-State Concurrency |
| 18 | 21 | Message Passing and Channels |
| 19 | 22 | Atomics and Lock-Free Programming |
| 20 | 23 | Asynchronous Programming with Futures |
| 21 | 24 | Concurrent Architecture Patterns |
| 22 | 25 | Foreign Function Interface |
| 25 | **26** | Dynamic and Static Linking 🔀 |
| 24 | **27** | No Std and Embedded Rust 🔀 |
| 26 | 28 | Security Engineering in Rust |
| 27 | 29 | Performance Engineering |
| 28 | 30 | Profiling and Benchmarking |
| 29 | 31 | Testing, Debugging and Reliability |
| 30 | 32 | Logging, Tracing and Observability |
| 31 | 33 | Capstone: Building an MCP Server |
| 32 | 34 | Real-World Rust Systems and Case Studies |

---

## Appendix C: Diagram plan by chapter

A starting list of planned diagrams for each chapter. Each chapter's concept map is implied; these are the diagrams for its key mechanisms. "Project" means the project-progress diagram at the end of the chapter.

| Ch | Planned diagrams |
|---|---|
| 1 | Projects dependency map (§1.3); Rust's safety/control/performance trade-off vs C, C++, Go; timeline from C to Rust |
| 2 | rustc pipeline (source → HIR → MIR → LLVM IR → machine code); Cargo workspace layout; dependency resolution graph |
| 3 | Package/crate/module containment; module tree mapped to file tree; visibility scopes |
| 4 | Expression vs statement evaluation; control flow paths through `match`, `if` and loops |
| 5 | Enum memory layout with tag and niche; `match` exhaustiveness tree; command enum state machine (Project A) |
| 6 | Stack/heap boxes for a move; borrow scopes over a code timeline; NLL before vs after; lifetime regions; closure capture modes (by ref, by mut ref, by move) |
| 7 | `String` vs `&str` vs `&'static str` in memory; UTF-8 byte layout and char boundaries; slice as pointer + length |
| 8 | Monomorphization vs dynamic dispatch; vtable layout for `dyn Trait`; trait class diagram for Project A |
| 9 | `Vec` growth and reallocation; `HashMap` buckets; `BTreeMap` nodes; iterator adapter chain as a pipeline |
| 10 | Error propagation through `?` up the call stack; error type hierarchy; decision tree for panic vs `Result` |
| 11 | `Rc` strong/weak counts; `RefCell` borrow-state machine; reference cycle and how `Weak` breaks it; `Pin` guarantee; TUI event loop sequence (Project A) |
| 12 | Stack frames during a call chain; struct padding before and after field reordering; fat pointer layout |
| 13 | Safe/unsafe boundary with invariants; pointer provenance; UB examples as "allowed vs undefined" pairs |
| 14 | `MaybeUninit` buffer lifecycle (uninit → partial → init); volatile vs normal access |
| 15 | Drop order for nested structs and scopes; drop guard sequence; leak/forget paths |
| 16 | User space ↔ kernel boundary for a syscall; process/fork/exec sequence; signal delivery |
| 17 | File descriptor table; buffered vs raw I/O call counts; mmap page mapping; directory walk tree (Project C) |
| 18 | Big- vs little-endian bytes; storage engine record format as a byte layout; WAL and crash-recovery sequence (Project B) |
| 19 | TCP handshake and lifecycle state diagram; blocking vs nonblocking server; mini-Redis protocol sequence (Project B) |
| 20 | Thread lifetimes on a timeline; `Send`/`Sync` decision chart; mutex contention; parallel walker architecture (Project C) |
| 21 | Channel variants side by side; actor message flow; scanner → TUI pipeline (Project C); ETL stages with bounded channels (Project D) |
| 22 | Memory-ordering happens-before diagrams (Relaxed, Acquire/Release, SeqCst); lock-free stack push/pop; ABA sequence |
| 23 | Future state machine; poll/wake sequence between executor, reactor and task; select and cancellation timeline; MCP stdio message flow (Project F) |
| 24 | Reactor pattern; hybrid sync/async bridge; backpressure with full vs drained buffers; one transaction per row vs per batch (Project D); deadlock cycle |
| 25 | Rust ↔ C call sequence; ownership handoff across the boundary; callback trampoline; libarchive wrapper layers (Project E) |
| 26 | Static vs dynamic linking; Mach-O/ELF/PE section layout; proc-macro expansion flow |
| 27 | `core`/`alloc`/`std` layers; memory-mapped register layout |
| 28 | Attack surface map across Projects B, C and F; path traversal attack and fix; supply-chain dependency graph |
| 29 | Cache hierarchy and access costs; array-of-structs vs struct-of-arrays; SIMD lanes |
| 30 | Flame graphs from Projects B and D; Criterion result charts; before-and-after optimization comparisons |
| 31 | Testing pyramid; fuzzing feedback loop; Miri/sanitizer coverage matrix |
| 32 | Span tree for one MCP tool call; logs vs traces vs metrics |
| 33 | Full capstone architecture; MCP request lifecycle sequence; transport comparison (stdio vs Streamable HTTP); how B, C and D plug in as tools |
| 34 | Case-study architecture sketches (each one cited) |

---

## Appendix D: Primary sources by chapter

Starting points for citations. Confirm each URL and pin the version when writing the chapter.

### Core references (used throughout)
- The Rust Reference — https://doc.rust-lang.org/reference/
- The Rust Standard Library docs — https://doc.rust-lang.org/std/
- The Rust Programming Language (the Book) — https://doc.rust-lang.org/book/
- The Rustonomicon — https://doc.rust-lang.org/nomicon/
- Rust RFCs — https://rust-lang.github.io/rfcs/
- Rust API Guidelines — https://rust-lang.github.io/api-guidelines/

### By chapter

| Ch | Key sources |
|---|---|
| 1 | Rust release announcements on the official Rust blog; history from rust-lang.org; any statistics only from their original publishers |
| 2 | The Cargo Book (doc.rust-lang.org/cargo); The rustc Book (doc.rust-lang.org/rustc); Edition Guide (doc.rust-lang.org/edition-guide); rustc dev guide on the compilation pipeline (rustc-dev-guide.rust-lang.org) |
| 3–9 | The Rust Reference (items, visibility, types, patterns, traits); std docs for each type; RFC 2094 (non-lexical lifetimes) for Ch 6 |
| 10 | std `Error` trait docs; thiserror and anyhow docs on docs.rs; the Book's chapter on error handling |
| 11 | std docs for `Rc`, `Arc`, `Cell`, `RefCell`, `Weak` and `std::pin` |
| 12–15 | Rust Reference: type layout and `repr`; the Rustonomicon; Unsafe Code Guidelines (rust-lang.github.io/unsafe-code-guidelines); std docs for `MaybeUninit`, `ptr` and `Drop` |
| 16–17 | POSIX specifications (The Open Group); macOS man pages; Apple developer docs on APFS and the file system; std `fs`, `os::unix` and `os::macos` docs; memmap2 docs |
| 18 | std docs for byte-order methods (`to_le_bytes` etc.); serde docs (serde.rs); format specs for anything implemented |
| 19 | RFC 793 / RFC 9293 (TCP); std `net` docs; mio docs |
| 20–22 | std `thread`, `sync` and `sync::atomic` docs; *Rust Atomics and Locks* by Mara Bos (marabos.nl/atomics); C++ memory-model reference (cppreference) for ordering semantics; crossbeam and rayon docs |
| 23–24 | Asynchronous Programming in Rust (rust-lang.github.io/async-book); std `future` and `task` docs; Tokio docs and tutorial (tokio.rs); the original C10K article by Dan Kegel; SQLite docs on transactions and bound parameters (sqlite.org); docs for the chosen SQLite library |
| 25–26 | Rustonomicon FFI chapter; Rust Reference on external blocks and linkage; bindgen user guide (rust-lang.github.io/rust-bindgen); libarchive docs (libarchive.org); Apple Mach-O docs; ELF spec; Microsoft PE format docs |
| 27 | The Embedded Rust Book (doc.rust-lang.org/embedded-book); `core` and `alloc` docs |
| 28 | RustSec advisory database (rustsec.org); cargo-audit and cargo-deny docs; OWASP guidance on path traversal |
| 29–30 | The Rust Performance Book (nnethercote.github.io/perf-book); Criterion.rs user guide; Brendan Gregg's flame graph work (brendangregg.com); rustc PGO docs |
| 31 | Rust Fuzz Book (rust-fuzz.github.io/book); Miri repo (github.com/rust-lang/miri); rustc sanitizer docs in the unstable book; proptest docs |
| 32 | `log`, `tracing` and `tracing-subscriber` docs on docs.rs; OpenTelemetry docs |
| 33 | Model Context Protocol specification (modelcontextprotocol.io/specification), pinned to a dated revision; official Rust SDK (github.com/modelcontextprotocol/rust-sdk); JSON-RPC 2.0 spec (jsonrpc.org/specification) |
| 34 | Rust for Linux (rust-for-linux.com) and kernel docs; *Firecracker: Lightweight Virtualization for Serverless Applications* (NSDI 2020); Cloudflare's engineering blog posts; Discord's engineering blog post on moving from Go to Rust. **Case-study claims need the strictest citations in the book: cite the organization's own publication for every number.** |
