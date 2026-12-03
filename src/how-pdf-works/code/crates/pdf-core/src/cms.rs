//! Chapter 23: the CMS SignedData inside a PDF signature (RFC 5652), and
//! the X.509 certificates it carries (RFC 5280). Only what checking a
//! signature needs is read: the signer's certificate, the signed
//! attributes and the signature value.

use crate::der::{self, parse_one, DerError, Tlv};
use crate::pubkey::{verify, Hash, PublicKey};
use num_bigint::BigUint;

pub const ID_SIGNED_DATA: &str = "1.2.840.113549.1.7.2";
pub const ID_DATA: &str = "1.2.840.113549.1.7.1";
pub const ID_CONTENT_TYPE: &str = "1.2.840.113549.1.9.3";
pub const ID_MESSAGE_DIGEST: &str = "1.2.840.113549.1.9.4";
pub const ID_SIGNING_TIME: &str = "1.2.840.113549.1.9.5";
const RSA_ENCRYPTION: &str = "1.2.840.113549.1.1.1";
const EC_PUBLIC_KEY: &str = "1.2.840.10045.2.1";
const PRIME256V1: &str = "1.2.840.10045.3.1.7";
const COMMON_NAME: &str = "2.5.4.3";

fn bad<T>(s: &str) -> Result<T, DerError> {
    Err(DerError(s.into()))
}

#[derive(Debug, Clone)]
pub struct Certificate {
    /// The whole certificate, and the part its issuer signed.
    pub raw: Vec<u8>,
    pub tbs: Vec<u8>,
    pub serial: Vec<u8>,
    pub issuer_raw: Vec<u8>,
    pub subject_raw: Vec<u8>,
    pub issuer: String,
    pub subject: String,
    pub not_before: String,
    pub not_after: String,
    pub key: PublicKey,
    pub sig_alg: String,
    pub signature: Vec<u8>,
}

/// The common names in a Name, or its first attribute when it has none.
fn name_text(name: &Tlv) -> String {
    let mut cn = Vec::new();
    let mut first = None;
    for rdn in name.children().unwrap_or_default() {
        for atv in rdn.children().unwrap_or_default() {
            let parts = atv.children().unwrap_or_default();
            if let [t, v] = parts.as_slice() {
                let oid = t.oid().unwrap_or_default();
                if oid == COMMON_NAME {
                    cn.push(v.text());
                }
                first.get_or_insert(v.text());
            }
        }
    }
    if cn.is_empty() { first.unwrap_or_default() } else { cn.join(", ") }
}

/// UTCTime YYMMDDHHMMSSZ (years 50-99 are 19xx, RFC 5280 4.1.2.5.1) or
/// GeneralizedTime YYYYMMDDHHMMSSZ, as ISO 8601.
pub fn time_text(t: &Tlv) -> String {
    // Work on bytes, and format only when the first 12 or 14 are digits:
    // slicing a lossily decoded string at fixed offsets panics when a
    // replacement character straddles one (found by fuzzing, Chapter 24).
    let c = t.content;
    let digits = |n: usize| c.len() >= n && c[..n].iter().all(u8::is_ascii_digit);
    let full: Vec<u8> = match t.tag {
        der::UTC_TIME if digits(12) => {
            let century: &[u8] = if c[0] >= b'5' { b"19" } else { b"20" };
            [century, c].concat()
        }
        der::GENERALIZED_TIME if digits(14) => c.to_vec(),
        _ => return String::from_utf8_lossy(c).into_owned(),
    };
    let f = |a: usize, b: usize| String::from_utf8_lossy(&full[a..b]).into_owned();
    format!("{}-{}-{}T{}:{}:{}Z", f(0, 4), f(4, 6), f(6, 8), f(8, 10), f(10, 12), f(12, 14))
}

