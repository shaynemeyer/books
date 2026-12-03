//! Part IX-B integration tests (Chapters 30 to 33): TrueType subsetting and
//! Unicode embedding, annotation & AcroForm editing, `/AP /N` appearance stream
//! generation, two-pass CMS digital signing (RSA-2048 & ECDSA P-256), and true
//! content-stream redaction.

use pdf_core::actions::ActionReport;
use pdf_core::annot_write::{
    add_freetext, add_ink, add_link_goto, add_link_uri, add_text_markup, add_text_note,
    remove_annotation, update_annotation_contents,
};
use pdf_core::appearance::{regenerate_all_appearances, DefaultAppearance};
use pdf_core::font_write::{build_unicode_font_sample, FontWriteError, TrueTypeFont};
use pdf_core::form_write::{
    set_checkbox, set_choice, set_radio, set_text_field, FillOptions, FormEditError,
};
use pdf_core::forms::Value;
use pdf_core::redact::{redact_to_bytes, RedactOptions, Redaction};
use pdf_core::sign::{decode_pem_chain, sign_document, SignAlgorithm, SignOptions, Signer};
use pdf_core::text::Rect;
use pdf_core::writer::{
    add_page, add_standard_font, ContentBuilder, IncrementalOptions, WriteOptions,
};
use pdf_core::{Dictionary, Document, MemSource, Name, Object, PdfString};
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

fn page_text(doc: &Document, page: &pdf_core::pages::Page) -> String {
    let mut it = pdf_core::interp::Interpreter::new(doc, pdf_core::extract::TextDevice::default());
    let _ = it.run_page(page);
    pdf_core::extract::lines(&it.device.chars).join("\n")
}

// ============================================================ Chapter 30

#[test]
fn truetype_subsetting_and_unicode_extraction() {
    let ttf = std::fs::read(fixture("DejaVuSans.ttf")).unwrap();
    let lines = [
        "Chapter 30: TrueType Subsetting",
        "Composite glyphs: café, naïve, résumé, Zürich, São Paulo",
        "Greek & symbols: α + β = γ, π ≈ 3.14159, €42.00 → ∞",
    ];
    let (doc, emb) = build_unicode_font_sample(&ttf, Some(&lines)).unwrap();
    assert_eq!(emb.full_font_bytes, ttf.len());
    assert!(emb.subset_glyphs < 100);
    assert!(emb.compressed_font_bytes < 15_000, "got {} B", emb.compressed_font_bytes);

    for use_objstm in [false, true] {
        let bytes = doc
            .to_bytes(&WriteOptions {
                use_xref_stream: use_objstm,
                use_object_streams: use_objstm,
                ..Default::default()
            })
            .unwrap();
        let reopened = Document::from_source(Box::new(MemSource::new(bytes))).unwrap();
        assert!(reopened.repaired.is_none());
        let (pages, rep) = pdf_core::pages::pages(&reopened).unwrap();
        assert!(rep.warnings.is_empty());
        let txt = page_text(&reopened, &pages[0]);
        for expected in ["TrueType Subsetting", "café", "Zürich", "São Paulo", "π ≈ 3.14159", "€42.00"] {
            assert!(txt.contains(expected), "missing {expected:?} in:\n{txt}");
        }
    }

    // Format guards.
    assert!(matches!(TrueTypeFont::parse(b"OTTO000000000000"), Err(FontWriteError::UnsupportedFormat(_))));
    assert!(matches!(TrueTypeFont::parse(b"ttcf000000000000"), Err(FontWriteError::UnsupportedFormat(_))));
    assert!(matches!(TrueTypeFont::parse(b"short"), Err(FontWriteError::InvalidFont(_))));
}

// ============================================================ Chapters 31 & 32

