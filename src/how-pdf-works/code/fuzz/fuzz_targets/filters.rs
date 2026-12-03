//! Decode the input with a chain of up to two filters and a predictor,
//! chosen by the first two bytes.
#![no_main]
use libfuzzer_sys::fuzz_target;
use pdf_core::filters::{decode_partial, Filter, FilterStep};
use pdf_core::{Dictionary, Name, Object};

const GENERAL: [Filter; 5] = [Filter::AsciiHex, Filter::Ascii85, Filter::Lzw, Filter::Flate, Filter::RunLength];

fuzz_target!(|data: &[u8]| {
    let [a, b, rest @ ..] = data else { return };
    let mut parms = Dictionary::new();
    let predictor = [1, 2, 10, 11, 12, 13, 14, 15][(b & 7) as usize];
    parms.insert(Name::new("Predictor"), Object::Integer(predictor));
    parms.insert(Name::new("Colors"), Object::Integer(1 + ((b >> 3) & 3) as i64));
    parms.insert(Name::new("BitsPerComponent"), Object::Integer([1, 2, 4, 8, 16, 8, 8, 8][((b >> 5) & 7) as usize]));
    parms.insert(Name::new("Columns"), Object::Integer(1 + (*a as i64 >> 4)));
    let mut steps = vec![FilterStep { filter: GENERAL[(a % 5) as usize], parms: Some(parms.clone()) }];
    if a & 8 != 0 {
        steps.insert(0, FilterStep { filter: GENERAL[((a >> 1) % 5) as usize], parms: None });
    }
    let _ = decode_partial(rest, &steps);
    let _ = pdf_core::images::jpeg_header(rest);
});
