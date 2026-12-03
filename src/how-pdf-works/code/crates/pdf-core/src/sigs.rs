//! Chapter 23: digital signatures (ISO 32000-1, 12.8). A signature
//! field's /V is a signature dictionary whose /ByteRange names the bytes
//! that were signed (the whole file as it was then, except the /Contents
//! hex string) and whose /Contents holds a CMS SignedData. Checking one
//! means: the byte range is sound; the digest of those bytes matches the
//! one the signer signed; the signer's key really made the signature; and
//! nothing after the signed revision changes what was signed. Whether the
//! signer should be trusted is a separate question this module does not
//! answer: it reports the certificates and leaves trust to the caller.

use crate::cms::{parse_signed_data, SignedData, ID_DATA};
use crate::document::{DocError, Document};
use crate::forms::{form, FieldKind, Value};
use crate::object::{Dictionary, ObjRef, Object};
use crate::pubkey::{verify, Hash};
use crate::text::{decode_text, text_of};

#[derive(Debug, Clone, PartialEq)]
pub enum Check {
    Pass(String),
    Fail(String),
    /// Could not be decided: unsupported algorithm, missing data.
    Unknown(String),
}

impl Check {
    pub fn passed(&self) -> bool {
        matches!(self, Check::Pass(_))
    }
}

#[derive(Debug, Clone)]
pub struct SignatureReport {
    pub field: String,
    pub id: Option<ObjRef>,
    pub sub_filter: String,
    pub name: Option<String>,
    pub reason: Option<String>,
    pub location: Option<String>,
    pub time: Option<String>,
    pub byte_range: Vec<i64>,
    /// File length when the signature was made: the end of the byte range.
    pub signed_length: u64,
    pub file_length: u64,
    /// DocMDP permissions, if this is a certification signature.
    pub docmdp: Option<i64>,
    pub signer: Option<String>,
    pub key: Option<String>,
    pub hash: Option<String>,
    pub checks: Vec<(String, Check)>,
    /// Certificates from the signer up: subject, issuer, and whether the
    /// next certificate's key verifies it ("self-signed" at the top).
    pub chain: Vec<String>,
    /// Objects changed or added by updates saved after this signature,
    /// with a short description of each.
    pub later_objects: Vec<(u32, String)>,
}

impl SignatureReport {
    /// The signed bytes are unchanged and the signer's key made the
    /// signature. Says nothing about whether the signer is trusted, or
    /// about what later updates changed.
    pub fn intact(&self) -> bool {
        ["byte range", "digest", "signature"].iter().all(|k| self.checks.iter().any(|(w, c)| w == k && c.passed()))
    }
}

/// What an object is, in a few words: a field's name, or its /Type.
fn describe(doc: &Document, num: u32) -> String {
    let Ok(o) = doc.get(ObjRef::new(num, 0)) else { return "?".into() };
    let d = match &o {
        Object::Dictionary(d) => d,
        Object::Stream(s) => &s.dict,
        other => return other.kind().into(),
    };
    if let Some(t) = text_of(d.get("T")) {
        return format!("field {t:?}");
    }
    match d.get("Type").and_then(Object::as_name) {
        Some(n) => format!("/{}", String::from_utf8_lossy(&n.0)),
        None => if matches!(o, Object::Stream(_)) { "stream".into() } else { "dictionary".into() },
    }
}

fn name(o: Option<&Object>) -> String {
    o.and_then(Object::as_name).map(|n| String::from_utf8_lossy(&n.0).into_owned()).unwrap_or_default()
}

/// DocMDP permission from /Reference: the first entry whose
/// /TransformMethod is /DocMDP, its /TransformParams /P (default 2).
fn docmdp(doc: &Document, sig: &Dictionary) -> Option<i64> {
    let refs = doc.resolve(sig.get("Reference")?).ok()?;
    for r in refs.as_array()? {
        let Ok(Object::Dictionary(d)) = doc.resolve(r) else { continue };
        if name(d.get("TransformMethod")) == "DocMDP" {
            let p = d.get("TransformParams").and_then(|t| doc.resolve(t).ok()).and_then(|t| t.as_dict().and_then(|t| t.get("P")).and_then(Object::as_i64));
            return Some(p.unwrap_or(2));
        }
    }
    None
}