#[test]
fn editing_annotations_and_incremental_save() {
    let mut doc = Document::open(fixture("doc-features.pdf")).unwrap();
    let note_ref = add_text_note(
        &mut doc,
        0,
        Rect { x0: 420.0, y0: 460.0, x1: 444.0, y1: 484.0 },
        "Shayne",
        "Check this heading",
        [1.0, 0.88, 0.25],
        true,
        Some("D:20261203120000Z"),
    )
    .unwrap();
    let hl_ref = add_text_markup(
        &mut doc,
        0,
        "Highlight",
        &[Rect { x0: 72.0, y0: 420.0, x1: 240.0, y1: 438.0 }],
        "Shayne",
        "Important clause",
        [1.0, 0.94, 0.35],
    )
    .unwrap();
    let ft_ref = add_freetext(
        &mut doc,
        0,
        Rect { x0: 280.0, y0: 360.0, x1: 480.0, y1: 396.0 },
        "Initial callout",
        "/Helv 11 Tf 0.70 0.15 0.12 rg",
        [0.70, 0.15, 0.12],
    )
    .unwrap();
    let _link1 = add_link_uri(&mut doc, 0, Rect { x0: 72.0, y0: 320.0, x1: 220.0, y1: 336.0 }, "https://pdfa.org/").unwrap();
    let _link2 = add_link_goto(&mut doc, 0, Rect { x0: 72.0, y0: 295.0, x1: 220.0, y1: 311.0 }, 1).unwrap();
    let _ink = add_ink(
        &mut doc,
        0,
        &[vec![(72.0, 240.0), (110.0, 270.0), (150.0, 245.0)]],
        "Shayne",
        "Sketch",
        [0.12, 0.35, 0.78],
    )
    .unwrap();

    // Update freetext and confirm its appearance refreshes.
    update_annotation_contents(&mut doc, ft_ref, "Revised callout").unwrap();

    let inc = doc.save_incremental_bytes(&IncrementalOptions::default()).unwrap();
    let mut reopened = Document::from_source(Box::new(MemSource::new(inc))).unwrap();
    assert!(reopened.repaired.is_none());
    let (pages, _) = pdf_core::pages::pages(&reopened).unwrap();
    let mut arep = ActionReport::default();
    let annots = pdf_core::annots::annotations(&reopened, &pages[0], &mut arep).unwrap();

    // Note + Popup + Highlight + FreeText + 2 Links + Ink = 7 added annotations.
    let ft = annots.iter().find(|a| a.id == Some(ft_ref)).expect("freetext present");
    assert_eq!(ft.contents.as_deref(), Some("Revised callout"));
    assert!(ft.appearance.is_some(), "FreeText must have /AP /N");
    let hl = annots.iter().find(|a| a.id == Some(hl_ref)).expect("highlight present");
    assert_eq!(hl.quad_points.len(), 8);
    assert!(hl.appearance.is_some(), "Highlight must have /AP /N");

    // Removing the note must also drop its linked Popup.
    let before_count = annots.len();
    remove_annotation(&mut reopened, 0, note_ref).unwrap();
    let (pages2, _) = pdf_core::pages::pages(&reopened).unwrap();
    let after = pdf_core::annots::annotations(&reopened, &pages2[0], &mut ActionReport::default()).unwrap();
    assert_eq!(after.len(), before_count - 2);
}

