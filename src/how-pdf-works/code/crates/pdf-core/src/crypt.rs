//! Chapter 11: the standard security handler. Revisions 2 to 4 derive the
//! file key from the password with MD5 and encrypt with RC4 or AES-128;
//! revisions 5 and 6 store a random AES-256 key, wrapped twice: once under
//! a key derived from the user password and once under the owner's.
//!
//! RC4 is written by hand below. MD5, SHA-2 and the AES block cipher come
//! from the RustCrypto crates `md-5`, `sha2` and `aes`; the CBC and ECB
//! modes are a few lines each and are written here.

use crate::object::{Dictionary, Name, ObjRef, Object, PdfString, Stream};
use aes::cipher::{BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};
use aes::{Aes128, Aes256, Block};
use md5::{Digest, Md5};
use sha2::{Sha256, Sha384, Sha512};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum CryptError {
    /// The password is neither the user nor the owner password.
    BadPassword,
    Unsupported(String),
    Malformed(String),
}

impl fmt::Display for CryptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CryptError::BadPassword => write!(f, "incorrect password"),
            CryptError::Unsupported(s) => write!(f, "unsupported encryption: {s}"),
            CryptError::Malformed(s) => write!(f, "malformed encryption dictionary: {s}"),
        }
    }
}

impl std::error::Error for CryptError {}

fn malformed(s: impl Into<String>) -> CryptError {
    CryptError::Malformed(s.into())
}

/// How a crypt filter encrypts: CFM in a crypt filter dictionary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Identity,
    Rc4,
    /// AES-128 with per-object keys.
    AesV2,
    /// AES-256 with the file key used directly.
    AesV3,
}

/// Which password opened the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Auth {
    User,
    Owner,
}

/// The P entry: permission bits, numbered from 1 at the low-order end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Permissions(pub u32);

impl Permissions {
    fn bit(self, n: u32) -> bool {
        self.0 >> (n - 1) & 1 == 1
    }
    pub fn print(self) -> bool {
        self.bit(3)
    }
    pub fn modify(self) -> bool {
        self.bit(4)
    }
    pub fn copy(self) -> bool {
        self.bit(5)
    }
    pub fn annotate(self) -> bool {
        self.bit(6)
    }
    pub fn fill_forms(self) -> bool {
        self.bit(9)
    }
    pub fn extract_for_accessibility(self) -> bool {
        self.bit(10)
    }
    pub fn assemble(self) -> bool {
        self.bit(11)
    }
    pub fn print_high_quality(self) -> bool {
        self.bit(12)
    }
}

/// The standard security handler, after a password was accepted.
#[derive(Debug, Clone)]
pub struct SecurityHandler {
    pub v: i64,
    pub r: i64,
    pub auth: Auth,
    pub permissions: Permissions,
    pub encrypt_metadata: bool,
    /// For revision 6: whether the encrypted Perms entry matched P.
    pub perms_valid: Option<bool>,
    key: Vec<u8>,
    stm: Method,
    str_: Method,
    filters: HashMap<Vec<u8>, Method>,
}

/// The 32-byte string that pads passwords in revisions 2 to 4.
const PAD: [u8; 32] = [
    0x28, 0xBF, 0x4E, 0x5E, 0x4E, 0x75, 0x8A, 0x41, 0x64, 0x00, 0x4E, 0x56, 0xFF, 0xFA, 0x01, 0x08, 0x2E, 0x2E, 0x00,
    0xB6, 0xD0, 0x68, 0x3E, 0x80, 0x2F, 0x0C, 0xA9, 0xFE, 0x64, 0x53, 0x69, 0x7A,
];

fn bytes_of(d: &Dictionary, key: &str) -> Result<Vec<u8>, CryptError> {
    match d.get(key) {
        Some(Object::String(s)) => Ok(s.bytes.clone()),
        _ => Err(malformed(format!("/{key} is missing or not a string"))),
    }
}

