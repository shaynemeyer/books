//! Chapter 9: stream filters. A stream's /Filter names one filter or an
//! array of them, applied in order when decoding; /DecodeParms holds the
//! parameters for each, in the same order.
//!
//! The general-purpose filters are decoded here. The image codecs (DCT,
//! JPX, JBIG2, CCITT fax) are not: decoding stops in front of them and the
//! caller gets the codec's own data (Chapter 10).

use crate::object::{Dictionary, Name, Object, Stream};
use flate2::read::ZlibDecoder;
use std::fmt;
use std::io::Read;

#[derive(Debug, Clone, PartialEq)]
pub enum FilterError {
    Unsupported(String),
    Corrupt(String),
}

impl fmt::Display for FilterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FilterError::Unsupported(s) => write!(f, "unsupported filter: {s}"),
            FilterError::Corrupt(s) => write!(f, "corrupt stream data: {s}"),
        }
    }
}

impl std::error::Error for FilterError {}

fn corrupt(s: impl Into<String>) -> FilterError {
    FilterError::Corrupt(s.into())
}

/// Hard cap on decoded size, so a tiny "zip bomb" stream cannot exhaust
/// memory. Our choice; Chapter 24 makes it configurable.
pub const MAX_DECODED: u64 = crate::limits::DECODED_BYTES;

fn check_size(out: &[u8]) -> Result<(), FilterError> {
    if out.len() as u64 > MAX_DECODED { Err(corrupt("decoded data exceeds the size limit")) } else { Ok(()) }
}

// ------------------------------------------------------------- the chain

/// The standard filters (ISO 32000-2, Table 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    AsciiHex,
    Ascii85,
    Lzw,
    Flate,
    RunLength,
    CcittFax,
    Jbig2,
    Dct,
    Jpx,
    Crypt,
}

impl Filter {
    /// Full names, plus the abbreviations that inline images may use.
    pub fn from_name(name: &[u8]) -> Option<Filter> {
        Some(match name {
            b"ASCIIHexDecode" | b"AHx" => Filter::AsciiHex,
            b"ASCII85Decode" | b"A85" => Filter::Ascii85,
            b"LZWDecode" | b"LZW" => Filter::Lzw,
            b"FlateDecode" | b"Fl" => Filter::Flate,
            b"RunLengthDecode" | b"RL" => Filter::RunLength,
            b"CCITTFaxDecode" | b"CCF" => Filter::CcittFax,
            b"JBIG2Decode" => Filter::Jbig2,
            b"DCTDecode" | b"DCT" => Filter::Dct,
            b"JPXDecode" => Filter::Jpx,
            b"Crypt" => Filter::Crypt,
            _ => return None,
        })
    }

    /// Image codecs: `pdf-core` identifies them and hands them off.
    pub fn is_image_codec(self) -> bool {
        matches!(self, Filter::CcittFax | Filter::Jbig2 | Filter::Dct | Filter::Jpx)
    }
}

/// One filter in a stream's chain, with its parameters, if any.
#[derive(Debug, Clone, PartialEq)]
pub struct FilterStep {
    pub filter: Filter,
    pub parms: Option<Dictionary>,
}

/// Read /Filter and /DecodeParms into a list of steps, in decoding order.
pub fn filter_chain(dict: &Dictionary) -> Result<Vec<FilterStep>, FilterError> {
    let names: Vec<Name> = match dict.get("Filter") {
        None => return Ok(Vec::new()),
        Some(Object::Name(n)) => vec![n.clone()],
        Some(Object::Array(a)) => a
            .iter()
            .map(|o| match o {
                Object::Name(n) => Ok(n.clone()),
                other => Err(corrupt(format!("/Filter entry {other} is not a name"))),
            })
            .collect::<Result<_, _>>()?,
        Some(other) => return Err(corrupt(format!("/Filter is a {}", other.kind()))),
    };
    // /DecodeParms is a dictionary for a single filter, or an array with
    // one entry per filter, where null means "no parameters".
    let parms: Vec<Option<Dictionary>> = match dict.get("DecodeParms") {
        Some(Object::Dictionary(d)) => vec![Some(d.clone())],
        Some(Object::Array(a)) => a.iter().map(|o| o.as_dict().cloned()).collect(),
        _ => Vec::new(),
    };
    names
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let filter = Filter::from_name(n.as_bytes())
                .ok_or_else(|| FilterError::Unsupported(String::from_utf8_lossy(n.as_bytes()).into_owned()))?;
            Ok(FilterStep { filter, parms: parms.get(i).cloned().flatten() })
        })
        .collect()
}

