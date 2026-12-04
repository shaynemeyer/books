# How PDF Rendering Works (Volume 2): Master Plan & Milestone 1 Blueprint

**Book slug:** `how-pdf-rendering-works`
**Title:** *How PDF Rendering Works*
**Subtitle:** *Turning PDF pages into pixels in Rust*
**Publishing model:** Live Part-by-Part on the site (8 Parts, 21 chapters, 4 delivery milestones)
**Language:** US English everywhere (prose, headings, diagrams, code identifiers, comments)
**Website credit:** `written_with: "Gemini 4 Neon"` (zero AI attribution lines in git commits)

---

## 1. Architecture & Crate Strategy (Quire-Ready)

Volume 2 adds a new crate `pdf-render` inside the existing Cargo workspace (`src/how-pdf-works/code/`), right alongside `pdf-core`, `pdfx`, and `pdf-wasm`:

```
src/how-pdf-works/code/
  crates/
    pdf-core/      # Volume 1 (read, edit, write, sign, redact) — MSRV 1.85, 6 direct crates
    pdf-render/    # Volume 2 (2D PDF renderer) — builds directly on pdf_core::interp::Device
    pdfx/          # CLI gains `pdfx render <pdf> <page> <out.png> [--dpi 150] [--svg out.svg]`
    pdf-wasm/      # Later gains `render_page_rgba(...)` for browser canvas rendering
```

### Dependency, License & MSRV Budget
Every runtime crate is pure Rust, permissive-licensed (commercial-safe for Quire), and requires zero C/C++ toolchains:

| Milestone / Parts | Added Runtime Crates | License | Crate MSRV |
| --- | --- | --- | --- |
| **Milestone 1 (Parts I–II, Ch. 1–6)** | *None* (0 new crates; PNG encoding reuses `pdf_core::raster::to_png`) | MIT | `1.85` |
| **Milestone 2 (Parts III–IV, Ch. 7–10)** | `moxcms` (ICC), `zune-jpeg` (JPEG), `hayro-jpeg2000`, `hayro-jbig2`, `hayro-ccitt` | MIT / Apache-2.0 / BSD-3-Clause / Zlib | `pdf-render`: `1.92` (`pdf-core` stays `1.85`) |
| **Milestone 3 (Parts V–VI, Ch. 11–15)** | `skrifa` (TrueType/CFF/Type 1 glyph outlines & hinting) | MIT OR Apache-2.0 | `1.82` (within `1.92`) |
| **Milestone 4 (Parts VII–VIII, Ch. 16–21)** | *None* (optional `tiny-skia` BSD-3-Clause in `dev-dependencies` only) | — | — |

### Site Theme & Identity (`src/how-pdf-rendering-works/book.json`)
- Matched two-volume companion to Volume 1's crimson-on-warm-paper theme:
  - Background `#F3EDE2` (warm paper), accent/band `#0F766E` (deep studio teal), serif display font `Fraunces`.
  - 4-tier cover stack: `Pixels & PNG` → `Compositor & Clip` → `Rasterizer & Glyphs` → `Device Trait & CTM`.
- Rebuilds alongside all other books via `python3 tools/build.py`.

---

## 2. Full 8-Part, 21-Chapter Roadmap (4 Delivery Milestones)

### Milestone 1 — Parts I & II: Pipeline & Geometry (Chapters 1–6)
- **Part I. From Objects to Pixels**
  - **Chapter 1: The Rendering Pipeline and the Device Trait** — coordinate systems (PDF user space Y-up → device pixels Y-down), `/CropBox` vs `/MediaBox`, `/Rotate` (0/90/180/270), DPI scaling, `RenderOptions`, `Pixmap`, `RasterDevice`, `SvgDevice`, `TestDevice`, and `pdfx render`.
  - **Chapter 2: Pixels, Coverage and Anti-Aliasing** — straight vs. premultiplied RGBA8, Porter-Duff `source-over` compositing, why binary point-sampling aliases, analytic pixel-cell area coverage, and pixel-diff metrics (RMSE, max delta, diff heatmaps against Poppler).