impl SecurityHandler {
    /// Check `password` against the encryption dictionary and derive the
    /// file key. `id0` is the first element of the trailer's /ID.
    pub fn new(enc: &Dictionary, id0: &[u8], password: &[u8]) -> Result<Self, CryptError> {
        let filter = enc.get("Filter").and_then(Object::as_name).map(|n| n.as_bytes().to_vec());
        if filter.as_deref() != Some(b"Standard") {
            let f = filter.map(|f| String::from_utf8_lossy(&f).into_owned()).unwrap_or_default();
            return Err(CryptError::Unsupported(format!("security handler /{f}")));
        }
        let int = |k: &str| enc.get(k).and_then(Object::as_i64);
        let v = int("V").unwrap_or(0);
        let r = int("R").ok_or_else(|| malformed("no /R"))?;
        let p = int("P").ok_or_else(|| malformed("no /P"))? as i32;
        let o = bytes_of(enc, "O")?;
        let u = bytes_of(enc, "U")?;
        let encrypt_metadata = !matches!(enc.get("EncryptMetadata"), Some(Object::Boolean(false)));

        // Methods: V 1 and 2 use RC4 for everything; V 4 and 5 name crypt
        // filters in /CF and choose them with /StmF and /StrF.
        let mut filters = HashMap::new();
        filters.insert(b"Identity".to_vec(), Method::Identity);
        let (stm, str_) = match v {
            1 | 2 => (Method::Rc4, Method::Rc4),
            4 | 5 => {
                if let Some(Object::Dictionary(cf)) = enc.get("CF") {
                    for (name, fd) in cf.iter() {
                        let cfm = fd.as_dict().and_then(|d| d.get("CFM")).and_then(Object::as_name);
                        let m = match cfm.map(|n| n.as_bytes()) {
                            Some(b"V2") => Method::Rc4,
                            Some(b"AESV2") => Method::AesV2,
                            Some(b"AESV3") => Method::AesV3,
                            None | Some(b"None") => Method::Identity,
                            Some(other) => {
                                return Err(CryptError::Unsupported(format!("CFM /{}", String::from_utf8_lossy(other))));
                            }
                        };
                        filters.insert(name.as_bytes().to_vec(), m);
                    }
                }
                let pick = |k: &str| -> Result<Method, CryptError> {
                    let name = enc.get(k).and_then(Object::as_name).map_or(b"Identity".to_vec(), |n| n.as_bytes().to_vec());
                    filters.get(&name).copied().ok_or_else(|| malformed(format!("/{k} names an undefined crypt filter")))
                };
                (pick("StmF")?, pick("StrF")?)
            }
            _ => return Err(CryptError::Unsupported(format!("/V {v}"))),
        };

        let mut h = SecurityHandler {
            v,
            r,
            auth: Auth::User,
            permissions: Permissions(p as u32),
            encrypt_metadata,
            perms_valid: None,
            key: Vec::new(),
            stm,
            str_,
            filters,
        };
        match r {
            2..=4 => {
                let len_bits = int("Length").unwrap_or(if v == 4 { 128 } else { 40 });
                let n = (len_bits / 8).clamp(5, 16) as usize;
                let n = if r == 2 { 5 } else { n };
                let args = R4 { r, n, o: &o, u: &u, p, id0, encrypt_metadata };
                if let Some(user_pw) = args.owner_to_user_password(password) {
                    h.key = args.file_key(&user_pw);
                    if args.user_password_ok(&h.key) {
                        h.auth = Auth::Owner;
                        return Ok(h);
                    }
                }
                h.key = args.file_key(password);
                if args.user_password_ok(&h.key) {
                    return Ok(h);
                }
                Err(CryptError::BadPassword)
            }
            5 | 6 => {
                let oe = bytes_of(enc, "OE")?;
                let ue = bytes_of(enc, "UE")?;
                if o.len() < 48 || u.len() < 48 || oe.len() < 32 || ue.len() < 32 {
                    return Err(malformed("O and U need 48 bytes, OE and UE 32"));
                }
                // Passwords are UTF-8, at most 127 bytes. (SASLprep is not
                // applied; see the chapter.)
                let pw = &password[..password.len().min(127)];
                let (auth, wrapped, key_salt, udata) = if hash_r6(r, pw, &o[32..40], &u[..48]) == o[..32] {
                    (Auth::Owner, &oe, &o[40..48], &u[..48])
                } else if hash_r6(r, pw, &u[32..40], &[]) == u[..32] {
                    (Auth::User, &ue, &u[40..48], &[][..])
                } else {
                    return Err(CryptError::BadPassword);
                };
                let kek = hash_r6(r, pw, key_salt, udata);
                h.key = aes256_cbc_no_pad(&kek, &[0; 16], &wrapped[..32]);
                h.auth = auth;
                if let Ok(perms) = bytes_of(enc, "Perms") {
                    if perms.len() >= 16 {
                        let clear = aes256_ecb_block(&h.key, &perms[..16]);
                        let ok = &clear[9..12] == b"adb" && clear[..4] == (p as u32).to_le_bytes();
                        h.perms_valid = Some(ok);
                    }
                }
                Ok(h)
            }
            _ => Err(CryptError::Unsupported(format!("/R {r}"))),
        }
    }