/// The result of decoding as far as `pdf-core` goes.
#[derive(Debug, Clone, PartialEq)]
pub struct Decoded {
    pub data: Vec<u8>,
    /// The image codec that still has to be applied, if decoding stopped
    /// in front of one.
    pub image: Option<FilterStep>,
}

/// Run the general-purpose filters, stopping in front of an image codec.
/// A Crypt step is skipped: decryption happens before filters (Chapter 11).
pub fn decode_partial(data: &[u8], steps: &[FilterStep]) -> Result<Decoded, FilterError> {
    let mut cur = data.to_vec();
    for (i, step) in steps.iter().enumerate() {
        if step.filter.is_image_codec() {
            if i + 1 != steps.len() {
                return Err(corrupt("an image codec must be the last filter"));
            }
            return Ok(Decoded { data: cur, image: Some(step.clone()) });
        }
        let empty = Dictionary::new();
        let parms = step.parms.as_ref().unwrap_or(&empty);
        cur = match step.filter {
            Filter::AsciiHex => ascii_hex(&cur)?,
            Filter::Ascii85 => ascii85(&cur)?,
            Filter::Lzw => unpredict(&lzw(&cur, int(parms, "EarlyChange", 1) != 0)?, parms)?,
            Filter::Flate => unpredict(&inflate(&cur)?, parms)?,
            Filter::RunLength => run_length(&cur)?,
            Filter::Crypt => cur,
            _ => unreachable!("image codecs are handled above"),
        };
    }
    Ok(Decoded { data: cur, image: None })
}

/// Decode a stream completely, or fail if it ends in an image codec.
pub fn decode_stream(stream: &Stream) -> Result<Vec<u8>, FilterError> {
    let steps = filter_chain(&stream.dict)?;
    let d = decode_partial(&stream.data, &steps)?;
    match d.image {
        None => Ok(d.data),
        Some(step) => Err(FilterError::Unsupported(format!("{:?} is an image codec; see images::identify", step.filter))),
    }
}

fn int(d: &Dictionary, key: &str, default: i64) -> i64 {
    d.get(key).and_then(Object::as_i64).unwrap_or(default)
}

fn is_white(b: u8) -> bool {
    crate::lexer::is_whitespace(b)
}

// --------------------------------------------------------- ASCIIHexDecode

/// Pairs of hex digits, whitespace ignored, `>` ends the data. A final odd
/// digit is read as if followed by 0.
pub fn ascii_hex(data: &[u8]) -> Result<Vec<u8>, FilterError> {
    let mut out = Vec::with_capacity(data.len() / 2);
    let mut high: Option<u8> = None;
    for &b in data {
        let v = match b {
            b'0'..=b'9' => b - b'0',
            b'a'..=b'f' => b - b'a' + 10,
            b'A'..=b'F' => b - b'A' + 10,
            b'>' => break,
            b if is_white(b) => continue,
            other => return Err(corrupt(format!("byte {other:#04x} in ASCIIHex data"))),
        };
        match high.take() {
            None => high = Some(v),
            Some(h) => out.push(h << 4 | v),
        }
    }
    if let Some(h) = high {
        out.push(h << 4);
    }
    Ok(out)
}

// ---------------------------------------------------------- ASCII85Decode

/// Base-85 groups of five characters from `!` to `u` give four bytes; `z`
/// stands for four zero bytes; `~>` ends the data. A final group of n
/// characters (2 to 4) gives n - 1 bytes.
pub fn ascii85(data: &[u8]) -> Result<Vec<u8>, FilterError> {
    // Tolerate the `<~` prefix some encoders write; PDF does not use it.
    let data = data.strip_prefix(b"<~").unwrap_or(data);
    let mut out = Vec::with_capacity(data.len() * 4 / 5);
    let mut group = [0u8; 5];
    let mut n = 0;
    for &b in data {
        match b {
            b'~' => break,
            b'z' if n == 0 => out.extend_from_slice(&[0; 4]),
            b'z' => return Err(corrupt("`z` inside an ASCII85 group")),
            b'!'..=b'u' => {
                group[n] = b - b'!';
                n += 1;
                if n == 5 {
                    out.extend_from_slice(&a85_group(&group)?);
                    n = 0;
                }
            }
            b if is_white(b) => {}
            other => return Err(corrupt(format!("byte {other:#04x} in ASCII85 data"))),
        }
    }
    match n {
        0 => {}
        1 => return Err(corrupt("a final ASCII85 group of one character")),
        _ => {
            // Pad with the highest digit (`u`), decode, keep n - 1 bytes.
            group[n..].fill(84);
            out.extend_from_slice(&a85_group(&group)?[..n - 1]);
        }
    }
    Ok(out)
}

