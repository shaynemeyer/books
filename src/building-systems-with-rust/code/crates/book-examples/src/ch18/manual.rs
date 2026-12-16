//! 18.2 Manual binary parsing with a zero-copy, panic-free `ByteReader`.

/// Errors produced while decoding a framed binary message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    UnexpectedEof {
        offset: usize,
        needed: usize,
        remaining: usize,
    },
    BadMagic([u8; 4]),
    UnsupportedVersion(u8),
    InvalidUtf8 {
        offset: usize,
    },
    TrailingBytes(usize),
}

/// Zero-copy cursor over a borrowed byte slice using checked slice splits.
pub struct ByteReader<'a> {
    buf: &'a [u8],
    offset: usize,
}

impl<'a> ByteReader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, offset: 0 }
    }

    pub fn offset(&self) -> usize {
        self.offset
    }

    pub fn remaining(&self) -> usize {
        self.buf.len()
    }

    pub fn read_array<const N: usize>(&mut self) -> Result<[u8; N], ParseError> {
        let (&chunk, rest) =
            self.buf
                .split_first_chunk::<N>()
                .ok_or(ParseError::UnexpectedEof {
                    offset: self.offset,
                    needed: N,
                    remaining: self.buf.len(),
                })?;
        self.buf = rest;
        self.offset += N;
        Ok(chunk)
    }

    pub fn read_u8(&mut self) -> Result<u8, ParseError> {
        Ok(self.read_array::<1>()?[0])
    }

    pub fn read_u16_le(&mut self) -> Result<u16, ParseError> {
        Ok(u16::from_le_bytes(self.read_array::<2>()?))
    }

    pub fn read_u32_le(&mut self) -> Result<u32, ParseError> {
        Ok(u32::from_le_bytes(self.read_array::<4>()?))
    }

    pub fn read_bytes(&mut self, len: usize) -> Result<&'a [u8], ParseError> {
        let (head, rest) = self
            .buf
            .split_at_checked(len)
            .ok_or(ParseError::UnexpectedEof {
                offset: self.offset,
                needed: len,
                remaining: self.buf.len(),
            })?;
        self.buf = rest;
        self.offset += len;
        Ok(head)
    }

    pub fn read_str(&mut self, len: usize) -> Result<&'a str, ParseError> {
        let start = self.offset;
        let raw = self.read_bytes(len)?;
        std::str::from_utf8(raw).map_err(|_| ParseError::InvalidUtf8 { offset: start })
    }

    pub fn finish(self) -> Result<(), ParseError> {
        if self.buf.is_empty() {
            Ok(())
        } else {
            Err(ParseError::TrailingBytes(self.buf.len()))
        }
    }
}

/// Magic bytes (`"METR"`) identifying a framed telemetry packet.
pub const PACKET_MAGIC: [u8; 4] = *b"METR";
pub const PACKET_VERSION: u8 = 1;

/// A zero-copy decoded packet borrowing its metric name straight from the input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetricPacket<'a> {
    pub sequence: u32,
    pub name: &'a str,
    pub payload: &'a [u8],
}

pub fn encode_metric_packet(sequence: u32, name: &str, payload: &[u8]) -> Vec<u8> {
    let name_len = u16::try_from(name.len()).expect("metric name exceeds u16");
    let payload_len = u32::try_from(payload.len()).expect("payload exceeds u32");
    let mut out = Vec::with_capacity(4 + 1 + 4 + 2 + name.len() + 4 + payload.len());
    out.extend_from_slice(&PACKET_MAGIC);
    out.push(PACKET_VERSION);
    out.extend_from_slice(&sequence.to_le_bytes());
    out.extend_from_slice(&name_len.to_le_bytes());
    out.extend_from_slice(name.as_bytes());
    out.extend_from_slice(&payload_len.to_le_bytes());
    out.extend_from_slice(payload);
    out
}

pub fn decode_metric_packet(input: &[u8]) -> Result<MetricPacket<'_>, ParseError> {
    let mut reader = ByteReader::new(input);
    let magic = reader.read_array::<4>()?;
    if magic != PACKET_MAGIC {
        return Err(ParseError::BadMagic(magic));
    }
    let version = reader.read_u8()?;
    if version != PACKET_VERSION {
        return Err(ParseError::UnsupportedVersion(version));
    }
    let sequence = reader.read_u32_le()?;
    let name_len = usize::from(reader.read_u16_le()?);
    let name = reader.read_str(name_len)?;
    let payload_len =
        usize::try_from(reader.read_u32_le()?).map_err(|_| ParseError::UnexpectedEof {
            offset: reader.offset(),
            needed: usize::MAX,
            remaining: reader.remaining(),
        })?;
    let payload = reader.read_bytes(payload_len)?;
    reader.finish()?;
    Ok(MetricPacket {
        sequence,
        name,
        payload,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metric_packet_round_trips_zero_copy() {
        let raw = encode_metric_packet(77, "disk.latency", b"\x01\x02\x03");
        let parsed = decode_metric_packet(&raw).unwrap();
        assert_eq!(parsed.sequence, 77);
        assert_eq!(parsed.name, "disk.latency");
        assert_eq!(parsed.payload, b"\x01\x02\x03");
    }

    #[test]
    fn truncated_and_bad_packets_return_exact_errors() {
        let raw = encode_metric_packet(77, "cpu", b"ok");
        assert_eq!(
            decode_metric_packet(&raw[..raw.len() - 1]),
            Err(ParseError::UnexpectedEof {
                offset: raw.len() - 2,
                needed: 2,
                remaining: 1,
            })
        );

        let mut bad_magic = raw.clone();
        bad_magic[0] = b'X';
        assert_eq!(
            decode_metric_packet(&bad_magic),
            Err(ParseError::BadMagic(*b"XETR"))
        );

        let mut trailing = raw;
        trailing.push(0x99);
        assert_eq!(
            decode_metric_packet(&trailing),
            Err(ParseError::TrailingBytes(1))
        );
    }
}
