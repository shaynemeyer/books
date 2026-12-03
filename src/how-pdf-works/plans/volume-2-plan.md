# How PDF Works, Volume 2: Rendering: Plan (v1, December 2, 2026)

Volume 1 ends with a library that understands every part of a page but never draws it. Volume 2 turns pages into pixels and becomes Quire's display engine. Same format, rules and three-platform support as Volume 1.

## Starting point
Volume 1's content interpreter (Chapter 17) sends drawing commands to a `Device` trait. Volume 2 writes devices that draw: first a bitmap renderer, then a test device and a debug SVG device. hayro, an existing pure-Rust renderer, splits its interpreter from its drawing devices the same way; it's worth studying, not copying.

```mermaid
flowchart LR
  V1["Volume 1 interpreter"] --> D["Device trait"]
  D --> R["Raster device"]
  D --> S["SVG debug device"]
  D --> T["Test device"]
  R --> P["Paths and fills"]
  R --> C["Color management"]
  R --> G["Glyphs"]
  R --> I["Images"]
  R --> X["Transparency compositor"]
  P --> PX["Pixels"]
  C --> PX
  G --> PX
  I --> PX
  X --> PX
  PX --> Q["Quire viewer"]
```

## Decisions to make
1. **Rasterizer: write our own, or use tiny-skia?**
   Recommendation: write our own scanline anti-aliased rasterizer in Chapters 3–6, because that's where the learning is. Keep tiny-skia (a small, CPU-only Rust port of Skia's algorithms) as a reference to compare pixels against, and as a fallback.
2. **Font outlines:** teach the TrueType, CFF and Type 1 formats, but load glyphs with skrifa (Google's Fontations project), which is built to replace FreeType. Writing all three outline formats plus hinting by hand would be a book of its own.
3. **Image codecs:** use pure-Rust decoders. zune-jpeg for JPEG, hayro-jpeg2000 for JPEG 2000. Still to find: JBIG2 and CCITT decoders. If none fits, write CCITT by hand, since it's a reasonable chapter-sized job.
4. **Color management:** moxcms (pure-Rust ICC transforms, including CMYK) rather than lcms2, which wraps a C library.
5. **GPU:** CPU-only in the main text, with GPU rendering as the final chapter's look ahead.

## Structure: 8 Parts, 21 chapters
| Part | Chapters |
|---|---|
| I. From Objects to Pixels | 1 The Rendering Pipeline and the Device Trait · 2 Pixels, Coverage and Anti-aliasing |
| II. Geometry | 3 Paths, Bézier Curves and Flattening · 4 Filling: Nonzero, Even-Odd and Scanline Rasterization · 5 Stroking: Joins, Caps, Dashes and Hairlines · 6 Clipping |
| III. Color | 7 From Any Color Space to Screen (device, CIE-based, ICC) · 8 Separation, DeviceN, Indexed and Overprint Preview |
| IV. Images | 9 Decoding Image Data (JPEG, JPEG 2000, JBIG2, CCITT) · 10 Sampling, Interpolation, Masks and Soft Masks |
| V. Text | 11 Glyph Outlines: TrueType, CFF and Type 1 · 12 Drawing Glyphs: Caching and Hinting · 13 Type 3 Fonts, Missing Fonts and Substitution |
| VI. Paint | 14 Shadings: Gradients and Meshes · 15 Tiling Patterns |
| VII. Transparency | 16 Blend Modes and Transparency Groups · 17 Soft Masks, Knockout and Isolation |
| VIII. Into Quire | 18 Drawing Annotations and Form Fields · 19 Performance: Tiles, Caches, Threads and Progressive Rendering · 20 Testing Against Reference Renderers (pixel diffs) · 21 GPU Rendering and What Comes Next |

Back of the book: Glossary, References.

## Testing approach
- Render the same pages with our renderer and a reference renderer, then compare the pixels (Chapter 20). Candidate references: Pdfium (through the pdfium-render bindings), pdf.js and hayro.
- Test corpus: pdf.js test files and the PDF Association corpus list (both checked for Volume 1).

## Cross-platform
- Pure Rust throughout the main renderer, so no C toolchain on Windows
- Pdfium is used only in the test setup, never in Quire's shipping renderer (to be decided)
- Same GitHub Actions setup: Ubuntu, macOS, Windows

## Sources
Checked (December 2, 2026):
- hayro README and docs (pure-Rust, CPU-only renderer; interpreter separate from drawing; tested on 1000+ PDFs from the pdf.js and PDFBox suites)
- tiny-skia README (CPU-only Skia subset; fills, strokes, dashes, clipping, blending)
- skrifa / Fontations docs (glyph outlines from glyf, CFF, CFF2 and Type 1; hinting)
- moxcms README (pure-Rust ICC transforms)
- lcms2 crate docs (Rust wrapper over the Little CMS C library)
- zune-jpeg docs (pure-Rust JPEG)
- hayro-jpeg2000 docs (pure-Rust JPEG 2000, tested on 20,000+ images from PDFs)
- pdfium-render docs (Rust bindings to Pdfium, the C++ library used in Chromium)

Not checked yet:
- Pure-Rust JBIG2 and CCITT decoders. A secondary summary says hayro includes both; still to confirm from its own docs
- vello / GPU rendering, for Chapter 21
- Which licenses can be shipped inside Quire (hayro's Apache-2.0 is confirmed; the others aren't yet)
- ISO 32000-2's sections on rendering, transparency and shading (checked when each chapter is written)

## Order
Write after Volume 1 Part VI, because Volume 2 builds directly on Volume 1's interpreter.

## What Volume 1 Part VI actually delivered (December 2, 2026)

- `interp::Device` methods: save, restore, fill_path, stroke_path, clip_path (called after the painting operator), show_glyph (with the text rendering matrix), end_text (with a text-clip flag), draw_image, shade, begin_form/end_form, marked content, operator. Paths arrive in user space with the CTM in the graphics state; the CTM starts at the identity.
- Already available to a renderer: colour spaces to RGB (no ICC), all four function types, raw image decoding with all four mask kinds, Type 3 glyphs run by the interpreter, shading colour at a point for types 1 to 3, separable blend formulas, transparency group and soft mask attributes.
- Gaps Volume 2 must fill: tiling pattern cells need a way to re-enter the interpreter with another device; pattern matrices need the CTM of the parent content stream; mesh shadings, non-separable blend modes, glyph outlines from font programs, DCT/JPX/JBIG2/CCITT decoding, ICC and overprint.