#[test]
fn filling_acroform_and_generating_appearances() {
    let mut doc = Document::open(fixture("form.pdf")).unwrap();
    let opts = FillOptions::default();

    set_text_field(&mut doc, "name.first", "Grace", &opts).unwrap();
    set_text_field(&mut doc, "name.last", "Hopper", &opts).unwrap();
    set_text_field(&mut doc, "email", "grace@navy.mil", &opts).unwrap();
    set_text_field(&mut doc, "comments", "Updated multiline comment\nSecond line with wrapping", &opts).unwrap();
    set_checkbox(&mut doc, "agree", false, &opts).unwrap();
    set_radio(&mut doc, "colour", "red", &opts).unwrap();
    set_choice(&mut doc, "country", &["US"], &opts).unwrap();
    set_choice(&mut doc, "toppings", &["Cheese", "Olives"], &opts).unwrap();

    // Guard checks: ReadOnly field `total` and /MaxLen 40 on `email`.
    assert!(matches!(set_text_field(&mut doc, "total", "99", &opts), Err(FormEditError::ReadOnly(_))));
    assert!(matches!(
        set_text_field(&mut doc, "email", &"a".repeat(45), &opts),
        Err(FormEditError::TooLong { max_len: 40, actual: 45, .. })
    ));
    assert!(matches!(
        set_radio(&mut doc, "colour", "purple", &opts),
        Err(FormEditError::InvalidOption { .. })
    ));

    // Also run full regeneration to ensure every remaining widget gets /AP /N.
    let count = regenerate_all_appearances(&mut doc).unwrap();
    assert!(count >= 8);

    let inc = doc.save_incremental_bytes(&IncrementalOptions::default()).unwrap();
    let reopened = Document::from_source(Box::new(MemSource::new(inc))).unwrap();
    assert!(reopened.repaired.is_none());
    let form = pdf_core::forms::form(&reopened).unwrap().unwrap();
    assert!(!form.need_appearances, "PDF 2.0 writer must not rely on /NeedAppearances");

    let by_name = |n: &str| form.fields.iter().find(|f| f.name == n).unwrap();
    assert_eq!(by_name("name.first").value, Value::Text("Grace".into()));
    assert_eq!(by_name("name.last").value, Value::Text("Hopper".into()));
    assert_eq!(by_name("agree").value, Value::Name("Off".into()));
    assert_eq!(by_name("colour").value, Value::Name("red".into()));
    assert_eq!(by_name("country").value, Value::Text("US".into()));
    assert_eq!(by_name("toppings").value, Value::List(vec!["Cheese".into(), "Olives".into()]));

    // Confirm radio sibling widgets have exact /AS states.
    let colour = by_name("colour");
    let active: Vec<_> = colour.widgets.iter().filter(|w| w.state.as_deref() == Some("red")).collect();
    let off: Vec<_> = colour.widgets.iter().filter(|w| w.state.as_deref() == Some("Off")).collect();
    assert_eq!(active.len(), 1);
    assert_eq!(off.len(), 2);

    // Confirm generated /AP /N stream on `name.first` actually contains `/Tx BMC` and `Grace`.
    let wid = by_name("name.first").widgets[0].id.unwrap();
    let Object::Dictionary(wd) = reopened.get(wid).unwrap() else { panic!() };
    let ap = reopened.resolve(wd.get("AP").unwrap()).unwrap();
    let n_stream = reopened.resolve(ap.as_dict().unwrap().get("N").unwrap()).unwrap();
    let Object::Stream(s) = n_stream else { panic!() };
    let decoded = String::from_utf8_lossy(&pdf_core::filters::decode_stream(&s).unwrap()).into_owned();
    assert!(decoded.contains("/Tx BMC"), "got: {decoded}");
    assert!(decoded.contains("(Grace)"), "got: {decoded}");
}

// ============================================================ Chapter 33: Signing

struct TestOpensslSigner {
    alg: SignAlgorithm,
    chain: Vec<Vec<u8>>,
    key_path: PathBuf,
}

fn openssl_bin() -> &'static str {
    #[cfg(windows)]
    {
        if std::path::Path::new(r"C:\Program Files\Git\usr\bin\openssl.exe").exists() {
            return r"C:\Program Files\Git\usr\bin\openssl.exe";
        }
    }
    "openssl"
}

impl Signer for TestOpensslSigner {
    fn algorithm(&self) -> SignAlgorithm {
        self.alg
    }
    fn certificate_chain(&self) -> &[Vec<u8>] {
        &self.chain
    }
    fn sign(&self, message: &[u8]) -> Result<Vec<u8>, String> {
        use std::io::Write;
        let mut child = Command::new(openssl_bin())
            .args(["dgst", "-sha256", "-sign", self.key_path.to_str().unwrap()])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        child.stdin.take().unwrap().write_all(message).map_err(|e| e.to_string())?;
        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).into_owned());
        }
        Ok(out.stdout)
    }
}

fn make_temp_cert(alg: SignAlgorithm, cn: &str, dir: &std::path::Path) -> TestOpensslSigner {
    let key_path = dir.join(format!("{cn}.key"));
    let cert_path = dir.join(format!("{cn}.pem"));
    let mut cmd = Command::new(openssl_bin());
    match alg {
        SignAlgorithm::RsaSha256 => {
            cmd.args([
                "req", "-x509", "-newkey", "rsa:2048", "-nodes",
                "-keyout", key_path.to_str().unwrap(),
                "-out", cert_path.to_str().unwrap(),
                "-days", "1", "-subj", &format!("/CN={cn}"),
            ]);
        }
        SignAlgorithm::EcdsaP256Sha256 => {
            cmd.args([
                "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1", "-nodes",
                "-keyout", key_path.to_str().unwrap(),
                "-out", cert_path.to_str().unwrap(),
                "-days", "1", "-subj", &format!("/CN={cn}"),
            ]);
        }
    }
    let st = cmd.stdout(Stdio::null()).stderr(Stdio::null()).status().expect("openssl installed");
    assert!(st.success(), "openssl req failed");
    let pem = std::fs::read_to_string(&cert_path).unwrap();
    let chain = decode_pem_chain(&pem).unwrap();
    TestOpensslSigner { alg, chain, key_path }
}

