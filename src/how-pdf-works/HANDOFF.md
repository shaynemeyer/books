# How PDF Works: handoff notes

State at the end of Volume 1 (December 3, 2026). All 9 Parts and 33 chapters of Volume 1 are complete. Read this first in a new session, then `plans/volume-2-plan.md`.

## Where things are

| What | Where (in `~/github/books`) |
| --- | --- |
| The book's source | `src/how-pdf-works/export.html` (one HTML file) |
| Metadata | `src/how-pdf-works/book.json` (no `draft` flag: the book is published) |
| Built page | `how-pdf-works/index.html`, made by `python3 tools/build.py` |
| Diagrams (PNG) | `how-pdf-works/img/<id>.png` |
| Diagram scripts | `src/how-pdf-works/tools/diagrams/` (this handoff) |
| Plans | `src/how-pdf-works/plans/volume-1-plan.md`, `volume-2-plan.md` |
| Rust workspace | `src/how-pdf-works/code/` (crates `pdf-core` and `pdfx`) |
| Test files and their generators | `code/crates/pdf-core/tests/fixtures/`, `code/tools/make-fixtures.py`, `part6_fixtures.py`, `part7_fixtures.py`, `part8_fixtures.py` |
| Fuzz targets (Chapter 24) | `code/fuzz/` (own workspace; seeds from `code/tools/make-seeds.py`, dictionary `fuzz/pdf.dict`) |
| Part VIII tools | `code/tools/differential.py` (pdfx vs qpdf vs pdfinfo), `check-rule-ids.py` (rule numbers vs veraPDF profiles), `tools/wasm/` (Node and Chrome runners) |
| CI workflow (installed) | `.github/workflows/how-pdf-works-ci.yml` (standalone copy in `code/ci.yml`) |

Shayne commits and pushes himself. Never add AI attribution lines (Co-Authored-By, Claude-Session) to commits. Do not commit or push.

## Progress

- Done: **Volume 1 complete** — Parts I to IX, Chapters 1 to 33 + Operator Reference appendix (33 chapters, 149 figures, 135 references, 118 glossary entries).
- Next: Volume 2 (Rendering), planned in `plans/volume-2-plan.md` (8 Parts, 21 chapters), plus any deferred Part VIII cleanup items below.
- Volume 2 (rendering) is planned in `plans/volume-2-plan.md`; its last section lists what Volume 1's Part VI delivered for it.

## The book's format (export.html)

- `h1` = Part (`id="part-viii-production"` style), `h2` = chapter (`id="chapter-24-..."`), `h3` = numbered section (`24.1 ...`).
- Figures: `<figure data-embed="node/<8hex>-<4hex>"><figcaption>Figure N.M. ...</figcaption></figure>`; the PNG is `how-pdf-works/img/<8hex>-<4hex>.png`. IDs are random; check they are unique.
- Citations are `[n]` in the text and an `<ol>` of `<li><p>...</p></li>` under `<h2 id="references">`. New references are appended at the end, numbered from 136. Every reference must be cited. Write a literal `[0]` as `&#91;0&#93;` so it is not read as a citation.
- Glossary: one `<ul>` under `<h2 id="glossary">`, entries `<li><p><strong>Term</strong>: definition (section)</p></li>`, kept sorted, all on one line.
- Each chapter ends with a "Dig deeper:" blockquote where useful and a "What this means for your code." blockquote. Each Part ends with a "Dig deeper: what was tested for Part N." blockquote (tests, tools and versions).
- A new Part is inserted before `<h1 id="appendices">`.
- Update `book.json`'s description ("Parts I to N are published").

## Rules for writing

