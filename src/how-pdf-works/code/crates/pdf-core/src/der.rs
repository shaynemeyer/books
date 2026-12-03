//! Chapter 23: a small DER reader. Signatures in PDF are CMS structures
//! (RFC 5652) holding X.509 certificates (RFC 5280), and both are encoded
//! in DER: every value is a tag byte, a length and the content, and
//! constructed values (SEQUENCE, SET, explicit tags) contain more values.
//! This reader handles exactly what signature checking needs: one-byte
//! tags, definite lengths, and keeping the raw bytes of every value.

use std::fmt;

pub const INTEGER: u8 = 0x02;
pub const BIT_STRING: u8 = 0x03;
pub const OCTET_STRING: u8 = 0x04;
pub const NULL: u8 = 0x05;
pub const OID: u8 = 0x06;
pub const UTF8_STRING: u8 = 0x0C;
pub const PRINTABLE_STRING: u8 = 0x13;
pub const IA5_STRING: u8 = 0x16;
pub const UTC_TIME: u8 = 0x17;
pub const GENERALIZED_TIME: u8 = 0x18;
pub const BMP_STRING: u8 = 0x1E;
pub const SEQUENCE: u8 = 0x30;
pub const SET: u8 = 0x31;

/// Context-specific tag `[n]`, constructed (0xA0 | n) or primitive (0x80 | n).
pub const fn ctx(n: u8, constructed: bool) -> u8 {
    0x80 | n | if constructed { 0x20 } else { 0 }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DerError(pub String);

impl fmt::Display for DerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DER: {}", self.0)
    }
}

impl std::error::Error for DerError {}

fn err<T>(s: impl Into<String>) -> Result<T, DerError> {
    Err(DerError(s.into()))
}

/// One value: its tag, its content, and the whole encoding.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tlv<'a> {
    pub tag: u8,
    pub content: &'a [u8],
    pub raw: &'a [u8],
}

impl<'a> Tlv<'a> {
    pub fn is_constructed(&self) -> bool {
        self.tag & 0x20 != 0
    }

    /// The values inside a constructed value.
    pub fn children(&self) -> Result<Vec<Tlv<'a>>, DerError> {
        let mut r = Reader::new(self.content);
        let mut out = Vec::new();
        while !r.is_empty() {
            out.push(r.read()?);
        }
        Ok(out)
    }

    /// An INTEGER as big-endian magnitude bytes (sign byte removed).
    pub fn unsigned(&self) -> Result<&'a [u8], DerError> {
        if self.tag != INTEGER {
            return err(format!("expected INTEGER, found tag {:02X}", self.tag));
        }
        let c = self.content;
        Ok(if c.len() > 1 && c[0] == 0 { &c[1..] } else { c })
    }

    pub fn small_int(&self) -> Result<i64, DerError> {
        let b = self.unsigned()?;
        if b.len() > 7 {
            return err("integer too large");
        }
        Ok(b.iter().fold(0i64, |v, x| (v << 8) | *x as i64))
    }

    /// A BIT STRING's bytes; the first content byte (unused bits) must be 0
    /// for the key and signature values this module reads.
    pub fn bits(&self) -> Result<&'a [u8], DerError> {
        match self.content.split_first() {
            Some((0, rest)) if self.tag == BIT_STRING => Ok(rest),
            _ => err("expected a BIT STRING with no unused bits"),
        }
    }

    pub fn oid(&self) -> Result<String, DerError> {
        if self.tag != OID {
            return err(format!("expected OBJECT IDENTIFIER, found tag {:02X}", self.tag));
        }
        oid_string(self.content)
    }

    /// Text of the string types certificates use.
    pub fn text(&self) -> String {
        match self.tag {
            BMP_STRING => {
                let units: Vec<u16> = self.content.chunks(2).map(|c| u16::from_be_bytes([c[0], *c.get(1).unwrap_or(&0)])).collect();
                String::from_utf16_lossy(&units)
            }
            _ => String::from_utf8_lossy(self.content).into_owned(),
        }
    }
}

