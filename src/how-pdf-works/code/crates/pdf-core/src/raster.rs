//! Chapter 18: turning image samples into pixels. An image is a grid of
//! samples, `BitsPerComponent` bits each, rows padded to whole bytes
//! (8.9.3). The Decode array maps each sample into its colour space's
//! range, and the colour space turns that into a colour. Masks add
//! transparency: a stencil (/ImageMask), a colour-key range (/Mask array),
//! an explicit mask image (/Mask stream) or a soft mask (/SMask).
//!
//! This module decodes images whose data is not in an image codec (DCT,
//! JPX, JBIG2, CCITT): those need their own decoders (Volume 2).

use crate::colour::ColourSpace;
use crate::document::Document;
use crate::filters::{decode_partial, filter_chain};
use crate::functions::interpolate;
use crate::interp::ImageSource;
use crate::object::{Dictionary, Object};

/// An image ready to show: 8-bit RGBA, row by row, top row first.
#[derive(Debug, Clone, PartialEq)]
pub struct Pixels {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

impl Pixels {
    pub fn has_alpha(&self) -> bool {
        self.rgba.chunks(4).any(|p| p[3] != 255)
    }
}

/// Read sample `i` (counting along the row) of `bits` bits from a row.
fn sample(row: &[u8], i: usize, bits: usize) -> u32 {
    match bits {
        8 => row.get(i).copied().unwrap_or(0) as u32,
        16 => {
            let j = 2 * i;
            u16::from_be_bytes([row.get(j).copied().unwrap_or(0), row.get(j + 1).copied().unwrap_or(0)]) as u32
        }
        _ => {
            let bit = i * bits;
            let byte = row.get(bit / 8).copied().unwrap_or(0) as u32;
            let shift = 8 - bits - bit % 8;
            (byte >> shift) & ((1 << bits) - 1)
        }
    }
}

fn get(doc: &Document, d: &Dictionary, key: &str) -> Option<Object> {
    d.get(key).and_then(|o| doc.resolve(o).ok())
}

/// The raw samples: filters applied, image codecs refused.
fn samples(dict: &Dictionary, data: &[u8]) -> Result<Vec<u8>, String> {
    let steps = filter_chain(dict).map_err(|e| e.to_string())?;
    let d = decode_partial(data, &steps).map_err(|e| e.to_string())?;
    match d.image {
        None => Ok(d.data),
        Some(step) => Err(format!("{:?} data needs an image decoder (not in pdf-core)", step.filter)),
    }
}

/// Decode an image to pixels. `fill` is the current fill colour as RGB,
/// used to paint stencil masks.
pub fn decode(doc: &Document, image: &ImageSource, resources: &Dictionary, fill: [f64; 3]) -> Result<Pixels, String> {
    let (dict, data): (&Dictionary, &[u8]) = match image {
        ImageSource::XObject { stream, .. } => (&stream.dict, &stream.data),
        ImageSource::Inline { dict, data } => (dict, data),
    };
    decode_dict(doc, dict, data, resources, fill)
}

fn decode_dict(doc: &Document, dict: &Dictionary, data: &[u8], resources: &Dictionary, fill: [f64; 3]) -> Result<Pixels, String> {
    let int = |k: &str| get(doc, dict, k).and_then(|o| o.as_i64());
    let width = int("Width").filter(|w| *w > 0).ok_or("image has no /Width")? as usize;
    let height = int("Height").filter(|h| *h > 0).ok_or("image has no /Height")? as usize;
    if width.saturating_mul(height) > 100_000_000 {
        return Err("image is too large".into());
    }
    let raw = samples(dict, data)?;
    let is_mask = matches!(get(doc, dict, "ImageMask"), Some(Object::Boolean(true)));
    let bpc = if is_mask { 1 } else { int("BitsPerComponent").unwrap_or(8) as usize };
    if ![1, 2, 4, 8, 16].contains(&bpc) {
        return Err(format!("BitsPerComponent {bpc} is not allowed"));
    }
    let decode_arr: Option<Vec<f64>> = get(doc, dict, "Decode").and_then(|o| o.as_array().map(|a| a.iter().filter_map(Object::as_f64).collect()));
    let max = ((1u32 << bpc) - 1) as f64;

    if is_mask {
        // A sample of 0 paints with the current colour, unless Decode is [1 0].
        let inverted = decode_arr.as_deref().is_some_and(|d| d.len() >= 2 && d[0] > d[1]);
        let stride = width.div_ceil(8);
        let colour = crate::colour::to_bytes(fill);
        let mut rgba = Vec::with_capacity(width * height * 4);
        for y in 0..height {
            let row = raw.get(y * stride..).unwrap_or(&[]);
            for x in 0..width {
                let painted = (sample(row, x, 1) == 0) != inverted;
                rgba.extend_from_slice(&[colour[0], colour[1], colour[2], if painted { 255 } else { 0 }]);
            }
        }
        return Ok(Pixels { width, height, rgba });
    }

    let cs_obj = get(doc, dict, "ColorSpace").ok_or("image has no /ColorSpace")?;
    let cs = ColourSpace::load(doc, &cs_obj, Some(resources))?;
    let n = cs.components();
    if n == 0 {
        return Err("image colour space has no components".into());
    }
    let decode = decode_arr.filter(|d| d.len() == 2 * n).unwrap_or_else(|| cs.default_decode(bpc as u32));
    let stride = (width * n * bpc).div_ceil(8);
    // Short data is tolerated: missing samples read as zero.
    let colour_key: Option<Vec<i64>> = match get(doc, dict, "Mask") {
        Some(Object::Array(a)) => Some(a.iter().filter_map(Object::as_i64).collect()),
        _ => None,
    };
    // Indexed images with few colours: convert each index once.
    let palette: Option<Vec<[u8; 3]>> = match &cs {
        ColourSpace::Indexed { hival, .. } => Some((0..=*hival).map(|i| crate::colour::to_bytes(cs.to_rgb(&[i as f64]))).collect()),
        _ => None,
    };
    let mut rgba = Vec::with_capacity(width * height * 4);
    let mut comps = vec![0.0; n];
    let mut raw_s = vec![0u32; n];
    for y in 0..height {
        let row = raw.get(y * stride..).unwrap_or(&[]);
        for x in 0..width {
            for c in 0..n {
                raw_s[c] = sample(row, x * n + c, bpc);
                comps[c] = interpolate(raw_s[c] as f64, 0.0, max, decode[2 * c], decode[2 * c + 1]);
            }
            let rgb = match &palette {
                Some(p) => p[(comps[0].round().max(0.0) as usize).min(p.len() - 1)],
                None => crate::colour::to_bytes(cs.to_rgb(&comps)),
            };
            // Colour key masking compares the samples before decoding (8.9.6.4).
            let masked = colour_key.as_ref().is_some_and(|k| k.len() >= 2 * n && (0..n).all(|c| k[2 * c] <= raw_s[c] as i64 && raw_s[c] as i64 <= k[2 * c + 1]));
            rgba.extend_from_slice(&[rgb[0], rgb[1], rgb[2], if masked { 0 } else { 255 }]);
        }
    }
    let mut px = Pixels { width, height, rgba };

    // /SMask overrides /Mask (Table 89); both are images.
    let mask_stream = match get(doc, dict, "SMask") {
        Some(Object::Stream(s)) => Some((s, true)),
        _ => match get(doc, dict, "Mask") {
            Some(Object::Stream(s)) => Some((s, false)),
            _ => None,
        },
    };
    if let Some((ms, soft)) = mask_stream {
        let alpha = if soft {
            // A soft mask is a DeviceGray image; its gray level is the alpha.
            decode_dict(doc, &ms.dict, &ms.data, resources, [0.0; 3]).map(|p| (p.rgba.chunks(4).map(|c| c[0]).collect::<Vec<u8>>(), p.width, p.height))
        } else {
            // An explicit mask is a stencil: painted samples are opaque.
            let mut d = ms.dict.clone();
            d.insert(crate::object::Name::new("ImageMask"), Object::Boolean(true));
            decode_dict(doc, &d, &ms.data, resources, [0.0; 3]).map(|p| (p.rgba.chunks(4).map(|c| c[3]).collect::<Vec<u8>>(), p.width, p.height))
        };
        match alpha {
            Ok((a, mw, mh)) => apply_alpha(&mut px, &a, mw, mh),
            Err(e) => return Err(format!("mask: {e}")),
        }
    }
    Ok(px)
}

/// Multiply in a mask of another size, sampled nearest-neighbour.
fn apply_alpha(px: &mut Pixels, a: &[u8], mw: usize, mh: usize) {
    for y in 0..px.height {
        let my = y * mh / px.height;
        for x in 0..px.width {
            let mx = x * mw / px.width;
            let m = a.get(my * mw + mx).copied().unwrap_or(255) as u32;
            let p = &mut px.rgba[(y * px.width + x) * 4 + 3];
            *p = (*p as u32 * m / 255) as u8;
        }
    }
}

// ------------------------------------------------------------------- PNG

/// CRC-32 as PNG uses it (ISO 3309 polynomial, reflected), computed
/// bit by bit; slow, but short and easy to check.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

/// Write pixels as a PNG: RGBA if any pixel is transparent, else RGB.
pub fn to_png(px: &Pixels) -> Vec<u8> {
    use flate2::{write::ZlibEncoder, Compression};
    use std::io::Write;
    let alpha = px.has_alpha();
    let channels = if alpha { 4 } else { 3 };
    let mut raw = Vec::with_capacity((px.width * channels + 1) * px.height);
    for row in px.rgba.chunks(px.width * 4) {
        raw.push(0); // filter type None
        for p in row.chunks(4) {
            raw.extend_from_slice(&p[..channels]);
        }
    }
    let mut z = ZlibEncoder::new(Vec::new(), Compression::default());
    z.write_all(&raw).expect("writing to a Vec");
    let idat = z.finish().expect("writing to a Vec");
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(px.width as u32).to_be_bytes());
    ihdr.extend_from_slice(&(px.height as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, if alpha { 6 } else { 2 }, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &idat);
    chunk(&mut out, b"IEND", &[]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_check_value() {
        // The standard check value for CRC-32: "123456789".
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        // The CRC of an empty IEND chunk, as every PNG ends with.
        assert_eq!(crc32(b"IEND"), 0xAE42_6082);
    }

    #[test]
    fn packed_samples() {
        let row = [0b1011_0001, 0xF0];
        assert_eq!((0..4).map(|i| sample(&row, i, 2)).collect::<Vec<_>>(), vec![2, 3, 0, 1]);
        assert_eq!(sample(&row, 2, 4), 0xF);
        assert_eq!(sample(&[0x12, 0x34], 0, 16), 0x1234);
    }
}
