//! 18.5 Parsing untrusted binary input safely: hard caps, checked bounds,
//! recursion depth limits, and CRC32 integrity verification.

/// Hard limits applied before any heap allocation or recursive descent.
pub const MAX_FRAME_LEN: usize = 64 * 1024;
pub const MAX_NESTING_DEPTH: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UntrustedError {
    Truncated,
    LengthExceedsLimit { declared: usize, max: usize },
    LengthExceedsInput { declared: usize, remaining: usize },
    DepthExceeded { max: usize },
    UnknownTag(u8),
    ChecksumMismatch { expected: u32, actual: u32 },
}

/// IEEE 802.3 CRC32 (polynomial `0xEDB8_8320`) for detecting accidental
/// corruption or torn writes. Not a cryptographic MAC!
pub fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Encodes a checksummed frame: `[u32_le len][payload][u32_le crc32(len + payload)]`.
pub fn encode_checked_frame(payload: &[u8]) -> Result<Vec<u8>, UntrustedError> {
    if payload.len() > MAX_FRAME_LEN {
        return Err(UntrustedError::LengthExceedsLimit {
            declared: payload.len(),
            max: MAX_FRAME_LEN,
        });
    }
    let len = u32::try_from(payload.len()).expect("MAX_FRAME_LEN fits in u32");
    let mut out = Vec::with_capacity(4 + payload.len() + 4);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(payload);
    let checksum = crc32_ieee(&out);
    out.extend_from_slice(&checksum.to_le_bytes());
    Ok(out)
}

/// Decodes a checksummed frame without trusting the declared length to
/// pre-allocate memory: validates cap, remaining bytes, and CRC32 first.
pub fn decode_checked_frame(input: &[u8]) -> Result<&[u8], UntrustedError> {
    let (len_bytes, rest) = input
        .split_first_chunk::<4>()
        .ok_or(UntrustedError::Truncated)?;
    let declared = usize::try_from(u32::from_le_bytes(*len_bytes)).map_err(|_| {
        UntrustedError::LengthExceedsLimit {
            declared: usize::MAX,
            max: MAX_FRAME_LEN,
        }
    })?;

    if declared > MAX_FRAME_LEN {
        return Err(UntrustedError::LengthExceedsLimit {
            declared,
            max: MAX_FRAME_LEN,
        });
    }
    let needed = declared.checked_add(4).ok_or(UntrustedError::Truncated)?;
    if rest.len() < needed {
        return Err(UntrustedError::LengthExceedsInput {
            declared,
            remaining: rest.len(),
        });
    }

    let (payload, tail) = rest.split_at(declared);
    let (crc_bytes, _) = tail
        .split_first_chunk::<4>()
        .ok_or(UntrustedError::Truncated)?;
    let expected = u32::from_le_bytes(*crc_bytes);
    let actual = crc32_ieee(&input[..4 + declared]);
    if actual != expected {
        return Err(UntrustedError::ChecksumMismatch { expected, actual });
    }
    Ok(payload)
}

/// Nested TLV value parsed with an explicit recursion-depth budget so a
/// hostile deeply nested packet cannot overflow the call stack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TlvValue<'a> {
    Bytes(&'a [u8]),
    List(Vec<TlvValue<'a>>),
}

pub fn decode_tlv(input: &[u8]) -> Result<TlvValue<'_>, UntrustedError> {
    let (val, rest) = decode_tlv_inner(input, MAX_NESTING_DEPTH)?;
    if !rest.is_empty() {
        return Err(UntrustedError::Truncated);
    }
    Ok(val)
}

fn decode_tlv_inner(
    input: &[u8],
    depth_left: usize,
) -> Result<(TlvValue<'_>, &[u8]), UntrustedError> {
    let ([tag], rest) = input
        .split_first_chunk::<1>()
        .ok_or(UntrustedError::Truncated)?;
    let (len_bytes, rest) = rest
        .split_first_chunk::<2>()
        .ok_or(UntrustedError::Truncated)?;
    let len = usize::from(u16::from_le_bytes(*len_bytes));
    let (body, after) = rest
        .split_at_checked(len)
        .ok_or(UntrustedError::LengthExceedsInput {
            declared: len,
            remaining: rest.len(),
        })?;

    match tag {
        1 => Ok((TlvValue::Bytes(body), after)),
        2 => {
            if depth_left == 0 {
                return Err(UntrustedError::DepthExceeded {
                    max: MAX_NESTING_DEPTH,
                });
            }
            let mut items = Vec::new();
            let mut cursor = body;
            while !cursor.is_empty() {
                let (item, next) = decode_tlv_inner(cursor, depth_left - 1)?;
                items.push(item);
                cursor = next;
            }
            Ok((TlvValue::List(items), after))
        }
        other => Err(UntrustedError::UnknownTag(*other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_matches_standard_ieee_check_vector() {
        assert_eq!(crc32_ieee(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn length_bomb_and_single_bit_flip_are_rejected_before_allocating() {
        // Malicious 4 GiB length prefix in an 8-byte buffer.
        let bomb = [0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(
            decode_checked_frame(&bomb),
            Err(UntrustedError::LengthExceedsLimit {
                declared: u32::MAX as usize,
                max: MAX_FRAME_LEN,
            })
        );

        let mut frame = encode_checked_frame(b"hello world").unwrap();
        assert_eq!(decode_checked_frame(&frame), Ok(b"hello world".as_slice()));

        // Flip 1 bit in the payload.
        frame[6] ^= 0x01;
        assert!(matches!(
            decode_checked_frame(&frame),
            Err(UntrustedError::ChecksumMismatch { .. })
        ));
    }

    #[test]
    fn tlv_depth_bomb_stops_at_max_nesting_depth() {
        // Wrap a byte leaf in MAX_NESTING_DEPTH + 2 nested lists.
        let mut raw = vec![1_u8, 2, 0, b'o', b'k'];
        for _ in 0..=(MAX_NESTING_DEPTH + 1) {
            let len = u16::try_from(raw.len()).unwrap().to_le_bytes();
            let mut wrapped = Vec::with_capacity(3 + raw.len());
            wrapped.push(2);
            wrapped.extend_from_slice(&len);
            wrapped.extend_from_slice(&raw);
            raw = wrapped;
        }
        assert_eq!(
            decode_tlv(&raw),
            Err(UntrustedError::DepthExceeded {
                max: MAX_NESTING_DEPTH,
            })
        );
    }
}