#[test]
fn signing_rsa_ecdsa_certify_countersign_and_tamper_detection() {
    let dir = std::env::temp_dir().join(format!("pdf-core-sign-test-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let rsa_signer = make_temp_cert(SignAlgorithm::RsaSha256, "Quire-RSA-Test", &dir);
    let ec_signer = make_temp_cert(SignAlgorithm::EcdsaP256Sha256, "Quire-EC-Test", &dir);

    // 1. Visible DocMDP certification signature with RSA-2048.
    let mut doc = Document::open(fixture("simple-2.0.pdf")).unwrap();
    let opts1 = SignOptions {
        field_name: "CertSig".into(),
        reason: Some("Approved for release".into()),
        location: Some("Seattle, WA".into()),
        visible: Some((0, Rect { x0: 72.0, y0: 520.0, x1: 300.0, y1: 575.0 })),
        certify_docmdp: Some(2),
        ..Default::default()
    };
    let (signed1, rep1) = sign_document(&mut doc, &rsa_signer, &opts1).unwrap();
    assert_eq!(rep1.signer_cn, "Quire-RSA-Test");

    let mut reopened1 = Document::from_source(Box::new(MemSource::new(signed1.clone()))).unwrap();
    assert!(reopened1.repaired.is_none());
    let sigs1 = pdf_core::sigs::signatures(&reopened1).unwrap();
    assert_eq!(sigs1.len(), 1);
    assert!(sigs1[0].intact(), "RSA signature failed: {:?}", sigs1[0].checks);
    assert_eq!(sigs1[0].docmdp, Some(2));
    assert_eq!(sigs1[0].signer.as_deref(), Some("Quire-RSA-Test"));

    // 2. Counter-sign with ECDSA P-256 in a second incremental update.
    let opts2 = SignOptions {
        field_name: "CounterSig".into(),
        reason: Some("Witnessed".into()),
        ..Default::default()
    };
    let (signed2, rep2) = sign_document(&mut reopened1, &ec_signer, &opts2).unwrap();
    assert_eq!(rep2.signer_cn, "Quire-EC-Test");
    let reopened2 = Document::from_source(Box::new(MemSource::new(signed2.clone()))).unwrap();
    assert!(reopened2.repaired.is_none());
    let sigs2 = pdf_core::sigs::signatures(&reopened2).unwrap();
    assert_eq!(sigs2.len(), 2);
    assert!(sigs2[0].intact(), "first RSA sig must stay intact after countersign: {:?}", sigs2[0].checks);
    assert!(sigs2[1].intact(), "second ECDSA sig failed: {:?}", sigs2[1].checks);

    // 3. Flip one byte inside the signed range -> must detect tampering.
    let mut tampered = signed1;
    tampered[20] ^= 0x01;
    let tdoc = Document::from_source(Box::new(MemSource::new(tampered))).unwrap();
    let tsigs = pdf_core::sigs::signatures(&tdoc).unwrap();
    assert!(!tsigs[0].intact(), "tampered byte must break digest check");

    let _ = std::fs::remove_dir_all(&dir);
}

// ============================================================ Chapter 33: Redaction

#[test]
fn true_redaction_excises_secret_bytes_and_history() {
    // Build a PDF with public + secret text on the same line, plus metadata and an incremental revision.
    let mut doc = Document::new("2.0");
    let font = add_standard_font(&mut doc, "Helvetica");
    let mut fonts = Dictionary::new();
    fonts.insert(Name::new("F1"), Object::Reference(font));
    let mut res = Dictionary::new();
    res.insert(Name::new("Font"), Object::Dictionary(fonts));

    let mut cb = ContentBuilder::new();
    cb.text("F1", 12.0, 72.0, 720.0, "Public line: stays completely intact.")
        .text("F1", 12.0, 72.0, 690.0, "Account: SECRET-998877 (confirmed)");
    add_page(&mut doc, pdf_core::pages::DEFAULT_MEDIA_BOX, res, cb.finish()).unwrap();

    let mut info = Dictionary::new();
    info.insert(Name::new("Author"), Object::String(PdfString::literal(b"SECRET-AUTHOR")));
    let info_ref = doc.add(Object::Dictionary(info));
    doc.trailer_mut().insert(Name::new("Info"), Object::Reference(info_ref));

    // Write initial PDF, then save an incremental update so the file has 2 sections.
    let base_bytes = doc.to_bytes(&WriteOptions::default()).unwrap();
    let mut multi = Document::from_source(Box::new(MemSource::new(base_bytes))).unwrap();
    add_text_note(
        &mut multi,
        0,
        Rect { x0: 120.0, y0: 682.0, x1: 240.0, y1: 705.0 },
        "Reviewer",
        "SECRET-NOTE-LEAK",
        [1.0, 0.9, 0.2],
        false,
        None,
    )
    .unwrap();
    let inc_bytes = multi.save_incremental_bytes(&IncrementalOptions::default()).unwrap();
    let mut to_redact = Document::from_source(Box::new(MemSource::new(inc_bytes))).unwrap();
    assert_eq!(to_redact.xref.sections.len(), 2);

    // Redact the "SECRET-998877" span on line y=690 (exact x ≈ 120..211 in 12pt Helvetica).
    let mut red = Redaction::black(0, Rect { x0: 120.0, y0: 682.0, x1: 211.0, y1: 704.0 });
    red.label = Some("REDACTED".into());
    let (redacted_bytes, report) = redact_to_bytes(&mut to_redact, &[red], &RedactOptions::default()).unwrap();
    assert!(report.glyphs_removed >= 10, "expected secret glyphs removed: {report:?}");
    assert_eq!(report.annots_removed, 1);

    let reopened = Document::from_source(Box::new(MemSource::new(redacted_bytes.clone()))).unwrap();
    assert!(reopened.repaired.is_none());
    assert_eq!(reopened.xref.sections.len(), 1, "redaction must wipe incremental history");
    let (pages, _) = pdf_core::pages::pages(&reopened).unwrap();
    let extracted = page_text(&reopened, &pages[0]);
    assert!(extracted.contains("Public line: stays completely intact."), "got: {extracted}");
    assert!(extracted.contains("Account:"), "surviving prefix lost: {extracted}");
    assert!(extracted.contains("(confirmed)"), "surviving suffix lost: {extracted}");
    assert!(extracted.contains("REDACTED"), "got: {extracted}");
    assert!(!extracted.contains("SECRET"), "secret leaked into text: {extracted}");
    assert!(!extracted.contains("998877"), "secret leaked into text: {extracted}");

    // Deep scan: verify zero occurrences of any secret in raw file OR any decoded stream!
    assert!(!redacted_bytes.windows(6).any(|w| w == b"SECRET"));
    assert!(!redacted_bytes.windows(6).any(|w| w == b"998877"));
    for id in reopened.live_object_ids() {
        let obj = reopened.get(id).unwrap();
        let s = obj.to_string();
        assert!(!s.contains("SECRET"), "secret found in object {id}: {s}");
        if let Object::Stream(st) = obj {
            if let Ok(dec) = pdf_core::filters::decode_stream(&st) {
                assert!(!dec.windows(6).any(|w| w == b"SECRET"), "secret in decoded stream {id}");
                assert!(!dec.windows(6).any(|w| w == b"998877"), "secret in decoded stream {id}");
            }
        }
    }
}

#[test]
fn damaged_part9b_inputs_never_panic() {
    for bad in [&b""[..], b"\x00\x01\x00\x00\xff\xff", b"\x00\x01\x00\x00\x00\x01head\x00\x00\x00\x00\x00\x00\x00\x00\xff\xff\xff\xff"] {
        let _ = TrueTypeFont::parse(bad);
    }
    let _ = DefaultAppearance::parse("((( broken \u{FFFD} Tf rg k");
    let _ = decode_pem_chain("not a pem block at all");
}
