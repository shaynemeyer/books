# How PDF Rendering Works (Volume 2): handoff notes

State after Milestone 1 (December 4, 2026). Parts I and II (Chapters 1 to 6) are published live on the site. Read `AGENTS.md` and `plans/volume-2-plan.md` before continuing with Milestone 2 (Parts III–IV).

## Where things are

| What | Where (in `~/github/books`) |
| --- | --- |
| Book source | `src/how-pdf-rendering-works/export.html` |
| Metadata | `src/how-pdf-rendering-works/book.json` |
| Built page | `how-pdf-rendering-works/index.html` (via `python3 tools/build.py`) |
| Diagrams (PNG) | `how-pdf-rendering-works/img/<id>.png` |
| Diagram scripts | `src/how-pdf-rendering-works/tools/diagrams/build1.py`, `part1_2_defs.py` |
| Master plan | `src/how-pdf-rendering-works/plans/volume-2-plan.md` |
| Rust crate | `src/how-pdf-works/code/crates/pdf-render/` (shared workspace with `pdf-core`) |
| Vector test fixture | `src/how-pdf-works/code/crates/pdf-core/tests/fixtures/geometry-paths.pdf` (from `tools/render_fixtures.py`) |
| CLI entry point | `pdfx render IN PAGE OUT.png [--dpi N] [--svg OUT.svg] [--transparent] [--media-box]` |
| Local ISO 32000-2 EC3 specs | `docs/.local-only/pdf-standards/` (`ISO_32000-2_sponsored_EC3.pdf`, `PDF20_AN001-BPC.pdf`, ISO/TS 32001–32005 — gitignored, use for primary clause/formula verification) |

## Progress

- **Done (Milestone 1):** Parts I and II (Chapters 1–6), 16 figures, 14 verified references, sorted glossary, `crates/pdf-render` (`pixmap`, `geom`, `rasterize`, `stroke`, `clip`, `device`, `lib`), `pdfx render`, `geometry-paths.pdf`, and 20 `pdf-render` unit + integration tests (including Poppler `pdftoppm` pixel-diff checks and hostile-input hardening). Also fixed a Volume 1 bug in `pdf-core/src/interp.rs` where `S` and `s` passed `stroke = false` to `paint()`.
- **Next (Milestone 2):** Parts III and IV (Chapters 7–10) — ICC color management (`moxcms`), Separation/DeviceN/overprint preview, pure-Rust image codecs (`zune-jpeg`, `hayro-jpeg2000`, `hayro-jbig2`, `hayro-ccitt`), resampling, and masks. Note: `pdf-render` will set `rust-version = "1.92"` when adding `moxcms`/`hayro-*`, while `pdf-core` stays at `1.85`.
- **Upcoming:** Milestone 3 (Parts V–VI: Text & Paint, Chapters 11–15) and Milestone 4 (Parts VII–VIII: Transparency & Into Quire, Chapters 16–21).

## Conventions

- **US English everywhere** (`color`, `rasterizer`, `serializing`, `behavior`, `defense`, `license`, `normalized`, `gray`, `center`, `labeled`).
- **Zero AI attribution lines in git commits.** Credit `Gemini 4 Neon` only in `book.json` / website footer.
- **Permissive-only pure-Rust crates** for Quire (MIT / Apache-2.0 / BSD-3-Clause / Zlib; zero C toolchains; zero `unsafe`).
