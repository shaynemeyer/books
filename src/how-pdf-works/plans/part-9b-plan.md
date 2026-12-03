# How PDF Works, Part IX-B & Volume 1 Wrap-Up — Plan (December 3, 2026)

Part IX-B finishes Volume 1 with Chapters 30–33, adds the planned **Operator Reference** appendix, and completes the Volume 1 publication wrap-up. Every crate choice and architecture decision below has been checked against the workspace constraints (`edition = "2024"`, `rust-version = "1.85"`, 100% pure Rust, zero C/`-sys` dependencies).

---

## Verified Technical Choices (Pre-Implementation Research)

1. **Font Subsetting (Chapter 30): Hand-Written Pure-Rust TrueType Subsetter (0 new crates)**
   - Evaluated `subsetter` (Typst, `rust-version = 1.85`, 2 MIT/Apache-2.0 crates) and `ttf-parser` (MSRV 1.88, incompatible with 1.85).
   - To keep Quire's commercial dependency and license footprint minimal, `pdf-core::font_write` implements **both** the TrueType table reader (`head`, `hhea`, `maxp`, `hmtx`, `loca`, `glyf`, `OS/2`, `post`, `name`, `cmap` format 4 & 12) **and** a pure-Rust TrueType subsetter by hand — zero new dependencies and zero new licenses across all of Volume 1.
   - The subsetter recursively collects component glyphs for composite `glyf` entries, remaps original GIDs to dense subset GIDs `0..K` (rewriting composite component GID fields in place), emits clean `head`, `hhea`, `maxp`, `hmtx`, `loca`, `glyf`, `cvt `, `fpgm`, `prep`, and `post` v3 tables with valid OpenType table checksums and `head.checkSumAdjustment`.
   - Limitation documented honestly: subsets TrueType (`glyf`) `.ttf` outlines; CFF `.otf` subsetting is left for later or an optional crate.

2. **Digital Signing Architecture (Chapter 33): `Signer` Trait + Pure-Rust DER/CMS Builder**
   - Chapter 23's `pubkey.rs` intentionally uses `num-bigint` only for *public-key verification* (no secrets). Rolling non-constant-time private-key math in `num-bigint` would be bad security practice.
   - Instead, `pdf-core::sign` exposes a **`Signer` trait** (`sign(&self, message: &[u8])`, certificate chain, digest algorithm, signature algorithm OID) and implements the entire **pure-Rust DER encoder, RFC 5652 CMS `SignedData` assembler, and two-pass incremental `/ByteRange` + `/Contents` patcher** with zero new crypto crates (MSRV 1.85).
   - That is also the exact abstraction **Quire** needs to plug in macOS Keychain, Windows CNG, PKCS#11 smartcards, or HSMs without handing raw private keys to `pdf-core`.
   - `pdfx` and integration tests supply an `OpensslSigner` wrapper (using `openssl pkeyutl` / `openssl dgst` with throwaway RSA-2048 and ECDSA P-256 test keys) and cross-check every signed PDF with `pdfx sigs`, Poppler `pdfsig -nocert`, and `openssl cms -verify`.

---

## Chapter-by-Chapter Breakdown

### Chapter 30: Fonts for Writing — Embedding and Subsetting (`font_write.rs`)
- **Minimal TrueType reader (`TrueTypeFont::parse(&[u8])`):**
  - Parses table directory and reads `head` (`unitsPerEm`, bounding box), `hhea` (`ascent`, `descent`, `numberOfHMetrics`), `maxp` (`numGlyphs`), `hmtx` (advance widths), `OS/2` (flags, cap height, weight), `post` (italic angle), `name` (PostScript name), and `cmap` (format 4 BMP + format 12 full Unicode).
