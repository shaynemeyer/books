//! Chapter 25: pdf-core in a browser, with nothing but WebAssembly.
//!
//! No wasm-bindgen: the module exports four plain functions, and the host
//! (a web page, Node, or a Tauri webview) copies the PDF into the module's
//! memory and reads the result back out.
//!
//!   let p = pdf_alloc(n)                reserve n bytes, write the PDF there
//!   let r = pdf_extract_text(p, n)      open it and extract every page's text
//!   pdf_result_ptr(), pdf_result_len()  UTF-8: "pages N\n" then the text
//!   pdf_free(p, n)
//!
//! The names carry a prefix because exported symbols share one namespace
//! with C: in the native test build, an export named `free` replaced the C
//! library's `free`, and the test binary crashed.
//!
//! `pdf_extract_text` returns the page count, or -1 if the file does not open
//! (the result then holds the error message).

use pdf_core::extract::{lines, TextDevice};
use pdf_core::interp::Interpreter;
use pdf_core::{Document, MemSource};
use std::cell::RefCell;

thread_local! {
    static RESULT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Reserve `len` bytes in the module's memory for the host to fill.
#[unsafe(no_mangle)]
pub extern "C" fn pdf_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len);
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Give back memory from `pdf_alloc`.
///
/// # Safety
/// `ptr` and `len` must come from one call to `pdf_alloc`, freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pdf_free(ptr: *mut u8, len: usize) {
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len) });
}

/// The text of every page, in the same form as `pdfx text`.
pub fn text_of(bytes: Vec<u8>) -> Result<(usize, String), String> {
    let doc = Document::from_source(Box::new(MemSource::new(bytes))).map_err(|e| e.to_string())?;
    let (pages, _) = pdf_core::pages::pages(&doc).map_err(|e| e.to_string())?;
    let mut out = String::new();
    for (i, p) in pages.iter().enumerate() {
        let mut it = Interpreter::new(&doc, TextDevice::default());
        it.run_page(p).map_err(|e| e.to_string())?;
        if i > 0 {
            out.push('\u{c}');
            out.push('\n');
        }
        for l in lines(&it.device.chars) {
            out.push_str(&l);
            out.push('\n');
        }
    }
    Ok((pages.len(), out))
}

/// Open the PDF at `ptr` and extract its text into the result buffer.
///
/// # Safety
/// `ptr` must point to `len` initialized bytes written by the host.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pdf_extract_text(ptr: *const u8, len: usize) -> i32 {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) }.to_vec();
    let (code, text) = match text_of(bytes) {
        Ok((n, t)) => (n as i32, format!("pages {n}\n{t}")),
        Err(e) => (-1, e),
    };
    RESULT.with(|r| *r.borrow_mut() = text.into_bytes());
    code
}

/// Render 0-based `page_index` at `dpi` into straight RGBA8 pixels, returning
/// `(width, height, rgba_bytes)` suitable for HTML `<canvas>` `ImageData`.
pub fn render_page_rgba(bytes: Vec<u8>, page_index: usize, dpi: f64) -> Result<(u32, u32, Vec<u8>), String> {
    let doc = Document::from_source(Box::new(MemSource::new(bytes))).map_err(|e| e.to_string())?;
    let opts = pdf_render::RenderOptions { dpi, ..pdf_render::RenderOptions::default() };
    let out = pdf_render::render_page(&doc, page_index, &opts).map_err(|e| e.to_string())?;
    let pixels = out.pixmap.to_pixels();
    Ok((pixels.width as u32, pixels.height as u32, pixels.rgba))
}

/// Render 0-based `page_index` of the PDF at `ptr..ptr+len` at `dpi` into the
/// result buffer formatted as `[width: u32 LE][height: u32 LE][straight RGBA8...]`.
/// Returns `0` on success or `-1` on error (with UTF-8 error message in result buffer).
///
/// # Safety
/// `ptr` must point to `len` initialized bytes written by the host.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pdf_render_page_rgba(ptr: *const u8, len: usize, page_index: u32, dpi: f32) -> i32 {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) }.to_vec();
    match render_page_rgba(bytes, page_index as usize, dpi as f64) {
        Ok((w, h, rgba)) => {
            let mut buf = Vec::with_capacity(8 + rgba.len());
            buf.extend_from_slice(&w.to_le_bytes());
            buf.extend_from_slice(&h.to_le_bytes());
            buf.extend_from_slice(&rgba);
            RESULT.with(|r| *r.borrow_mut() = buf);
            0
        }
        Err(e) => {
            RESULT.with(|r| *r.borrow_mut() = e.into_bytes());
            -1
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn pdf_result_ptr() -> *const u8 {
    RESULT.with(|r| r.borrow().as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn pdf_result_len() -> usize {
    RESULT.with(|r| r.borrow().len())
}

#[cfg(test)]
mod tests {
    #[test]
    fn same_text_as_the_library() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../pdf-core/tests/fixtures/text-fonts.pdf");
        let (n, text) = super::text_of(std::fs::read(path).unwrap()).unwrap();
        assert_eq!(n, 1);
        assert!(text.starts_with("Hello, World!\n"), "{text}");
    }

    #[test]
    fn renders_page_rgba_for_canvas() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../pdf-core/tests/fixtures/geometry-paths.pdf");
        let (w, h, rgba) = super::render_page_rgba(std::fs::read(path).unwrap(), 0, 72.0).unwrap();
        assert_eq!((w, h), (540, 440));
        assert_eq!(rgba.len(), (w as usize) * (h as usize) * 4);
    }
}
