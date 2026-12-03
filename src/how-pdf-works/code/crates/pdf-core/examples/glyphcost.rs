//! Chapter 25: where the time goes when extracting text. Runs every page
//! through a device that does nothing, then through TextDevice.
//!   cargo run --release -p pdf-core --example glyphcost FILE.pdf
use pdf_core::extract::TextDevice;
use pdf_core::interp::{Device, Interpreter};
use pdf_core::Document;
use std::time::Instant;

struct Nothing;
impl Device for Nothing {
    fn paints(&self) -> bool {
        false
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("FILE.pdf");
    let doc = Document::open(&path).unwrap();
    let (pages, _) = pdf_core::pages::pages(&doc).unwrap();
    let t = Instant::now();
    let mut contents = 0;
    for p in &pages {
        contents += pdf_core::interp::page_contents(&doc, &p.dict).map(|c| c.len()).unwrap_or(0);
    }
    println!("read and inflate content: {:>8.1} ms ({contents} bytes)", t.elapsed().as_secs_f64() * 1e3);
    let t = Instant::now();
    for p in &pages {
        let mut it = Interpreter::new(&doc, Nothing);
        let _ = it.run_page(p);
    }
    println!("interpret, no device:     {:>8.1} ms", t.elapsed().as_secs_f64() * 1e3);
    let t = Instant::now();
    let mut chars = 0;
    for p in &pages {
        let mut it = Interpreter::new(&doc, TextDevice::default());
        let _ = it.run_page(p);
        chars += it.device.chars.len();
    }
    println!("interpret, TextDevice:    {:>8.1} ms ({chars} glyphs)", t.elapsed().as_secs_f64() * 1e3);
}
