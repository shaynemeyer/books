# How PDF Works, Volume 1: Reading and Writing: Plan (v2, December 2, 2026)

An original book about how PDF works, written in Rust. It does not reuse the outline or text of *Mastering PDF Parsing* (Leanpub, C++). The topics come from ISO 32000-2. The structure and prose are new. The library built in this book becomes the core of **Quire**.

## Decisions
- [x] Title: **How PDF Works**. A December 2, 2026 search found no book with this exact title. The closest are *PDF Explained* (O'Reilly, 2011) and *Developing with PDF* (O'Reilly). Check again before publishing.
- [x] Libraries: no outside PDF libraries. Use pure-Rust crates for deflate (flate2 + miniz_oxide), hashing, AES and signature parsing (CMS/X.509). Write by hand: lexer, parser, xref, RC4, LZW, ASCII85, ASCIIHex, RunLength, predictors, CMaps, text extraction, the writer.
- [x] Quire: the library is Quire's core.
  - The object model can be changed in place and written back out (owned objects, `ObjectId` handles, no borrowed lifetimes in the public API)
  - The core reads from a byte-source trait, never from `std::fs` directly (Tauri on desktop; WebAssembly to be checked)
  - Every object remembers its original byte span, for incremental saves
  - `pdfx` is a thin layer over the library, the same way Quire's UI will be
- [x] Part IX "Writing PDFs" added
- [x] Five chapters added for Quire (now 33)
- [x] Rendering is Volume 2 (planned separately)

## Pipeline
```mermaid
flowchart LR
  A["Raw bytes"] --> B["Lexer"]
  B --> C["Object parser"]
  C --> D["Xref and trailer"]
  D --> E["Object store and cache"]
  E --> F["Filters and decryption"]
  F --> G["Document model"]
  G --> H["Content interpreter"]
  H --> I["Text, images, forms, signatures"]
  G --> W["Writer"]
  W --> X["Saved PDF"]
```

## Structure: 9 Parts, 33 chapters
| Part | Chapters |
|---|---|
| I. Foundations | 1 What a PDF Is · 2 Your Workbench (Rust on macOS, Windows and Linux; sample PDFs; `pdfx`; differential testing against established tools) |
| II. Bytes to Objects | 3 The Lexer · 4 Objects as a Rust Enum · 5 Indirect Objects and Streams |
| III. Finding Things | 6 Header, Trailer and xref Tables · 7 xref Streams, Object Streams and Incremental Updates · 8 Repairing Broken Files |
| IV. Decoding Data | 9 Filters (ASCII, LZW, Flate plus predictors, RunLength) · 10 Image Codecs: Identify and Hand Off · 11 Encryption |
| V. The Document | 12 Catalog, Page Tree and Inheritance · 13 Name Trees, Outlines and Destinations · 14 Metadata (Info and XMP) · **15 Logical Structure and Tagged PDF** · **16 Layers, Attachments and Page Labels** |
| VI. Page Content | 17 The Content Interpreter and Graphics State · 18 Color Spaces and Images · 19 Fonts and Text Extraction · 20 Patterns, Shadings and Transparency |
| VII. Interactivity and Trust | 21 Annotations and Actions (JavaScript callout) · 22 AcroForms · 23 Digital Signatures |
| VIII. Production | 24 Hardening and Fuzzing (round-trip and differential tests) · 25 Performance (and a WebAssembly build check) · 26 PDF 2.0 in Practice (PDF/A and PDF/UA) |
| IX. Writing PDFs | 27 Serializing Objects and Building a File (object streams, xref streams) · 28 Incremental Saves · **29 Page Operations** · **30 Fonts for Writing (embedding and subsetting)** · 31 Editing Annotations and Form Fields · 32 Appearance Streams · **33 Signing, Redaction and the Road to Quire** |

Back of the book: Glossary, Operator Reference, References. Each chapter has a "PDF 2.0" callout.

Deliberately left out: running JavaScript, OCR, full-text search (Quire's SQLite layer), XFA, rendering (Volume 2).

## Format
Same as macOS Internals v5: one self-contained HTML file, a cover with Part bands, a sidebar of contents, numbered sections, inline [n] citations, "Dig deeper" callouts, a glossary and References. Target about 50 diagrams (Mermaid, following the label rules) plus annotated hex dumps.

## Cross-platform
- Rust 2024 edition (stable since Rust 1.85)
- Pure-Rust dependencies: flate2 with its default miniz_oxide backend instead of zlib
- A built-in hex dump in `pdfx`, so output matches on every operating system
- GitHub Actions tests every chapter on Ubuntu, macOS and Windows
- `.gitattributes`: `*.pdf binary`
- Fuzzing on Windows: the cargo-fuzz README says no, but the Rust Fuzz Book has a Windows setup page. Test both before Chapter 24

## Sources
Checked:
- ISO 32000-2:2020, free from the PDF Association (includes Errata Collection 2)
- Warnock's Camelot paper (1991)
- PDF Association on UTF-8 in PDF 2.0
- PDF Association on what PDF 2.0 deprecates (XFA and others)
- Rust 1.85 release notes
- flate2 documentation
- cargo-fuzz README and the Rust Fuzz Book
- pdf.js and the PDF Association corpus list
- The Corkami PDF corpus and pdf.js's test/pdfs (Chapter 24)
- memmap2 0.9.12 (Chapter 25: evaluated, not adopted)
- cargo-fuzz on Windows: README says no, the Rust Fuzz Book says yes; untested

Not checked yet:
- RustCrypto's `cms` and `x509-cert` crates (Chapter 23 wrote its own DER reader instead)
- A font-subsetting crate for Chapter 30
- Every ISO section number (to be checked against the spec as each chapter is written)

## Rules
- Every claim cites a source that was opened and read
- Anything that can't be checked is noted, not written
- Written Part by Part into `~/github/books/how-pdf-works`
