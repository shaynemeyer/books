//! Section 28.3: Buffer safety, bounds checking, and panic-free untrusted parsing.

#![forbid(unsafe_code)]

use std::io::{self, Read};

/// Structured error from panic-free binary frame parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    TruncatedHeader,
    TruncatedBody { expected: usize, available: usize },
    TooManyFrames { max_frames: usize },
    PayloadTooLarge { len: usize, max_payload: usize },
}

/// One decoded Tag-Length-Value frame borrowing directly from the input buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TlvFrame<'a> {
    pub tag: u8,
    pub payload: &'a [u8],
}

/// Parses a sequence of `[tag: u8][len: u16 LE][payload: len bytes]` frames
/// without a single panicking slice index (`buf[i]` or `buf[a..b]`).
///
/// Uses `split_at_checked` (stabilized in Rust 1.80) and enforces explicit
/// per-frame payload and frame-count budgets.
pub fn parse_tlv_frames<'a>(
    mut input: &'a [u8],
    max_frames: usize,
    max_payload: usize,
) -> Result<Vec<TlvFrame<'a>>, FrameError> {
    let mut frames = Vec::new();
    while !input.is_empty() {
        if frames.len() >= max_frames {
            return Err(FrameError::TooManyFrames { max_frames });
        }
        let Some((hdr, rest)) = input.split_at_checked(3) else {
            return Err(FrameError::TruncatedHeader);
        };
        let tag = hdr[0];
        let len = usize::from(u16::from_le_bytes([hdr[1], hdr[2]]));
        if len > max_payload {
            return Err(FrameError::PayloadTooLarge { len, max_payload });
        }
        let Some((payload, next)) = rest.split_at_checked(len) else {
            return Err(FrameError::TruncatedBody {
                expected: len,
                available: rest.len(),
            });
        };
        frames.push(TlvFrame { tag, payload });
        input = next;
    }
    Ok(frames)
}

/// Reads at most `limit` bytes from `reader`, returning `ErrorKind::InvalidData`
/// if the stream produces even one byte beyond `limit`.
///
/// Defends against decompression bombs and unbounded HTTP/RPC bodies without
/// ever allocating more than `limit + 1` bytes.
pub fn read_bounded(reader: impl Read, limit: usize) -> io::Result<Vec<u8>> {
    let cap_plus_one = u64::try_from(limit)
        .ok()
        .and_then(|n| n.checked_add(1))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "limit overflow"))?;
    let mut buf = Vec::new();
    reader.take(cap_plus_one).read_to_end(&mut buf)?;
    if buf.len() > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("input exceeds maximum allowed {limit} bytes"),
        ));
    }
    Ok(buf)
}

/// Bounds-check-elimination friendly sum of little-endian `u32` words using
/// `as_chunks::<4>()` rather than manual `buf[i..i+4]` indexing.
pub fn sum_le_u32_words(bytes: &[u8]) -> (u64, usize) {
    let (chunks, remainder) = bytes.as_chunks::<4>();
    let sum = chunks.iter().fold(0_u64, |acc, chunk| {
        acc.wrapping_add(u64::from(u32::from_le_bytes(*chunk)))
    });
    (sum, remainder.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tlv_parser_handles_valid_and_adversarial_buffers_without_panicking() {
        let valid = [1_u8, 3, 0, b'a', b'b', b'c', 2, 0, 0];
        let frames = parse_tlv_frames(&valid, 8, 64).unwrap();
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].tag, 1);
        assert_eq!(frames[0].payload, b"abc");
        assert_eq!(frames[1].tag, 2);
        assert!(frames[1].payload.is_empty());

        // Truncated header
        assert_eq!(
            parse_tlv_frames(&[1, 2], 8, 64),
            Err(FrameError::TruncatedHeader)
        );
        // Length claims 500 bytes, only 2 present
        assert_eq!(
            parse_tlv_frames(&[1, 0xF4, 0x01, b'x', b'y'], 8, 1024),
            Err(FrameError::TruncatedBody {
                expected: 500,
                available: 2,
            })
        );
        // Payload cap exceeded
        assert_eq!(
            parse_tlv_frames(&[1, 0x00, 0x01], 8, 64),
            Err(FrameError::PayloadTooLarge {
                len: 256,
                max_payload: 64,
            })
        );
        // Too many frames
        let three_empty = [1, 0, 0, 2, 0, 0, 3, 0, 0];
        assert_eq!(
            parse_tlv_frames(&three_empty, 2, 64),
            Err(FrameError::TooManyFrames { max_frames: 2 })
        );
    }

    #[test]
    fn read_bounded_rejects_oversized_streams_before_oom() {
        let ok_data = [b'x'; 16];
        assert_eq!(read_bounded(&ok_data[..], 16).unwrap().len(), 16);

        let bomb = vec![b'x'; 10_000];
        let err = read_bounded(&bomb[..], 16).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn chunks_exact_sums_words_and_reports_trailing_bytes() {
        let mut data = Vec::new();
        data.extend_from_slice(&10_u32.to_le_bytes());
        data.extend_from_slice(&25_u32.to_le_bytes());
        data.push(0xFF);
        assert_eq!(sum_le_u32_words(&data), (35, 1));
    }
}
