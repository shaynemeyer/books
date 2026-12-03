//! Chapter 10: image codecs. `pdf-core` does not decode JPEG, JPEG 2000,
//! JBIG2 or CCITT fax data. It identifies which codec an image uses, checks
//! the codec's own header against the image dictionary, and hands the bytes
//! on in a form another program can open.

use crate::document::Document;
use crate::filters::{decode_partial, filter_chain, Filter, FilterError};
use crate::object::{Dictionary, Object, Stream};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    /// Samples, after the general-purpose filters (if any).
    Raw,
    Jpeg,
    Jpeg2000,
    Jbig2,
    CcittFax,
}

#[derive(Debug)]
pub enum ImageError {
    NotAnImage,
    Filter(FilterError),
    Missing(&'static str),
}

impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImageError::NotAnImage => write!(f, "not an image XObject"),
            ImageError::Filter(e) => write!(f, "{e}"),
            ImageError::Missing(k) => write!(f, "image dictionary has no /{k}"),
        }
    }
}

impl std::error::Error for ImageError {}

impl From<FilterError> for ImageError {
    fn from(e: FilterError) -> Self {
        ImageError::Filter(e)
    }
}

/// What an image is, and its data ready to hand to a codec.
#[derive(Debug, Clone)]
pub struct ImageInfo {
    pub width: u32,
    pub height: u32,
    /// From the dictionary. Optional for JPX images, which carry their own.
    pub bits_per_component: Option<u32>,
    /// Colour components, worked out from /ColorSpace when possible.
    pub components: Option<u32>,
    pub image_mask: bool,
    pub codec: Codec,
    /// The codec's parameters from /DecodeParms, if any.
    pub parms: Option<Dictionary>,
    /// The data after every general-purpose filter: codec input, or samples.
    pub data: Vec<u8>,
    /// Disagreements between the dictionary and the codec's own header.
    pub warnings: Vec<String>,
}

/// Identify the codec of an image XObject and run the filters before it.
pub fn identify(doc: &Document, s: &Stream) -> Result<ImageInfo, ImageError> {
    if s.dict.get("Subtype").and_then(Object::as_name).map(|n| n.as_bytes()) != Some(b"Image") {
        return Err(ImageError::NotAnImage);
    }
    let get_int = |k: &'static str| -> Option<i64> { doc.resolve(s.dict.get(k)?).ok()?.as_i64() };
    let width = get_int("Width").ok_or(ImageError::Missing("Width"))?.clamp(0, u32::MAX as i64) as u32;
    let height = get_int("Height").ok_or(ImageError::Missing("Height"))?.clamp(0, u32::MAX as i64) as u32;
    let image_mask = matches!(s.dict.get("ImageMask"), Some(Object::Boolean(true)));
    let bits_per_component = if image_mask { Some(1) } else { get_int("BitsPerComponent").map(|b| b as u32) };
    let components = if image_mask {
        Some(1)
    } else {
        s.dict.get("ColorSpace").and_then(|cs| color_components(doc, cs))
    };

    let steps = filter_chain(&s.dict)?;
    let decoded = decode_partial(&s.data, &steps)?;
    let (codec, parms) = match decoded.image {
        None => (Codec::Raw, None),
        Some(step) => {
            let codec = match step.filter {
                Filter::Dct => Codec::Jpeg,
                Filter::Jpx => Codec::Jpeg2000,
                Filter::Jbig2 => Codec::Jbig2,
                Filter::CcittFax => Codec::CcittFax,
                _ => unreachable!("decode_partial stops only at image codecs"),
            };
            (codec, step.parms)
        }
    };

    let mut info = ImageInfo {
        width,
        height,
        bits_per_component,
        components,
        image_mask,
        codec,
        parms,
        data: decoded.data,
        warnings: Vec::new(),
    };
    check_against_codec(&mut info);
    Ok(info)
}

/// The number of colour components a colour space has, for the common
/// cases. Chapter 18 covers colour spaces properly.
pub fn color_components(doc: &Document, cs: &Object) -> Option<u32> {
    let cs = doc.resolve(cs).ok()?;
    match &cs {
        Object::Name(n) => match n.as_bytes() {
            b"DeviceGray" | b"CalGray" | b"G" => Some(1),
            b"DeviceRGB" | b"CalRGB" | b"RGB" => Some(3),
            b"DeviceCMYK" | b"CMYK" => Some(4),
            _ => None,
        },
        Object::Array(a) => {
            let family = a.first()?.as_name()?.as_bytes().to_vec();
            match family.as_slice() {
                b"CalGray" | b"Indexed" | b"I" | b"Separation" => Some(1),
                b"CalRGB" | b"Lab" => Some(3),
                b"ICCBased" => match doc.resolve(a.get(1)?).ok()? {
                    Object::Stream(icc) => icc.dict.get("N").and_then(Object::as_i64).map(|n| n as u32),
                    _ => None,
                },
                b"DeviceN" => match doc.resolve(a.get(1)?).ok()? {
                    Object::Array(names) => Some(names.len() as u32),
                    _ => None,
                },
                _ => None,
            }
        }
        _ => None,
    }
}

