# Building Systems with Rust: handoff notes

State on December 14, 2026: the Introduction, Chapters 1 to 5 and sections 6.1 to 6.7 are drafted. Read this first in a new session, then `plans/master-plan.md`.

## Where things are

| What | Where (in `~/github/books`) |
| --- | --- |
| Plan, outline, decisions and checklist | `src/building-systems-with-rust/plans/master-plan.md` |
| Metadata and cover theme | `src/building-systems-with-rust/book.json` (`"draft": true`) |
| Book source | `src/building-systems-with-rust/export.html` (same format as the PDF books) |
| Draft preview | `building-systems-with-rust/draft.html` (gitignored), made by `python3 tools/build.py --drafts` |
| Rust workspace | `src/building-systems-with-rust/code/` |
| Project A | `code/crates/project-a-textkit/` (library and binary, both named `textkit`) |
| Short examples quoted in the text | `code/crates/book-examples/` (one module per chapter; "doesn't compile" claims are `compile_fail` doctests) |
| CI | `.github/workflows/building-systems-with-rust-ci.yml` (macOS, Linux, Windows and Rust 1.100) |
| Diagram scripts | `src/building-systems-with-rust/tools/diagrams/` (`common.py`; `build0.py` and `intro_defs.py` for the Introduction; `build1.py` and `part1_defs.py` for Part I) |
| Diagrams (PNG) | `building-systems-with-rust/img/<id>.png` and `<id>-dark.png` |

Not created yet: the published page and `fuzz/`.

## Progress

