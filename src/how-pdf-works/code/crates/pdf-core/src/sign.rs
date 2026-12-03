//! Chapter 33 (signing): pure-Rust DER encoder, RFC 5652 CMS `SignedData`
//! assembler, and two-pass incremental PDF signing behind a pluggable `Signer`
//! trait (zero new crypto dependencies, MSRV 1.85).
//!
//! `pdf-core` never holds or computes with raw private keys directly: a host
//! application such as Quire implements `Signer` against macOS Security.framework,
//! Windows CNG, PKCS#11 smartcards or an HSM, while `pdfx` and tests supply an
//! OpenSSL CLI wrapper.

use crate::appearance::generate_signature_ap;
use crate::cms::{parse_certificate, ID_CONTENT_TYPE, ID_DATA, ID_MESSAGE_DIGEST, ID_SIGNED_DATA, ID_SIGNING_TIME};
use crate::document::{DocError, Document};
use crate::object::{Dictionary, Name, Object, PdfString};
use crate::pages;
use crate::pubkey::Hash;
use crate::text::Rect;
use crate::writer::{IncrementalOptions, WriteError};
use std::fmt;

/// Default reserved hex-string byte capacity for `/Contents` (8 KiB raw DER = 16,384 hex chars).
pub const DEFAULT_CONTENTS_BYTES: usize = 8192;

/// Fixed-width placeholder written for `/ByteRange` during pass 1 so pass 2 can
/// overwrite it in place without shifting any subsequent byte offset.
const BYTE_RANGE_PLACEHOLDER_LEN: usize = 47;

#[derive(Debug)]
pub enum SignError {
    Doc(DocError),
    Write(WriteError),
    Der(String),
    Signer(String),
    ContentsTooSmall { needed: usize, reserved: usize },
    Invalid(String),
}

impl fmt::Display for SignError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SignError::Doc(e) => write!(f, "{e}"),
            SignError::Write(e) => write!(f, "{e}"),
            SignError::Der(s) => write!(f, "DER/CMS error: {s}"),
            SignError::Signer(s) => write!(f, "signer failed: {s}"),
            SignError::ContentsTooSmall { needed, reserved } => {
                write!(f, "CMS SignedData ({needed} bytes) exceeds reserved /Contents ({reserved} bytes)")
            }
            SignError::Invalid(s) => write!(f, "invalid signing request: {s}"),
        }
    }
}

impl std::error::Error for SignError {}

impl From<DocError> for SignError {
    fn from(e: DocError) -> Self {
        SignError::Doc(e)
    }
}

impl From<WriteError> for SignError {
    fn from(e: WriteError) -> Self {
        SignError::Write(e)
    }
}

/// Signature algorithm supported by the CMS `SignedData` builder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignAlgorithm {
    /// RSASSA-PKCS1-v1_5 with SHA-256 (`1.2.840.113549.1.1.11`).
    RsaSha256,
    /// ECDSA over P-256 with SHA-256 (`1.2.840.10045.4.3.2`, DER `SEQUENCE { r, s }`).
    EcdsaP256Sha256,
}

impl SignAlgorithm {
    pub fn digest_hash(self) -> Hash {
        Hash::Sha256
    }

    pub fn digest_oid(self) -> &'static str {
        "2.16.840.1.101.3.4.2.1" // id-sha256
    }

    pub fn sig_alg_oid(self) -> &'static str {
        match self {
            SignAlgorithm::RsaSha256 => "1.2.840.113549.1.1.11",
            SignAlgorithm::EcdsaP256Sha256 => "1.2.840.10045.4.3.2",
        }
    }

    fn sig_alg_has_null_param(self) -> bool {
        matches!(self, SignAlgorithm::RsaSha256)
    }
}

/// Pluggable cryptographic signing callback implemented by the host application
/// (OS keychain, hardware token, HSM, or test OpenSSL wrapper).
pub trait Signer {
    /// Algorithm used to sign the DER-encoded `SignedAttributes` message.
    fn algorithm(&self) -> SignAlgorithm;
    /// DER-encoded X.509 certificate chain: `[signer_cert, intermediate..., root?]`.
    fn certificate_chain(&self) -> &[Vec<u8>];
    /// Sign `message` (the DER `SET OF Attribute` bytes of `SignedAttributes`)
    /// using the hash + key algorithm returned by `algorithm()`.
    fn sign(&self, message: &[u8]) -> Result<Vec<u8>, String>;
}

