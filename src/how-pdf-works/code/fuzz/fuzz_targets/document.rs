//! Open the input as a PDF file and run every reader over it.
#![no_main]
use libfuzzer_sys::fuzz_target;
use pdf_core::exercise::{bytes, Budget};

fuzz_target!(|data: &[u8]| {
    // A smaller budget than the default keeps each run fast.
    let budget = Budget { max_pages: 4, max_objects: 500, decode_images: true };
    let _ = bytes(data, &budget);
});
