# How PDF Works, Part IX: Writing PDFs — Plan (December 3, 2026)

Part IX completes Volume 1 (Chapters 27–33) and adds the write path that **Quire** will build on. Because 7 chapters is the largest Part in the book, it is split into two milestones:

- **Part IX-A (Chapters 27–29):** Core mutation model, full writer, incremental saves, and page operations.
- **Part IX-B (Chapters 30–33):** Fonts for writing, editing annotations and form fields, appearance streams, signing/redaction, and the road to Quire, followed by the Volume 1 wrap-up (Operator Reference appendix and final metadata).

---

## Core Mutation Model on `Document` (Shared by Ch. 27–33 & Quire)

Rather than creating a separate writer-only document type, `Document` gains an in-memory **edit overlay** so every existing reader (`pages`, `interp`, `forms`, `conformance`, etc.) immediately reflects unsaved edits:

- **Internal state on `Document` (`document.rs`):**
  - `edits: BTreeMap<u32, Edit>` where `Edit` is `Put { generation: u16, object: Object }` or `Free { generation: u16 }`.
  - `next_num: u32` (initialized to max object number in `xref` + 1).
- **Public mutation API on `Document`:**
  - `Document::new(version: &str) -> Self` — starts an empty in-memory document (`MemSource::new(&[])`) with a minimal `/Catalog` and empty `/Pages` root.
  - `doc.alloc() -> ObjRef` / `doc.add(obj: Object) -> ObjRef` — allocates the next object number (gen 0).
  - `doc.set(id: ObjRef, obj: Object)` — records the replacement in `edits` and **invalidates `cache`, `fonts`, and `content`** for `id` (and `objstm_cache` if needed).
  - `doc.remove(id: ObjRef)` — marks `id` free (incrementing generation if below 65535) and invalidates caches.
  - `doc.trailer_mut() -> &mut Dictionary` — edits `/Root`, `/Info`, `/ID`, etc.
  - `doc.is_dirty() -> bool` / `doc.dirty_ids() -> Vec<u32>` — inspection for Quire's unsaved-changes state and incremental saves.
- **Ergonomic additions in `object.rs`:**
  - `Dictionary::remove(&mut self, key: &str) -> Option<Object>`
  - `Dictionary::get_mut(&mut self, key: &str) -> Option<&mut Object>`
  - `Stream::new(dict: Dictionary, data: Vec<u8>) -> Self` (`data_offset: 0`, `length_source: LengthSource::Direct`)
- **Read path update:** `Document::get_indirect` checks `self.edits` before `self.cache` and `self.read_object`.

---

## Part IX-A: Core Writer & Page Operations (Chapters 27–29)

### Chapter 27: Serializing Objects and Building a File (`writer.rs`)
- **Binary-safe serializer (`write_object(&Object, &mut impl Write)`):**
  - Writes exact bytes to `io::Write` (unlike `fmt::Display`, which summarizes stream payloads).
  - Streams always emit an accurate direct `/Length` matching `stream.data.len()`, followed by `\nstream\n<bytes>\nendstream`.
  - Guards `write_real` against `NaN` and non-finite floats (errors cleanly instead of emitting invalid PDF syntax).
  - `flate_compress(stream: &mut Stream)` via the existing `flate2` dependency (only replaces data when Flate is smaller and no filter is already present).
- **Full file writer (`Document::write_to(&self, out: &mut impl Write, opts: &WriteOptions) -> Result<WriteReport, WriteError>`):**
  - Header (`%PDF-X.Y` + 4-byte binary marker `%\xE2\xE3\xCF\xD3`).
  - **Classic xref table + `trailer`** (`SectionKind::Table`, 20-byte fixed entries, free-list head at object 0; ISO 32000-2 §7.5.4–7.5.5).
  - **Cross-reference stream** (`SectionKind::Stream`, `/Type /XRef`, `/W`, `/Index`, `/Size`, Flate-compressed; ISO 32000-2 §7.5.8).
  - **Object streams** (`/Type /ObjStm`, `/N`, `/First`, Flate-compressed, packing up to 100 eligible gen-0 non-stream objects per stream; excludes streams, `/Encrypt`, and the xref stream itself; ISO 32000-2 §7.5.7).
  - **Optional garbage collection & renumbering** (`garbage_collect: bool`): BFS from `/Root` and `/Info`, dropping unreachable objects and compacting object numbers `1..=N`.
  - **File `/ID` generation:** preserves `ID[0]`, computes a fresh `ID[1]` (with optional `deterministic_id` in `WriteOptions` for reproducible tests/fixtures).
  - **Encrypted files guard:** refuses to silently write plaintext under an `/Encrypt` trailer (`WriteError::Encrypted` by default; optional `allow_decrypt: bool` opt-in on full rewrite).
- **Building a PDF from scratch:** a minimal `ContentBuilder` and example that constructs a valid PDF 2.0 file with Helvetica text and vector shapes from zero bytes.
- **`pdfx` subcommands:**
  - `pdfx rewrite IN OUT [--xref-stream] [--objstm] [--compress] [--gc]`
  - `pdfx build-sample OUT`

