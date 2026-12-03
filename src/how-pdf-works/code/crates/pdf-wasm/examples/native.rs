//! The same work as the WebAssembly module, run natively, for comparison:
//!   cargo run --release -p pdf-wasm --example native FILE.pdf
fn main() {
    let path = std::env::args().nth(1).expect("FILE.pdf");
    let bytes = std::fs::read(&path).unwrap();
    let t = std::time::Instant::now();
    let (pages, text) = pdf_wasm::text_of(bytes).unwrap();
    eprintln!("pages {pages}, {} chars, {:.1} ms native", text.chars().count(), t.elapsed().as_secs_f64() * 1000.0);
}