fn a85_group(g: &[u8; 5]) -> Result<[u8; 4], FilterError> {
    let v = g.iter().fold(0u64, |acc, &d| acc * 85 + d as u64);
    u32::try_from(v).map(u32::to_be_bytes).map_err(|_| corrupt("ASCII85 group above 2^32 - 1"))
}

// ------------------------------------------------------------- LZWDecode

/// Variable-width codes from 9 to 12 bits, high-order bit first. 256
/// clears the table, 257 ends the data, new entries start at 258. With
/// EarlyChange (the default), the width grows one code early.
pub fn lzw(data: &[u8], early_change: bool) -> Result<Vec<u8>, FilterError> {
    const CLEAR: usize = 256;
    const EOD: usize = 257;
    let early = early_change as usize;
    let mut table: Vec<Vec<u8>> = Vec::with_capacity(4096);
    let reset = |t: &mut Vec<Vec<u8>>| {
        t.clear();
        t.extend((0..=255u8).map(|b| vec![b]));
        t.push(Vec::new()); // 256: clear
        t.push(Vec::new()); // 257: EOD
    };
    reset(&mut table);
    let mut width = 9;
    let mut bits = BitReader::new(data);
    let mut prev: Option<Vec<u8>> = None;
    let mut out = Vec::new();
    while let Some(code) = bits.read(width) {
        let code = code as usize;
        if code == CLEAR {
            reset(&mut table);
            width = 9;
            prev = None;
            continue;
        }
        if code == EOD {
            break;
        }
        let entry = if code < table.len() && code > EOD {
            table[code].clone()
        } else if code < 256 {
            vec![code as u8]
        } else if code == table.len() {
            // The code being defined right now: previous + its first byte.
            let p = prev.as_ref().ok_or_else(|| corrupt("LZW code before any data"))?;
            let mut e = p.clone();
            e.push(p[0]);
            e
        } else {
            return Err(corrupt(format!("LZW code {code} is not in the table")));
        };
        out.extend_from_slice(&entry);
        check_size(&out)?;
        if let Some(p) = prev {
            if table.len() < 4096 {
                let mut e = p;
                e.push(entry[0]);
                table.push(e);
            }
        }
        prev = Some(entry);
        if table.len() + early >= (1 << width) && width < 12 {
            width += 1;
        }
    }
    Ok(out)
}

/// Reads codes of up to 16 bits, high-order bit first.
struct BitReader<'a> {
    data: &'a [u8],
    pos: usize, // in bits
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        BitReader { data, pos: 0 }
    }
    fn read(&mut self, n: usize) -> Option<u32> {
        if self.pos + n > self.data.len() * 8 {
            return None;
        }
        let mut v = 0u32;
        for _ in 0..n {
            let byte = self.data[self.pos / 8];
            let bit = (byte >> (7 - self.pos % 8)) & 1;
            v = v << 1 | bit as u32;
            self.pos += 1;
        }
        Some(v)
    }
}

// ----------------------------------------------------------- FlateDecode

/// zlib-wrapped deflate data, as FlateDecode stores it.
pub fn inflate(data: &[u8]) -> Result<Vec<u8>, FilterError> {
    let mut out = Vec::new();
    ZlibDecoder::new(data)
        .take(MAX_DECODED + 1)
        .read_to_end(&mut out)
        .map_err(|e| FilterError::Corrupt(e.to_string()))?;
    check_size(&out)?;
    Ok(out)
}

// ------------------------------------------------------- RunLengthDecode

/// A length byte L, then: L in 0..=127 copies the next L + 1 bytes; L in
/// 129..=255 repeats the next byte 257 - L times; 128 ends the data.
pub fn run_length(data: &[u8]) -> Result<Vec<u8>, FilterError> {
    let mut out = Vec::with_capacity(data.len() * 2);
    let mut i = 0;
    while i < data.len() {
        let len = data[i] as usize;
        i += 1;
        match len {
            0..=127 => {
                let run = data.get(i..i + len + 1).ok_or_else(|| corrupt("RunLength literal runs past the end"))?;
                out.extend_from_slice(run);
                i += len + 1;
            }
            128 => break,
            _ => {
                let b = *data.get(i).ok_or_else(|| corrupt("RunLength repeat runs past the end"))?;
                out.extend(std::iter::repeat_n(b, 257 - len));
                i += 1;
            }
        }
        check_size(&out)?;
    }
    Ok(out)
}