/// Decode an OID's content bytes: the first byte packs the first two
/// arcs as 40X + Y, the rest are base 128 with a continuation bit.
pub fn oid_string(c: &[u8]) -> Result<String, DerError> {
    let mut arcs: Vec<u64> = Vec::new();
    let mut v: u64 = 0;
    for (i, b) in c.iter().enumerate() {
        if v > (u64::MAX >> 7) {
            return err("OID arc too large");
        }
        v = (v << 7) | (b & 0x7F) as u64;
        if b & 0x80 == 0 {
            if arcs.is_empty() {
                let first = (v / 40).min(2);
                arcs.push(first);
                arcs.push(v - first * 40);
            } else {
                arcs.push(v);
            }
            v = 0;
        } else if i == c.len() - 1 {
            return err("OID ends inside an arc");
        }
    }
    Ok(arcs.iter().map(u64::to_string).collect::<Vec<_>>().join("."))
}

pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Reader { data, pos: 0 }
    }

    pub fn is_empty(&self) -> bool {
        self.pos >= self.data.len()
    }

    pub fn read(&mut self) -> Result<Tlv<'a>, DerError> {
        let start = self.pos;
        let tag = *self.data.get(self.pos).ok_or(DerError("unexpected end".into()))?;
        if tag & 0x1F == 0x1F {
            return err("multi-byte tags are not supported");
        }
        let first = *self.data.get(self.pos + 1).ok_or(DerError("missing length".into()))?;
        self.pos += 2;
        let len = if first < 0x80 {
            first as usize
        } else if first == 0x80 {
            return err("indefinite length is not DER");
        } else {
            let n = (first & 0x7F) as usize;
            if n > 4 {
                return err("length too large");
            }
            let bytes = self.data.get(self.pos..self.pos + n).ok_or(DerError("length runs past the end".into()))?;
            self.pos += n;
            bytes.iter().fold(0usize, |v, b| (v << 8) | *b as usize)
        };
        let end = self.pos.checked_add(len).filter(|e| *e <= self.data.len()).ok_or(DerError(format!("value at {start} runs past the end")))?;
        let tlv = Tlv { tag, content: &self.data[self.pos..end], raw: &self.data[start..end] };
        self.pos = end;
        Ok(tlv)
    }
}

/// Parse exactly one value from `data`, allowing trailing zero bytes
/// (PDF pads /Contents with zeros).
pub fn parse_one(data: &[u8]) -> Result<Tlv<'_>, DerError> {
    let mut r = Reader::new(data);
    let t = r.read()?;
    if !data[r.pos..].iter().all(|b| *b == 0) {
        return err("data after the value");
    }
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oid_from_the_letsencrypt_guide() {
        // 1.2.840.113549.1.1.11 = 06 09 2a 86 48 86 f7 0d 01 01 0b
        let t = parse_one(&[0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x0b]).unwrap();
        assert_eq!(t.oid().unwrap(), "1.2.840.113549.1.1.11");
    }

    #[test]
    fn lengths_and_integers() {
        // 255 needs a leading zero byte.
        let t = parse_one(&[0x02, 0x02, 0x00, 0xFF]).unwrap();
        assert_eq!(t.small_int().unwrap(), 255);
        // Long-form length: 0x81 then one length byte.
        let mut long = vec![0x04, 0x81, 0x80];
        long.extend([7u8; 128]);
        assert_eq!(parse_one(&long).unwrap().content.len(), 128);
        assert!(parse_one(&[0x30, 0x80, 0x00, 0x00]).is_err()); // indefinite
        assert!(parse_one(&[0x30, 0x05, 0x02]).is_err()); // too short
        // A value inside a SEQUENCE that runs past the SEQUENCE's end.
        let bad = parse_one(&[0x30, 0x03, 0x02, 0x05, 0x01]).unwrap().children().unwrap_err();
        assert!(bad.0.contains("runs past"));
        let seq = parse_one(&[0x30, 0x05, 0x02, 0x01, 0x05, 0x05, 0x00, 0, 0]).unwrap();
        assert_eq!(seq.children().unwrap().len(), 2);
    }
}
