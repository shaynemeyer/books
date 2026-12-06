# Test files

These seven files come from the PDF Association's PDF 2.0 examples
(https://github.com/pdf-association/pdf20examples) and are used under the
Creative Commons Attribution-ShareAlike 4.0 International license
(https://creativecommons.org/licenses/by-sa/4.0/). They were renamed only.

| File here | Original name |
| --- | --- |
| `simple-2.0.pdf` | `Simple PDF 2.0 file.pdf` |
| `offset-start-2.0.pdf` | `PDF 2.0 with offset start.pdf` |
| `incremental-2.0.pdf` | `PDF 2.0 via incremental save.pdf` |
| `image-bpc-2.0.pdf` | `PDF 2.0 image with BPC.pdf` |
| `output-intent-2.0.pdf` | `PDF 2.0 with page level output intent.pdf` |
| `utf8-annotation-2.0.pdf` | `PDF 2.0 UTF-8 string and annotation.pdf` |
| `utf8-test-2.0.pdf` | `pdf20-utf8-test.pdf` |

## Derived files

The files below are made by `tools/make-fixtures.py`. Those made from
`simple-2.0.pdf` or `utf8-annotation-2.0.pdf` are adaptations of CC BY-SA 4.0
works and carry the same license.
Run `python3 tools/make-fixtures.py --check` to confirm the committed bytes
still match the script.

| File | How it was made | Used in |
| --- | --- | --- |
| `objstm-2.0.pdf` | `qpdf --object-streams=generate --deterministic-id` (qpdf 11.9.0): a cross-reference stream plus one object stream holding objects 2 to 7 | Chapter 7 |
| `damaged-startxref.pdf` | `startxref` changed from 4851 to 4000 | Chapter 8 |
| `damaged-shifted.pdf` | a 29-byte comment line inserted before object 4; `startxref` corrected, table offsets not | Chapter 8 |
| `damaged-truncated.pdf` | cut at byte 4751, before the table and trailer | Chapter 8 |
| `damaged-objstm-startxref.pdf` | `objstm-2.0.pdf` with `startxref` changed from 3666 to 3000 | Chapter 8 |
| `damaged-objstm-truncated.pdf` | `objstm-2.0.pdf` cut just before the xref stream (object 11) | Chapter 8 |
| `filters.pdf` | written by the script: one stream per filter (ASCIIHex, ASCII85, LZW with both EarlyChange values, RunLength, Flate with the TIFF and PNG predictors, two chains) plus a 40,000-byte LZW stream; qpdf must decode every stream to the same bytes | Chapter 9 |
| `image-jpx.pdf` | a 64 x 48 picture drawn by Pillow, saved as JPEG 2000 and wrapped by img2pdf | Chapter 10 |
| `image-ccitt.pdf` | the same picture in black and white, CCITT Group 4, `/BlackIs1 true` | Chapter 10 |
| `image-ccitt-black-is-0.pdf` | `image-ccitt.pdf` with `/BlackIs1 false`, rewritten by qpdf | Chapter 10 |
| `doc-features.pdf` | written by the script: nine pages in a nested tree with inherited attributes, page labels, named destinations (name tree and the older `/Dests` dictionary), an outline, Info and XMP, two optional content groups, an embedded file and a small structure tree; qpdf --check must accept it | Chapters 12 to 16 |
| `doc-damaged.pdf` | written by the script: a page tree that lists nodes twice with a wrong `/Count`, and an outline whose `/Next` loops | Chapters 12 and 13 |
| `chrome-tagged.pdf` | an HTML page printed by headless Chrome (Chrome for Testing 158) through Playwright with `tagged` and `outline` on | Chapter 15 |
| `enc-*.pdf` | `simple-2.0.pdf` (or `utf8-annotation-2.0.pdf` for the two `annotation` files) encrypted by qpdf in revisions 2 to 6, user password `user`, owner password `owner`; `enc-r6-no-user-password.pdf` has no user password | Chapter 11 |

`chrome-tagged.pdf` needs Playwright and Google Chrome to rebuild, and Chrome's
output changes between versions, so the script keeps it unless run with
`--force`, like the encrypted files. The image files need Pillow and img2pdf to rebuild (tested with Pillow 13.0.0
and img2pdf 0.6.3). The encrypted files are not byte-for-byte reproducible,
because qpdf chooses random keys and salts for revisions 5 and 6, so the
script keeps them unless run with `--force`; `--check` only confirms that
qpdf still decrypts them. The tests compare the file keys `pdf-core`
computes with the keys `qpdf --show-encryption-key` printed for these copies.
| `text-fonts.pdf` | written by `tools/part6_fixtures.py`: one page of text in five fonts (Helvetica with no widths; Times-Roman with a `/Differences` array; a Type 3 font; two Type 0 fonts using a subset of DejaVu Sans, one with Identity-H and one with its own CMap) and every text operator; `pdftotext -raw` (Poppler 24.02.0) gives the same text | Chapters 17 and 19 |
| `graphics.pdf` | written by `tools/part6_fixtures.py`: page 1 paths, eight color spaces, clipping, alpha, layers and forms that draw each other; page 2 thirteen images covering every bit depth, Decode arrays and all four kinds of mask; page 3 shadings, patterns, a soft mask and a transparency group; qpdf --check must accept it | Chapters 17, 18 and 20 |
| `chrome-graphics.pdf` | an HTML page with CSS gradients, opacity, a blend mode and text in Latin, Greek and Chinese, printed by headless Chrome (Chrome for Testing 158) through Playwright | Chapters 19 and 20 |
| `annots-actions.pdf` | written by `tools/part7_fixtures.py`: fourteen annotations (five links with different actions, a note with a pop-up and a reply, FreeText, Highlight, Square, Ink, and a Hidden and a NoView one), an open action whose `/Next` loops, catalog and page additional actions and a JavaScript name tree | Chapter 21 |
| `form.pdf` | written by `tools/part7_fixtures.py`: an AcroForm with a non-terminal field, text fields, a check box, a radio group, combo and list boxes, submit and reset buttons, a calculated field and an empty signature field; qpdf --json's acroform output agrees with it | Chapter 22 |
| `form-reportlab.pdf` | a similar form made by ReportLab 5.0.1's AcroForm support, with `invariant=1` | Chapter 22 |
| `signed-rsa.pdf`, `signed-ec.pdf`, `signed-certified.pdf`, `signed-then-updated.pdf`, `signed-tampered.pdf`, `signing-ca.pem` | `form.pdf` signed by pyHanko 0.38.2 with keys made by OpenSSL 3.0.13 for each rebuild (an RSA signer certified by a test CA, and a self-signed P-256 key): adbe.pkcs7.detached, ETSI.CAdES.detached, a DocMDP P = 1 certification, an incremental update after signing, and one byte changed inside the signed range. Kept unless rebuilt with `--force`. pdfsig, `openssl cms -verify` and pyHanko agree on every verdict. The keys are not kept; the CA certificate is | Chapter 23 |
| `conform.pdf` | written by `tools/part8_fixtures.py`: a PDF 2.0 page meant to pass every PDF/A-4 and PDF/UA-2 rule pdf-core checks (embedded DejaVu Sans subset, sRGB output intent, XMP claims, structure tree, artifacts). Not checked with veraPDF | Chapter 26 |
| `conform-broken.pdf` | the same page with planted faults: no /ID, an Info dictionary, unembedded untagged Helvetica, an interpolated image, a flagless Launch link outside the structure tree, no /Alt, /Lang, /Tabs or dc:title, /DisplayDocTitle false, /NeedAppearances true, wrong identification values | Chapter 26 |
| `DejaVuSans.ttf` | DejaVu Sans 2.37 (unmodified static TrueType font, Bitstream Vera / public domain license in `DEJAVU-LICENSE.txt`); used to test pure-Rust TrueType parsing, composite-glyph subsetting and Type 0 Unicode embedding | Chapter 30 |
| `geometry-paths.pdf` | written by `tools/render_fixtures.py`: page 1 exercises NonZero vs. Even-Odd fills, cubic Béziers, Butt/Round/Square caps, Miter/Round/Bevel joins, miter-limit fallback, dashes, 0-width hairlines, anisotropic CTM strokes, and nested `q`/`Q` clips; page 2 tests `/Rotate 90` and a non-zero `/CropBox` origin | Volume 2, Chapters 1–6 |
| `color-images.pdf` | written by `tools/render_fixtures.py`: page 1 exercises `CalGray`, `CalRGB` (`RelativeColorimetric` vs. `AbsoluteColorimetric`), CIE `Lab`, `ICCBased` (sRGB and raised-black BPC `/OFF` vs. `/ON`), `Indexed` over `CalRGB`, `Separation` spot inks + `/None`, `DeviceN`, and CMYK/Separation overprint (`OPM = 1` vs. knockout); page 2 exercises `DCTDecode`, `JPXDecode`, `CCITTFaxDecode`, `JBIG2Decode`, `/Interpolate` false vs. true, rotated/sheared CTM, inline images, stencil `/ImageMask`, color-key `/Mask`, explicit `/Mask` stream, and `/SMask` with and without `/Matte` | Volume 2, Chapters 7–10 |
| `text-render.pdf` | written by `tools/render_fixtures.py`: page 1 exercises embedded TrueType (`FontFile2` DejaVu Sans subset), bare CFF (`FontFile3 /Type1C`), PostScript Type 1 (`FontFile` with `eexec` encryption), Type 0 with binary `/CIDToGIDMap`, all 8 text rendering modes (`Tr 0–7` including `BT..ET` gradient text clipping), horizontal scaling (`Tz`), tracking (`Tc`), rise (`Ts`), rotated `Tm`, and Type 3 `d0`/`d1` glyphs; page 2 exercises all 5 unembedded Standard 14 families (`Helvetica`, `Times`, `Courier`, `Symbol`, `ZapfDingbats`) and `/Encoding /Differences` | Volume 2, Chapters 11–13 |
| `paint-shadings.pdf` | written by `tools/render_fixtures.py`: page 1 exercises all 7 PDF shading types (Type 1 Function-based wave, Type 2 Axial multi-stop with `/Extend [false true]`, Type 3 Radial eccentric cone with `/Background` inside a Type 2 pattern, Type 4 Free-form Gouraud triangle mesh, Type 5 Lattice 3×3 Gouraud mesh, Type 6 Coons 2-patch curved mesh, Type 7 Tensor-product 16-point pinched patch); page 2 exercises colored (`PaintType 1`), rotated (`30° /Matrix`), and uncolored (`PaintType 2`) tiling patterns plus gradient-filled display text and a gradient-stroked star | Volume 2, Chapters 14–15 |
| `transparency-annots.pdf` | written by `tools/render_fixtures.py`: page 1 exercises all 16 standard PDF blend modes (12 separable + 4 non-separable HSL), the 2×2 Isolated/Non-Isolated × Knockout/Non-Knockout transparency group matrix, and `/SMask` (`/Alpha` radial vignette, `/Luminosity` gradient with `/BC`, and `/Luminosity` with `/TR` inversion); page 2 exercises `/AP /N` annotations (`Highlight`, `Square`, `FreeText`, rotated `Stamp`), AcroForm checkbox `/AS` (`/Yes` vs. `/Off`), `Hidden` and `NoView`/`Print` flags, and appearance-less fallback rendering (`Highlight`, `Circle`, `Widget`) | Volume 2, Chapters 16–20 |

`fuzz/` holds inputs that crashed a fuzz target (Chapter 24), named after
the target: `cms-time-not-utf8.der` (a certificate date that is not ASCII),
`objects-huge-real.txt` (a real that wrote out without its point) and
`objects-rounding-edge.txt` (the input that showed the round-trip oracle's
tolerance was too tight). `tests/hardening.rs` replays them.

`text-fonts.pdf`, `conform.pdf` and `conform-broken.pdf` embed a subset of DejaVu Sans. Its license (the Bitstream
Vera license; the DejaVu changes are public domain) allows redistribution
with the notice, which is in `DEJAVU-LICENSE.txt`. `graphics.pdf` and the two conform files embed an sRGB ICC profile generated by
Pillow (LittleCMS).
