# How PDF Rendering Works (Volume 2): handoff notes

State after Milestone 2 (December 4, 2026). Parts I to IV (Chapters 1 to 10) are published live on the site. Read `AGENTS.md` and `plans/volume-2-plan.md` before continuing with Milestone 3 (Parts V–VI).

## Where things are

| What | Where (in `~/github/books`) |
| --- | --- |
| Book source | `src/how-pdf-rendering-works/export.html` |
| Metadata | `src/how-pdf-rendering-works/book.json` |
| Built page | `how-pdf-rendering-works/index.html` (via `python3 tools/build.py`) |
| Diagrams (PNG) | `how-pdf-rendering-works/img/<id>.png` and `<id>-dark.png` |
| Diagram scripts | `src/how-pdf-rendering-works/tools/diagrams/common.py`, `build1.py`, `part1_2_defs.py`, `build2.py`, `part3_4_defs.py` |
| Master plan | `src/how-pdf-rendering-works/plans/volume-2-plan.md` |
| Rust crate | `src/how-pdf-works/code/crates/pdf-render/` (shared workspace with `pdf-core`, Rust 1.85 MSRV) |
| Render test fixtures | `geometry-paths.pdf`, `color-images.pdf` in `crates/pdf-core/tests/fixtures/` (from `tools/render_fixtures.py`) |
| CLI entry point | `pdfx render IN PAGE OUT.png [--dpi N] [--svg OUT.svg] [--transparent] [--media-box] [--no-overprint] [--no-bpc]` |
| Local ISO 32000-2 EC3 specs | `docs/.local-only/pdf-standards/` (`ISO_32000-2_sponsored_EC3.pdf`, `PDF20_AN001-BPC.pdf`, ISO/TS 32001–32005 — gitignored, use for primary clause/formula verification) |

## Progress

- **Done (Milestone 1):** Parts I and II (Chapters 1–6), 16 figures, 14 verified references, sorted glossary, `crates/pdf-render` (`pixmap`, `geom`, `rasterize`, `stroke`, `clip`, `device`, `lib`), `pdfx render`, `geometry-paths.pdf`, and 20 `pdf-render` tests (including Poppler `pdftoppm` pixel-diff checks and hostile-input hardening). Also fixed a Volume 1 bug in `pdf-core/src/interp.rs` where `S` and `s` passed `stroke = false` to `paint()`.
- **Done (Milestone 2):** Parts III and IV (Chapters 7–10), 10 new figures (+ updated Fig. 0.1 = 26 total), 24 verified references, expanded sorted glossary, minimal `pdf-core` hooks (`CalGray`/`CalRGB`/`Lab` params, `ICCBased` profile bytes, `/Default*` substitution, `ExtGState` `/OP`/`/op`/`/OPM`/`/UseBlackPtComp`), `color_mgmt.rs` (Bradford CAT, `moxcms` ICC cache, ISO 18619 BPC, `Indexed`/`Separation`/`DeviceN`, CMYK/spot overprint preview), `image_decode.rs` (`zune-jpeg`, `hayro-jpeg2000`, `hayro-ccitt`, `hayro-jbig2`, `/Decode`, all 4 masks + `/SMask /Matte`), `image_draw.rs` (inverse-CTM unit-square mapping, nearest/premultiplied bilinear/box resampling), `color-images.pdf`, and 32 `pdf-render` tests (210 workspace total, zero Clippy warnings, zero duplicate deps, Rust 1.85 MSRV preserved).
- **Next (Milestone 3):** Parts V and VI (Chapters 11–15) — Text & Glyph Outlines (TrueType/CFF/Type 1 via `skrifa`, glyph cache, Type 3, Standard 14 fallback) and Paint (Axial, radial & mesh shadings Types 1–7; colored/uncolored tiling patterns).
- **Upcoming (Milestone 4):** Parts VII and VIII (Chapters 16–21) — Transparency (16 blend modes, isolated/knockout groups, alpha/luminosity SMasks) and Into Quire (annotations/forms, tiles/threads, pixel-diff suite, GPU look-ahead).

## Conventions

- **US English everywhere** (`color`, `rasterizer`, `serializing`, `behavior`, `defense`, `license`, `normalized`, `gray`, `center`, `labeled`).
- **Zero AI attribution lines in git commits.** Credit `Gemini 4 Neon` only in `book.json` / website footer.
- **Dark-mode diagrams:** Every Volume 2 diagram script imports `tools/diagrams/common.py` and emits both `<id>.png` (light) and `<id>-dark.png` (dark `#181A1D` chrome around untouched white-paper PDF renders). Use CSS variables (`--svg-*`, `--grid-*`, `.embed-img`, `.sep-top`) for any custom SVG or borders so both modes render cleanly from one definition.
- **Permissive-only pure-Rust crates** for Quire (MIT / Apache-2.0 / BSD-3-Clause / Zlib; zero C toolchains; zero `unsafe`).
