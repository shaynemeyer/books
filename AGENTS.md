# Repository Instructions

## Language and Style

- **Use US English everywhere**: book prose, headings, anchor IDs, glossary entries, diagram labels, documentation, code identifiers, and comments (`color`, `serializing`, `behavior`, `defense`, `license`, `normalized`, `gray`, `center`, `labeled`, etc.).
- Only preserve non-US spellings inside verbatim external quotes, external URLs, or existing internal CSS class names (such as `.licence` or `.grey`).

## Git and Attribution

- **Never add AI attribution lines** (`Co-Authored-By`, `Claude-Session`, etc.) to git commit messages.
- Credit AI models on the website itself (`book.json`'s `written_with` / `written_with_detail` and the site footer in `tools/library.py`), not in git history.
- Do not run `git commit` or `git push` unless explicitly requested.

## Building the Site

- After changing any book source (`src/<slug>/export.html`, `src/<slug>/book.json`), diagram PNG (`<slug>/img/*.png`), or generator script (`tools/*.py`), rebuild with:
  ```sh
  python3 tools/build.py
  ```

## Book-Specific Handoffs

- For *How PDF Works* (Rust crates, MSRV `1.85` for `pdf-core` and `1.88` for the rest, permissive-only/pure-Rust constraints, fixtures, and diagram scripts), read `src/how-pdf-works/HANDOFF.md` first.
- For *How PDF Rendering Works* (Volume 2, `crates/pdf-render`), read `src/how-pdf-rendering-works/HANDOFF.md` and `src/how-pdf-rendering-works/plans/volume-2-plan.md` first.
- For *Building Systems with Rust* (draft; Cargo workspace, Rust `1.100`, diagram scripts, `--drafts` preview), read `src/building-systems-with-rust/HANDOFF.md` and `src/building-systems-with-rust/plans/master-plan.md` first.

## Local Authoritative PDF Standards

- The official ISO 32000-2:2020 (PDF 2.0) Errata Collection 3 PDF (`ISO_32000-2_sponsored_EC3.pdf`), ISO/TS 32001–32005, and PDF Association Application Notes (including `PDF20_AN001-BPC.pdf`) are stored locally in `docs/.local-only/pdf-standards/` (gitignored via `.local-only`).
- Use these local PDFs as the primary authoritative reference to verify exact PDF 2.0 clause numbers, table numbers, formulas, and errata (inspectable with `pdfx outline`/`pdfx text` or `pdftotext`).
- Never commit anything inside `docs/.local-only/` and never reproduce large verbatim copyrighted passages from ISO standards.
