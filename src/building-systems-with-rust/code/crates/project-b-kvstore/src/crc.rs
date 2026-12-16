//! Pure-Rust IEEE 802.3 CRC32 checksum for `kvstore` records.
//!
//! Uses a compile-time 256-entry lookup table for the reflected IEEE polynomial
//! `0xEDB8_8320`. CRC32 detects accidental bit rot and torn writes cleanly at
//! high speed, but is **not** a cryptographic MAC.

#![forbid(unsafe_code)]

const IEEE_POLY: u32 = 0xEDB8_8320;

const CRC32_TABLE: [u32; 256] = {
    let mut table = [0_u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut crc = i as u32;
        let mut bit = 0;
        while bit < 8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ IEEE_POLY;
            } else {
                crc >>= 1;
            }
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
};

/// Incremental IEEE CRC32 hasher.
#[derive(Clone, Copy, Debug)]
pub struct Crc32 {
    state: u32,
}

impl Crc32 {
    /// Creates a new CRC32 hasher initialized to `0xFFFF_FFFF`.
    pub const fn new() -> Self {
        Self { state: 0xFFFF_FFFF }
    }

    /// Feeds `bytes` into the running CRC32 state.
    pub fn update(&mut self, bytes: &[u8]) {
        let mut crc = self.state;
        for &byte in bytes {
            let idx = ((crc ^ u32::from(byte)) & 0xFF) as usize;
            crc = (crc >> 8) ^ CRC32_TABLE[idx];
        }
        self.state = crc;
    }

    /// Returns the finalized IEEE CRC32 checksum.
    pub const fn finalize(self) -> u32 {
        !self.state
    }
}

impl Default for Crc32 {
    fn default() -> Self {
        Self::new()
    }
}

/// Computes the IEEE CRC32 checksum of `bytes` in a single pass.
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut hasher = Crc32::new();
    hasher.update(bytes);
    hasher.finalize()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_standard_ieee_check_vector_and_streaming() {
        assert_eq!(crc32(b""), 0x0000_0000);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);

        let mut streaming = Crc32::new();
        streaming.update(b"1234");
        streaming.update(b"56789");
        assert_eq!(streaming.finalize(), 0xCBF4_3926);
    }

    #[test]
    fn detects_single_bit_flip() {
        let mut msg = *b"kvstore record payload";
        let orig = crc32(&msg);
        msg[11] ^= 0x04;
        assert_ne!(crc32(&msg), orig);
    }
}
