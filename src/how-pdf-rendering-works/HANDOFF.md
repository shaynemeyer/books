# How PDF Rendering Works (Volume 2): handoff notes

State after Milestone 4 (December 6, 2026). **All eight parts (Chapters 1 to 21, 51 light + dark figures, 37 verified references)** are complete and published live on the site. Read `AGENTS.md` and `plans/volume-2-plan.md` for full architectural context.

## Where things are

| What | Where (in `~/github/books`) |
| --- | --- |
| Book source | `src/how-pdf-rendering-works/export.html` |
| Metadata | `src/how-pdf-rendering-works/book.json` |
| Built page | `how-pdf-rendering-works/index.html` (via `python3 tools/build.py`) |
| Diagrams (PNG) | `how-pdf-rendering-works/img/<id>.png` and `<id>-dark.png` (51 pairs = 102 PNGs) |
| Diagram scripts | `src/how-pdf-rendering-works/tools/diagrams/common.py`, `build1.py`–`build4.py`, `part1_2_defs.py`, `part3_4_defs.py`, `part5_6_defs.py`, `part7_8_defs.py` |
| Master plan | `src/how-pdf-rendering-works/plans/volume-2-plan.md` |
| Rust crate | `src/how-pdf-works/code/crates/pdf-render/` (shared workspace with `pdf-core`, `pdf-wasm`, `pdfx`; needs Rust 1.88 because of the `hayro` codecs, while `pdf-core` alone supports 1.85) |
| Render test fixtures | `geometry-paths.pdf`, `color-images.pdf`, `text-render.pdf`, `paint-shadings.pdf`, `transparency-annots.pdf` in `crates/pdf-core/tests/fixtures/` (from `tools/render_fixtures.py`) |
| CLI entry point | `pdfx render IN PAGE OUT.png [--dpi N] [--svg OUT.svg] [--transparent] [--media-box] [--no-overprint] [--no-bpc] [--hint none|auto|native] [--no-annots] [--print]` |
| WASM entry point | `pdf-wasm` exports `pdf_render_page_rgba(ptr, len, page_index, dpi)` (compiles cleanly for `wasm32-unknown-unknown`) |
| Local ISO 32000-2 EC3 specs | `docs/.local-only/pdf-standards/` (`ISO_32000-2_sponsored_EC3.pdf`, `PDF20_AN001-BPC.pdf`, ISO/TS 32001–32005 — gitignored, use for primary clause/formula verification) |

## Progress

- **Done (Milestone 1):** Parts I and II (Chapters 1–6), 16 figures, 14 verified references, sorted glossary, `crates/pdf-render` (`pixmap`, `geom`, `rasterize`, `stroke`, `clip`, `device`, `lib`), `pdfx render`, `geometry-paths.pdf`, and 20 `pdf-render` tests (including Poppler `pdftoppm` pixel-diff checks and hostile-input hardening). Also fixed a Volume 1 bug in `pdf-core/src/interp.rs` where `S` and `s` passed `stroke = false` to `paint()`.
- **Done (Milestone 2):** Parts III and IV (Chapters 7–10), 10 new figures (+ updated Fig. 0.1 = 26 total), 24 verified references, expanded sorted glossary, minimal `pdf-core` hooks (`CalGray`/`CalRGB`/`Lab` params, `ICCBased` profile bytes, `/Default*` substitution, `ExtGState` `/OP`/`/op`/`/OPM`/`/UseBlackPtComp`), `color_mgmt.rs` (Bradford CAT, `moxcms` ICC cache, ISO 18619 BPC, `Indexed`/`Separation`/`DeviceN`, CMYK/spot overprint preview), `image_decode.rs` (`zune-jpeg`, `hayro-jpeg2000`, `hayro-ccitt`, `hayro-jbig2`, `/Decode`, all 4 masks + `/SMask /Matte`), `image_draw.rs` (inverse-CTM unit-square mapping, nearest/premultiplied bilinear/box resampling), `color-images.pdf`, and 32 `pdf-render` tests.
- **Done (Milestone 3):** Parts V and VI (Chapters 11–15), 12 new figures (+ updated Fig. 0.1 = 38 total, light + dark), 30 verified references, expanded sorted glossary, minimal `pdf-core` hooks (`FontProgram`, `CidToGidMap`, `cache_id`, `Shading` mesh stream/bit fields, `Pattern::Tiling` stream/resources, `Interpreter::run_with_state`), `skrifa` v0.50 (`features = ["type1"]`, MIT/Apache-2.0, MSRV 1.85), `font.rs`, `text.rs`, `shading.rs` (Types 1–7), `pattern.rs` (colored/uncolored tiling + Type 2 shading patterns), `text-render.pdf` & `paint-shadings.pdf`, and 43 `pdf-render` tests.
- **Done (Milestone 4 — Volume 2 Complete):** Parts VII and VIII (Chapters 16–21), 13 new figures (+ final Fig. 0.1 = 51 total light + dark pairs), 37 verified references, expanded sorted glossary, minimal `pdf-core` hooks (`Interpreter::form` `/Group /S /Transparency` state reset per §11.6.6, `soft_mask_ctm` + `soft_mask_id` capture at `gs` time per §11.6.5.1), `blend.rs` (all 16 PDF blend modes including PDF 2.0 continuous `ColorDodge`/`ColorBurn` edge cases and HSL `Lum`/`Sat`/`ClipColor`/`SetLum`/`SetSat`), `transparency.rs` (isolated/non-isolated/knockout groups per §11.4.8 with backdrop removal + `/SMask` `/Alpha` & `/Luminosity` with `/BC` & `/TR`, plus ISO 32000-2 §11.4.7 isolated page group compositing), `annot_draw.rs` (`/F` visibility flags, `/AP /N` + `/AS`, and appearance-less fallback synthesis), `tile.rs` (`render_page_region`, `render_page_tiled_parallel`, `render_pages_parallel`, `render_page_progressive` with `AtomicBool` cancellation), `metrics.rs` (O(W×H) summed-area-table SSIM + RMSE), `pdf-wasm` `pdf_render_page_rgba` (`wasm32-unknown-unknown` verified), `pdfx render --no-annots --print`, `transparency-annots.pdf`, and 57 `pdf-render` tests (236 workspace total, zero Clippy warnings, zero duplicate deps, zero `unsafe` in `pdf-render`, Rust 1.88 minimum, 17-page Poppler SSIM/RMSE sweep passing).

## Conventions

- **US English everywhere** (`color`, `rasterizer`, `serializing`, `behavior`, `defense`, `license`, `normalized`, `gray`, `center`, `labeled`).
- **Zero AI attribution lines in git commits.** Credit `Gemini 4 Neon` only in `book.json` / website footer.
- **Dark-mode diagrams:** Every Volume 2 diagram script imports `tools/diagrams/common.py` and emits both `<id>.png` (light) and `<id>-dark.png` (dark `#181A1D` chrome around untouched white-paper PDF renders). Use CSS variables (`--svg-*`, `--grid-*`, `.embed-img`, `.sep-top`) for any custom SVG or borders so both modes render cleanly from one definition.
- **Permissive-only pure-Rust crates** for Quire (MIT / Apache-2.0 / BSD-3-Clause / Zlib; zero C toolchains; zero `unsafe` in `pdf-render`).
