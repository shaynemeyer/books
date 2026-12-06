# How PDF Rendering Works (Volume 2): Milestone 4 Plan (Parts VII & VIII, Chapters 16–21)

**Goal:** Complete Volume 2 (*How PDF Rendering Works*) with Part VII (Transparency) and Part VIII (Into Quire).
**Crate & MSRV budget:** Zero new runtime crates (`pdf-render` stays at 6 pure-Rust permissive crates, zero duplicate transitive dependencies, zero `unsafe`, Rust **1.85** MSRV preserved).

---

## 1. Minimal `pdf-core` Hook (`crates/pdf-core/src/interp.rs`)
- In `Interpreter::form()` (lines 909–922): after calling `self.device.begin_form(id, &s.dict, &self.gs)`, check whether `/Group` has `/S /Transparency`.
- If so, per ISO 32000-2 §11.6.6, reset inner `gs.fill_alpha = 1.0`, `gs.stroke_alpha = 1.0`, `gs.blend_mode = "Normal".into()`, and `gs.soft_mask = None` before running the form's content stream (so group-level alpha, blend mode, and soft mask apply once when compositing the group at `end_form`, never double-applied to children). `self.restore()` automatically restores the outer values.

---

## 2. Part VII — Transparency (Chapters 16–17)

### A. `crates/pdf-render/src/blend.rs` (Chapter 16)
- `BlendMode` enum covering all 16 standard PDF blend modes:
  - **12 separable modes** (ISO 32000-2 §11.3.5.2, Table 134): `Normal` (`Compatible`), `Multiply`, `Screen`, `Overlay`, `Darken`, `Lighten`, `ColorDodge`, `ColorBurn`, `HardLight`, `SoftLight`, `Difference`, `Exclusion`.
  - **4 non-separable HSL modes** (ISO 32000-2 §11.3.5.3, Table 135): `Hue`, `Saturation`, `Color`, `Luminosity` using exact ISO `Lum(C) = 0.30*R + 0.59*G + 0.11*B`, `Sat(C) = max - min`, `ClipColor`, `SetLum`, and `SetSat`.
- General compositing on premultiplied RGBA8 pixels (ISO 32000-2 §11.3.3):
  - `α_r = α_b + α_s − α_b · α_s`
  - `C_r = (1 − α_s/α_r)·C_b + (α_s/α_r)·[(1 − α_b)·C_s + α_b·B(C_b, C_s)]`
  - Fast integer Porter-Duff `source-over` path when `mode == BlendMode::Normal`.

### B. `crates/pdf-render/src/transparency.rs` (Chapters 16–17)
- **Transparency Group Layer Stack (`MAX_GROUP_DEPTH = 16`):**
  - **Isolated (`/I true`, §11.4.5):** renders into a transparent offscreen `Pixmap` sized tightly to clipped `/BBox`; at `end_form`, composites onto parent using the group's outer `fill_alpha`, `blend_mode`, and `soft_mask`.
  - **Non-isolated (`/I false`, §11.4.3):** initializes from the parent backdrop `(C_0, α_0)`, renders children, and applies ISO 32000-2 §11.4.3 backdrop removal (`C_g = C_n + (C_n − C_0)·(α_0/α_g − α_0)`) before compositing back onto parent.
  - **Knockout (`/K true`, §11.4.6):** each child composites against the group's initial backdrop rather than accumulated siblings, replacing overlapping sibling coverage.
- **Graphics-State Soft Masks (`/SMask` in `ExtGState`, ISO 32000-2 §11.5 & §11.6.5.1, Table 142):**
  - Renders the `/G` transparency group Form XObject into a mask buffer:
    - `/S /Alpha` (§11.5.2): extracts group alpha `α_g`.
    - `/S /Luminosity` (§11.5.3): composites `/G` over opaque `/BC` backdrop color (defaulting to black `[0, 0, 0]`) and computes `Y = 0.30*R + 0.59*G + 0.11*B`.
  - Evaluates optional `/TR` transfer function (`pdf_core::functions::Function` or `/Identity`).
  - Cached and synchronized with `q`/`Q`, modulating coverage for paths, strokes, glyphs, images, shadings, patterns, and nested groups.