- Done: plan, workspace and diagram tools.
- Chapter 1 drafted: about 3,000 words, 7 figures, 28 references, 12 glossary entries. Its examples are tested in `book-examples`.
- Introduction drafted: Figure 0.1, Tables 0.1 and 0.2, references 29 to 31. Prerequisites, Rust version and platforms are covered there, not in section 1.6. It says the book can be followed on macOS, Linux and Windows; the first CI run (commit `2f76c5a`) passed on all three.
- Shared site changes made along the way, which affect every book: the `--drafts` option in `tools/build.py`, and wide mode in `assets/book.css`, where text, figures, tables and code now share one 1000px column.
- Chapter 2 code: `textkit` prints its name and version, with one unit test, one doc test and one integration test (`tests/cli.rs`) for section 2.7 to use. Passes on macOS; not yet run in CI. Counting lines and bytes waits for Chapter 4.
- Chapter 2's concept map is Figure 2.1 (`b94d20e7-61cf`). It follows the order of a build, so 2.3 comes before 2.2; the opening explains this.
- Shayne approved Chapter 1's style for the rest of the book (December 13, 2026).
- Chapter 2's opening and section 2.1 drafted: Figure 2.2 (`3e71a0d9-c45b`), Table 2.1, references 32 to 41, 4 glossary entries. The Windows setup steps come from the official docs and are untested. Shayne will test Windows once the book is complete, so keep a list here of what to check: the install steps in 2.1, the walkthroughs in 2.3 to 2.5, building a Linux program with `rust-lld` in 2.6, and adding the three tests in 2.7.
- Section 2.2 drafted: Figure 2.3 (`7c4d15be-82fa`), references 42 to 48, 5 glossary entries. Its examples are in `book-examples/src/ch02.rs`. The MIR and assembly come from Rust 1.100.0 on Apple silicon, so recheck them if the version changes. It leaves overflow settings, codegen units and incremental builds for 2.5 to explain.
- Section 2.3 drafted: Figure 2.4 (`9b2e60fa-17dc`), Tables 2.2 and 2.3, references 49 to 56, 3 glossary entries. The reader creates a `systems` workspace and the first `textkit`; every step was run on macOS and Linux. With Cargo 1.100, `cargo new crates/x` makes a nested Git repository if `crates/` doesn't exist yet, so the steps create it first. Recheck that if the version changes. The doc test and integration test are left for 2.7.
- Section 2.4 drafted: Figures 2.5 (`d85f3c21-6e0b`) and 2.6 (`41ac97e5-b2d8`), Table 2.4, references 57 to 63, 3 glossary entries. It uses a throwaway `finder` project with `regex`, because `textkit` has no dependencies yet. Crate versions and Cargo output were captured on December 14, 2026, and aren't covered by a test.
- Section 2.5 drafted: Figure 2.7 (`c20d7a58-93ef`), Table 2.5, references 64 to 66, 3 glossary entries. It continues the throwaway `finder` project. The program sizes were measured once, on December 14, 2026, with Rust 1.100.0 on Apple silicon. No test covers the `finder` or build script examples.
- Checked on Linux, December 14, 2026: the install steps in 2.1, the walkthroughs in 2.3 to 2.5 and the workspace tests (dev, and `book-examples` in release) all passed in a clean Ubuntu 24.04 arm64 container under Podman, with Rust 1.100.1. The overflow check setting and the program sizes were only tried on macOS.
- Section 2.6 drafted: Figure 2.8 (`5ea9c3b7-14d0`), Table 2.6, references 67 to 72, 2 glossary entries, and `home_variable` in `ch02.rs`. On December 14, 2026, `textkit` was cross-compiled on a Mac with `rust-lld` for both musl targets: the Arm build ran in Ubuntu and Alpine containers, and the Intel build ran in Alpine under emulation. Only a Mac was tried as the host.
- Section 2.7 drafted: Figure 2.9 (`e6b84f02-7d1c`), Table 2.7, references 73 to 77, 3 glossary entries. The reader adds the same three tests that are in the repository, which matched the text until 3.7 moved `version` and its tests to `cli.rs`. `tests/cli.rs` matched until 4.7 changed it.
- Section 2.8, the summary, drafted: Figure 2.10 (`a37d92ce-50f4`), the first project diagram, with no new references. It sets the pattern for later chapters: one bullet per section, "Project A so far" with the diagram, a check to run, and a lead-in to the next chapter. In project diagrams, orange is new, blue is existing and dashed is planned (`later` and `checks` in `part1_defs.py`).
- Chapter 2 is fully drafted: sections 2.1 to 2.8, Figures 2.1 to 2.10, Tables 2.1 to 2.7.
- Chapter 3's opening and section 3.1 drafted: Figures 3.1 (`f1c86b3a-40e7`, the concept map) and 3.2 (`2d9e70b5-c8a4`), Table 3.1, references 78 to 80, 3 glossary entries. It uses a throwaway `line-counter` package, so `textkit` is unchanged. The private-function, `crate::` and duplicate-type errors have `compile_fail` doctests in `ch03.rs`; the exact messages and the cyclic dependency error were captured on macOS on December 14, 2026.
- Section 3.2 drafted: Figure 3.3 (`84b6f1d3-9e2c`), Table 3.2, reference 81. It continues `line-counter`, and the finished version is `ch03/stats_in_files.rs` in `book-examples`. The errors in Table 3.2 were captured on macOS on December 14, 2026. The file name case problem was reproduced on a case-sensitive APFS disk image, not on Linux itself.
- Section 3.3 drafted: Figure 3.4 (`e37a5c90-1bd8`), Table 3.3, references 82 to 85, 1 glossary entry. `line-counter` gains a `report` module, and `words` becomes `pub(crate)`; `ch03/report.rs` and `ch03/stats_in_files.rs` in `book-examples` match it. The errors have `compile_fail` doctests. The unused-function warning and the `unreachable_pub` lint were checked by hand on macOS on December 14, 2026.
- Section 3.4 drafted: Figure 3.5 (`0fa4d762-3c9b`), Tables 3.4 and 3.5, references 86 to 89, 2 glossary entries. It finishes `line-counter`: both modules are private, and `lib.rs` re-exports `title` and `summary`. `book-examples` has a small `facade` module for this, and doctests for every error except E0364, which was checked by hand on macOS on December 14, 2026.
- Section 3.5 drafted: Figure 3.6 (`7be09a4f-62d1`), Table 3.6, references 90 to 94, 1 glossary entry. The examples, including the version-ordering trap, are in `ch03/derived.rs`. It promises more on `Default` in Chapter 5, `Clone` and `Copy` in Chapter 6, equality in Chapter 8, ordering and hashing in Chapter 9, `serde` in Chapter 18 and writing a derive macro in Chapter 26.
- Section 3.6 drafted: Figure 3.7 (`c5d20e8b-47fa`), Table 3.7, references 95 to 97, 1 glossary entry. `ch03/platform.rs` has one file per platform. CI passed on macOS, Linux, Windows and Rust 1.100 (commit `abdcc03`), so both sides are tested. The misspelled-condition warning and the missing `windows.rs` case were captured on macOS on December 14, 2026.
- Section 3.7, the summary, drafted: Figure 3.8 (`96e3b1af-08d7`), no new references. `textkit` now has private modules `cli`, `config` and `stats`, and `lib.rs` re-exports `version`, `Config` and `Counts`. The source files match the text, so keep them in step. `Config` and `Counts` aren't used by the program yet.
- Chapter 3 is fully drafted: sections 3.1 to 3.7, Figures 3.1 to 3.8, Tables 3.1 to 3.7.
- Chapter 4's opening and section 4.1 drafted: Figures 4.1 (`4a91c7e2-b6d3`, the concept map) and 4.2 (`1b8f53d0-2ae9`), Tables 4.1 and 4.2, references 98 to 109, 2 glossary entries. It uses a throwaway `last-line` project, so `textkit` is unchanged. The examples are tested in `ch04.rs`, in dev and release builds on macOS, and in dev builds by CI on macOS, Linux, Windows and Rust 1.100 (commit `b2bc957`). It promises `Option` in Chapter 5, character counts in Chapter 7 and handling `try_from` errors in Chapter 10.
- Section 4.2 drafted: Figure 4.3 (`6c0e94ab-35f7`), Table 4.3, references 110 to 115, 2 glossary entries. It uses a throwaway `line-limit` project. The examples are in `ch04.rs`, tested in dev and release builds on macOS, and in dev builds by CI on macOS, Linux, Windows and Rust 1.100 (commit `b2bc957`); the exact error messages were captured on macOS on December 14, 2026. It promises `()` in 4.3 and `mut` and loops in 4.5.
- Section 4.3 drafted: Figure 4.4 (`d27b4e08-91cf`), Table 4.4, references 116 to 119, 4 glossary entries. It uses a throwaway `byte-counts` project, and the examples are in `ch04.rs`, tested in dev and release builds on macOS, and in dev builds by CI on macOS, Linux, Windows and Rust 1.100 (commit `b2bc957`). The stack overflow from a 100 MB array was checked by hand on macOS on December 14, 2026, and has no test. It promises the usual cause of a stray `()` in 4.4, and the stack, heap and layout in Chapter 12.
- Section 4.4 drafted: Figure 4.5 (`a9f5017c-6ed2`), Table 4.5, references 120 to 124, 3 glossary entries. It uses a throwaway `average-line` project, and the examples are in `ch04.rs`, tested in dev and release builds on macOS and in CI (commit `4e3e516`). It promises `if` and `match` as expressions in 4.5, and how arguments are copied, borrowed or moved in Chapter 6.
- CI also runs the `book-examples` tests in a release build since commit `be7af82`. At commit `4e3e516`, all of Chapter 4 passed: every test in dev builds on macOS, Linux, Windows and Rust 1.100, and `book-examples` in release builds on the three systems. CI does not test `textkit` in a release build.
- Section 4.5 drafted: Figures 4.6 (`f83d16b0-a24c`) and 4.7 (`35ce82d7-0b9f`), Tables 4.6 and 4.7, references 125 to 130, 2 glossary entries. It uses a throwaway `log-levels` project, and the examples are in `ch04.rs`, tested in dev and release builds on macOS and in CI (commit `4e3e516`). It promises patterns for structs and enums in Chapter 5, and `'static` in Chapter 6.
- Section 4.6 drafted: Figure 4.8 (`e04b9d73-c81a`), Table 4.8, references 131 to 134, 3 glossary entries. It uses a throwaway `line-filter` project, and the examples are in `ch04.rs`, tested in dev and release builds on macOS and in CI (commit `4e3e516`). It promises how closures capture in Chapter 6, `impl Fn` in Chapter 8 and iterators in Chapter 9.
- Section 4.7, the summary, drafted: Figure 4.9 (`72d1fe4a-95b3`), reference 135, 1 glossary entry. `textkit stats [FILE]` counts lines and bytes, from a file or standard input. `--version` prints the version, and anything else prints usage on standard error with exit code 2. Missing files and invalid UTF-8 still panic, until Chapter 10. The source files matched the text until 5.7 changed `cli.rs`, `lib.rs` and `main.rs`; `tests/cli.rs` still does. Tested on macOS and in CI (commit `4e3e516`).
- Chapter 4 is fully drafted: sections 4.1 to 4.7, Figures 4.1 to 4.9, Tables 4.1 to 4.8.
- Chapter 5's opening and section 5.1 drafted: Figures 5.1 (`0d6b82f5-91ae`, the concept map) and 5.2 (`b3e7195c-08fd`), Table 5.1, references 136 to 140, 4 glossary entries. It uses a throwaway `line-rules` project, so `textkit` is unchanged. The examples are in `ch05.rs`, tested in dev and release builds on macOS and in CI (commit `7229967`). The error messages and the 24-byte size of `Rules` were captured on macOS on December 14, 2026. It promises handwritten default values in 5.2, moves and lifetimes in Chapter 6, operators for newtypes in Chapter 8 and layout in Chapter 12.
- Section 5.2 drafted: Figure 5.3 (`e5a90c34-7d2f`), Table 5.2, references 141 to 145, 3 glossary entries. It continues `line-rules`: `keeps` becomes a method, and `Default` is written by hand. The examples are in `ch05/methods.rs`, tested in dev and release builds on macOS and in CI (commit `ad50824`). It promises moves in Chapter 6, and traits, including adding methods to types from other crates, in Chapter 8.
- Section 5.3 drafted: Figure 5.4 (`f70b1d6e-c3a5`), Table 5.3, references 146 to 149, 4 glossary entries. It uses a throwaway `log-events` project. The examples are in `ch05/events.rs`, tested in dev and release builds on macOS and in CI (commit `aca6e79`). The 32-byte size of `Event` was measured on macOS on December 14, 2026. It promises patterns in 5.5, ruling out impossible combinations in 5.6, and `Box` for large variants in Chapter 11.
- Section 5.4 drafted: Figure 5.5 (`1c94e8a7-5db0`), Table 5.4, reference 150, 2 glossary entries. It uses a throwaway `first-error` project. The examples are in `ch05/absence.rs`, tested in dev and release builds on macOS and in CI (commit `20db6f1`). It leaves `if let` and `let else` for 5.5, and promises borrowing in Chapter 6, generic types in Chapter 8, and `Result` and `?` for errors in Chapter 10.
- Section 5.5 drafted: Figure 5.6 (`a8d25f90-e1b7`), Tables 5.5 and 5.6, references 151 and 152, 2 glossary entries. It uses a throwaway `event-report` project. The examples are in `ch05/patterns.rs`, tested in dev and release builds on macOS and in CI (commit `773b62f`). The misspelled-variant example was checked by hand on macOS on December 14, 2026, and has no test. It leaves `while let` for a later chapter that needs it, and promises references and moves in Chapter 6.
- Section 5.6 drafted: Figure 5.7 (`93f6d0c2-4ae8`), Table 5.7, reference 153, 2 glossary entries. It uses a throwaway `download-state` project. The examples are in `ch05/states.rs`, tested in dev and release builds on macOS and in CI (commit `756f64a`). It promises `Result` for actions that make no sense in Chapter 10.
- Section 5.7, the summary, drafted: Figure 5.8 (`4be17a9d-02fc`), reference 154, 1 glossary entry. `textkit` gains `command.rs` (`Command`, with `from_args`) and `report.rs` (`Report`, with `to_text`), and `run` takes a `&Command` and returns a `Report`. What the program does is unchanged, and so is `tests/cli.rs`. The source files match the text, so keep them in step. `Command` has only `Stats` and `Version`; `Search` and `Freq` come with their chapters. The two errors shown for a new variant and a new field were captured on macOS on December 14, 2026. Tested on macOS and in CI (commit `570ea55`).
- Chapter 5 is fully drafted: sections 5.1 to 5.7, Figures 5.1 to 5.8, Tables 5.1 to 5.7.
- Chapter 6 opening and section 6.1 drafted: Figures 6.1 (`c8027be4-69d1`) and 6.2 (`27d5e9b0-a46c`), Table 6.1, references 155 to 158, 6 glossary entries. It uses a throwaway `ownership-rules` project. The examples are in `ch06/rules.rs`, tested in dev and release builds on macOS and in CI (commit `3060156`). Stack and heap are introduced briefly here, with the details left to Chapter 12, and `Drop` to Chapter 15.
- Section 6.2 drafted: Figure 6.3 (`e1b40d93-58f7`), Table 6.2, references 159 to 163, 4 glossary entries. It uses a throwaway `moving-values` project. The examples are in `ch06/moves.rs`, tested in dev and release builds on macOS and in CI (commit `3060156`). The error messages were captured on macOS on December 14, 2026. It promises lending a value in 6.3, and what happens to `&mut` references in 6.4.
- Section 6.3 drafted: Figures 6.4 (`50c7d2ae-1f96`) and 6.5 (`b96e3f08-d4a1`), Tables 6.3 and 6.4, 5 glossary entries, no new references. It uses a throwaway `lending-values` project. The examples are in `ch06/references.rs`, tested in dev and release builds on macOS and in CI (commit `27c74db`). The error messages were captured on macOS on December 14, 2026. It promises `&str` and `String` in Chapter 7, returned references in 6.5, and when a borrow ends in 6.6. The glossary entries for Module and Module tree, which had ended up in a list in 2.2, were moved to the glossary.
- Section 6.4 drafted: Figure 6.6 (`6fa2d815-03ce`), Table 6.5, references 164 to 167, 2 glossary entries. It uses a throwaway `passing-edits` project. The examples are in `ch06/reborrowing.rs`, tested in dev and release builds on macOS and in CI (commit `a4b6ae8`). When a reference is reborrowed automatically isn't fully documented, so Table 6.5 rests on tests with Rust 1.100; recheck it if the version changes. `borrow_lanes` in `part1_defs.py` draws the timeline, and can be used again for 6.6.
- Section 6.5 drafted: Figure 6.7 (`d74b19e6-a03f`), Table 6.6, references 168 to 170, 2 glossary entries. It uses a throwaway `returned-text` project. The examples are in `ch06/lifetimes.rs`, tested in dev and release builds on macOS and in CI (commit `8d6bc6c`). The error messages were captured on macOS on December 14, 2026. It promises that `search` in Chapter 7 will return results that borrow from the input, like `Match` here.
- Section 6.6 drafted: Figure 6.8 (`0e95b7c4-d26a`), Table 6.7, references 171 to 173, 1 glossary entry. It uses a throwaway `last-use` project. The examples are in `ch06/last_use.rs`, tested in dev and release builds on macOS and in CI (commit `820d0b5`). It says that `first_or_add` is still refused by Rust 1.100. If a later version accepts it (Polonius), its `compile_fail` doctest will fail, and the text needs changing. It promises locks in Chapter 20 and `entry` in Chapter 9.
- Section 6.7 drafted: Figure 6.9 (`8c3de592-70b1`), Table 6.8, references 174 to 176, no new glossary entries (Capture was extended). It uses a throwaway `captured-values` project. The examples are in `ch06/captures.rs`, tested in dev and release builds on macOS, not yet in CI. It promises `move` closures for threads in Chapter 20.
- Next: section 6.8, the summary. The chapter's project work, in 6.8, is to pass data through `textkit` by reference, and to explain the ownership decisions.