// -------------------------------------------------------------- sniffing

/// Recognise a codec from the first bytes of its data. JBIG2 data embedded
/// in PDF and CCITT fax data have no signature, so they are never found.
pub fn sniff(data: &[u8]) -> Option<Codec> {
    const JP2_SIGNATURE: &[u8] = b"\x00\x00\x00\x0cjP  \r\n\x87\n";
    if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(Codec::Jpeg)
    } else if data.starts_with(JP2_SIGNATURE) || data.starts_with(&[0xFF, 0x4F, 0xFF, 0x51]) {
        Some(Codec::Jpeg2000)
    } else {
        None
    }
}

/// The parts of a JPEG frame header that matter for a PDF image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JpegHeader {
    pub precision: u8,
    pub width: u16,
    pub height: u16,
    pub components: u8,
    /// The transform byte of an Adobe APP14 segment, if there is one.
    pub adobe_transform: Option<u8>,
}

/// Walk the JPEG markers up to the first start-of-frame (SOF) segment.
pub fn jpeg_header(data: &[u8]) -> Option<JpegHeader> {
    if !data.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut i = 2;
    let mut adobe_transform = None;
    while i + 4 <= data.len() {
        if data[i] != 0xFF {
            return None;
        }
        let marker = data[i + 1];
        if marker == 0xFF {
            i += 1; // fill byte
            continue;
        }
        let len = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
        let seg = data.get(i + 4..i + 2 + len)?;
        match marker {
            // APP14 "Adobe": version(2) flags0(2) flags1(2) transform(1)
            0xEE if seg.starts_with(b"Adobe") && seg.len() >= 12 => adobe_transform = Some(seg[11]),
            // SOF0..SOF15, except DHT (C4), JPG (C8) and DAC (CC)
            0xC0..=0xCF if !matches!(marker, 0xC4 | 0xC8 | 0xCC) => {
                return Some(JpegHeader {
                    precision: *seg.first()?,
                    height: u16::from_be_bytes([*seg.get(1)?, *seg.get(2)?]),
                    width: u16::from_be_bytes([*seg.get(3)?, *seg.get(4)?]),
                    components: *seg.get(5)?,
                    adobe_transform,
                });
            }
            0xDA | 0xD9 => return None, // scan data or end before any frame
            _ => {}
        }
        i += 2 + len;
    }
    None
}

fn check_against_codec(info: &mut ImageInfo) {
    let sniffed = sniff(&info.data);
    match (info.codec, sniffed) {
        (Codec::Jpeg | Codec::Jpeg2000, s) if s != Some(info.codec) => {
            info.warnings.push(format!("the data does not start with a {:?} signature", info.codec));
        }
        (Codec::Raw, Some(c)) => info.warnings.push(format!("unfiltered data looks like {c:?}")),
        _ => {}
    }
    if info.codec == Codec::Jpeg {
        if let Some(h) = jpeg_header(&info.data) {
            // A frame height of 0 means a later DNL marker gives the height.
            if h.width as u32 != info.width || (h.height != 0 && h.height as u32 != info.height) {
                info.warnings.push(format!(
                    "JPEG frame is {}x{}, the dictionary says {}x{}",
                    h.width, h.height, info.width, info.height
                ));
            }
            if info.components.is_some_and(|c| c != h.components as u32) {
                info.warnings.push(format!("JPEG has {} components, the colour space {}", h.components, info.components.unwrap()));
            }
        } else {
            info.warnings.push("no JPEG frame header found".into());
        }
    }
    if info.codec == Codec::Raw {
        if let (Some(bpc), Some(c)) = (info.bits_per_component, info.components) {
            let row = (info.width as u64 * c as u64 * bpc as u64).div_ceil(8);
            let need = row * info.height as u64;
            if (info.data.len() as u64) < need {
                info.warnings.push(format!("{} bytes of samples, {need} needed", info.data.len()));
            }
        }
    }
}

// --------------------------------------------------------------- hand-off

/// A file another program can open: an extension and the bytes.
pub fn export(info: &ImageInfo) -> (&'static str, Vec<u8>) {
    match info.codec {
        // A DCTDecode stream is a complete JPEG file.
        Codec::Jpeg => ("jpg", info.data.clone()),
        Codec::Jpeg2000 if info.data.starts_with(b"\x00\x00\x00\x0cjP") => ("jp2", info.data.clone()),
        Codec::Jpeg2000 => ("j2k", info.data.clone()),
        // Embedded JBIG2 has no file header, and its shared segments live
        // in a separate /JBIG2Globals stream: written as-is.
        Codec::Jbig2 => ("jbig2-embedded", info.data.clone()),
        Codec::CcittFax => ("tif", ccitt_to_tiff(info)),
        Codec::Raw => raw_to_pnm(info).unwrap_or(("raw", info.data.clone())),
    }
}