    /// The file encryption key (for comparison with other tools).
    pub fn file_key(&self) -> &[u8] {
        &self.key
    }

    pub fn string_method(&self) -> Method {
        self.str_
    }

    pub fn stream_method(&self) -> Method {
        self.stm
    }

    /// The method a stream uses: a Crypt filter at the front of its
    /// /Filter chain names one; otherwise /StmF decides.
    pub fn method_for_stream(&self, s: &Stream) -> Method {
        if let Some(Object::Array(f)) = s.dict.get("Filter") {
            if f.first().and_then(Object::as_name).map(Name::as_bytes) == Some(b"Crypt") {
                let name = match s.dict.get("DecodeParms") {
                    Some(Object::Array(p)) => p.first().and_then(|d| d.as_dict()?.get("Name")?.as_name().cloned()),
                    Some(Object::Dictionary(d)) => d.get("Name").and_then(Object::as_name).cloned(),
                    _ => None,
                };
                let name = name.map_or(b"Identity".to_vec(), |n| n.as_bytes().to_vec());
                return self.filters.get(&name).copied().unwrap_or(Method::Identity);
            }
        }
        if let Some(Object::Name(n)) = s.dict.get("Filter") {
            if n.as_bytes() == b"Crypt" {
                return Method::Identity;
            }
        }
        self.stm
    }

    /// Algorithm 1: the key for one object, for RC4 and AES-128.
    fn object_key(&self, id: ObjRef, aes: bool) -> Vec<u8> {
        let mut k = self.key.clone();
        k.extend_from_slice(&id.num.to_le_bytes()[..3]);
        k.extend_from_slice(&id.generation.to_le_bytes());
        if aes {
            k.extend_from_slice(b"sAlT");
        }
        let digest = Md5::digest(&k);
        digest[..(self.key.len() + 5).min(16)].to_vec()
    }

    /// Decrypt one string or stream body belonging to object `id`.
    pub fn decrypt(&self, method: Method, id: ObjRef, data: &[u8]) -> Vec<u8> {
        match method {
            Method::Identity => data.to_vec(),
            Method::Rc4 => rc4(&self.object_key(id, false), data),
            Method::AesV2 => aes_cbc_decrypt(&self.object_key(id, true), data),
            Method::AesV3 => aes_cbc_decrypt(&self.key, data),
        }
    }

    /// Decrypt every string in `obj`, and the data of a stream, in place.
    pub fn decrypt_object(&self, obj: &mut Object, id: ObjRef) {
        match obj {
            Object::String(s) => s.bytes = self.decrypt(self.str_, id, &s.bytes),
            Object::Array(a) => a.iter_mut().for_each(|o| self.decrypt_object(o, id)),
            Object::Dictionary(d) => self.decrypt_dict(d, id),
            Object::Stream(s) => {
                self.decrypt_dict(&mut s.dict, id);
                let skip = s.dict.type_name().as_deref() == Some("XRef")
                    || (!self.encrypt_metadata && s.dict.type_name().as_deref() == Some("Metadata"));
                if !skip {
                    let m = self.method_for_stream(s);
                    s.data = self.decrypt(m, id, &s.data);
                }
            }
            _ => {}
        }
    }

    fn decrypt_dict(&self, d: &mut Dictionary, id: ObjRef) {
        // A signature's /Contents is not encrypted (Chapter 23).
        let is_sig = d.get("ByteRange").is_some() && matches!(d.get("Contents"), Some(Object::String(_)));
        for (k, v) in d.iter_mut() {
            if is_sig && k.as_bytes() == b"Contents" {
                continue;
            }
            self.decrypt_object(v, id);
        }
    }
}

// ------------------------------------------------- revisions 2, 3 and 4

struct R4<'a> {
    r: i64,
    n: usize,
    o: &'a [u8],
    u: &'a [u8],
    p: i32,
    id0: &'a [u8],
    encrypt_metadata: bool,
}

fn pad_password(pw: &[u8]) -> [u8; 32] {
    let mut out = PAD;
    let n = pw.len().min(32);
    out[..n].copy_from_slice(&pw[..n]);
    out[n..].copy_from_slice(&PAD[..32 - n]);
    out
}

