//! Run the input as a page's content stream, with the fonts and images of
//! a real test file as its resources.
#![no_main]
use libfuzzer_sys::fuzz_target;
use pdf_core::extract::TextDevice;
use pdf_core::interp::Interpreter;
use pdf_core::{Document, MemSource};

thread_local! {
    static DOC: (Document, pdf_core::Dictionary) = {
        let bytes = include_bytes!("../../crates/pdf-core/tests/fixtures/text-fonts.pdf");
        let doc = Document::from_source(Box::new(MemSource::new(bytes.to_vec()))).unwrap();
        let page = pdf_core::pages::page(&doc, 0).unwrap().unwrap();
        let res = page.dict.get("Resources").and_then(|r| doc.resolve(r).ok()).and_then(|r| r.as_dict().cloned()).unwrap_or_default();
        (doc, res)
    };
}

fuzz_target!(|data: &[u8]| {
    DOC.with(|(doc, res)| {
        let mut it = Interpreter::new(doc, TextDevice::default());
        it.run(data, res);
        let _ = pdf_core::extract::lines(&it.device.chars);
    });
});
