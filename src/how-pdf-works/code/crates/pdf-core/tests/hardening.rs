//! Chapter 24: hardening tests that run on stable Rust, on every platform.
//!
//! The fuzzers in `fuzz/` need nightly and a sanitizer runtime. These tests
//! need neither: they replay every input the fuzzers found, check the
//! round-trip oracle on every object of every test file, and push
//! deterministic mutants of the test files through `exercise::everything`.

use pdf_core::exercise::{self, Budget};
use pdf_core::{Document, MemSource, ObjRef, Object};
use std::path::PathBuf;

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn small() -> Budget {
    Budget { max_pages: 4, max_objects: 500, decode_images: true }
}

/// Every crash the fuzzers or the corpus sweep found, replayed through the
/// code that crashed. The file name says which code that was.
#[test]
fn fuzz_regressions_do_not_panic() {
    let dir = fixtures().join("fuzz");
    let mut n = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let data = std::fs::read(&path).unwrap();
        match name.split('-').next().unwrap() {
            "cms" => {
                if let Ok(sd) = pdf_core::cms::parse_signed_data(&data) {
                    for s in &sd.signers {
                        let _ = sd.chain(s);
                    }
                }
                let _ = pdf_core::cms::parse_certificate(&data);
            }
            "objects" => {
                exercise::roundtrip(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
            }
            "document" => {
                let _ = exercise::bytes(&data, &small());
            }
            "content" => {
                let doc = Document::open(fixtures().join("text-fonts.pdf")).unwrap();
                let mut it = pdf_core::interp::Interpreter::new(&doc, pdf_core::extract::TextDevice::default());
                it.run(&data, &pdf_core::Dictionary::new());
            }
            "filters" => {
                let _ = pdf_core::filters::inflate(&data);
                let _ = pdf_core::filters::lzw(&data, true);
            }
            other => panic!("{name}: unknown target {other}"),
        }
        n += 1;
    }
    assert!(n >= 2, "only {n} regression inputs");
}

/// Write every object of every unencrypted test file with `Display` and
/// read it back: the value must survive.
#[test]
fn every_object_round_trips() {
    let mut checked = 0;
    for entry in std::fs::read_dir(fixtures()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "pdf") {
            continue;
        }
        let Ok(doc) = Document::open(&path) else { continue };
        for &num in doc.xref.entries.keys() {
            let Ok(o) = doc.get(ObjRef::new(num, 0)) else { continue };
            let o = match o {
                Object::Stream(s) => Object::Dictionary(s.dict),
                other => other,
            };
            let text = o.to_string();
            let n = exercise::roundtrip(text.as_bytes()).unwrap_or_else(|e| panic!("{}: object {num}: {e}", path.display()));
            checked += n;
        }
    }
    assert!(checked > 600, "only {checked} objects checked");
}

/// A small deterministic pseudo-random generator (xorshift64*), so the
/// mutants are the same on every machine and every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next() % n as u64) as usize }
    }
}

const TOKENS: &[&[u8]] = &[b"<<", b">>", b"[", b"]", b"(", b")", b"0 0 R", b"obj", b"endobj", b"stream\n", b"endstream", b"-1", b"99999999999", b"/Length 1 0 R", b"/Kids [1 0 R]", b"/Parent 3 0 R"];

/// One mutation of six kinds, the same kinds libFuzzer's mutators make.
fn mutate(data: &[u8], rng: &mut Rng) -> Vec<u8> {
    let mut d = data.to_vec();
    if d.is_empty() {
        return d;
    }
    match rng.below(6) {
        0 => {
            // Flip a few bits.
            for _ in 0..1 + rng.below(8) {
                let i = rng.below(d.len());
                d[i] ^= 1 << rng.below(8);
            }
        }
        1 => {
            // Overwrite a byte with a delimiter or digit.
            let i = rng.below(d.len());
            d[i] = b"<>[]()/%0 9-.\n"[rng.below(14)];
        }
        2 => d.truncate(rng.below(d.len())),
        3 => {
            // Delete a run.
            let i = rng.below(d.len());
            let n = rng.below(64).min(d.len() - i);
            d.drain(i..i + n);
        }
        4 => {
            // Copy a run somewhere else.
            let i = rng.below(d.len());
            let n = rng.below(256).min(d.len() - i);
            let run = d[i..i + n].to_vec();
            let at = rng.below(d.len());
            d.splice(at..at, run);
        }
        _ => {
            // Insert a PDF token.
            let at = rng.below(d.len());
            d.splice(at..at, TOKENS[rng.below(TOKENS.len())].iter().copied());
        }
    }
    d
}

