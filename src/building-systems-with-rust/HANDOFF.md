# Building Systems with Rust: handoff notes

State on December 13, 2026: Chapter 1 is drafted as a pilot for the whole pipeline and is waiting for Shayne's review. Read this first in a new session, then `plans/master-plan.md`.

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
| Diagram scripts | `src/building-systems-with-rust/tools/diagrams/` (`common.py`, `build1.py`, `part1_defs.py`) |
| Diagrams (PNG) | `building-systems-with-rust/img/<id>.png` and `<id>-dark.png` |

Not created yet: the published page, CI and `fuzz/`.

## Progress

- Done: plan, workspace and diagram tools. `project-a-textkit` is an empty crate.
- Chapter 1 drafted: about 3,000 words, 7 figures, 28 references, 12 glossary entries. Its examples are tested in `book-examples`.
- Shared site changes made along the way, which affect every book: the `--drafts` option in `tools/build.py`, and wide mode in `assets/book.css`, where text, figures, tables and code now share one 1000px column.
- Next: apply any Chapter 1 feedback on tone and depth (it sets the pattern for the other 33), then write the Introduction and Chapter 2 (including the first `textkit` code).

## Chapter 1 notes

- The early Rust history (2006 to 2013) and the Rust Foundation's founding rest on one MIT Technology Review article [19]. A primary source would be better.
- Microsoft's "70% of vulnerabilities" post and rustfoundation.org blocked automated access, so neither is cited. Chromium's figures [3] are used instead.
- Compiler output and assembly claims come from Rust 1.100.0 and Apple clang 21 on Apple silicon. Recheck them if the Rust version changes.
- The advice in 1.4 and 1.5 is labeled as judgment.

## Conventions

- Write the manuscript fresh from the plan.
- `export.html` is edited directly. There is no Claude Doc for this book.
- Cite only pages that were opened and read. References are numbered across the whole book; the next is 29. `[n]` links only outside `<code>` and `<pre>`.
- `tools/build.py` warns about a citation with no matching reference and leaves `[n]` as plain text. It does not report references that are never cited, so check for those separately.
- Stable Rust doesn't check the error code in `compile_fail,E0505`, only that compilation fails. Run the snippet with `rustc` before quoting its error.
- The visual and citation standards are in section 1.5 of the plan; the publishing format is in section 1.6.
- US English everywhere. No AI attribution in commits. Do not commit or push unless asked.

## Diagrams

- Render Part I from the repository root: `uv run --no-project --with pillow src/building-systems-with-rust/tools/diagrams/build1.py`.
- The accent is the cover's rust color (`.acc`, `--svg-acc`). `.warm` is gold here so it doesn't clash.
- Figure ids must be unique and use only `0-9`, `a-f` and `-`, or the build won't match them.
- Check every figure in both light and dark.

## Code

- Edition 2024, `rust-version = "1.100"`, tested on Rust 1.100.0 (macOS).
- Chapter 2 builds on the empty `project-a-textkit` crate. The `textkit` spec is in section 1.2 of the plan.
- Add each project's crate to the workspace when its project starts. Names are under "Decisions" in the plan.
- Check with `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings`, run from `code/`.