### Chapter 28: Incremental Saves (`writer.rs` / `incremental.rs`)
- **How incremental updates work (ISO 32000-2 §7.5.6):**
  - Copies original `src` bytes verbatim (`0..src.len()`), preserving any pre-header `base` offset so every new xref offset is relative to `base`.
  - Appends only `self.edits` (modified/added objects plus free entries for deleted objects).
  - **Section-kind matching rule:** matches the document's existing latest xref kind — classic `xref` table after a table, xref stream after an xref stream (ISO 32000-2 §7.5.8.1 prohibits hybridizing a classic table on top of an xref stream).
  - Writes `/Prev <previous_startxref>`, updated `/Size`, and updated `ID[1]` (leaving `ID[0]` untouched).
  - **Overriding compressed objects:** modifying an object that lived inside an older `ObjStm` emits it as a new top-level entry (or new `ObjStm`), shadowing the old entry without touching prior bytes.
  - **Safety guards:** refuses incremental save if `doc.repaired.is_some()` (no trustworthy `/Prev` offset) or `doc.security.is_some()` (until encrypted writing exists), directing the caller to full rewrite.
- **API:** `Document::save_incremental(&self, out: &mut impl Write, opts: &IncrementalOptions) -> Result<WriteReport, WriteError>`.
- **Signature preservation proof:** edits `signed-rsa.pdf` incrementally and verifies with `pdfx sigs` and Poppler's `pdfsig` that the earlier signature's byte range remains cryptographically intact.
- **`pdfx` subcommand:** `pdfx set-meta IN OUT [--title T] [--author A] [--incremental]`

### Chapter 29: Page Operations (`page_ops.rs`)
- **Single-document mutations (work with both full rewrite and incremental save):**
  - `rotate_page(doc, idx, delta_deg)` & `set_page_rotation(doc, idx, deg)` — accounts for inherited `/Rotate` before computing the new multiple of 90.
  - `set_crop_box(doc, idx, rect)` & `set_media_box(doc, idx, rect)`.
  - `delete_pages(doc, indices)` — updates `/Kids` and `/Count` up the ancestor chain, prunes empty intermediate `/Pages` nodes, and documents side effects on outlines, link destinations, and structure trees.
  - `reorder_pages(doc, new_order)` — materializes inherited attributes (`Resources`, `MediaBox`, `CropBox`, `Rotate`) onto pages before re-parenting, then builds a balanced `/Pages` tree (e.g. fanout 16) with accurate `/Parent` and `/Count`.
- **Cross-document operations (deep object-graph cloning + `ObjRef` remapping):**
  - `extract_pages(src, indices) -> Result<Document, DocError>` — creates a new `Document` with only the requested pages, copying their transitive object closure (content streams, `/Resources`, fonts, images, `/Annots` with cross-page `/Dest` cleaned up) while remapping every `ObjRef` safely without cycles.
  - `merge(docs: &[&Document]) -> Result<Document, DocError>` and `append_pages(dst, src, indices)` — imports pages via the same remapper, keeps each page's `/Resources` isolated (preventing resource-name collisions), and builds a balanced `/Pages` tree.
  - Document-level structures callout (`/Outlines`, `/AcroForm`, `/StructTreeRoot`, `/OCProperties`) explaining what Quire must merge or reconcile for interactive/tagged PDFs.
- **`pdfx` subcommands:**
  - `pdfx rotate IN OUT PAGES DEG [--incremental]`
  - `pdfx crop IN OUT PAGES X0 Y0 X1 Y1 [--incremental]`
  - `pdfx extract IN OUT PAGES`
  - `pdfx merge OUT IN1 IN2...`

### Part IX-A Verification & Deliverables
- **Integration tests (`crates/pdf-core/tests/writing.rs`):**
  - Full-rewrite round-trip over existing unencrypted fixtures (both classic xref and xref-stream + objstm), verifying identical pages, boxes, text extraction, metadata, and outlines.
  - Incremental save tests: exact byte-prefix match (`out[..orig.len()] == orig`), `/Prev` chain growth, cache invalidation on mutated cached objects, compressed-object override, signed-file byte-range preservation, and error paths on repaired/encrypted files.
  - Page ops tests: inherited `/Rotate`/`/MediaBox`/`/Resources` preservation on rotate/reorder/extract/merge, cyclic-reference safety during deep copy, balanced tree `/Count` verification, and damaged-input non-panic checks.
- **Second-opinion checks (with `qpdf` + `poppler`):** validate generated PDFs with `qpdf --check`, `pdfinfo`, `pdftotext`, `pdfsig`, and render test outputs with `pdftoppm` for diagrams.
- **Book updates:** add Part IX (`id="part-ix-writing"`) and Chapters 27–29 to `src/how-pdf-works/export.html`, diagrams via `tools/diagrams/build9.py` + `part9_defs.py`, verified ISO citations from `[136]`, sorted glossary entries, and rebuild via `python3 tools/build.py`.

---