// ------------------------------------------------------------ predictors

/// Undo the predictor named in the parameters of LZW or Flate data:
/// 1 is none, 2 is the TIFF predictor, 10 to 15 are the PNG predictors.
pub fn unpredict(data: &[u8], parms: &Dictionary) -> Result<Vec<u8>, FilterError> {
    let predictor = int(parms, "Predictor", 1);
    let colors = int(parms, "Colors", 1);
    let bpc = int(parms, "BitsPerComponent", 8);
    let columns = int(parms, "Columns", 1);
    if predictor == 1 {
        return Ok(data.to_vec());
    }
    if !(1..=32).contains(&colors) || ![1, 2, 4, 8, 16].contains(&bpc) || !(1..=1 << 24).contains(&columns) {
        return Err(corrupt("bad /Colors, /BitsPerComponent or /Columns"));
    }
    let (colors, bpc, columns) = (colors as usize, bpc as usize, columns as usize);
    match predictor {
        2 => Ok(tiff_predictor(data, colors, bpc, columns)),
        10..=15 => png_predictor(data, colors, bpc, columns),
        p => Err(FilterError::Unsupported(format!("Predictor {p}"))),
    }
}

/// TIFF Predictor 2: each component is stored as the difference from the
/// same component of the pixel to its left, modulo 2^bpc.
fn tiff_predictor(data: &[u8], colors: usize, bpc: usize, columns: usize) -> Vec<u8> {
    let row_len = (colors * bpc * columns).div_ceil(8);
    let mut out = data.to_vec();
    let mask = if bpc == 16 { 0xFFFF } else { (1u32 << bpc) - 1 };
    for row in out.chunks_mut(row_len) {
        let samples = (row.len() * 8 / bpc).min(colors * columns);
        for i in colors..samples {
            let v = get_sample(row, i, bpc).wrapping_add(get_sample(row, i - colors, bpc)) & mask;
            set_sample(row, i, bpc, v);
        }
    }
    out
}

fn get_sample(row: &[u8], i: usize, bpc: usize) -> u32 {
    match bpc {
        8 => row[i] as u32,
        16 => u16::from_be_bytes([row[2 * i], row[2 * i + 1]]) as u32,
        _ => {
            let bit = i * bpc;
            (row[bit / 8] as u32 >> (8 - bpc - bit % 8)) & ((1 << bpc) - 1)
        }
    }
}

fn set_sample(row: &mut [u8], i: usize, bpc: usize, v: u32) {
    match bpc {
        8 => row[i] = v as u8,
        16 => row[2 * i..2 * i + 2].copy_from_slice(&(v as u16).to_be_bytes()),
        _ => {
            let bit = i * bpc;
            let shift = 8 - bpc - bit % 8;
            let mask = (((1u32 << bpc) - 1) << shift) as u8;
            row[bit / 8] = (row[bit / 8] & !mask) | ((v << shift) as u8 & mask);
        }
    }
}