/// Netpbm files for the simple cases: 8-bit grey (P5) and 8-bit RGB (P6).
fn raw_to_pnm(info: &ImageInfo) -> Option<(&'static str, Vec<u8>)> {
    let (magic, ext) = match (info.bits_per_component?, info.components?) {
        (8, 1) => ("P5", "pgm"),
        (8, 3) => ("P6", "ppm"),
        _ => return None,
    };
    let need = info.width as usize * info.height as usize * info.components? as usize;
    let mut out = format!("{magic}\n{} {}\n255\n", info.width, info.height).into_bytes();
    out.extend_from_slice(info.data.get(..need)?);
    Some((ext, out))
}

/// Wrap CCITT fax data in a minimal single-strip TIFF file, so that image
/// tools can decode it. /K picks the TIFF compression: negative is Group 4
/// (TIFF compression 4); zero or positive is Group 3 (compression 3).
fn ccitt_to_tiff(info: &ImageInfo) -> Vec<u8> {
    let p = info.parms.clone().unwrap_or_default();
    let int = |k: &str, d: i64| p.get(k).and_then(Object::as_i64).unwrap_or(d);
    let k = int("K", 0);
    let columns = int("Columns", 1728) as u32;
    let rows = match int("Rows", 0) {
        0 => info.height,
        r => r as u32,
    };
    // "Blackls1", with a lower-case L, occurs in real files often enough
    // that the Arlington model lists it as a known malformation.
    let black_is_1 = matches!(p.get("BlackIs1").or(p.get("Blackls1")), Some(Object::Boolean(true)));
    let compression = if k < 0 { 4 } else { 3 };
    // TIFF 6.0 treats WhiteIsZero (0) as the normal interpretation of CCITT
    // data: white runs are white, black runs black. BlackIsZero (1) makes
    // the reader swap them. In PDF, BlackIs1 false (the default) turns
    // black runs into 0 samples, which DeviceGray paints black: the normal
    // picture. BlackIs1 true turns them into 1 samples, painted white: the
    // swapped picture. (A /Decode array in the image dictionary would swap
    // them again; it is not applied here.)
    let photometric = if black_is_1 { 1 } else { 0 };
    let mut entries: Vec<(u16, u16, u32)> = vec![
        (256, 4, columns),                // ImageWidth
        (257, 4, rows),                   // ImageLength
        (258, 3, 1),                      // BitsPerSample
        (259, 3, compression),            // Compression
        (262, 3, photometric),            // PhotometricInterpretation
        (273, 4, 0),                      // StripOffsets, patched below
        (278, 4, rows),                   // RowsPerStrip
        (279, 4, info.data.len() as u32), // StripByteCounts
    ];
    if compression == 3 {
        entries.push((292, 4, if k > 0 { 1 } else { 0 })); // T4Options: bit 0 = 2-D coding
    }
    let ifd_len = 2 + entries.len() * 12 + 4;
    let data_at = 8 + ifd_len as u32;
    let mut out = Vec::with_capacity(data_at as usize + info.data.len());
    out.extend_from_slice(b"II*\0");
    out.extend_from_slice(&8u32.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    for (tag, typ, val) in entries {
        let val = if tag == 273 { data_at } else { val };
        out.extend_from_slice(&tag.to_le_bytes());
        out.extend_from_slice(&typ.to_le_bytes());
        out.extend_from_slice(&1u32.to_le_bytes());
        if typ == 3 {
            out.extend_from_slice(&(val as u16).to_le_bytes());
            out.extend_from_slice(&[0, 0]);
        } else {
            out.extend_from_slice(&val.to_le_bytes());
        }
    }
    out.extend_from_slice(&0u32.to_le_bytes()); // no next IFD
    out.extend_from_slice(&info.data);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniffing() {
        assert_eq!(sniff(&[0xFF, 0xD8, 0xFF, 0xE0]), Some(Codec::Jpeg));
        assert_eq!(sniff(b"\x00\x00\x00\x0cjP  \r\n\x87\n\x00"), Some(Codec::Jpeg2000));
        assert_eq!(sniff(&[0xFF, 0x4F, 0xFF, 0x51]), Some(Codec::Jpeg2000));
        assert_eq!(sniff(b"\x00\x00\x00\x00\x30"), None);
    }

    #[test]
    fn jpeg_frame_header() {
        // SOI, APP14 Adobe (transform 1), SOF0 8-bit 2x3, 3 components.
        let mut j = vec![0xFF, 0xD8, 0xFF, 0xEE, 0x00, 0x0E];
        j.extend_from_slice(b"Adobe\x00\x64\x00\x00\x00\x00\x01");
        j.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 8, 0, 3, 0, 2, 3]);
        j.extend_from_slice(&[0; 9]);
        let h = jpeg_header(&j).unwrap();
        assert_eq!((h.precision, h.width, h.height, h.components), (8, 2, 3, 3));
        assert_eq!(h.adobe_transform, Some(1));
    }
}
