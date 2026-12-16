//! 19.5 Protocol implementation strategies: sans-I/O incremental framing
//! decoupled from socket transport.

/// Hard cap on a single length-prefixed frame (64 KiB) to prevent OOM bombs.
pub const MAX_FRAME_BYTES: usize = 64 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrameError {
    FrameTooLarge { len: usize, max: usize },
}

/// Pure, sans-I/O incremental decoder for big-endian length-prefixed frames:
/// `[u32_be len][payload]`.
///
/// Works identically whether fed from a blocking `TcpStream`, a nonblocking
/// `mio` connection, or a unit test feeding 1 byte at a time.
#[derive(Default)]
pub struct LengthPrefixedDecoder {
    buf: Vec<u8>,
}

impl LengthPrefixedDecoder {
    pub fn push(&mut self, chunk: &[u8]) {
        self.buf.extend_from_slice(chunk);
    }

    /// Attempts to extract the next complete frame without blocking.
    ///
    /// Returns `Ok(None)` when more bytes are still needed from the socket.
    pub fn next_frame(&mut self) -> Result<Option<Vec<u8>>, FrameError> {
        let Some((len_bytes, rest)) = self.buf.split_first_chunk::<4>() else {
            return Ok(None);
        };
        let len = usize::try_from(u32::from_be_bytes(*len_bytes)).unwrap_or(usize::MAX);
        if len > MAX_FRAME_BYTES {
            return Err(FrameError::FrameTooLarge {
                len,
                max: MAX_FRAME_BYTES,
            });
        }
        if rest.len() < len {
            return Ok(None);
        }
        let payload = rest[..len].to_vec();
        self.buf.drain(..4 + len);
        Ok(Some(payload))
    }
}

pub fn encode_length_prefixed(payload: &[u8]) -> Result<Vec<u8>, FrameError> {
    if payload.len() > MAX_FRAME_BYTES {
        return Err(FrameError::FrameTooLarge {
            len: payload.len(),
            max: MAX_FRAME_BYTES,
        });
    }
    let len = u32::try_from(payload.len()).expect("MAX_FRAME_BYTES fits in u32");
    let mut out = Vec::with_capacity(4 + payload.len());
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incremental_decoder_handles_one_byte_trickle_and_coalesced_frames() {
        let mut wire = encode_length_prefixed(b"SET k v").unwrap();
        wire.extend_from_slice(&encode_length_prefixed(b"GET k").unwrap());

        let mut dec = LengthPrefixedDecoder::default();
        let mut frames = Vec::new();
        for &byte in &wire {
            dec.push(&[byte]);
            while let Some(frame) = dec.next_frame().unwrap() {
                frames.push(frame);
            }
        }
        assert_eq!(frames, vec![b"SET k v".to_vec(), b"GET k".to_vec()]);
    }

    #[test]
    fn decoder_rejects_oversized_frame_before_buffering_body() {
        let mut dec = LengthPrefixedDecoder::default();
        dec.push(&u32::MAX.to_be_bytes());
        assert_eq!(
            dec.next_frame(),
            Err(FrameError::FrameTooLarge {
                len: u32::MAX as usize,
                max: MAX_FRAME_BYTES,
            })
        );
    }
}