- **Use US English everywhere**: book prose, headings, diagram labels, code identifiers, and comments (`color`, `serializing`, `behavior`, `defense`, `license`, `normalized`, `gray`, `center`, `labeled`). Only keep `.grey` / `.licence` where they are existing CSS class names.
- Every claim cites a source that was opened and read. If it cannot be verified, say so or leave it out. Label the library's own choices (limits, heuristics) as such.
- Main sources: the hellowac transcription of ISO 32000-1 (`https://hellowac.github.io/pdf-std-zh-cn/iso32000/c<clause>/s<section>`, annexes as `a1`...), and the PDF 2.0 errata (`https://pdf-issues.pdfa.org/32000-2-2020/clauseNN.html`; source repo `pdf-association/pdf-issues`, files `docs/32000-2-2020/clauseNN.md`). The Arlington model (`pdf-association/arlington-pdf-model`) for table numbers.
- Check behavior against second opinions and say which: qpdf 11.9.0, Poppler 24.02.0 (pdfinfo, pdfimages, pdftotext, pdftoppm, pdfsig), pypdf 6.17.0, pyHanko 0.38.2, OpenSSL 3.0.13, Chrome for Testing 158 through Playwright 1.63.0.
- Don't copy the Leanpub "Mastering PDF Parsing" book. No PDF libraries in pdf-core; pure-Rust helper crates are fine.
- Shayne is a visual learner: plenty of figures, including Poppler renderings of the test files.
- Mermaid (if used): no `\n` in labels, no "1." list syntax in edge labels.

## Code

- Rust 2024. `pdf-core` supports Rust 1.85; `pdf-render`, `pdfx` and `pdf-wasm` need 1.88, because the `hayro` codecs use newer features without declaring a `rust-version`. CI tests both. Tested on Rust 1.97 (Linux) and Rust 1.100 (macOS) so far. Check new dependencies by building with the minimum toolchain, because the `rust_version` field in `cargo metadata` can be missing: the current p256 pulls in crates needing 1.87, which is why P-256 is hand-written.
- Dependencies: flate2, md-5 0.11, sha2 0.11, aes 0.9.2, sha1 0.11, num-bigint 0.4 (optimized in dev builds via the workspace `Cargo.toml`).
- 178 tests (177 in `pdf-core`, 1 in `pdf-wasm`), `cargo clippy --workspace --all-targets` clean. Zero new crate dependencies were added in Part IX (same 6 pure-Rust direct crates, MSRV ≤ 1.85, permissive licenses only). Each Part has an integration test file (`tests/content.rs` for VI, `tests/interactive.rs` for VII, `tests/hardening.rs`, `performance.rs` and `conformance.rs` for VIII, `tests/writing.rs` for IX-A, `tests/writing_part9b.rs` for IX-B) and a "damaged input never panics" test.
- Crates: `pdf-core`, `pdfx`, `pdf-wasm` (WebAssembly C-style exports). `fuzz/` is excluded from the workspace.
- `limits.rs` holds every resource limit; add new ones there (a test checks `limits::ALL` lists them all).
- `Document` caches parsed objects (not streams), fonts and decoded content (forms, Type 3 procedures), and now holds an in-memory `edits` overlay (`new`, `alloc`, `add`, `set`, `remove`, `trailer_mut`). `set` and `remove` invalidate cached entries automatically (`set_object_cache(false)` turns caching off).
- Writing API (Part IX): `writer.rs` (`write_object`, `compress_stream`, `Document::write_to`, `Document::save_incremental`, `ContentBuilder`, `build_sample_document`), `page_ops.rs` (`rotate_page`, `set_page_rotation`, `set_crop_box`, `set_media_box`, `delete_pages`, `reorder_pages`, `append_pages`, `extract_pages`, `merge_documents`), `font_write.rs` (zero-dep TrueType parser & composite-glyph subsetter + Type 0/CIDFontType2/`ToUnicode`), `annot_write.rs` & `form_write.rs`, `appearance.rs` (`/DA` parser + PDF 2.0 `/AP /N` Form XObjects), `sign.rs` (`Signer` trait + pure-Rust DER/CMS `SignedData` two-pass signer), and `redact.rs` (true glyph/path/image excision + forced compacted rewrite).
- `Device::paints()` (default true); `TextDevice` returns false, which skips Type 3 glyph procedures.
- `python3 tools/make-fixtures.py` rebuilds test files; `--check` confirms committed bytes match; `--force` also rebuilds the kept ones (encrypted, Chrome, signed). Part VI fixtures need fontTools and Pillow; Part VII needs ReportLab, pyHanko and openssl.