/// Check every signature field in the document.
pub fn signatures(doc: &Document) -> Result<Vec<SignatureReport>, DocError> {
    let Some(f) = form(doc)? else { return Ok(vec![]) };
    let file_length = doc.source().len();
    let mut out = Vec::new();
    for field in f.fields.iter().filter(|x| x.kind == FieldKind::Signature) {
        let Value::Signature(id) = &field.value else { continue };
        let sig = match id {
            Some(r) => doc.get(*r)?,
            None => continue,
        };
        let Some(sig) = sig.as_dict() else { continue };
        out.push(check(doc, &field.name, *id, sig, file_length)?);
    }
    Ok(out)
}

pub fn check(doc: &Document, field: &str, id: Option<ObjRef>, sig: &Dictionary, file_length: u64) -> Result<SignatureReport, DocError> {
    let r = |k: &str| sig.get(k).and_then(|o| doc.resolve(o).ok());
    let byte_range: Vec<i64> = r("ByteRange").and_then(|o| o.as_array().map(|a| a.iter().filter_map(Object::as_i64).collect())).unwrap_or_default();
    let mut rep = SignatureReport {
        field: field.into(),
        id,
        sub_filter: name(sig.get("SubFilter")),
        name: text_of(r("Name").as_ref()),
        reason: text_of(r("Reason").as_ref()),
        location: text_of(r("Location").as_ref()),
        time: r("M").and_then(|m| match m {
            Object::String(s) => crate::text::parse_date(&s.bytes).map(|d| d.to_string()).or(Some(decode_text(&s.bytes))),
            _ => None,
        }),
        signed_length: 0,
        file_length,
        docmdp: docmdp(doc, sig),
        signer: None,
        key: None,
        hash: None,
        checks: vec![],
        chain: vec![],
        later_objects: vec![],
        byte_range: byte_range.clone(),
    };

    // 1. The byte range: two ranges, from the start of the file, with only
    // the /Contents hex string between them.
    let contents = match r("Contents") {
        Some(Object::String(s)) => s.bytes,
        _ => {
            rep.checks.push(("contents".into(), Check::Fail("no /Contents string".into())));
            return Ok(rep);
        }
    };
    let br_ok = match byte_range.as_slice() {
        [0, a, b, c] if *a > 0 && *b > *a && *c >= 0 && (*b + *c) as u64 <= file_length => {
            let gap = doc.source().read_vec(*a as u64, (*b - *a) as usize).map_err(DocError::Io)?;
            let hex_ok = gap.first() == Some(&b'<')
                && gap.last() == Some(&b'>')
                && gap[1..gap.len() - 1].iter().all(|x| x.is_ascii_hexdigit())
                && (gap.len() - 2) / 2 == contents.len();
            rep.signed_length = (*b + *c) as u64;
            if hex_ok {
                rep.checks.push(("byte range".into(), Check::Pass(format!("covers 0..{a} and {b}..{}; the gap is exactly /Contents", b + c))));
                true
            } else {
                rep.checks.push(("byte range".into(), Check::Fail("the gap is not exactly the /Contents hex string".into())));
                false
            }
        }
        _ => {
            rep.checks.push(("byte range".into(), Check::Fail(format!("{byte_range:?} is not [0 a b c] within the file"))));
            false
        }
    };

    // 2. The CMS structure.
    let sd = match parse_signed_data(&contents) {
        Ok(sd) => sd,
        Err(e) => {
            rep.checks.push(("CMS".into(), Check::Fail(e.to_string())));
            return Ok(rep);
        }
    };
    let Some(signer) = sd.signers.first() else {
        rep.checks.push(("CMS".into(), Check::Fail("no SignerInfo".into())));
        return Ok(rep);
    };
    if sd.signers.len() > 1 {
        rep.checks.push(("CMS".into(), Check::Unknown(format!("{} signers; only the first is checked", sd.signers.len()))));
    }
    let cert = sd.signer_certificate(signer);
    rep.signer = cert.map(|c| c.subject.clone());
    rep.key = cert.map(|c| c.key.describe());
    let Some(hash) = Hash::from_oid(&signer.digest_alg) else {
        rep.checks.push(("digest".into(), Check::Unknown(format!("digest algorithm {} not supported", signer.digest_alg))));
        return Ok(rep);
    };
    rep.hash = Some(hash.name().into());

    // 3. The digest of the signed bytes.
    if br_ok {
        let [_, a, b, c] = byte_range[..] else { unreachable!() };
        let first = doc.source().read_vec(0, a as usize).map_err(DocError::Io)?;
        let second = doc.source().read_vec(b as u64, c as usize).map_err(DocError::Io)?;
        let doc_digest = hash.digest(&[&first, &second]);
        rep.checks.push(digest_check(&rep.sub_filter, &sd, signer, &[&first, &second], &doc_digest));
    }

    // 4. The signature value, over the signed attributes (or, without
    // them, over the content digest).
    let signed_bytes_digest = match &signer.signed_attrs {
        Some(sa) => hash.digest(&[sa]),
        None => match &sd.content {
            Some(c) => hash.digest(&[c]),
            None => signer.message_digest.clone().unwrap_or_default(),
        },
    };
    rep.checks.push((
        "signature".into(),
        match cert {
            None => Check::Unknown("the signer's certificate is not in the signature".into()),
            Some(c) => match verify(&c.key, hash, &signed_bytes_digest, &signer.signature) {
                Ok(true) => Check::Pass(format!("{} signature made by the key in {:?}'s certificate", c.key.describe(), c.subject)),
                Ok(false) => Check::Fail("the signature value does not verify with the signer's key".into()),
                Err(e) => Check::Unknown(e),
            },
        },
    ));

    // 5. The certificates, as far as the signature carries them.
    for (c, check) in sd.chain(signer) {
        let how = match check {
            Some(Ok(true)) if c.issuer_raw == c.subject_raw => "self-signed".to_string(),
            Some(Ok(true)) => format!("signed by {:?}", c.issuer),
            Some(Ok(false)) => format!("signature by {:?} does NOT verify", c.issuer),
            Some(Err(e)) => e,
            None => format!("issuer {:?} not included", c.issuer),
        };
        rep.chain.push(format!("{:?}, valid {} to {}: {how}", c.subject, c.not_before, c.not_after));
    }
    if let Some(t) = &signer.signing_time {
        rep.checks.push(("signing time".into(), Check::Pass(format!("{t} (claimed by the signer, not proven)"))));
    }
    if signer.unsigned_attrs.iter().any(|o| o == "1.2.840.113549.1.9.16.2.14") {
        rep.checks.push(("timestamp".into(), Check::Unknown("a timestamp token is attached; it is not checked".into())));
    }

    // 6. Later revisions.
    if rep.signed_length > 0 && rep.signed_length < file_length {
        let mut later: Vec<u32> = doc.xref.sections.iter().filter(|s| s.offset >= rep.signed_length).flat_map(|s| s.entries.keys().copied()).filter(|n| *n != 0).collect();
        later.sort_unstable();
        later.dedup();
        let check = match rep.docmdp {
            // DocMDP P = 1: no changes at all are permitted (12.8.2.2).
            Some(1) => Check::Fail(format!("{} object(s) changed after a certification signature that permits no changes", later.len())),
            _ => Check::Unknown(format!("the file has {} bytes after the signed revision, changing {} object(s); whether that is allowed is a policy question", file_length - rep.signed_length, later.len())),
        };
        rep.checks.push(("coverage".into(), check));
        rep.later_objects = later.iter().map(|n| (*n, describe(doc, *n))).collect();
    } else if rep.signed_length == file_length {
        rep.checks.push(("coverage".into(), Check::Pass("the signature covers the whole file".into())));
    }
    Ok(rep)
}