/// PNG predictors: every row starts with a tag byte naming the PNG filter
/// used for that row (0 None, 1 Sub, 2 Up, 3 Average, 4 Paeth).
fn png_predictor(data: &[u8], colors: usize, bpc: usize, columns: usize) -> Result<Vec<u8>, FilterError> {
    let bpp = (colors * bpc).div_ceil(8); // bytes per pixel, at least 1
    let row_len = (colors * bpc * columns).div_ceil(8);
    let mut out = Vec::with_capacity(data.len());
    let mut prev = vec![0u8; row_len];
    for chunk in data.chunks(row_len + 1) {
        if chunk.len() < 2 {
            break;
        }
        let tag = chunk[0];
        let mut row = chunk[1..].to_vec();
        row.resize(row_len, 0);
        for i in 0..row_len {
            let left = if i >= bpp { row[i - bpp] } else { 0 };
            let up = prev[i];
            let up_left = if i >= bpp { prev[i - bpp] } else { 0 };
            let add = match tag {
                0 => 0,
                1 => left,
                2 => up,
                3 => ((left as u16 + up as u16) / 2) as u8,
                4 => paeth(left, up, up_left),
                t => return Err(corrupt(format!("PNG filter tag {t}"))),
            };
            row[i] = row[i].wrapping_add(add);
        }
        out.extend_from_slice(&row);
        prev = row;
    }
    Ok(out)
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let p = a as i16 + b as i16 - c as i16;
    let (pa, pb, pc) = ((p - a as i16).abs(), (p - b as i16).abs(), (p - c as i16).abs());
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object::Name;

    fn parms(pairs: &[(&str, i64)]) -> Dictionary {
        let mut d = Dictionary::new();
        for (k, v) in pairs {
            d.insert(Name::new(k), Object::Integer(*v));
        }
        d
    }

    #[test]
    fn png_up_rows() {
        // Two rows of 3 bytes, both with tag 2 (Up).
        let data = [2, 1, 2, 3, 2, 1, 1, 1];
        let p = parms(&[("Predictor", 12), ("Columns", 3)]);
        assert_eq!(unpredict(&data, &p).unwrap(), vec![1, 2, 3, 2, 3, 4]);
    }

    #[test]
    fn png_sub_and_paeth() {
        let data = [1, 10, 5, 5, 4, 0, 0, 0];
        let p = parms(&[("Predictor", 15), ("Columns", 3)]);
        assert_eq!(unpredict(&data, &p).unwrap(), vec![10, 15, 20, 10, 15, 20]);
    }

    #[test]
    fn flate_round_trip() {
        use flate2::{write::ZlibEncoder, Compression};
        use std::io::Write;
        let mut e = ZlibEncoder::new(Vec::new(), Compression::default());
        e.write_all(b"hello hello hello").unwrap();
        assert_eq!(inflate(&e.finish().unwrap()).unwrap(), b"hello hello hello");
    }

    #[test]
    fn ascii_hex_rules() {
        assert_eq!(ascii_hex(b"48 65\n6C6c6F>").unwrap(), b"Hello");
        // An odd final digit is read as if followed by 0.
        assert_eq!(ascii_hex(b"414>").unwrap(), vec![0x41, 0x40]);
        assert!(ascii_hex(b"4G>").is_err());
    }

    #[test]
    fn ascii85_rules() {
        // From Python: base64.a85encode(b"Hello, PDF!")
        assert_eq!(ascii85(b"87cURD_*#-6q/=~>").unwrap(), b"Hello, PDF!");
        assert_eq!(ascii85(b"z~>").unwrap(), vec![0; 4]);
        assert!(ascii85(b"!!z!!~>").is_err());
        assert!(ascii85(b"s8W-\"~>").is_err(), "above 2^32 - 1");
    }

    #[test]
    fn lzw_example_from_the_standard() {
        // ISO 32000-1, 7.4.4.2: the bytes 45 45 45 45 45 65 45 45 45 66
        // encode as 80 0B 60 50 22 0C 0C 85 01.
        let enc = [0x80, 0x0B, 0x60, 0x50, 0x22, 0x0C, 0x0C, 0x85, 0x01];
        assert_eq!(lzw(&enc, true).unwrap(), vec![45, 45, 45, 45, 45, 65, 45, 45, 45, 66]);
    }

    #[test]
    fn run_length_rules() {
        // 2 literal bytes, then 'z' repeated 257 - 254 = 3 times, then EOD.
        assert_eq!(run_length(&[1, b'a', b'b', 254, b'z', 128, 9]).unwrap(), b"abzzz");
        assert!(run_length(&[5, b'a']).is_err());
    }

    #[test]
    fn tiff_predictor_8_and_4_bits() {
        let p = parms(&[("Predictor", 2), ("Colors", 1), ("Columns", 4)]);
        assert_eq!(unpredict(&[10, 1, 1, 255], &p).unwrap(), vec![10, 11, 12, 11]);
        // 4-bit samples: 0x1 0x1 0x1 0x1 -> 1 2 3 4
        let p4 = parms(&[("Predictor", 2), ("BitsPerComponent", 4), ("Columns", 4)]);
        assert_eq!(unpredict(&[0x11, 0x11], &p4).unwrap(), vec![0x12, 0x34]);
    }

    #[test]
    fn chain_with_null_parms_and_an_image_codec() {
        let mut d = Dictionary::new();
        d.insert(Name::new("Filter"), Object::Array(vec![Object::Name(Name::new("AHx")), Object::Name(Name::new("DCTDecode"))]));
        d.insert(Name::new("DecodeParms"), Object::Array(vec![Object::Null, Object::Dictionary(parms(&[("ColorTransform", 0)]))]));
        let steps = filter_chain(&d).unwrap();
        assert_eq!(steps[0], FilterStep { filter: Filter::AsciiHex, parms: None });
        let out = decode_partial(b"FFD8FF>", &steps).unwrap();
        assert_eq!(out.data, vec![0xFF, 0xD8, 0xFF]);
        assert_eq!(out.image.unwrap().filter, Filter::Dct);
    }
}