## Diagrams

- `tools/diagrams/buildN.py` renders Part N's figures from `partN_defs.py` (1344 px wide at 2x). Run `python3 buildN.py <outdir>`. `build9a.py` and `build9b.py` support both Playwright and headless Chrome fallback.
- `tools/diagrams/build_dark.py` renders native dark-chrome `<id>-dark.png` variants for the 24 color-sensitive and embedded-render figures (Parts VI–IX) so Poppler renders, color swatches, gradients, masks, and blend strips stay pixel-accurate in dark mode; pure conceptual diagrams adapt via CSS in `assets/book.css`.
- `part6_defs.py` and `part7_defs.py` embed Poppler renderings from `/tmp/rend/` (made with `pdftoppm -r 110 -png <fixture> /tmp/rend/<prefix>`).
- Shared CSS classes: `box`, `acc` (blue), `green`, `warm` (orange), `grey`, `b`, `s`, `mono`, `row`, `col`, `lbl`, `arrow`, `c`; helpers `fb()`, `step()`, `img()`.
- `screenshot.py` screenshots sections of a built copy of the site to check figures in place.

## Delivering a Part

1. Build and check: `cargo test`, `cargo clippy --all-targets`, `make-fixtures.py --check`.
2. Before overwriting a repo file, stage it and compare with what was last delivered, so Shayne's own edits are not lost; use the staged mtime as `expectedMtimeMs` when writing back.
3. Write the files (at most 50 per call).
4. Run `python3 tools/build.py` in the repo so `how-pdf-works/index.html` is current. (It used to be skipped while the book was marked draft.)

## Part VIII environment notes

- No nightly toolchain or rustup downloads were available. cargo-fuzz ran on stable with `RUSTC_BOOTSTRAP=1`; the wasm build used `-Z build-std` with the Rust 1.97.0 library source copied into the toolchain's `lib/rustlib/src/rust/library`. On a normal machine: `cargo +nightly fuzz run ...` and `rustup target add wasm32-unknown-unknown`.
- Corpora used (not committed): pdf.js `test/pdfs` at 99b87c5 (1,111 files) and Corkami `pocs/pdf` at 6d277c8 (128 files).
- Benchmarks: `book.pdf` = Parts I-VII built page printed by Chrome 158 via Playwright (`page.pdf(tagged=True, outline=True)`); `text2000.pdf` = ReportLab, 2000 pages of Helvetica. Neither is committed.
- Diagrams: `tools/diagrams/build8.py OUTDIR [REND]` finds `part8_defs.py` beside itself and uses Playwright's Chromium; REND holds the Poppler/Chrome renderings listed in its docstring.

## Open items

- CI workflow is installed in `.github/workflows/how-pdf-works-ci.yml` (Ubuntu/macOS/Windows matrix, minimum-version checks on Rust 1.85 and 1.88, Clippy, and `pdf-wasm` + Node test); first cross-platform run will trigger on push.
- `pdf-wasm` (`wasm32-unknown-unknown`, 701 KB release binary) built and tested in Node on macOS (`pages 1, 5.7 ms`).
- Run veraPDF on `conform.pdf` and `conform-broken.pdf` and compare with `pdfx conform` (requires a JDK + veraPDF install; not installed on this Mac yet).
- Check cargo-fuzz on Windows (its README says no; the Rust Fuzz Book has a Windows page).
- `issue15893_reduced.pdf` (pdf.js): RC4, damaged; pdf-core rejects the empty password. Not investigated.
- Repair could skip a stray token inside a dictionary, as Poppler does for issue22011 page 40 (careful: Corkami-style parser differentials).
- Known gaps carried forward: DocMDP change analysis beyond listing changed objects, timestamps, revocation, LTV, XFA, CFF (.otf) subsetting and complex-script shaping, nested Form XObject / raster image redaction, and image codecs + rendering (Volume 2).