- **Subsetting & Type 0 / CIDFontType2 embedding (`FontBuilder` / `embed_truetype_subset`):**
  - Collects used Unicode characters across one or more strings, maps them to original GIDs, always retains `.notdef` (GID 0), recursively walks composite `glyf` component GIDs, and remaps all retained glyphs to dense subset GIDs `0..K`.
  - Computes a deterministic 6-letter uppercase subset tag (`ABCDEF+PostScriptName`, ISO 32000-2 §9.6.4).
  - Builds the subset TrueType binary with `subset_truetype(&ttf_bytes, &used_gids)` (zero external crates) and embeds it as a Flate-compressed `/FontFile2` stream (recording `/Length1` = uncompressed byte count).
  - Emits the full four-object Type 0 composite font structure:
    1. `/FontDescriptor` (`/Flags`, `/FontBBox`, `/ItalicAngle`, `/Ascent`, `/Descent`, `/CapHeight`, `/StemV`, `/FontFile2`)
    2. `/CIDFontType2` descendant (`/CIDSystemInfo` Adobe-Identity-0, `/DW`, compact `/W` width array scaled to 1000 units/em, `/CIDToGIDMap /Identity`)
    3. `/ToUnicode` CMap stream (`beginbfchar` / `endbfchar` mapping 2-byte subset GIDs to UTF-16BE scalars — including surrogate pairs for astral characters — so copy/paste and `pdftotext` work seamlessly)
    4. `/Type0` font dictionary (`/Encoding /Identity-H`, `/DescendantFonts`, `/ToUnicode`)
  - Helpers: `encode_text(&str) -> Vec<u8>` (2-byte big-endian subset GIDs as hex string for `Tj`) and `measure_width(&str, size) -> f64`.
- **Test font:** bundle one open-licensed static TrueType font (e.g. `DejaVuSans.ttf`, whose `DEJAVU-LICENSE.txt` is already in `tests/fixtures/`, or a smaller SIL OFL TTF) so `cargo test` is 100% self-contained on Linux, macOS, and Windows and Chapter 30 can report real before/after subset byte counts.
- **`pdfx` subcommand:** `pdfx font-demo OUT FONT.ttf [TEXT]` — builds a Unicode PDF 2.0 sample (Latin, accented characters, Greek, symbols), prints full vs. subset font sizes, and verifies extraction with `pdfx text`, `pdftotext`, `qpdf --check`, and `pdftoppm`.

### Chapter 31: Editing Annotations and Form Fields (`annot_write.rs` + `form_write.rs`)
- **Annotations (`annot_write.rs`):**
  - Appends/edits/removes annotations in a page's `/Annots` array (works with both full rewrite and incremental save, setting `/P`, `/F` flags such as `Print = 4`, `/M` PDF date, `/T` author, `/NM` unique page name, `/C` colour):
    - `add_text_note` (`/Text` sticky note + optional linked `/Popup`)
    - `add_highlight`, `add_underline`, `add_strikeout` (writing valid `/QuadPoints` per ISO 32000-2 Table 181 errata)
    - `add_freetext` (`/FreeText` with `/DA`)
    - `add_link_uri` and `add_link_goto` (`/Link` with `/A` URI or explicit `/Dest`)
    - `add_ink` (`/Ink` with `/InkList`)
    - `update_annotation_contents` and `remove_annotation` (by `/NM` or `ObjRef`, cleaning up linked `/Popup` objects)
- **AcroForms (`form_write.rs`):**
  - Looks up terminal fields by fully qualified name (e.g. `"name.first"`, `"agree"`, `"colour"`, `"country"`, `"toppings"`) across both merged field+widget dictionaries and split parent/kid trees:
    - `set_text_field(doc, name, value)` — respects `ReadOnly` (returns error unless `force`) and `/MaxLen`, updates `/V` (encoded as PDFDocEncoding or UTF-16BE / UTF-8).
    - `set_checkbox(doc, name, checked)` — discovers the widget's real on-state name from `/AP /N` (not hardcoding `/Yes`), updates both `/V` and `/AS`.
    - `set_radio(doc, name, state)` — updates parent `/V` and sets `/AS` across *every* sibling widget (`/<state>` on the selected widget, `/Off` on all others).
    - `set_choice(doc, name, values)` — validates against `/Opt` export/display pairs, updates `/V` and `/I` indices for combo boxes and multi-select list boxes.
  - Explicitly addresses `/NeedAppearances`: why legacy PDF 1.7 tools set it, why PDF 2.0 removed it (ISO 32000-2 §12.7.2), and how Chapter 32's appearance generator lets us clear `/NeedAppearances` cleanly.