## Chapter 1 notes

- The early Rust history (2006 to 2013) and the Rust Foundation's founding rest on one MIT Technology Review article [19]. A primary source would be better.
- Microsoft's "70% of vulnerabilities" post and rustfoundation.org blocked automated access, so neither is cited. Chromium's figures [3] are used instead.
- Compiler output and assembly claims come from Rust 1.100.0 and Apple clang 21 on Apple silicon. Recheck them if the Rust version changes.
- The advice in 1.4 and 1.5 is labeled as judgment.

## Conventions

- Write the manuscript fresh from the plan.
- `export.html` is edited directly. There is no Claude Doc for this book.
- Cite only pages that were opened and read. References are numbered across the whole book; the next is 177. `[n]` links only outside `<code>` and `<pre>`.
- `tools/build.py` warns about a citation with no matching reference and leaves `[n]` as plain text. It does not report references that are never cited, so check for those separately.
- Stable Rust doesn't check the error code in `compile_fail,E0505`, only that compilation fails. Run the snippet with `rustc` before quoting its error.
- The visual and citation standards are in section 1.5 of the plan; the publishing format is in section 1.6.
- US English everywhere. No AI attribution in commits. Do not commit or push unless asked.

## Diagrams

- For the Introduction, run `build0.py` the same way as `build1.py` below.
- Render Part I from the repository root: `uv run --no-project --with pillow src/building-systems-with-rust/tools/diagrams/build1.py`.
- The accent is the cover's rust color (`.acc`, `--svg-acc`). `.warm` is gold here so it doesn't clash.
- Figure ids must be unique and use only `0-9`, `a-f` and `-`, or the build won't match them.
- Check every figure in both light and dark.

## Code

- Edition 2024, `rust-version = "1.100"`, tested on Rust 1.100.0 (macOS).
- The `textkit` spec is in section 1.2 of the plan.
- Write portable code: everything except Project C's macOS module must also pass on Linux and Windows. See "Windows" under "Decisions" in the plan.
- Add each project's crate to the workspace when its project starts. Names are under "Decisions" in the plan.
- Check with `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings`, run from `code/`.
