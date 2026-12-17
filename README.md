# Shayne Meyer's Online Books

Technical books, free to read in the browser, hosted on GitHub Pages.

| Book | Folder |
| --- | --- |
| Building Systems with Rust: Reliable, Secure and Efficient Systems Software | [`building-systems-with-rust/`](building-systems-with-rust/) |
| How PDF Rendering Works: Turning PDF Pages into Pixels in Rust | [`how-pdf-rendering-works/`](how-pdf-rendering-works/) |
| How PDF Works: Reading and Writing the PDF Format in Rust | [`how-pdf-works/`](how-pdf-works/) |
| Cloudflare for AWS People | [`cloudflare-for-aws-people/`](cloudflare-for-aws-people/) |
| Get to Know Linux: Kernel, Runtime and Security for App Developers | [`get-to-know-linux/`](get-to-know-linux/) |
| How Windows Works: Kernel, Runtime and Security for App Developers | [`how-windows-works/`](how-windows-works/) |
| iOS Internals: Kernel, Runtime and Security for App Developers | [`ios-internals/`](ios-internals/) |
| Android Internals: Kernel, Runtime and Security for App Developers | [`android-internals/`](android-internals/) |
| macOS Internals: Kernel, Systems and Security on Apple Silicon | [`macos-internals/`](macos-internals/) |

## Layout

```
index.html              library page (generated)
assets/                 shared by every book
  book.css, book.js     book page styles and behavior
  library.css           library page styles
  fonts/                Source Serif 4, Archivo, JetBrains Mono, and the book display faces
                        Fraunces, Roboto Flex, Bricolage Grotesque (SIL OFL, licenses included)
  favicon.svg
<slug>/                 one folder per book
  index.html            the book (generated)
  img/                  diagrams, named <widget-id>.png (optional <widget-id>-dark.png for dark mode)
src/<slug>/             what a book is built from
  book.json             title, subtitle, author, date, description, and the
                        excerpts shown on the library page (showcase);
                        optional written_with names the AI model that wrote it;
                        optional theme sets the book's colors, display font and
                        the architecture stack drawn on its cover
  export.html           HTML export of the book's Claude Doc
tools/build.py          builds every book, then the library page
tools/library.py        the library page template (site title, repo link)
tools/themes.py         turns a book's theme into page styles and its cover stack
.nojekyll               tells GitHub Pages to serve files as they are
LICENSE                 MIT, for the code
LICENSE-content         CC BY 4.0, for the book content
```

## Build

Python 3.8 or later, standard library only:

```sh
python3 tools/build.py
```

Preview locally with the same `/books/` path GitHub Pages uses (this serves the parent folder):

```sh
cd .. && python3 -m http.server 8000
# open http://localhost:8000/books/
```

## Add a book

1. Make `src/<slug>/book.json` (copy the macOS Internals one) and save the doc's HTML export as `src/<slug>/export.html`.
   The newest book (latest `date`, then highest `sequence` for books on the same day) leads the library page; `showcase.hero` sets the citation chip, the Dig deeper chip and the excerpt labels shown there.
   Set `"draft": true` in `book.json` to keep a book out of the build (and off the library page) until it is ready; remove it to publish.
2. Put each diagram in `<slug>/img/<widget-id>.png`. The widget ids come from the `data-embed="node/<widget-id>"` figures in `export.html`.
3. Run `python3 tools/build.py` and commit.

## Publish

In the GitHub repo: Settings → Pages → Build and deployment → Source: **Deploy from a branch**, branch `main`, folder `/ (root)`.

## License

- Book content (`src/*/export.html`, `src/*/book.json`, the generated book pages and `<slug>/img/`): [CC BY 4.0](LICENSE-content)
- Code (`tools/`, `assets/*.css`, `assets/*.js`, `src/how-pdf-works/code/`, `src/building-systems-with-rust/code/`): [MIT](LICENSE)
- Fonts in `assets/fonts/`: SIL Open Font License, see the license files there
- Test fixtures in `src/how-pdf-works/code/crates/pdf-core/tests/fixtures/`: see [its README](src/how-pdf-works/code/crates/pdf-core/tests/fixtures/README.md)
