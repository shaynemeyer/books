//! Section 28.6: Cryptographic API usage, constant-time comparison,
//! volatile zeroization, HMAC-SHA256, and nonce-reuse hazards.
//!
//! Educational implementations illustrating cryptographic API invariants.
//! In production systems, reach for audited crates (`ring`, `aws-lc-rs`,
//! RustCrypto `hmac`/`sha2`/`chacha20poly1305`/`aes-gcm`, `subtle`, `zeroize`).

use std::hint::black_box;
use std::ptr;
use std::sync::atomic::{Ordering, compiler_fence};

// FIPS 180-4 SHA-256 initial state and round constants.
const H0: [u32; 8] = [
    0x6a09_e667,
    0xbb67_ae85,
    0x3c6e_f372,
    0xa54f_f53a,
    0x510e_527f,
    0x9b05_688c,
    0x1f83_d9ab,
    0x5be0_cd19,
];

const K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// Computes the FIPS 180-4 SHA-256 digest of `data`.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut state = H0;
    let bit_len = (data.len() as u64) * 8;

    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    let (blocks, _) = padded.as_chunks::<64>();
    for block in blocks {
        let mut w = [0_u32; 64];
        let (words, _) = block.as_chunks::<4>();
        for (dst, word) in w[..16].iter_mut().zip(words) {
            *dst = u32::from_be_bytes(*word);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        let vals = [a, b, c, d, e, f, g, h];
        for (s, v) in state.iter_mut().zip(vals) {
            *s = s.wrapping_add(v);
        }
    }

    let mut out = [0_u8; 32];
    for (i, word) in state.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// Computes RFC 2104 HMAC-SHA256(key, message).
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut key_block = [0_u8; 64];
    if key.len() > 64 {
        let digest = sha256(key);
        key_block[..32].copy_from_slice(&digest);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36_u8; 64];
    let mut opad = [0x5c_u8; 64];
    for i in 0..64 {
        ipad[i] ^= key_block[i];
        opad[i] ^= key_block[i];
    }

    let mut inner = Vec::with_capacity(64 + message.len());
    inner.extend_from_slice(&ipad);
    inner.extend_from_slice(message);
    let inner_hash = sha256(&inner);

    let mut outer = [0_u8; 96];
    outer[..64].copy_from_slice(&opad);
    outer[64..].copy_from_slice(&inner_hash);
    let tag = sha256(&outer);

    // Wipe temporary key material before returning.
    zeroize_slice(&mut key_block);
    zeroize_slice(&mut ipad);
    zeroize_slice(&mut opad);
    tag
}

/// Constant-time fixed-length byte-array comparison (pedagogical model of
/// `subtle::ConstantTimeEq`).
///
/// Accumulates XOR differences across all bytes without short-circuiting on
/// the first mismatch. Production code should use `subtle::ConstantTimeEq`
/// because Rust/LLVM offer no language-level guarantee against compiler
/// timing transformations (even with `core::hint::black_box`).
pub fn constant_time_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff: u8 = 0;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    black_box(diff) == 0
}

/// Verifies an HMAC-SHA256 authentication tag without short-circuiting.
pub fn verify_hmac_sha256(key: &[u8], message: &[u8], expected_tag: &[u8; 32]) -> bool {
    let computed = hmac_sha256(key, message);
    constant_time_eq_32(&computed, expected_tag)
}

/// Overwrites every byte of `buf` with `0` using `ptr::write_volatile` followed
/// by `compiler_fence(Ordering::SeqCst)` so dead-store elimination cannot
/// remove the wipe (the same core technique used by the `zeroize` crate).
pub fn zeroize_slice(buf: &mut [u8]) {
    for slot in buf.iter_mut() {
        // SAFETY: `slot` is a valid, aligned, uniquely borrowed `&mut u8`.
        unsafe {
            ptr::write_volatile(slot, 0);
        }
    }
    compiler_fence(Ordering::SeqCst);
}

/// Secret byte buffer that wipes its heap storage automatically on `Drop`
/// and redacts its contents in `Debug` output so secrets never leak to logs.
pub struct SecretBuffer {
    bytes: Vec<u8>,
}

impl SecretBuffer {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl std::fmt::Debug for SecretBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SecretBuffer([REDACTED; {} bytes])", self.bytes.len())
    }
}

impl Drop for SecretBuffer {
    fn drop(&mut self) {
        zeroize_slice(&mut self.bytes);
    }
}

/// Demonstrates why reusing a nonce in a stream cipher or CTR-mode AEAD
/// (`AES-GCM` / `ChaCha20-Poly1305`) cancels the keystream completely:
/// `(p1 ^ keystream) ^ (p2 ^ keystream) == p1 ^ p2`.
pub fn xor_bytes(a: &[u8], b: &[u8]) -> Vec<u8> {
    a.iter().zip(b.iter()).map(|(&x, &y)| x ^ y).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to_hex(bytes: &[u8]) -> String {
        let mut s = String::with_capacity(bytes.len() * 2);
        for b in bytes {
            use std::fmt::Write;
            let _ = write!(s, "{b:02x}");
        }
        s
    }

    #[test]
    fn hmac_sha256_matches_rfc_4231_test_cases_1_and_2() {
        // RFC 4231 Section 4.2, Test Case 1
        let key1 = [0x0b_u8; 20];
        let tag1 = hmac_sha256(&key1, b"Hi There");
        assert_eq!(
            to_hex(&tag1),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
        assert!(verify_hmac_sha256(&key1, b"Hi There", &tag1));

        // Flipping any bit in message or tag fails verification.
        assert!(!verify_hmac_sha256(&key1, b"Hi Therd", &tag1));
        let mut forged = tag1;
        forged[31] ^= 0x01;
        assert!(!verify_hmac_sha256(&key1, b"Hi There", &forged));

        // RFC 4231 Section 4.3, Test Case 2
        let tag2 = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        assert_eq!(
            to_hex(&tag2),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn secret_buffer_redacts_debug_and_zeroizes_on_wipe() {
        let mut raw = b"super-secret-api-key".to_vec();
        zeroize_slice(&mut raw);
        assert!(raw.iter().all(|&b| b == 0));

        let secret = SecretBuffer::new(b"top-secret".to_vec());
        assert_eq!(secret.as_bytes(), b"top-secret");
        let rendered = format!("{secret:?}");
        assert!(!rendered.contains("top-secret"));
        assert!(rendered.contains("REDACTED"));
    }

    #[test]
    fn nonce_reuse_cancels_keystream_and_leaks_plaintext_xor() {
        let keystream = sha256(b"key||reused-nonce");
        let p1 = b"TRANSFER 0010 USD TO ALICE      ";
        let p2 = b"TRANSFER 9999 USD TO MALLORY    ";
        let c1 = xor_bytes(p1, &keystream);
        let c2 = xor_bytes(p2, &keystream);

        // An attacker with only c1 and c2 recovers p1 ^ p2 immediately!
        assert_eq!(xor_bytes(&c1, &c2), xor_bytes(p1, p2));
    }
}