impl R4<'_> {
    /// Algorithm 2: the file key from a user password.
    fn file_key(&self, password: &[u8]) -> Vec<u8> {
        let mut md5 = Md5::new();
        md5.update(pad_password(password));
        md5.update(self.o);
        md5.update(self.p.to_le_bytes());
        md5.update(self.id0);
        if self.r >= 4 && !self.encrypt_metadata {
            md5.update([0xFF; 4]);
        }
        let mut key = md5.finalize().to_vec();
        if self.r >= 3 {
            for _ in 0..50 {
                key = Md5::digest(&key[..self.n]).to_vec();
            }
        }
        key.truncate(self.n);
        key
    }

    /// Algorithms 4, 5 and 6: does this key produce the stored /U?
    fn user_password_ok(&self, key: &[u8]) -> bool {
        if self.r == 2 {
            rc4(key, &PAD) == self.u[..self.u.len().min(32)]
        } else {
            let mut md5 = Md5::new();
            md5.update(PAD);
            md5.update(self.id0);
            let mut x = md5.finalize().to_vec();
            for i in 0..20u8 {
                let k: Vec<u8> = key.iter().map(|b| b ^ i).collect();
                x = rc4(&k, &x);
            }
            self.u.len() >= 16 && x[..16] == self.u[..16]
        }
    }

    /// Algorithm 7: treat the password as the owner password and recover
    /// the user password from /O.
    fn owner_to_user_password(&self, owner: &[u8]) -> Option<Vec<u8>> {
        if self.o.len() < 32 {
            return None;
        }
        let mut key = Md5::digest(pad_password(owner)).to_vec();
        if self.r >= 3 {
            for _ in 0..50 {
                key = Md5::digest(&key[..self.n]).to_vec();
            }
        }
        key.truncate(self.n);
        let mut x = self.o[..32].to_vec();
        if self.r == 2 {
            x = rc4(&key, &x);
        } else {
            for i in (0..20u8).rev() {
                let k: Vec<u8> = key.iter().map(|b| b ^ i).collect();
                x = rc4(&k, &x);
            }
        }
        Some(x)
    }
}

// --------------------------------------------------- revisions 5 and 6

/// Algorithm 2.B (revision 6), or plain SHA-256 (revision 5).
fn hash_r6(r: i64, password: &[u8], salt: &[u8], udata: &[u8]) -> Vec<u8> {
    let mut k = Sha256::new().chain_update(password).chain_update(salt).chain_update(udata).finalize().to_vec();
    if r < 6 {
        return k;
    }
    let mut round = 0u32;
    loop {
        round += 1;
        let mut k1 = Vec::with_capacity(64 * (password.len() + k.len() + udata.len()));
        for _ in 0..64 {
            k1.extend_from_slice(password);
            k1.extend_from_slice(&k);
            k1.extend_from_slice(udata);
        }
        let e = aes128_cbc_encrypt_no_pad(&k[..16], &k[16..32], &k1);
        // The first 16 bytes of E as a big number, mod 3. Since 256 mod 3
        // is 1, that is the sum of the bytes mod 3.
        let m = e[..16].iter().map(|&b| b as u32).sum::<u32>() % 3;
        k = match m {
            0 => Sha256::digest(&e).to_vec(),
            1 => Sha384::digest(&e).to_vec(),
            _ => Sha512::digest(&e).to_vec(),
        };
        if round >= 64 && (*e.last().unwrap() as u32) <= round - 32 {
            break;
        }
    }
    k.truncate(32);
    k
}

// ------------------------------------------------------------- ciphers

/// RC4: the key schedule, then XOR the data with the key stream.
pub fn rc4(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut s: [u8; 256] = std::array::from_fn(|i| i as u8);
    let mut j = 0u8;
    for i in 0..256 {
        j = j.wrapping_add(s[i]).wrapping_add(key[i % key.len()]);
        s.swap(i, j as usize);
    }
    let (mut i, mut j) = (0u8, 0u8);
    data.iter()
        .map(|&b| {
            i = i.wrapping_add(1);
            j = j.wrapping_add(s[i as usize]);
            s.swap(i as usize, j as usize);
            b ^ s[s[i as usize].wrapping_add(s[j as usize]) as usize]
        })
        .collect()
}