/// Options for signing a PDF document incrementally.
#[derive(Debug, Clone)]
pub struct SignOptions {
    /// Signature field name (`/T`, default `"Signature1"`).
    pub field_name: String,
    /// Optional reason (`/Reason`) and location (`/Location`).
    pub reason: Option<String>,
    pub location: Option<String>,
    /// Signing timestamp in UTC: `(year, month, day, hour, minute, second)`.
    pub utc_time: (u16, u8, u8, u8, u8, u8),
    /// Optional `(page_index, rect)` for a visible signature widget. `None`
    /// places an invisible `[0 0 0 0]` widget on page 0.
    pub visible: Option<(usize, Rect)>,
    /// Optional DocMDP certification permission (`1` = no changes, `2` = form
    /// fill & sign, `3` = annotations, form fill & sign). `None` = approval signature.
    pub certify_docmdp: Option<i64>,
    /// Reserved raw byte capacity inside `/Contents` (default 8,192 bytes).
    pub reserve_bytes: usize,
}

impl Default for SignOptions {
    fn default() -> Self {
        Self {
            field_name: "Signature1".into(),
            reason: None,
            location: None,
            utc_time: (2026, 12, 3, 12, 0, 0),
            visible: None,
            certify_docmdp: None,
            reserve_bytes: DEFAULT_CONTENTS_BYTES,
        }
    }
}

/// Summary returned after signing a PDF.
#[derive(Debug, Clone)]
pub struct SignReport {
    pub byte_range: [u64; 4],
    pub cms_bytes: usize,
    pub total_bytes: usize,
    pub signer_cn: String,
}

// -------------------------------------------------- minimal DER encoder

fn der_tlv(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + 4 + content.len());
    out.push(tag);
    let len = content.len();
    if len < 0x80 {
        out.push(len as u8);
    } else if len <= 0xFF {
        out.push(0x81);
        out.push(len as u8);
    } else if len <= 0xFFFF {
        out.push(0x82);
        out.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        out.push(0x83);
        out.push(((len >> 16) & 0xFF) as u8);
        out.push(((len >> 8) & 0xFF) as u8);
        out.push((len & 0xFF) as u8);
    }
    out.extend_from_slice(content);
    out
}

fn der_seq(parts: &[&[u8]]) -> Vec<u8> {
    let body: Vec<u8> = parts.iter().flat_map(|p| p.iter().copied()).collect();
    der_tlv(0x30, &body)
}

fn der_set(mut items: Vec<Vec<u8>>) -> Vec<u8> {
    // DER SET OF requires elements sorted lexicographically by encoded bytes.
    items.sort();
    let body: Vec<u8> = items.into_iter().flatten().collect();
    der_tlv(0x31, &body)
}

fn der_integer_u8(v: u8) -> Vec<u8> {
    der_tlv(0x02, &[v])
}

fn der_integer_unsigned(bytes: &[u8]) -> Vec<u8> {
    let trimmed = match bytes.iter().position(|&b| b != 0) {
        Some(i) => &bytes[i..],
        None => &[0],
    };
    if trimmed[0] & 0x80 != 0 {
        let mut padded = Vec::with_capacity(trimmed.len() + 1);
        padded.push(0x00);
        padded.extend_from_slice(trimmed);
        der_tlv(0x02, &padded)
    } else {
        der_tlv(0x02, trimmed)
    }
}

fn der_octet_string(bytes: &[u8]) -> Vec<u8> {
    der_tlv(0x04, bytes)
}

fn der_null() -> Vec<u8> {
    vec![0x05, 0x00]
}

fn der_oid(oid: &str) -> Result<Vec<u8>, SignError> {
    let arcs: Vec<u64> = oid
        .split('.')
        .map(|s| s.parse::<u64>().map_err(|_| SignError::Der(format!("bad OID {oid}"))))
        .collect::<Result<_, _>>()?;
    if arcs.len() < 2 {
        return Err(SignError::Der(format!("OID too short: {oid}")));
    }
    let mut body = vec![(arcs[0] * 40 + arcs[1]) as u8];
    for &arc in &arcs[2..] {
        if arc == 0 {
            body.push(0);
            continue;
        }
        let mut chunks = Vec::new();
        let mut v = arc;
        while v > 0 {
            chunks.push((v & 0x7F) as u8);
            v >>= 7;
        }
        chunks.reverse();
        for (i, &c) in chunks.iter().enumerate() {
            let bit = if i + 1 < chunks.len() { 0x80 } else { 0 };
            body.push(c | bit);
        }
    }
    Ok(der_tlv(0x06, &body))
}

