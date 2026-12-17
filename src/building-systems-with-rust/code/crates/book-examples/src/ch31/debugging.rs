//! Section 31.6: Debugging, `#[track_caller]`, backtraces, and core-dump prep.

use std::panic::Location;

/// Structured packet header used in the `rust-lldb` inspection walkthrough.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketHeader {
    pub version: u8,
    pub flags: u8,
    pub sequence: u16,
    pub payload_len: u32,
}

/// Decodes an 8-byte big-endian header, using `#[inline(never)]` so a debugger
/// breakpoint (`b decode_packet_header`) always resolves to a concrete frame.
#[inline(never)]
pub fn decode_packet_header(bytes: &[u8]) -> Option<PacketHeader> {
    if bytes.len() < 8 {
        return None;
    }
    Some(PacketHeader {
        version: bytes[0],
        flags: bytes[1],
        sequence: u16::from_be_bytes([bytes[2], bytes[3]]),
        payload_len: u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
    })
}

/// Assertion helper annotated with `#[track_caller]` so failure reports point
/// to the *caller's* line instead of the helper's internal body.
#[track_caller]
pub fn require_in_range(value: u64, min: u64, max: u64) -> Result<u64, String> {
    if (min..=max).contains(&value) {
        Ok(value)
    } else {
        let caller = Location::caller();
        Err(format!(
            "value {value} outside [{min}, {max}] at {}:{}",
            caller.file(),
            caller.line()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_packet_header_parses_big_endian_fields() {
        let raw = [2u8, 0x05, 0x01, 0x2C, 0x00, 0x00, 0x04, 0x00];
        let hdr = decode_packet_header(&raw).unwrap();
        assert_eq!(
            hdr,
            PacketHeader {
                version: 2,
                flags: 0x05,
                sequence: 300,
                payload_len: 1024,
            }
        );
        assert!(decode_packet_header(&raw[..7]).is_none());
    }

    #[test]
    fn track_caller_reports_call_site_not_helper_body() {
        let call_line = line!() + 1;
        let err = require_in_range(999, 1, 100).unwrap_err();
        assert!(
            err.contains(&format!(":{call_line}")),
            "expected call site line {call_line}, got: {err}"
        );
    }
}