- **`pdfx` subcommands:**
  - `pdfx annotate IN OUT PAGE note|highlight|freetext|link ... [--incremental]`
  - `pdfx fill-form IN OUT FIELD=VALUE... [--incremental] [--no-ap]`

### Chapter 32: Appearance Streams (`appearance.rs`)
- **Default Appearance (`/DA`) parser (`DefaultAppearance::parse`):**
  - Parses font resource name (`/Helv`), font size (including `0` = auto-size to fit widget height), and fill colour (`g`, `rg`, `k`) with proper inheritance from widget → parent field → `/AcroForm /DA`.
- **Form XObject generator (`/Type /XObject /Subtype /Form`, `/BBox [0 0 w h]`, `/Resources`):**
  - **Text & Combo fields:** paints `/MK` background (`/BG`) and border (`/BC` + `/BS /W`), clips to inner padding (`re W n`), wraps text in `/Tx BMC ... EMC` (ISO 32000-2 §12.7.4.3), supports left/center/right alignment (`/Q` 0/1/2), auto-sizing when `Tf` size is 0, multiline word-wrapping (`Ff` bit 13), and comb cell spacing (`Ff` bit 25) using `std14.rs` font widths (and `/AcroForm /DR` resources).
  - **List boxes:** highlights selected rows and draws visible options inside `/BBox`.
  - **Checkboxes & Radio buttons:** generates crisp on-state and `/Off` normal appearance streams (vector checkmark/dot + `/MK` border/background so they render reliably even without ZapfDingbats).
  - **Annotations:** generates `/AP /N` for `/Highlight` (semi-transparent `/ExtGState` with `/BM /Multiply` and `/ca 0.4` over `/QuadPoints`), `/Underline`, `/StrikeOut`, `/FreeText`, `/Text` (vector note icon), and `/Ink` (stroked polylines).
- Wired directly into `form_write.rs` and `annot_write.rs` so filled forms and new annotations immediately ship PDF 2.0-compliant `/AP /N` streams that render identically in Poppler (`pdftoppm`), Chrome, and Preview.
- **`pdfx` subcommand:** `pdfx regen-ap IN OUT [--incremental]` (regenerates missing or stale appearances on form fields and annotations).