fn der_utc_time(t: (u16, u8, u8, u8, u8, u8)) -> Vec<u8> {
    let s = format!("{:02}{:02}{:02}{:02}{:02}{:02}Z", t.0 % 100, t.1, t.2, t.3, t.4, t.5);
    der_tlv(0x17, s.as_bytes())
}

fn der_alg_id(oid: &str, with_null: bool) -> Result<Vec<u8>, SignError> {
    let o = der_oid(oid)?;
    if with_null {
        let n = der_null();
        Ok(der_seq(&[&o, &n]))
    } else {
        Ok(der_seq(&[&o]))
    }
}

/// Assemble a detached RFC 5652 CMS `ContentInfo(SignedData)` DER envelope for
/// `content_digest` (the SHA-256 hash of the PDF byte ranges).
pub fn build_cms_signed_data(
    signer: &dyn Signer,
    content_digest: &[u8],
    utc_time: (u16, u8, u8, u8, u8, u8),
) -> Result<(Vec<u8>, String), SignError> {
    let chain = signer.certificate_chain();
    if chain.is_empty() {
        return Err(SignError::Invalid("signer supplied an empty certificate chain".into()));
    }
    let leaf = parse_certificate(&chain[0]).map_err(|e| SignError::Der(e.to_string()))?;
    let alg = signer.algorithm();

    let digest_alg = der_alg_id(alg.digest_oid(), true)?;
    let sig_alg = der_alg_id(alg.sig_alg_oid(), alg.sig_alg_has_null_param())?;

    // Build SignedAttributes (RFC 5652 §5.3–5.4): contentType, signingTime, messageDigest.
    let attr_ct = {
        let oid = der_oid(ID_CONTENT_TYPE)?;
        let val = der_set(vec![der_oid(ID_DATA)?]);
        der_seq(&[&oid, &val])
    };
    let attr_st = {
        let oid = der_oid(ID_SIGNING_TIME)?;
        let val = der_set(vec![der_utc_time(utc_time)]);
        der_seq(&[&oid, &val])
    };
    let attr_md = {
        let oid = der_oid(ID_MESSAGE_DIGEST)?;
        let val = der_set(vec![der_octet_string(content_digest)]);
        der_seq(&[&oid, &val])
    };

    // Sort attributes in DER SET order, sign with outer tag 0x31 (SET OF),
    // then embed in SignerInfo with outer tag 0xA0 ([0] IMPLICIT).
    let signed_attrs_set = der_set(vec![attr_ct, attr_st, attr_md]);
    let sig_bytes = signer.sign(&signed_attrs_set).map_err(SignError::Signer)?;
    let mut signed_attrs_ctx = signed_attrs_set;
    signed_attrs_ctx[0] = 0xA0;

    // SignerInfo ::= SEQUENCE { version 1, sid IssuerAndSerialNumber, digestAlg, signedAttrs, sigAlg, signature }
    let sid = {
        let ser = der_integer_unsigned(&leaf.serial);
        der_seq(&[&leaf.issuer_raw, &ser])
    };
    let v1 = der_integer_u8(1);
    let sig_octets = der_octet_string(&sig_bytes);
    let signer_info = der_seq(&[&v1, &sid, &digest_alg, &signed_attrs_ctx, &sig_alg, &sig_octets]);

    // SignedData ::= SEQUENCE { version 1, digestAlgorithms, encapContentInfo, [0] certs, signerInfos }
    let digest_algs = der_set(vec![digest_alg]);
    let encap_oid = der_oid(ID_DATA)?;
    let encap_ci = der_seq(&[&encap_oid]);
    let certs_body: Vec<u8> = chain.iter().flat_map(|c| c.iter().copied()).collect();
    let certs_ctx = der_tlv(0xA0, &certs_body);
    let signer_infos = der_set(vec![signer_info]);
    let signed_data = der_seq(&[&v1, &digest_algs, &encap_ci, &certs_ctx, &signer_infos]);

    // ContentInfo ::= SEQUENCE { id-signedData, [0] EXPLICIT SignedData }
    let sd_oid = der_oid(ID_SIGNED_DATA)?;
    let sd_explicit = der_tlv(0xA0, &signed_data);
    let content_info = der_seq(&[&sd_oid, &sd_explicit]);
    Ok((content_info, leaf.subject))
}

