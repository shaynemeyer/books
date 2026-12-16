//! 18.1 Endianness and byte order.

/// Encodes a 32-bit integer in explicit big-endian (network) and little-endian
/// byte orders.
pub fn encode_both_orders(value: u32) -> ([u8; 4], [u8; 4]) {
    (value.to_be_bytes(), value.to_le_bytes())
}

/// Encodes a small network packet header in big-endian (network byte order):
/// `[u16 version][u16 flags][u32 sequence][f64 metric_le_bits_be]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WireHeader {
    pub version: u16,
    pub flags: u16,
    pub sequence: u32,
    pub sample: f64,
}

impl WireHeader {
    pub const SIZE: usize = 16;

    pub fn to_be_bytes(self) -> [u8; Self::SIZE] {
        let mut out = [0_u8; Self::SIZE];
        out[0..2].copy_from_slice(&self.version.to_be_bytes());
        out[2..4].copy_from_slice(&self.flags.to_be_bytes());
        out[4..8].copy_from_slice(&self.sequence.to_be_bytes());
        out[8..16].copy_from_slice(&self.sample.to_bits().to_be_bytes());
        out
    }

    pub fn from_be_bytes(bytes: [u8; Self::SIZE]) -> Self {
        Self {
            version: u16::from_be_bytes([bytes[0], bytes[1]]),
            flags: u16::from_be_bytes([bytes[2], bytes[3]]),
            sequence: u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
            sample: f64::from_bits(u64::from_be_bytes([
                bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14],
                bytes[15],
            ])),
        }
    }
}

/// Returns the compile-time target endianness string (`"little"` or `"big"`).
pub const fn host_endianness() -> &'static str {
    if cfg!(target_endian = "little") {
        "little"
    } else {
        "big"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_and_little_endian_byte_layouts_are_exact_reverses() {
        let (be, le) = encode_both_orders(0x1234_5678);
        assert_eq!(be, [0x12, 0x34, 0x56, 0x78]);
        assert_eq!(le, [0x78, 0x56, 0x34, 0x12]);
        assert_eq!(u32::from_be_bytes(be), 0x1234_5678);
        assert_eq!(u32::from_le_bytes(le), 0x1234_5678);
        assert_eq!(0x1234_5678_u32.swap_bytes(), 0x7856_3412);
    }

    #[test]
    fn wire_header_round_trips_independently_of_host_endianness() {
        let hdr = WireHeader {
            version: 1,
            flags: 0x0081,
            sequence: 0x0102_0304,
            sample: 42.5,
        };
        let wire = hdr.to_be_bytes();
        assert_eq!(
            &wire[0..8],
            &[0x00, 0x01, 0x00, 0x81, 0x01, 0x02, 0x03, 0x04]
        );
        assert_eq!(WireHeader::from_be_bytes(wire), hdr);
        assert!(matches!(host_endianness(), "little" | "big"));
    }
}