fn public_key(spki: &Tlv) -> Result<PublicKey, DerError> {
    let parts = spki.children()?;
    let [alg, key] = parts.as_slice() else { return bad("bad SubjectPublicKeyInfo") };
    let alg_parts = alg.children()?;
    let oid = alg_parts.first().map(|o| o.oid()).transpose()?.unwrap_or_default();
    let bits = key.bits()?;
    Ok(match oid.as_str() {
        RSA_ENCRYPTION => {
            let k = parse_one(bits)?.children()?;
            let [n, e] = k.as_slice() else { return bad("bad RSAPublicKey") };
            PublicKey::Rsa { n: BigUint::from_bytes_be(n.unsigned()?), e: BigUint::from_bytes_be(e.unsigned()?) }
        }
        EC_PUBLIC_KEY => {
            let curve = alg_parts.get(1).map(|o| o.oid()).transpose()?.unwrap_or_default();
            if curve != PRIME256V1 {
                PublicKey::Unsupported(format!("EC curve {curve}"))
            } else if bits.len() == 65 && bits[0] == 4 {
                PublicKey::P256 { x: BigUint::from_bytes_be(&bits[1..33]), y: BigUint::from_bytes_be(&bits[33..]) }
            } else {
                PublicKey::Unsupported("compressed EC point".into())
            }
        }
        other => PublicKey::Unsupported(other.to_string()),
    })
}

pub fn parse_certificate(raw: &[u8]) -> Result<Certificate, DerError> {
    let cert = parse_one(raw)?;
    let parts = cert.children()?;
    let [tbs, sig_alg, sig] = parts.as_slice() else { return bad("a certificate has three parts") };
    let mut f = tbs.children()?;
    // version [0] EXPLICIT is optional (default v1).
    if f.first().is_some_and(|t| t.tag == der::ctx(0, true)) {
        f.remove(0);
    }
    if f.len() < 6 {
        return bad("TBSCertificate is too short");
    }
    let validity = f[3].children()?;
    Ok(Certificate {
        raw: cert.raw.to_vec(),
        tbs: tbs.raw.to_vec(),
        serial: f[0].unsigned()?.to_vec(),
        issuer_raw: f[2].raw.to_vec(),
        subject_raw: f[4].raw.to_vec(),
        issuer: name_text(&f[2]),
        subject: name_text(&f[4]),
        not_before: validity.first().map(time_text).unwrap_or_default(),
        not_after: validity.get(1).map(time_text).unwrap_or_default(),
        key: public_key(&f[5])?,
        sig_alg: sig_alg.children()?.first().map(|o| o.oid()).transpose()?.unwrap_or_default(),
        signature: sig.bits()?.to_vec(),
    })
}

impl Certificate {
    /// Is this certificate's signature made by `issuer`'s key?
    pub fn signed_by(&self, issuer: &Certificate) -> Result<bool, String> {
        let hash = Hash::from_oid(&self.sig_alg).ok_or(format!("unknown signature algorithm {}", self.sig_alg))?;
        verify(&issuer.key, hash, &hash.digest(&[&self.tbs]), &self.signature)
    }
}

#[derive(Debug, Clone)]
pub struct SignerInfo {
    /// Issuer name (raw DER) and serial of the signer's certificate.
    pub issuer_raw: Vec<u8>,
    pub serial: Vec<u8>,
    pub digest_alg: String,
    /// The signed attributes, re-encoded with a SET tag (RFC 5652, 5.4).
    pub signed_attrs: Option<Vec<u8>>,
    pub message_digest: Option<Vec<u8>>,
    pub content_type: Option<String>,
    pub signing_time: Option<String>,
    pub sig_alg: String,
    pub signature: Vec<u8>,
    /// OIDs of unsigned attributes, such as a timestamp token.
    pub unsigned_attrs: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct SignedData {
    pub certificates: Vec<Certificate>,
    pub signers: Vec<SignerInfo>,
    /// encapContentInfo's content, if the signature encapsulates data.
    pub content: Option<Vec<u8>>,
}

fn attrs<'a>(t: &Tlv<'a>) -> Result<Vec<(String, Vec<Tlv<'a>>)>, DerError> {
    let mut out = Vec::new();
    for a in t.children()? {
        let p = a.children()?;
        let [ty, values] = p.as_slice() else { return bad("bad Attribute") };
        out.push((ty.oid()?, values.children()?));
    }
    Ok(out)
}