/// Decode a PEM block (e.g. `-----BEGIN CERTIFICATE-----`) to raw DER bytes.
pub fn decode_pem(pem: &str) -> Result<Vec<u8>, SignError> {
    let b64: String = pem
        .lines()
        .filter(|l| !l.trim().starts_with("-----"))
        .map(str::trim)
        .collect();
    base64_decode(&b64).ok_or_else(|| SignError::Der("invalid base64 in PEM".into()))
}

/// Decode all PEM certificates concatenated in one string.
pub fn decode_pem_chain(pem: &str) -> Result<Vec<Vec<u8>>, SignError> {
    let mut certs = Vec::new();
    let mut cur = String::new();
    let mut inside = false;
    for line in pem.lines() {
        let t = line.trim();
        if t.starts_with("-----BEGIN ") {
            inside = true;
            cur.clear();
        } else if t.starts_with("-----END ") {
            inside = false;
            let der = base64_decode(&cur).ok_or_else(|| SignError::Der("invalid PEM base64".into()))?;
            certs.push(der);
        } else if inside {
            cur.push_str(t);
        }
    }
    if certs.is_empty() {
        return Err(SignError::Der("no PEM blocks found".into()));
    }
    Ok(certs)
}

fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u8;
    for b in s.bytes() {
        if b.is_ascii_whitespace() {
            continue;
        }
        if b == b'=' {
            break;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    Some(out)
}

// ------------------------------------------ two-pass incremental PDF signer

fn pdf_date(t: (u16, u8, u8, u8, u8, u8)) -> String {
    format!("D:{:04}{:02}{:02}{:02}{:02}{:02}Z", t.0, t.1, t.2, t.3, t.4, t.5)
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Sign `doc` incrementally using `signer` (ISO 32000-2 §12.8).
///
/// The document must have a valid base file (`save_incremental` rules apply).
/// Returns `(signed_pdf_bytes, SignReport)`.
pub fn sign_document(
    doc: &mut Document,
    signer: &dyn Signer,
    opts: &SignOptions,
) -> Result<(Vec<u8>, SignReport), SignError> {
    let chain = signer.certificate_chain();
    if chain.is_empty() {
        return Err(SignError::Invalid("signer has no certificates".into()));
    }
    let leaf = parse_certificate(&chain[0]).map_err(|e| SignError::Der(e.to_string()))?;

    let (all_pages, _) = pages::pages(doc)?;
    if all_pages.is_empty() {
        return Err(SignError::Invalid("document has no pages".into()));
    }
    let (page_idx, rect, visible) = match opts.visible {
        Some((idx, r)) if idx < all_pages.len() => (idx, r, true),
        Some((idx, _)) => {
            return Err(SignError::Invalid(format!("signature page {idx} out of range")));
        }
        None => (0, Rect { x0: 0.0, y0: 0.0, x1: 0.0, y1: 0.0 }, false),
    };
    let page_ref = all_pages[page_idx].id;

    // 1. Build the /Sig value dictionary with fixed-width /ByteRange and zeroed /Contents.
    // Use a distinctive marker byte pattern inside the /ByteRange placeholder via large
    // 10-digit integers so we can patch exact offsets in place without shifting bytes.
    let br_sentinel: i64 = 1_111_111_111;
    let br_sentinel2: i64 = 2_222_222_222;
    let br_sentinel3: i64 = 3_333_333_333;
    let date_str = pdf_date(opts.utc_time);

    let mut sig_dict = Dictionary::new();
    sig_dict.insert(Name::new("Type"), Object::Name(Name::new("Sig")));
    sig_dict.insert(Name::new("Filter"), Object::Name(Name::new("Adobe.PPKLite")));
    sig_dict.insert(Name::new("SubFilter"), Object::Name(Name::new("adbe.pkcs7.detached")));
    sig_dict.insert(
        Name::new("ByteRange"),
        Object::Array(vec![
            Object::Integer(0),
            Object::Integer(br_sentinel),
            Object::Integer(br_sentinel2),
            Object::Integer(br_sentinel3),
        ]),
    );
    sig_dict.insert(
        Name::new("Contents"),
        Object::String(PdfString::hex(vec![0u8; opts.reserve_bytes])),
    );
    sig_dict.insert(Name::new("M"), Object::String(PdfString::literal(date_str.as_bytes())));
    sig_dict.insert(Name::new("Name"), crate::annot_write::encode_pdf_text(&leaf.subject));
    if let Some(reason) = &opts.reason {
        sig_dict.insert(Name::new("Reason"), crate::annot_write::encode_pdf_text(reason));
    }
    if let Some(loc) = &opts.location {
        sig_dict.insert(Name::new("Location"), crate::annot_write::encode_pdf_text(loc));
    }

    let sig_ref = doc.alloc();
    if let Some(p_level) = opts.certify_docmdp {
        if !(1..=3).contains(&p_level) {
            return Err(SignError::Invalid(format!("DocMDP /P must be 1, 2 or 3, got {p_level}")));
        }
        let mut tp = Dictionary::new();
        tp.insert(Name::new("Type"), Object::Name(Name::new("TransformParams")));
        tp.insert(Name::new("P"), Object::Integer(p_level));
        tp.insert(Name::new("V"), Object::Name(Name::new("1.2")));

        let mut sig_ref_dict = Dictionary::new();
        sig_ref_dict.insert(Name::new("Type"), Object::Name(Name::new("SigRef")));
        sig_ref_dict.insert(Name::new("TransformMethod"), Object::Name(Name::new("DocMDP")));
        sig_ref_dict.insert(Name::new("TransformParams"), Object::Dictionary(tp));
        sig_dict.insert(Name::new("Reference"), Object::Array(vec![Object::Dictionary(sig_ref_dict)]));
    }
    doc.set(sig_ref, Object::Dictionary(sig_dict));

    // 2. Create the merged signature field + widget annotation.
    let mut widget = Dictionary::new();
    widget.insert(Name::new("Type"), Object::Name(Name::new("Annot")));
    widget.insert(Name::new("Subtype"), Object::Name(Name::new("Widget")));
    widget.insert(Name::new("FT"), Object::Name(Name::new("Sig")));
    widget.insert(Name::new("T"), crate::annot_write::encode_pdf_text(&opts.field_name));
    widget.insert(Name::new("V"), Object::Reference(sig_ref));
    widget.insert(Name::new("P"), Object::Reference(page_ref));
    widget.insert(Name::new("F"), Object::Integer(132)); // Print (4) + Locked (128)
    widget.insert(
        Name::new("Rect"),
        Object::Array(vec![
            Object::Real(rect.x0),
            Object::Real(rect.y0),
            Object::Real(rect.x1),
            Object::Real(rect.y1),
        ]),
    );
    if visible {
        let display_date = format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC",
            opts.utc_time.0, opts.utc_time.1, opts.utc_time.2, opts.utc_time.3, opts.utc_time.4, opts.utc_time.5
        );
        let ap_ref = generate_signature_ap(doc, rect, &leaf.subject, opts.reason.as_deref(), &display_date);
        let mut ap = Dictionary::new();
        ap.insert(Name::new("N"), Object::Reference(ap_ref));
        widget.insert(Name::new("AP"), Object::Dictionary(ap));
    }
    let widget_ref = doc.add(Object::Dictionary(widget));

    // 3. Attach widget to page's /Annots.
    let Object::Dictionary(mut pdict) = doc.get(page_ref)? else {
        return Err(SignError::Invalid("page is not a dictionary".into()));
    };
    let mut annots = match pdict.get("Annots").cloned() {
        Some(Object::Array(a)) => a,
        Some(r @ Object::Reference(_)) => match doc.resolve(&r)? {
            Object::Array(a) => a,
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    annots.push(Object::Reference(widget_ref));
    pdict.insert(Name::new("Annots"), Object::Array(annots));
    doc.set(page_ref, Object::Dictionary(pdict));

    // 4. Update /Catalog /AcroForm (/Fields, /SigFlags 3) and optional /Perms /DocMDP.
    let root_ref = doc.root_ref().ok_or_else(|| SignError::Invalid("missing /Root".into()))?;
    let Object::Dictionary(mut cat) = doc.get(root_ref)? else {
        return Err(SignError::Invalid("catalog is not a dictionary".into()));
    };
    let (af_indirect, mut af) = match cat.get("AcroForm").cloned() {
        Some(Object::Reference(r)) => match doc.get(r)? {
            Object::Dictionary(d) => (Some(r), d),
            _ => (Some(r), Dictionary::new()),
        },
        Some(Object::Dictionary(d)) => (None, d),
        _ => (None, Dictionary::new()),
    };
    let mut fields = match af.get("Fields").cloned() {
        Some(Object::Array(a)) => a,
        Some(r @ Object::Reference(_)) => match doc.resolve(&r)? {
            Object::Array(a) => a,
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    fields.push(Object::Reference(widget_ref));
    af.insert(Name::new("Fields"), Object::Array(fields));
    af.insert(Name::new("SigFlags"), Object::Integer(3)); // SignaturesExist | AppendOnly

    if let Some(af_ref) = af_indirect {
        doc.set(af_ref, Object::Dictionary(af));
    } else {
        cat.insert(Name::new("AcroForm"), Object::Dictionary(af));
    }
    if opts.certify_docmdp.is_some() {
        let mut perms = match cat.get("Perms").cloned() {
            Some(Object::Dictionary(d)) => d,
            Some(r @ Object::Reference(_)) => match doc.resolve(&r)? {
                Object::Dictionary(d) => d,
                _ => Dictionary::new(),
            },
            _ => Dictionary::new(),
        };
        perms.insert(Name::new("DocMDP"), Object::Reference(sig_ref));
        cat.insert(Name::new("Perms"), Object::Dictionary(perms));
    }
    doc.set(root_ref, Object::Dictionary(cat));

    // 5. Pass 1: emit the incremental update with placeholders.
    let mut pdf = doc.save_incremental_bytes(&IncrementalOptions::default())?;

    // Locate the exact placeholder bytes inside the newly appended tail.
    let tail_start = doc.source().len() as usize;
    let br_needle = format!("/ByteRange [0 {br_sentinel} {br_sentinel2} {br_sentinel3}]");
    assert_eq!(br_needle.len(), BYTE_RANGE_PLACEHOLDER_LEN);
    let br_pos = find_subslice(&pdf[tail_start..], br_needle.as_bytes())
        .map(|p| tail_start + p)
        .ok_or_else(|| SignError::Invalid("failed to locate /ByteRange placeholder".into()))?;

    let hex_placeholder = format!("<{}>", "00".repeat(opts.reserve_bytes));
    let contents_pos = find_subslice(&pdf[br_pos..], hex_placeholder.as_bytes())
        .map(|p| br_pos + p)
        .ok_or_else(|| SignError::Invalid("failed to locate /Contents placeholder".into()))?;

    // 6. Compute exact ByteRange excluding `<...>` and patch in place with space padding.
    let range0_start = 0u64;
    let range0_len = contents_pos as u64;
    let range1_start = (contents_pos + hex_placeholder.len()) as u64;
    let range1_len = (pdf.len() as u64) - range1_start;

    let actual_br = format!("/ByteRange [{range0_start} {range0_len} {range1_start} {range1_len}]");
    if actual_br.len() > br_needle.len() {
        return Err(SignError::Invalid("actual /ByteRange exceeds placeholder width".into()));
    }
    let mut padded_br = actual_br.into_bytes();
    padded_br.resize(br_needle.len(), b' ');
    pdf[br_pos..br_pos + br_needle.len()].copy_from_slice(&padded_br);

    // 7. Hash the two signed byte ranges and assemble the CMS SignedData DER.
    let part1 = &pdf[range0_start as usize..(range0_start + range0_len) as usize];
    let part2 = &pdf[range1_start as usize..(range1_start + range1_len) as usize];
    let digest = signer.algorithm().digest_hash().digest(&[part1, part2]);
    let (cms_der, signer_cn) = build_cms_signed_data(signer, &digest, opts.utc_time)?;
    if cms_der.len() > opts.reserve_bytes {
        return Err(SignError::ContentsTooSmall { needed: cms_der.len(), reserved: opts.reserve_bytes });
    }

    // 8. Patch hex-encoded DER into `/Contents <...>` (zero-padded to exact placeholder length).
    let mut hex_out = Vec::with_capacity(hex_placeholder.len());
    hex_out.push(b'<');
    for &b in &cms_der {
        use std::io::Write as _;
        let _ = write!(hex_out, "{b:02x}");
    }
    while hex_out.len() + 1 < hex_placeholder.len() {
        hex_out.push(b'0');
    }
    hex_out.push(b'>');
    pdf[contents_pos..contents_pos + hex_placeholder.len()].copy_from_slice(&hex_out);

    let total_bytes = pdf.len();
    Ok((
        pdf,
        SignReport {
            byte_range: [range0_start, range0_len, range1_start, range1_len],
            cms_bytes: cms_der.len(),
            total_bytes,
            signer_cn,
        },
    ))
}