- **Part II. Geometry**
  - **Chapter 3: Paths, Bézier Curves and Flattening** — subpaths, implicit/explicit closing, Wang's formula & adaptive de Casteljau subdivision, flatness tolerance in device pixels, degenerate segments.
  - **Chapter 4: Filling: Nonzero, Even-Odd and Scanline Rasterization** — signed edge winding, exact analytic coverage (`area` + `cover` per scanline cell), NonZero vs. Even-Odd rules, clamping & DoS bounds (`MAX_RENDER_PIXELS`, `MAX_FLATTENED_SEGMENTS`).
  - **Chapter 5: Stroking: Joins, Caps, Dashes and Hairlines** — stroke expansion in user space before CTM (matching PDF's elliptical pen under non-uniform scaling!), Butt/Round/Square caps, Miter (with `miter_limit` bevel fallback)/Round/Bevel joins, dash splitting (`d` operator, phase wrapping, zero-length dash dots), and ISO 32000-2 zero-width hairline strokes (`1 device pixel`).
  - **Chapter 6: Clipping** — `W` / `W*` deferred clip execution (`n` vs painting ops), `q`/`Q` copy-on-write clip stack (`Rc<ClipMask>`), analytic anti-aliased clip intersection, bounding-box fast rejection, and visual side-by-side comparison of `geometry-paths.pdf` and `graphics.pdf` against Poppler.

### Milestone 2 — Parts III & IV: Color & Images (Chapters 7–10)
- **Part III. Color**
  - **Chapter 7:** From Any Color Space to Screen (Device, CalGray/CalRGB/Lab, ICC profiles via `moxcms`, rendering intents).
  - **Chapter 8:** Separation, DeviceN, Indexed, and Overprint Preview (`/OP`, `/op`, `/OPM`).
- **Part IV. Images**
  - **Chapter 9:** Decoding Image Data (`zune-jpeg`, `hayro-jpeg2000`, `hayro-jbig2`, `hayro-ccitt`, Adobe APP14 `ColorTransform`).
  - **Chapter 10:** Sampling, Interpolation (`/Interpolate` nearest vs. bilinear), Stencil Masks, Color-Key Masks, Explicit Masks, and Soft Masks (`/SMask`, `/Matte` pre-blended un-matting).

### Milestone 3 — Parts V & VI: Text & Paint (Chapters 11–15)
- **Part V. Text**
  - **Chapter 11:** Glyph Outlines: TrueType (`glyf`), CFF/CFF2, and Type 1 via `skrifa`; `PathSink` feeding our Chapter 4–5 rasterizer.
  - **Chapter 12:** Drawing Glyphs: Subpixel Positioning, Glyph Caching, Hinting, and Text Rendering Modes (0–7 including stroke & text-clip `Tr 4..7`).
  - **Chapter 13:** Type 3 Fonts, Missing Fonts, and Standard-14 Substitution (metrics-compatible open fonts).
- **Part VI. Paint**
  - **Chapter 14:** Shadings: Function-based, Axial, Radial, and Mesh Shadings (Types 4–7 Gouraud, Coons, Tensor-product patches).
  - **Chapter 15:** Tiling Patterns (Colored & Uncolored `PaintType 1/2`, pattern matrix + parent CTM, re-entrant interpreter).

### Milestone 4 — Parts VII & VIII: Transparency & Into Quire (Chapters 16–21)
- **Part VII. Transparency**
  - **Chapter 16:** Blend Modes (all 12 separable + 4 non-separable HSL modes) and Transparency Groups (`/Group /S /Transparency`).
  - **Chapter 17:** Soft Masks (`/Alpha` and `/Luminosity`), Knockout (`/K`), and Isolation (`/I`).
- **Part VIII. Into Quire**
  - **Chapter 18:** Drawing Annotations and Form Fields (BBox-to-Rect matrix, `Hidden`/`NoView` flags, `/AP /N` rendering).
  - **Chapter 19:** Performance: Tile-Based Rendering, Caches, Parallel Threads (and `pdf-core` `Send`/`Sync` strategy for Quire), and Progressive Rendering.
  - **Chapter 20:** Testing Against Reference Renderers (Poppler `pdftoppm`, `pdf.js`/Chrome, SSIM & pixel-diff regression suite on real PDFs).
  - **Chapter 21:** GPU Rendering and What Comes Next (CPU rasterizer vs. Vello/wgpu compute shaders, hybrid tiling for Quire).

---

## 3. Milestone 1 Detailed Execution Plan (Parts I & II, Chapters 1–6)

### A. Small `pdf-core` Prerequisite Check (100% Backwards-Compatible)
- Inspect `Interpreter::run_page` in `crates/pdf-core/src/interp.rs` to confirm inherited `/Resources` on `Page` are passed cleanly (Volume 1's `Page` already resolves inherited `resources`, `media_box`, `crop_box`, `rotation`). Add any small helper needed without breaking existing API or MSRV `1.85`.
- Add `pdf-render` resource limits cleanly in `pdf-render` (and document policy alongside Volume 1's `limits.rs`).

### B. `crates/pdf-render` Modules (Zero New Crates)
1. `src/pixmap.rs` — Premultiplied RGBA8 `Pixmap`, `clear`, `blend_pixel`, `blend_span` (source-over with fill alpha + clip coverage), `to_pixels()` → `pdf_core::raster::to_png()`, and test diff helpers (`PixelDiff`: `max_delta`, `rmse`, `mismatched_pixels`, `heatmap_png`).
2. `src/geom.rs` — `Point`, `Matrix` helpers, `page_transform(crop_box, rotation, dpi)` mapping PDF user space to device pixels, `Subpath`, `flatten_path(path, ctm, tolerance)` using adaptive de Casteljau subdivision with segment cap.
3. `src/rasterize.rs` — Analytic scanline anti-aliased rasterizer:
   - Edge list builder from flattened subpaths (clipping edges vertically to viewport `0..height`).
   - Exact signed area + vertical coverage accumulation per pixel row (`area` & `cover` arrays).
   - `FillRule::NonZero` (`|winding|.clamp(0.0, 1.0)`) and `FillRule::EvenOdd` (`1.0 - (|winding| % 2.0 - 1.0).abs()`).
   - Produces sparse per-row coverage spans or a `Mask` (`Vec<u8>` alpha grid) for both direct painting and clipping.
4. `src/stroke.rs` — Full PDF path stroker:
   - Dash pattern splitter (handles phase normalization, negative phase, empty/all-zero dash arrays, max dash-step cap against hostile `[0.0001]` DoS dashes!).
   - Polyline offsetter producing closed stroke outline subpaths in user space, then mapped by CTM (so anisotropic scale shears stroke thickness identically to ISO 32000-2 §8.4.3.2).
   - Caps: Butt (`0`), Round (`1`, circular arc approximation), Projecting Square (`2`).
   - Joins: Miter (`0` with `miter_limit = 1 / sin(θ/2)` check falling back to Bevel), Round (`1`), Bevel (`2`).
   - Hairline rule: when `line_width == 0.0`, stroke at exact `1.0` device pixel in device space.
   - Zero-length closed/open subpath handling (Round cap draws a dot, Butt/Square skipped per PDF rules).
5. `src/clip.rs` — Copy-on-write `ClipStack` (`Rc<ClipMask>`):
   - Starts at `ClipMask::Unclipped`.
   - `save()` clones `Rc` (O(1)); `restore()` pops.
   - `intersect(mask)` multiplies coverage pixel-by-pixel (`(a * b + 127) / 255`) and shrinks active clip bounding box.
6. `src/device.rs` — Three devices implementing `pdf_core::interp::Device`:
   - `RasterDevice`: paints filled/stroked paths with current color, `fill_alpha`/`stroke_alpha`, and active `ClipStack`.
   - `SvgDevice`: emits clean, human-readable `<svg>` with `<g clip-path="...">` and `<path>` elements for debugging and inspection.
   - `TestDevice`: captures device-space draw commands and bounding boxes for deterministic unit tests.
7. `src/lib.rs` — `RenderOptions`, `RenderError`, `render_page`, `render_page_svg`, `render_page_png`.

### C. CLI & Integration Tests
- Extend `crates/pdfx/src/main.rs` with `pdfx render <pdf> <page> <out.png> [--dpi 150] [--svg <out.svg>]`.
- Add `src/how-pdf-works/code/tools/render_fixtures.py` generating `geometry-paths.pdf` (covering curves, NonZero vs. EvenOdd, all 3 caps, all 3 joins + miter-limit cutoff, dashes + phase, 0-width hairline, anisotropic CTM stroke, nested `q`/`Q` clips, and rotated `/Rotate 90` page).
- Add `crates/pdf-render/tests/geometry.rs`:
  - Unit tests for flattening accuracy, analytic coverage on axis-aligned and diagonal edges, NonZero vs. Even-Odd star/ring center pixels, miter-limit cutoff, dash splitting, and clip save/restore isolation.
  - Poppler (`pdftoppm`) side-by-side pixel-diff comparison on `geometry-paths.pdf` and `graphics.pdf` vector layers.
  - Hardening test: degenerate curves, NaN/Inf coords, `[0.00001]` dash DoS, huge MediaBox (`1e9 × 1e9`), deep `q` nesting — zero panics, bounded memory.
- Verify CI workflow (`.github/workflows/how-pdf-works-ci.yml`) tests `pdf-render` across Ubuntu/macOS/Windows, Clippy `-D warnings`, and MSRV `1.85`!

### D. Book Prose & Diagrams (`src/how-pdf-rendering-works/`)
- Create `src/how-pdf-rendering-works/book.json`, `export.html`, `HANDOFF.md`, and `tools/diagrams/build1.py` + `part1_2_defs.py`.
- Write **Part I (Chapters 1–2)** and **Part II (Chapters 3–6)** with verified ISO 32000-2 citations, glossary, and reference list.
- Render **16–18 visual diagrams** (1344 px wide at 2x), including:
  - User-space → device-pixel transform & `/Rotate` diagram
  - Zoomed pixel-grid aliasing vs. analytic coverage diagram
  - De Casteljau subdivision & flatness tolerance diagram
  - NonZero vs. Even-Odd winding & scanline coverage walk-through
  - Stroke caps, joins, miter-limit geometry, and user-space vs. device-space anisotropic stroke comparison
  - Clip stack (`q`/`Q`) intersection diagram
  - Real side-by-side Poppler vs. `pdf-render` PNG comparisons (plus zoomed edge diff!) for `geometry-paths.pdf` and `graphics.pdf`.
- Rebuild site (`python3 tools/build.py`), verify zero British spellings, 0 broken links/anchors, and update `README.md` book table.