- **Bonus verification:** Volume 1's `graphics.pdf` page 3 (`/GSsoft` Luminosity SMask + `/FmGroup` Screen blend) and `chrome-graphics.pdf` (`mix-blend-mode: multiply`) will drop dramatically in RMSE against Poppler.

---

## 3. Part VIII — Into Quire (Chapters 18–21)

### A. Annotations & Form Fields (`crates/pdf-render/src/annot_draw.rs`, Chapter 18)
- Add `RenderOptions::render_annotations: bool` (default `true`, CLI `--no-annots`) and `print_mode: bool`.
- Reuse `pdf_core::annots::annotations`, `Annotation::shown_on_screen` (`Hidden`/`NoView` flags), `normal_appearance` (`/AP /N` + `/AS`), `appearance_matrix`, and `Interpreter::draw_form_at`.
- Synthesize clean fallback appearances when `/AP /N` is absent (`Highlight` `/QuadPoints` with Multiply blend, `Underline`/`StrikeOut`, `Square`/`Circle` with `/C` & border width, basic `Widget` field frames/values).

### B. Performance: Tiling, Parallelism & Progressive Rendering (`crates/pdf-render/src/tile.rs`, Chapter 19)
- **Viewport tile rendering (`render_page_region`):** shifts `page_matrix` by `(-x0, -y0)` to render any sub-rectangle of a zoomed page without allocating a full-page framebuffer.
- **Parallel tiled / multi-page rendering:** uses `std::thread::scope` + shared `Arc<[u8]>` `ByteSource` (explaining `pdf-core`'s `Rc`/`RefCell` single-threaded design and the clean multi-worker architecture for Quire) with real wall-clock multi-core benchmarks.
- **Progressive rendering (`render_page_progressive`):** quick low-DPI preview followed by full-DPI tiles checked against `&AtomicBool` cancellation.
- Verify `pdf-wasm` compatibility / clean WASM build (and optional `pdf_render_page_rgba` export).

### C. Reference Pixel-Diff & SSIM Regression Suite (`crates/pdf-render/src/metrics.rs` + `tests/transparency_quire.rs`, Chapter 20)
- Implement **SSIM** (Wang et al. 2004) alongside RMSE and max-channel-diff.
- Sweep all Volume 1 & Volume 2 visual fixtures (`geometry-paths`, `color-images`, `text-render`, `paint-shadings`, `transparency-annots`, `graphics` p1–3, `text-fonts`, `chrome-graphics`, `form`, `annots-actions`) against Poppler `pdftoppm`, recording SSIM + RMSE.
- Hostile-input hardening: deep nested transparency groups (> 16), self-referencing `/SMask`, invalid `/TR` functions, huge/negative tile coordinates, and malformed annotations.

### D. GPU Rendering & What Comes Next (Chapter 21)
- Engineering comparison of CPU scanline rendering (`pdf-render`) vs. GPU compute-shader 2D renderers (`vello`/`wgpu`, Impeller, Skia Graphite) and the recommended hybrid CPU-tile + GPU-compositor architecture for Quire.

---

## 4. Fixtures, Diagrams, Book Prose & Verification
- **New fixture** `transparency-annots.pdf` in `tools/render_fixtures.py`:
  - Page 1 (`540 × 440` pt): all 16 blend modes, Isolated vs. Non-Isolated Multiply groups, Knockout vs. Non-Knockout overlapping discs, `/SMask /Alpha` radial vignette + `/SMask /Luminosity` gradient mask with `/BC` and `/TR` inversion.
  - Page 2 (`540 × 320` pt): page content + annotations & AcroForm widgets (`Highlight`, `Square`, `FreeText`, `Stamp`, `Hidden` & `NoView`, checkbox `/AS /Yes` vs. `/Off`, appearance-less fallback).
- **Diagrams:** ~13 new light + dark pairs (`build4.py` + `part7_8_defs.py`) plus final **Figure 0.1** (all 8 Parts teal — Volume 2 complete).
- **Prose:** Chapters 16–21 in `src/how-pdf-rendering-works/export.html`, updated sorted glossary, verified references, updated `book.json` and `HANDOFF.md`, and `python3 tools/build.py`.
- **Checks:** `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo tree --duplicates`, Poppler RMSE + SSIM checks, and US English / figure / citation / glossary audits.