### Chapter 33: Signing, Redaction, and the Road to Quire (`sign.rs` + `redact.rs`)
- **Digital Signing (`sign.rs`):**
  - Pure-Rust DER encoder (`der_seq`, `der_set`, `der_octet_string`, `der_integer`, `der_oid`, `der_utc_time`, explicit `[0]`/`[1]` wrappers) and RFC 5652 CMS `SignedData` builder (supporting RSA-SHA256 and ECDSA P-256-SHA256, with DER-sorted `SignedAttributes`: `contentType`, `messageDigest`, `signingTime`, plus embedded certificate chain).
  - `Signer` trait + two-pass incremental PDF signer (`sign_document`):
    1. Creates/populates a `/Sig` field & widget (invisible or visible via Chapter 32's appearance generator), inserts fixed-width `/ByteRange [0 0000000000 0000000000 0000000000]` and zero-padded hex `/Contents <0000...>` (default 8,192 bytes), updates `/AcroForm /SigFlags 3`, and optionally adds a DocMDP `/Reference` dictionary (`/P 1|2|3`) for certification signatures.
    2. Runs `save_incremental_bytes`, locates the placeholder delimiters, patches `/ByteRange` in place (space-padded to exact placeholder byte width so no offset shifts), digests the two signed byte ranges, invokes `Signer::sign`, builds the CMS `SignedData` DER, and patches `/Contents` in place.
  - Cross-checked with `pdfx sigs`, Poppler `pdfsig -nocert`, and `openssl cms -verify`.
- **True Redaction (`redact.rs`):**
  - Explains why drawing a black rectangle over text is fake redaction (and why incremental saves leak redacted bytes in earlier revisions).
  - Implements `redact_document(doc, &[RedactionSpec], opts)`:
    1. Runs Chapter 17's interpreter and text/graphics state tracker alongside `content::parse_content` to compute the user-space bounding box of every glyph (`Tj`/`TJ`/`'`/`"`), painted path, and drawn image (`Do` / inline image).
    2. Rewrites each affected content stream **excising** glyphs (splitting `Tj`/`TJ` strings at glyph granularity while emitting exact `TJ` kerning adjustments so surviving text on the same line never shifts!), paths, and images intersecting any redaction rectangle, while keeping graphics-state operators intact.
    3. Paints the opaque redaction box (configurable fill colour + optional overlay label such as `"REDACTED"`).
    4. Strips `/ActualText` touching redacted zones, removes intersecting annotations, drops `/Thumb` thumbnails, optionally scrubs `/Info`/XMP, and **forces a full rewrite with `garbage_collect: true`** (refusing incremental save) so no redacted bytes remain anywhere in the output bytes.
  - Verified by inspecting raw decompressed streams, `pdfx text`, `pdftotext`, and `pdftoppm` visual before/after renderings.
- **The Road to Quire:**
  - Summarizes how Volume 1's crates become Quire's core (Tauri desktop + WebAssembly, `ByteSource`, `Document` edit overlay, incremental vs. compacted saves, `Signer` integration with OS keychains, keeping `!Send` `Document` on a dedicated worker thread vs. `Arc`/`RwLock`), and hands off cleanly to Volume 2's rendering engine.
- **`pdfx` subcommands:**
  - `pdfx sign IN OUT --cert CERT.pem --key KEY.pem [--reason R] [--certify 1|2|3] [--rect X0 Y0 X1 Y1]`
  - `pdfx redact IN OUT PAGE X0 Y0 X1 Y1 [--label TEXT]`

---

## Volume 1 Wrap-Up (After Chapter 33)

1. **Operator Reference Appendix (`export.html`):**
   - Complete table of all **73 ISO 32000 content-stream operators** (matching `content.rs::OPERATORS` and ISO 32000-1 Table A.1 / ISO 32000-2 Annex A), grouped by category, listing operand signatures, purpose, chapter link, and `pdf-core` support status.
2. **Figures (`tools/diagrams/build9b.py` + `part9b_defs.py`):**
   - ~12 new 1344 px @2x diagrams (3 per chapter), including real Poppler (`pdftoppm`) visual renderings of:
     - Chapter 30: embedded Unicode subset font page + full-vs-subset byte-size comparison
     - Chapter 31 & 32: `form.pdf` filled & rendered before/after appearance generation, plus new markup annotations rendered by Poppler
     - Chapter 33: two-pass signing byte-range diagram + visible signed PDF + before/after true redaction rendered by Poppler (with raw-byte verification)
3. **Final Metadata, Audit & Verification:**
   - Update `book.json` (`description` to reflect Volume 1 complete: Parts I to IX, 33 chapters; `date` = `"2026-12-03"`).
   - Verify `cargo metadata` confirms every dependency (including `subsetter` and `rustc-hash`) has `rust_version <= 1.85` and zero `-sys`/C crates.
   - Run `cargo test --workspace`, `cargo clippy --workspace --all-targets`, `python3 tools/build.py`, and the full HTML/figure/citation/glossary audit script.
   - Update `HANDOFF.md` to reflect Volume 1 complete and the starting state for Volume 2.

---

## Decisions (Confirmed)

- [x] **Test font for Chapter 30:** Bundle static `DejaVuSans.ttf` in `tests/fixtures/` (`DEJAVU-LICENSE.txt` is already there; test-only fixture, never compiled into Quire).
- [x] **Chapter 30 font subsetter:** Hand-written pure-Rust TrueType subsetter in `pdf-core` (0 new dependencies, 0 new licenses).
- [x] **Chapter 33 signing:** `Signer` trait + pure-Rust DER/CMS `SignedData` builder in `pdf-core` (0 new dependencies/licenses; Quire plugs into macOS Keychain / Windows CNG; `pdfx` and tests use local `openssl` CLI and cross-check against `pdfsig` and `openssl cms`).
- [x] **Volume 1 wrap-up scope:** Deliver Chapters 30–33 + the 73-operator **Operator Reference** appendix + `book.json` / `HANDOFF.md` / site rebuild now, leaving deferred Part VIII cleanup items (`ci.yml`, veraPDF, `issue15893_reduced.pdf`) for a separate pass.
