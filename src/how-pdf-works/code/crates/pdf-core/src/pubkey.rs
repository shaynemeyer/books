//! Chapter 23: checking a signature value with a public key. Two
//! algorithms cover the signatures in the test files: RSA with PKCS #1
//! v1.5 padding (RFC 8017) and ECDSA on the P-256 curve. Both only need
//! public-key operations, which use no secrets, so they are written here
//! plainly with big integers. Hashing uses the RustCrypto crates.

use num_bigint::BigUint;
use sha2::Digest;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hash {
    Sha1,
    Sha256,
    Sha384,
    Sha512,
}

impl Hash {
    /// From a digest algorithm OID (or a signature algorithm OID that
    /// names its hash).
    pub fn from_oid(oid: &str) -> Option<Hash> {
        Some(match oid {
            "1.3.14.3.2.26" | "1.2.840.113549.1.1.5" | "1.2.840.10045.4.1" => Hash::Sha1,
            "2.16.840.1.101.3.4.2.1" | "1.2.840.113549.1.1.11" | "1.2.840.10045.4.3.2" => Hash::Sha256,
            "2.16.840.1.101.3.4.2.2" | "1.2.840.113549.1.1.12" | "1.2.840.10045.4.3.3" => Hash::Sha384,
            "2.16.840.1.101.3.4.2.3" | "1.2.840.113549.1.1.13" | "1.2.840.10045.4.3.4" => Hash::Sha512,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Hash::Sha1 => "SHA-1",
            Hash::Sha256 => "SHA-256",
            Hash::Sha384 => "SHA-384",
            Hash::Sha512 => "SHA-512",
        }
    }

    /// Hash several slices as one message (a ByteRange has two parts).
    pub fn digest(self, parts: &[&[u8]]) -> Vec<u8> {
        fn run<D: Digest>(parts: &[&[u8]]) -> Vec<u8> {
            let mut h = D::new();
            for p in parts {
                h.update(p);
            }
            h.finalize().to_vec()
        }
        match self {
            Hash::Sha1 => run::<sha1::Sha1>(parts),
            Hash::Sha256 => run::<sha2::Sha256>(parts),
            Hash::Sha384 => run::<sha2::Sha384>(parts),
            Hash::Sha512 => run::<sha2::Sha512>(parts),
        }
    }

    /// The DER DigestInfo prefix for EMSA-PKCS1-v1_5 (RFC 8017, 9.2 note 1).
    fn digest_info_prefix(self) -> &'static [u8] {
        match self {
            Hash::Sha1 => &[0x30, 0x21, 0x30, 0x09, 0x06, 0x05, 0x2b, 0x0e, 0x03, 0x02, 0x1a, 0x05, 0x00, 0x04, 0x14],
            Hash::Sha256 => &[0x30, 0x31, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01, 0x05, 0x00, 0x04, 0x20],
            Hash::Sha384 => &[0x30, 0x41, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x02, 0x05, 0x00, 0x04, 0x30],
            Hash::Sha512 => &[0x30, 0x51, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x03, 0x05, 0x00, 0x04, 0x40],
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum PublicKey {
    Rsa { n: BigUint, e: BigUint },
    /// An uncompressed P-256 point.
    P256 { x: BigUint, y: BigUint },
    Unsupported(String),
}

impl PublicKey {
    pub fn describe(&self) -> String {
        match self {
            PublicKey::Rsa { n, .. } => format!("RSA {} bits", n.bits()),
            PublicKey::P256 { .. } => "ECDSA P-256".into(),
            PublicKey::Unsupported(s) => format!("unsupported key: {s}"),
        }
    }
}

/// RSASSA-PKCS1-v1_5 verification (RFC 8017, 8.2.2): m = s^e mod n, then
/// compare with 0x00 0x01 FF..FF 0x00 DigestInfo(hash).
pub fn rsa_verify(n: &BigUint, e: &BigUint, hash: Hash, digest: &[u8], sig: &[u8]) -> bool {
    let k = n.bits().div_ceil(8) as usize;
    if sig.len() != k {
        return false;
    }
    let s = BigUint::from_bytes_be(sig);
    if &s >= n {
        return false;
    }
    let m = s.modpow(e, n).to_bytes_be();
    let mut em = vec![0u8; k - m.len()];
    em.extend(m);
    let prefix = hash.digest_info_prefix();
    let t_len = prefix.len() + digest.len();
    if k < t_len + 11 {
        return false;
    }
    let mut expected = vec![0x00, 0x01];
    expected.extend(std::iter::repeat_n(0xFF, k - t_len - 3));
    expected.push(0x00);
    expected.extend_from_slice(prefix);
    expected.extend_from_slice(digest);
    em == expected
}

// ------------------------------------------------------------------ P-256

struct Curve {
    p: BigUint,
    a: BigUint,
    b: BigUint,
    n: BigUint,
    g: (BigUint, BigUint),
}

fn hex(s: &str) -> BigUint {
    BigUint::parse_bytes(s.as_bytes(), 16).expect("constant")
}

/// The P-256 domain parameters (SEC 2, secp256r1).
fn p256() -> Curve {
    let p = hex("ffffffff00000001000000000000000000000000ffffffffffffffffffffffff");
    Curve {
        a: &p - 3u32,
        b: hex("5ac635d8aa3a93e7b3ebbd55769886bc651d06b0cc53b0f63bce3c3e27d2604b"),
        n: hex("ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551"),
        g: (hex("6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296"), hex("4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5")),
        p,
    }
}

type Point = Option<(BigUint, BigUint)>;

impl Curve {
    fn sub(&self, x: &BigUint, y: &BigUint) -> BigUint {
        ((x + &self.p) - (y % &self.p)) % &self.p
    }

    fn inv(&self, x: &BigUint, m: &BigUint) -> BigUint {
        // The extended Euclidean algorithm; m is prime, so x has an inverse
        // unless it is 0, which callers rule out.
        x.modinv(m).unwrap_or_default()
    }

    fn on_curve(&self, x: &BigUint, y: &BigUint) -> bool {
        x < &self.p && y < &self.p && (y * y) % &self.p == ((x * x % &self.p) * x + &self.a * x + &self.b) % &self.p
    }

    fn add(&self, a: &Point, b: &Point) -> Point {
        let (Some((x1, y1)), Some((x2, y2))) = (a, b) else { return a.clone().or_else(|| b.clone()) };
        let p = &self.p;
        let l = if x1 == x2 {
            if (y1 + y2) % p == BigUint::ZERO {
                return None; // P + (-P)
            }
            // Doubling: (3x² + a) / 2y
            let num = (BigUint::from(3u32) * x1 * x1 + &self.a) % p;
            num * self.inv(&((BigUint::from(2u32) * y1) % p), p) % p
        } else {
            self.sub(y2, y1) * self.inv(&self.sub(x2, x1), p) % p
        };
        let x3 = self.sub(&self.sub(&(&l * &l % p), x1), x2);
        let y3 = self.sub(&(&l * self.sub(x1, &x3) % p), y1);
        Some((x3, y3))
    }

    fn mul(&self, k: &BigUint, pt: &Point) -> Point {
        let mut acc: Point = None;
        for i in (0..k.bits()).rev() {
            acc = self.add(&acc, &acc);
            if k.bit(i) {
                acc = self.add(&acc, pt);
            }
        }
        acc
    }
}

/// ECDSA verification on P-256 (SEC 1, 4.1.4) for a DER signature
/// SEQUENCE { r INTEGER, s INTEGER }.
pub fn p256_verify(qx: &BigUint, qy: &BigUint, digest: &[u8], sig_der: &[u8]) -> bool {
    let c = p256();
    let Ok(sig) = crate::der::parse_one(sig_der) else { return false };
    let Ok(parts) = sig.children() else { return false };
    let [r, s] = parts.as_slice() else { return false };
    let (Ok(r), Ok(s)) = (r.unsigned(), s.unsigned()) else { return false };
    let (r, s) = (BigUint::from_bytes_be(r), BigUint::from_bytes_be(s));
    if r == BigUint::ZERO || s == BigUint::ZERO || r >= c.n || s >= c.n || !c.on_curve(qx, qy) {
        return false;
    }
    // e: the leftmost 256 bits of the hash.
    let e = BigUint::from_bytes_be(&digest[..digest.len().min(32)]) % &c.n;
    let w = c.inv(&s, &c.n);
    let u1 = &e * &w % &c.n;
    let u2 = &r * &w % &c.n;
    let g = Some(c.g.clone());
    let q = Some((qx.clone(), qy.clone()));
    match c.add(&c.mul(&u1, &g), &c.mul(&u2, &q)) {
        Some((x, _)) => x % &c.n == r,
        None => false,
    }
}

/// Check a signature over `digest` with `key`.
pub fn verify(key: &PublicKey, hash: Hash, digest: &[u8], sig: &[u8]) -> Result<bool, String> {
    match key {
        PublicKey::Rsa { n, e } => Ok(rsa_verify(n, e, hash, digest, sig)),
        PublicKey::P256 { x, y } => Ok(p256_verify(x, y, digest, sig)),
        PublicKey::Unsupported(s) => Err(format!("cannot check signatures made with {s}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generator_is_on_the_curve_and_has_order_n() {
        let c = p256();
        assert!(c.on_curve(&c.g.0, &c.g.1));
        // n * G is the point at infinity; (n - 1) * G is -G.
        let g = Some(c.g.clone());
        assert_eq!(c.mul(&c.n, &g), None);
        let minus = c.mul(&(&c.n - 1u32), &g).unwrap();
        assert_eq!(minus.0, c.g.0);
        assert_eq!(minus.1, &c.p - &c.g.1);
    }

    #[test]
    fn digests() {
        assert_eq!(Hash::Sha256.digest(&[b"ab", b"c"]), Hash::Sha256.digest(&[b"abc"]));
        assert_eq!(Hash::Sha1.digest(&[b"abc"])[..4], [0xa9, 0x99, 0x3e, 0x36]);
    }
}