#[test]
fn mutants_of_every_test_file_never_panic() {
    let mut rng = Rng(0x005E_ED0F_2026);
    let mut opened = 0;
    let mut runs = 0;
    for entry in std::fs::read_dir(fixtures()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "pdf") {
            continue;
        }
        let data = std::fs::read(&path).unwrap();
        for _ in 0..25 {
            let m = mutate(&data, &mut rng);
            runs += 1;
            if exercise::bytes(&m, &small()).is_some() {
                opened += 1;
            }
        }
    }
    // Most mutants still open, through repair if need be.
    assert!(opened * 2 > runs, "{opened} of {runs} mutants opened");
}

/// The cycle the corpus sweep found (poppler bug 91414, in pdf.js's test
/// files): object 6's /Length is 7 0 R and 7's is 6 0 R.
#[test]
fn length_cycles_do_not_recurse() {
    let mut f = b"%PDF-1.5\n".to_vec();
    let mut offsets = Vec::new();
    let objects: [&[u8]; 3] = [
        b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n",
        b"2 0 obj\n<< /Length 3 0 R >>\nstream\nab\nendstream\nendobj\n",
        b"3 0 obj\n<< /Length 2 0 R >>\nstream\ncd\nendstream\nendobj\n",
    ];
    for o in objects {
        offsets.push(f.len());
        f.extend_from_slice(o);
    }
    let xref = f.len();
    f.extend_from_slice(b"xref\n0 4\n0000000000 65535 f \n");
    for o in offsets {
        f.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    f.extend_from_slice(format!("trailer\n<< /Size 4 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").as_bytes());
    let doc = Document::from_source(Box::new(MemSource::new(f))).unwrap();
    let Object::Stream(s) = doc.get(ObjRef::new(2, 0)).unwrap() else { panic!() };
    assert_eq!(s.data, b"ab");
    assert_eq!(s.length_source, pdf_core::LengthSource::Searched);
}

/// Differential testing against qpdf and Poppler (pdf.js's issue22011.pdf):
/// one page object that does not parse must not cost the file its other
/// pages. It becomes a blank page, so the pages after it keep their numbers.
#[test]
fn an_unreadable_page_keeps_its_place() {
    let mut f = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    let objects: [&[u8]; 5] = [
        b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n",
        b"2 0 obj\n<< /Type /Pages /Kids [3 0 R 4 0 R 5 0 R] /Count 3 /MediaBox [0 0 200 200] >>\nendobj\n",
        b"3 0 obj\n<< /Type /Page /Parent 2 0 R >>\nendobj\n",
        b"4 0 obj\n<< /Type /Page /Parent 2 0 R ) >>\nendobj\n",
        b"5 0 obj\n<< /Type /Page /Parent 2 0 R /Rotate 90 >>\nendobj\n",
    ];
    for o in objects {
        offsets.push(f.len());
        f.extend_from_slice(o);
    }
    let xref = f.len();
    f.extend_from_slice(b"xref\n0 6\n0000000000 65535 f \n");
    for o in offsets {
        f.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    f.extend_from_slice(format!("trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").as_bytes());
    let doc = Document::from_source(Box::new(MemSource::new(f))).unwrap();
    let (pages, report) = pdf_core::pages::pages(&doc).unwrap();
    assert_eq!(pages.len(), 3);
    assert_eq!(pages[1].id, ObjRef::new(4, 0));
    assert_eq!(pages[1].media_box.width(), 200.0, "inherited attributes still apply");
    assert_eq!(pages[2].rotate, 90);
    assert!(report.warnings.iter().any(|w| w.contains("kept as a blank page")));
}
