//! 18.4 Compact binary formats: LEB128 varints, ZigZag signed encoding,
//! and `postcard` vs JSON size comparison.

use serde::{Deserialize, Serialize};

/// Encodes an unsigned 64-bit integer as an unsigned LEB128 varint
/// (7 payload bits per byte, MSB = 1 while more bytes follow).
pub fn encode_varint_u64(mut value: u64, out: &mut Vec<u8>) {
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

/// Decodes a canonical unsigned LEB128 `u64` varint, rejecting truncated
/// inputs, shift overflow (> 10 bytes or 10th byte > 1), and non-canonical
/// overlong encodings.
pub fn decode_varint_u64(bytes: &[u8]) -> Result<(u64, &[u8]), VarintError> {
    let mut acc: u64 = 0;
    for (idx, &byte) in bytes.iter().enumerate() {
        if idx == 9 && byte > 1 {
            return Err(VarintError::Overflow);
        }
        if idx > 0 && byte == 0 {
            return Err(VarintError::NonCanonical);
        }
        let low = u64::from(byte & 0x7F);
        acc |= low << (idx * 7);
        if byte & 0x80 == 0 {
            return Ok((acc, &bytes[idx + 1..]));
        }
        if idx == 9 {
            return Err(VarintError::Overflow);
        }
    }
    Err(VarintError::Truncated)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VarintError {
    Truncated,
    Overflow,
    NonCanonical,
}

/// Maps signed integers to unsigned integers so small negative numbers stay
/// tiny in varint encoding: `0 -> 0`, `-1 -> 1`, `1 -> 2`, `-2 -> 3`, ...
pub const fn zigzag_encode(n: i64) -> u64 {
    ((n << 1) ^ (n >> 63)) as u64
}

/// Inverse of [`zigzag_encode`].
pub const fn zigzag_decode(n: u64) -> i64 {
    ((n >> 1) as i64) ^ (-((n & 1) as i64))
}

/// Sample telemetry event used to compare JSON, `postcard`, and manual fixed binary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelemetryEvent {
    pub timestamp_ms: u64,
    pub node_id: u32,
    pub latency_delta_us: i64,
    pub ok: bool,
    pub path: String,
}

impl TelemetryEvent {
    pub fn to_json(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("TelemetryEvent is always valid JSON")
    }

    pub fn to_postcard(&self) -> Vec<u8> {
        postcard::to_allocvec(self).expect("TelemetryEvent always encodes with postcard")
    }

    pub fn to_manual_binary(&self) -> Vec<u8> {
        let path_bytes = self.path.as_bytes();
        let path_len = u16::try_from(path_bytes.len()).expect("path fits in u16");
        let mut out = Vec::with_capacity(8 + 4 + 8 + 1 + 2 + path_bytes.len());
        out.extend_from_slice(&self.timestamp_ms.to_le_bytes());
        out.extend_from_slice(&self.node_id.to_le_bytes());
        out.extend_from_slice(&self.latency_delta_us.to_le_bytes());
        out.push(u8::from(self.ok));
        out.extend_from_slice(&path_len.to_le_bytes());
        out.extend_from_slice(path_bytes);
        out
    }

    pub fn from_manual_binary(bytes: &[u8]) -> Option<Self> {
        let (ts, rest) = bytes.split_first_chunk::<8>()?;
        let (node, rest) = rest.split_first_chunk::<4>()?;
        let (delta, rest) = rest.split_first_chunk::<8>()?;
        let ([ok_byte], rest) = rest.split_first_chunk::<1>()?;
        let ok = match ok_byte {
            0 => false,
            1 => true,
            _ => return None,
        };
        let (plen, rest) = rest.split_first_chunk::<2>()?;
        let path_len = usize::from(u16::from_le_bytes(*plen));
        let (path_bytes, tail) = rest.split_at_checked(path_len)?;
        if !tail.is_empty() {
            return None;
        }
        let path = std::str::from_utf8(path_bytes).ok()?.to_owned();
        Some(Self {
            timestamp_ms: u64::from_le_bytes(*ts),
            node_id: u32::from_le_bytes(*node),
            latency_delta_us: i64::from_le_bytes(*delta),
            ok,
            path,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leb128_and_zigzag_keep_small_values_compact() {
        for value in [0_u64, 1, 127, 128, 300, 16_383, 16_384, u64::MAX] {
            let mut buf = Vec::new();
            encode_varint_u64(value, &mut buf);
            let (decoded, rest) = decode_varint_u64(&buf).unwrap();
            assert_eq!(decoded, value);
            assert!(rest.is_empty());
        }

        // 300 = 0b10_0101100 -> low 7 bits 0x2C | 0x80 = 0xAC, high bits 0x02.
        let mut buf = Vec::new();
        encode_varint_u64(300, &mut buf);
        assert_eq!(buf, [0xAC, 0x02]);

        // Overlong encoding of 0 ([0x80, 0x00]) is rejected.
        assert_eq!(
            decode_varint_u64(&[0x80, 0x00]),
            Err(VarintError::NonCanonical)
        );

        // ZigZag keeps small negatives tiny: -1 -> 1 (1 byte instead of 10).
        assert_eq!(zigzag_encode(0), 0);
        assert_eq!(zigzag_encode(-1), 1);
        assert_eq!(zigzag_encode(1), 2);
        assert_eq!(zigzag_encode(-2), 3);
        for signed in [i64::MIN, -1_000, -2, -1, 0, 1, 2, 1_000, i64::MAX] {
            assert_eq!(zigzag_decode(zigzag_encode(signed)), signed);
        }
    }

    #[test]
    fn postcard_and_manual_binary_shrink_payload_compared_to_json() {
        let ev = TelemetryEvent {
            timestamp_ms: 1_700_000_000_000,
            node_id: 7,
            latency_delta_us: -12,
            ok: true,
            path: "/v1/kv/get".into(),
        };
        let json = ev.to_json();
        let pc = ev.to_postcard();
        let manual = ev.to_manual_binary();

        assert!(pc.len() < manual.len());
        assert!(manual.len() < json.len());

        let from_json: TelemetryEvent = serde_json::from_slice(&json).unwrap();
        let from_pc: TelemetryEvent = postcard::from_bytes(&pc).unwrap();
        let from_manual = TelemetryEvent::from_manual_binary(&manual).unwrap();
        assert_eq!(from_json, ev);
        assert_eq!(from_pc, ev);
        assert_eq!(from_manual, ev);
    }
}