fn digest_check(sub_filter: &str, sd: &SignedData, s: &crate::cms::SignerInfo, parts: &[&[u8]], doc_digest: &[u8]) -> (String, Check) {
    let label = "digest".to_string();
    // adbe.pkcs7.sha1: the SHA-1 digest of the byte range is the
    // encapsulated content (12.8.3.3.1), and the message-digest attribute
    // (if any) covers that content.
    if sub_filter == "adbe.pkcs7.sha1" {
        let sha1 = Hash::Sha1.digest(parts);
        return match &sd.content {
            Some(c) if *c == sha1 => (label, Check::Pass("the encapsulated SHA-1 matches the byte range".into())),
            Some(_) => (label, Check::Fail("the byte range has changed since signing: the SHA-1 differs".into())),
            None => (label, Check::Fail("adbe.pkcs7.sha1 needs encapsulated content".into())),
        };
    }
    match &s.message_digest {
        Some(md) if md == doc_digest => (label, Check::Pass("the signed message digest matches the byte range".into())),
        Some(_) => (label, Check::Fail("the byte range has changed since signing: the digests differ".into())),
        None => (label, Check::Fail("no message-digest attribute".into())),
    }
}

/// The content type of the SignedData's encapsulated content should be
/// id-data for PDF signatures.
pub fn is_data(oid: &Option<String>) -> bool {
    oid.as_deref() == Some(ID_DATA)
}
