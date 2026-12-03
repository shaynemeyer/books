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

- For *How PDF Works* (Rust crates, MSRV `1.85`, permissive-only/pure-Rust constraints, fixtures, and diagram scripts), read `src/how-pdf-works/HANDOFF.md` first.