## Part IX-B Outline: Fonts, Interactivity, Signing & Quire (Chapters 30–33)

### Chapter 30: Fonts for Writing — Embedding and Subsetting
- **Pre-work:** evaluate pure-Rust TrueType/OpenType subsetting crates (checking `rust-version <= 1.85` via `cargo metadata` and pure-Rust constraints; fallback options if none meets MSRV 1.85).
- **Topics & code:**
  - Choosing between Standard 14 (WinAnsi), Type 0 / CIDFontType2 (TrueType) with `/Identity-H` for arbitrary Unicode, and `/ToUnicode` CMap generation so copy/paste and search keep working.
  - Building `/FontDescriptor`, `/W` width arrays, `/CIDToGIDMap`, and subset font tags (`ABCDEF+FontName`).
  - Subsetting a real TrueType font down to only the glyphs used on a page, comparing file sizes before and after.
  - Verifying text extraction round-trip with `pdfx text`, `pdftotext`, and Poppler rendering.

### Chapter 31: Editing Annotations and Form Fields
- **Topics & code:**
  - Adding, editing, and removing page annotations (`/Text` sticky notes, `/Highlight`/`/Underline` with `/QuadPoints`, `/FreeText`, `/Link`, `/Ink`), setting required fields (`/Rect`, `/F`, `/M`, `/T`, `/Contents`, `/P`).
  - Updating AcroForm field values (`/V`), checkbox/radio button states (`/AS` and matching `/AP /N` keys), choice fields, and toggling `/NeedAppearances` (and why PDF 2.0 deprecates `/NeedAppearances` — motivating Chapter 32).
  - Updating interactive state via incremental saves so earlier signatures and form workflows stay intact.
  - `pdfx` subcommands for adding an annotation and filling form fields, cross-checked against `qpdf` and `pypdf`.

### Chapter 32: Appearance Streams
- **Topics & code:**
  - Why viewers ignore `/V` and draw `/AP /N` instead (closing the Chapter 21/22 gap and satisfying PDF 2.0's removal of `/NeedAppearances`).
  - Generating `/XObject /Form` appearance streams with `/BBox`, `/Matrix`, `/Resources`, and `/DA` (default appearance) parsing for text fields, checkboxes/radios, highlights, sticky notes, and free-text annotations.
  - Clipping, padding, single-line vs. multiline text layout, and alignment (`/Q`).
  - Rendering generated appearances with Poppler (`pdftoppm`) and Chrome to verify visual match across viewers.

### Chapter 33: Signing, Redaction, and the Road to Quire
- **Digital signing (closing the loop with Chapter 23):**
  - Reserving `/Contents` hex placeholder and `/ByteRange` placeholder in an incremental update, hashing the two byte ranges, embedding a CMS/PKCS#7 `SignedData` signature (RSA or ECDSA P-256 via existing crypto or OpenSSL test harness), and patching `/ByteRange` and `/Contents` in place.
  - Verifying signed output with `pdfx sigs`, Poppler's `pdfsig`, and `pyHanko`.
- **True redaction vs. fake black boxes:**
  - Why drawing a black rectangle over text leaves the text extractable in the content stream (and why naive content-stream deletion breaks graphics state or leaves bytes in incremental history).
  - Removing redacted glyphs/paths/image regions from content streams, stripping `/ActualText` / structure / metadata / thumbnails / previous revisions via a clean full rewrite.
- **The road to Quire:**
  - Mapping `pdf-core` into Quire's desktop/WASM architecture (byte sources, edit overlay, incremental undo/save, threading considerations for `Rc`/`RefCell` vs. worker thread, and the handoff into Volume 2's rendering engine).

---

## Volume 1 Wrap-Up (After Chapter 33)

- Add the **Operator Reference** appendix to `src/how-pdf-works/export.html` (between Glossary and References, or right before Glossary).
- Update `src/how-pdf-works/book.json` (`description` to reflect Volume 1 complete; update `date`).
- Re-check title uniqueness before final publication (per `volume-1-plan.md`).
- Run full test suite (`cargo test`, `cargo clippy --all-targets`, `make-fixtures.py --check`, `python3 tools/build.py`) and cross-platform CI (Linux, macOS, Windows, Rust 1.85 MSRV).
- Revisit deferred Part VIII cleanup items as time allows (veraPDF comparison on `conform*.pdf`, `issue15893_reduced.pdf`, dictionary stray-token repair, Windows `cargo-fuzz`).

---

## Decisions (Confirmed)
- [x] **Local second-opinion tools:** Install `qpdf` and `poppler` via Homebrew before Part IX-A so every generated PDF is cross-checked and figures can be rendered with `pdftoppm`.
- [x] **Encrypted documents:** Refuse by default (`WriteError::Encrypted`), allow explicit `allow_decrypt: bool` opt-in on full rewrite, and always refuse incremental save on encrypted files.
- [x] **Milestone order:** Deliver Part IX-A (Ch. 27–29 code, tests, prose, and diagrams) end-to-end first, then Part IX-B (Ch. 30–33).