/// AES-CBC decryption as PDF uses it: a 16-byte IV at the start of the
/// data, then whole blocks, then padding (PKCS #5) to remove. The key is
/// 16 bytes (AES-128) or 32 (AES-256).
pub fn aes_cbc_decrypt(key: &[u8], data: &[u8]) -> Vec<u8> {
    if data.len() < 32 || data.len() % 16 != 0 {
        // Too short for an IV and a block, or not whole blocks: there is
        // nothing sensible to decrypt. An empty string encrypts to 32 bytes.
        return Vec::new();
    }
    let (iv, body) = data.split_at(16);
    let mut out = match key.len() {
        32 => aes256_cbc_no_pad(key, iv, body),
        _ => {
            let c = Aes128::new_from_slice(&key[..16]).expect("16-byte key");
            cbc_decrypt(|b| c.decrypt_block(b), iv, body)
        }
    };
    let pad = *out.last().unwrap() as usize;
    if (1..=16).contains(&pad) && out[out.len() - pad..].iter().all(|&b| b as usize == pad) {
        out.truncate(out.len() - pad);
    }
    out
}

fn cbc_decrypt(decrypt: impl Fn(&mut Block), iv: &[u8], body: &[u8]) -> Vec<u8> {
    let mut prev: [u8; 16] = iv.try_into().expect("16-byte IV");
    let mut out = Vec::with_capacity(body.len());
    for chunk in body.chunks_exact(16) {
        let mut b = Block::try_from(chunk).expect("16 bytes");
        decrypt(&mut b);
        out.extend(b.iter().zip(prev).map(|(x, p)| x ^ p));
        prev.copy_from_slice(chunk);
    }
    out
}

fn aes256_cbc_no_pad(key: &[u8], iv: &[u8], body: &[u8]) -> Vec<u8> {
    let c = Aes256::new_from_slice(&key[..32]).expect("32-byte key");
    cbc_decrypt(|b| c.decrypt_block(b), iv, &body[..body.len() / 16 * 16])
}

fn aes256_ecb_block(key: &[u8], block: &[u8]) -> Vec<u8> {
    let c = Aes256::new_from_slice(&key[..32]).expect("32-byte key");
    let mut b = Block::try_from(&block[..16]).expect("16 bytes");
    c.decrypt_block(&mut b);
    b.to_vec()
}

fn aes128_cbc_encrypt_no_pad(key: &[u8], iv: &[u8], data: &[u8]) -> Vec<u8> {
    let c = Aes128::new_from_slice(key).expect("16-byte key");
    let mut prev: [u8; 16] = iv.try_into().expect("16-byte IV");
    let mut out = Vec::with_capacity(data.len());
    for chunk in data.chunks_exact(16) {
        let mut b = Block::default();
        for (i, x) in b.iter_mut().enumerate() {
            *x = chunk[i] ^ prev[i];
        }
        c.encrypt_block(&mut b);
        prev.copy_from_slice(&b);
        out.extend_from_slice(&b);
    }
    out
}

/// A string as it reads after decryption. Kept for callers that only
/// have a `PdfString`.
pub fn decrypt_string(h: &SecurityHandler, id: ObjRef, s: &PdfString) -> Vec<u8> {
    h.decrypt(h.string_method(), id, &s.bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rc4_test_vectors() {
        // RFC 6229, key 0x0102030405, first 16 bytes of key stream.
        let ks = rc4(&[1, 2, 3, 4, 5], &[0; 16]);
        assert_eq!(ks, [0xb2, 0x39, 0x63, 0x05, 0xf0, 0x3d, 0xc0, 0x27, 0xcc, 0xc3, 0x52, 0x4a, 0x0a, 0x11, 0x18, 0xa8]);
    }

    #[test]
    fn aes_round_trip_with_padding() {
        // Encrypt "hello" by hand: IV, then one block with 11 bytes of pad.
        let key = [7u8; 16];
        let iv = [9u8; 16];
        let block = *b"hello\x0b\x0b\x0b\x0b\x0b\x0b\x0b\x0b\x0b\x0b\x0b";
        let enc = aes128_cbc_encrypt_no_pad(&key, &iv, &block);
        let mut data = iv.to_vec();
        data.extend_from_slice(&enc);
        assert_eq!(aes_cbc_decrypt(&key, &data), b"hello");
    }

    #[test]
    fn permission_bits() {
        // -3904 is 0xFFFFF0C0: bits 7, 8 and 13 to 32 set; 3 to 6 and 9 to 12 clear.
        let p = Permissions(-3904i32 as u32);
        assert!(!p.print() && !p.modify() && !p.copy() && !p.fill_forms());
        let all = Permissions(-4i32 as u32);
        assert!(all.print() && all.copy() && all.print_high_quality());
    }
}