/// Parse a ContentInfo holding SignedData: the bytes of a PDF signature's
/// /Contents, which may end in zero padding.
pub fn parse_signed_data(data: &[u8]) -> Result<SignedData, DerError> {
    let ci = parse_one(data)?;
    let p = ci.children()?;
    let [ct, content] = p.as_slice() else { return bad("bad ContentInfo") };
    if ct.oid()? != ID_SIGNED_DATA {
        return bad("ContentInfo is not SignedData");
    }
    let sd = content.children()?;
    let sd = sd.first().ok_or(DerError("empty [0]".into()))?.children()?;
    // version, digestAlgorithms, encapContentInfo, [0] certs, [1] crls, signerInfos
    if sd.len() < 4 {
        return bad("SignedData is too short");
    }
    let encap = sd[2].children()?;
    let content = match encap.get(1) {
        Some(e) => Some(e.children()?.first().map(|o| o.content.to_vec()).unwrap_or_default()),
        None => None,
    };
    let mut certificates = Vec::new();
    for t in &sd[3..sd.len() - 1] {
        if t.tag == der::ctx(0, true) {
            for c in t.children()? {
                if c.tag == der::SEQUENCE {
                    certificates.push(parse_certificate(c.raw)?);
                }
            }
        }
    }
    let mut signers = Vec::new();
    for si in sd[sd.len() - 1].children()? {
        let f = si.children()?;
        if f.len() < 5 {
            return bad("SignerInfo is too short");
        }
        let sid = f[1].children()?;
        let (issuer_raw, serial) = match sid.as_slice() {
            [issuer, serial] if f[1].tag == der::SEQUENCE => (issuer.raw.to_vec(), serial.unsigned()?.to_vec()),
            _ => (Vec::new(), Vec::new()), // subjectKeyIdentifier: not matched here
        };
        let digest_alg = f[2].children()?.first().map(|o| o.oid()).transpose()?.unwrap_or_default();
        let mut i = 3;
        let mut signed_attrs = None;
        let (mut message_digest, mut content_type, mut signing_time) = (None, None, None);
        if f[i].tag == der::ctx(0, true) {
            // Re-tag [0] IMPLICIT as SET OF for hashing.
            let mut enc = f[i].raw.to_vec();
            enc[0] = der::SET;
            for (oid, values) in attrs(&f[i])? {
                match oid.as_str() {
                    ID_MESSAGE_DIGEST => message_digest = values.first().map(|v| v.content.to_vec()),
                    ID_CONTENT_TYPE => content_type = values.first().and_then(|v| v.oid().ok()),
                    ID_SIGNING_TIME => signing_time = values.first().map(time_text),
                    _ => {}
                }
            }
            signed_attrs = Some(enc);
            i += 1;
        }
        let sig_alg = f[i].children()?.first().map(|o| o.oid()).transpose()?.unwrap_or_default();
        let signature = f.get(i + 1).ok_or(DerError("no signature".into()))?.content.to_vec();
        let unsigned_attrs = match f.get(i + 2) {
            Some(t) if t.tag == der::ctx(1, true) => attrs(t)?.into_iter().map(|(o, _)| o).collect(),
            _ => vec![],
        };
        signers.push(SignerInfo { issuer_raw, serial, digest_alg, signed_attrs, message_digest, content_type, signing_time, sig_alg, signature, unsigned_attrs });
    }
    Ok(SignedData { certificates, signers, content })
}

impl SignedData {
    /// The certificate a signer names by issuer and serial number.
    pub fn signer_certificate(&self, s: &SignerInfo) -> Option<&Certificate> {
        self.certificates.iter().find(|c| c.serial == s.serial && c.issuer_raw == s.issuer_raw)
    }

    /// The certificates from the signer up, following issuer names within
    /// this SignedData, with whether each one's signature checks out.
    pub fn chain(&self, s: &SignerInfo) -> Vec<(&Certificate, Option<Result<bool, String>>)> {
        let mut out = Vec::new();
        let mut cur = self.signer_certificate(s);
        while let Some(c) = cur {
            if out.iter().any(|(x, _): &(&Certificate, _)| std::ptr::eq(*x, c)) || out.len() > 10 {
                break;
            }
            let issuer = self.certificates.iter().find(|i| i.subject_raw == c.issuer_raw);
            out.push((c, issuer.map(|i| c.signed_by(i))));
            cur = issuer.filter(|i| !std::ptr::eq(*i, c));
        }
        out
    }
}
