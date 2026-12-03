//! Lex and parse objects, and check that each one writes out and reads
//! back as the same value (the round-trip oracle in exercise.rs).
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Err(e) = pdf_core::exercise::roundtrip(data) {
        panic!("round trip failed: {e}");
    }
});
