//! Chapter 9: PDF image stream decoding (`DCTDecode`, `JPXDecode`, `JBIG2Decode`,
//! `CCITTFaxDecode`, and packed raw samples), `/Decode` remapping, color
//! management through `ColorContext`, and all four PDF masking mechanisms
//! (stencil `/ImageMask`, color-key `/Mask` array, explicit `/Mask` stream, and
//! soft-mask `/SMask` with ISO 32000-2 §11.6.5.2 `/Matte` un-matting).

use crate::color_mgmt::{ColorContext, PdfRenderingIntent};
use crate::pixmap::MAX_RENDER_PIXELS;
use pdf_core::color::ColorSpace;
use pdf_core::document::Document;
use pdf_core::filters::{decode_partial, decode_stream, filter_chain, Filter, FilterStep};
use pdf_core::functions::interpolate;
use pdf_core::images::jpeg_header;
use pdf_core::interp::{GraphicsState, ImageSource};
use pdf_core::object::{Dictionary, Name, Object};
use std::rc::Rc;
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::colorspace::ColorSpace as ZuneColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;
use zune_jpeg::JpegDecoder;

/// Maximum pixel count accepted from any single decoded image (~256 MB RGBA8).
pub const MAX_IMAGE_PIXELS: u64 = MAX_RENDER_PIXELS;

/// A decoded PDF image ready for resampling and compositing onto a `Pixmap`.
#[derive(Debug, Clone)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    /// Straight (unpremultiplied) 8-bit RGBA, row-major, top row first.
    pub rgba: Vec<u8>,
    /// Value of the image dictionary's `/Interpolate` flag (ISO 32000-2 §8.9.5.3).
    pub interpolate: bool,
}

/// Intermediate unpacked sample grid returned by a codec before `/Decode`,
/// color management, and masking.
struct DecodedSamples {
    width: u32,
    height: u32,
    bpc: u32,
    components: usize,
    data: Vec<u8>,
    embedded_alpha: Option<Vec<u8>>,
    jpx_color_space: Option<ColorSpace>,
}

/// Decode a PDF Image XObject or inline image into straight RGBA8 pixels,
/// applying filters, image codecs, `/Decode`, `/Matte` un-matting, ICC/CIE
/// color management, and masks.
pub fn decode_image(
    doc: &Document,
    image: &ImageSource,
    resources: &Dictionary,
    gs: &GraphicsState,
    colors: &mut ColorContext,
) -> Result<DecodedImage, String> {
    let (dict, data): (&Dictionary, &[u8]) = match image {
        ImageSource::XObject { stream, .. } => (&stream.dict, &stream.data),
        ImageSource::Inline { dict, data } => (dict, data),
    };
    decode_image_dict(doc, dict, data, resources, gs, colors, false)
}

fn get_resolved(doc: &Document, d: &Dictionary, key: &str) -> Option<Object> {
    d.get(key).and_then(|o| doc.resolve(o).ok())
}

fn read_f64_array(doc: &Document, obj: &Object) -> Option<Vec<f64>> {
    let arr = doc.resolve(obj).ok()?;
    let items = arr.as_array()?;
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let resolved = doc.resolve(item).ok()?;
        out.push(resolved.as_f64()?);
    }
    Some(out)
}

fn check_dimensions(width: u32, height: u32) -> Result<(), String> {
    if width == 0 || height == 0 {
        return Err("image has zero width or height".into());
    }
    if (width as u64).saturating_mul(height as u64) > MAX_IMAGE_PIXELS {
        return Err(format!("image {width}x{height} exceeds pixel limit {MAX_IMAGE_PIXELS}"));
    }
    Ok(())
}

fn decode_image_dict(
    doc: &Document,
    dict: &Dictionary,
    raw_stream: &[u8],
    resources: &Dictionary,
    gs: &GraphicsState,
    colors: &mut ColorContext,
    is_mask_recursion: bool,
) -> Result<DecodedImage, String> {
    let get_int = |k: &str| get_resolved(doc, dict, k).and_then(|o| o.as_i64());
    let dict_w = get_int("Width").filter(|&w| w > 0).unwrap_or(0) as u32;
    let dict_h = get_int("Height").filter(|&h| h > 0).unwrap_or(0) as u32;
    let is_stencil = matches!(get_resolved(doc, dict, "ImageMask"), Some(Object::Boolean(true)));
    let interpolate_flag = matches!(get_resolved(doc, dict, "Interpolate"), Some(Object::Boolean(true)));

    // Per-image rendering intent overrides the graphics state (ISO 32000-2 Table 89).
    let intent_name = get_resolved(doc, dict, "Intent")
        .and_then(|o| o.as_name().map(|n| String::from_utf8_lossy(n.as_bytes()).into_owned()));
    let intent = PdfRenderingIntent::from_pdf(intent_name.as_deref().unwrap_or(&gs.rendering_intent));
    let bpc_active = if intent == PdfRenderingIntent::AbsoluteColorimetric {
        false
    } else {
        match gs.black_point_compensation.as_str() {
            "ON" => true,
            "OFF" => false,
            _ => colors.default_bpc,
        }
    };

    // Resolve PDF /ColorSpace upfront (optional for ImageMask and JPXDecode).
    let pdf_cs = if is_stencil {
        None
    } else {
        match get_resolved(doc, dict, "ColorSpace") {
            Some(cs_obj) => Some(ColorSpace::load(doc, &cs_obj, Some(resources))?),
            None => None,
        }
    };
    let is_pdf_indexed = matches!(pdf_cs, Some(ColorSpace::Indexed { .. }));

    // Run all general-purpose filters up to any terminal image codec.
    let steps = filter_chain(dict).map_err(|e| e.to_string())?;
    let partial = decode_partial(raw_stream, &steps).map_err(|e| e.to_string())?;

    let samples = match partial.image {
        None => {
            check_dimensions(dict_w, dict_h)?;
            let bpc = if is_stencil {
                1
            } else {
                get_int("BitsPerComponent").unwrap_or(8) as u32
            };
            if ![1, 2, 4, 8, 16].contains(&bpc) {
                return Err(format!("unsupported BitsPerComponent {bpc}"));
            }
            let components = if is_stencil {
                1
            } else {
                pdf_cs.as_ref().map_or(0, ColorSpace::components)
            };
            if components == 0 {
                return Err("raw image has no /ColorSpace".into());
            }
            DecodedSamples {
                width: dict_w,
                height: dict_h,
                bpc,
                components,
                data: partial.data,
                embedded_alpha: None,
                jpx_color_space: None,
            }
        }
        Some(step) => decode_codec(doc, &step, &partial.data, dict_w, dict_h, is_pdf_indexed)?,
    };

    let width = samples.width as usize;
    let height = samples.height as usize;
    check_dimensions(samples.width, samples.height)?;

    let decode_arr = dict.get("Decode").and_then(|o| read_f64_array(doc, o));
    let bpc = samples.bpc as usize;
    let max_sample = ((1u32 << bpc) - 1) as f64;

    // 1. Stencil mask (/ImageMask true): paints current fill color where sample == 0
    //    (or sample == 1 if /Decode is [1 0]).
    if is_stencil {
        if crate::color_mgmt::is_none_color(&gs.fill.space) {
            return Ok(DecodedImage {
                width: samples.width,
                height: samples.height,
                rgba: vec![0; width * height * 4],
                interpolate: interpolate_flag,
            });
        }
        let inverted = decode_arr.as_deref().is_some_and(|d| d.len() >= 2 && d[0] > d[1]);
        let fill_rgb = colors.to_srgb(&gs.fill.space, &gs.fill.components, intent, bpc_active);
        let rgb = [
            (fill_rgb[0].clamp(0.0, 1.0) * 255.0).round() as u8,
            (fill_rgb[1].clamp(0.0, 1.0) * 255.0).round() as u8,
            (fill_rgb[2].clamp(0.0, 1.0) * 255.0).round() as u8,
        ];
        let stride = (width * bpc).div_ceil(8);
        let mut rgba = Vec::with_capacity(width * height * 4);
        for y in 0..height {
            let row = samples.data.get(y * stride..).unwrap_or(&[]);
            for x in 0..width {
                let painted = (read_sample(row, x, bpc) == 0) != inverted;
                rgba.extend_from_slice(&[rgb[0], rgb[1], rgb[2], if painted { 255 } else { 0 }]);
            }
        }
        return Ok(DecodedImage {
            width: samples.width,
            height: samples.height,
            rgba,
            interpolate: interpolate_flag,
        });
    }

    // 2. Normal sampled image: determine effective color space.
    let cs = match (pdf_cs, samples.jpx_color_space) {
        (Some(c), _) => c,
        (None, Some(jpx_cs)) => jpx_cs,
        (None, None) => return Err("image has no /ColorSpace".into()),
    };
    let n = cs.components();
    if n == 0 {
        return Err("image color space has 0 components".into());
    }
    if samples.components != n {
        return Err(format!(
            "image codec produced {} component(s), but color space {} expects {n}",
            samples.components,
            cs.family()
        ));
    }
    let decode = decode_arr
        .filter(|d| d.len() == 2 * n)
        .unwrap_or_else(|| cs.default_decode(samples.bpc));

    // 3. Load optional /SMask (with optional /Matte) or /Mask (stream or color-key array).
    //    ISO 32000-2 Table 89: /SMask takes precedence over /Mask.
    let mut color_key: Option<Vec<i64>> = None;
    let mut smask_plane: Option<(Vec<u8>, usize, usize)> = None;
    let mut matte: Option<Vec<f64>> = None;

    if !is_mask_recursion {
        if let Some(Object::Stream(sm)) = get_resolved(doc, dict, "SMask") {
            matte = sm.dict.get("Matte").and_then(|o| read_f64_array(doc, o)).filter(|m| m.len() == n);
            let mut sm_dict = sm.dict.clone();
            // Soft masks are always DeviceGray (ISO 32000-2 §11.6.5.2 Table 144).
            if sm_dict.get("ColorSpace").is_none() {
                sm_dict.insert(Name::new("ColorSpace"), Object::Name(Name::new("DeviceGray")));
            }
            if let Ok(sm_img) = decode_image_dict(doc, &sm_dict, &sm.data, resources, gs, colors, true) {
                let alpha: Vec<u8> = sm_img.rgba.chunks_exact(4).map(|p| p[0]).collect();
                smask_plane = Some((alpha, sm_img.width as usize, sm_img.height as usize));
            }
        } else if let Some(mask_obj) = get_resolved(doc, dict, "Mask") {
            match mask_obj {
                Object::Array(a) => {
                    color_key = Some(
                        a.iter()
                            .filter_map(|e| doc.resolve(e).ok().and_then(|r| r.as_i64()))
                            .collect(),
                    );
                }
                Object::Stream(ms) => {
                    let mut m_dict = ms.dict.clone();
                    m_dict.insert(Name::new("ImageMask"), Object::Boolean(true));
                    if let Ok(m_img) = decode_image_dict(doc, &m_dict, &ms.data, resources, gs, colors, true) {
                        let alpha: Vec<u8> = m_img.rgba.chunks_exact(4).map(|p| p[3]).collect();
                        smask_plane = Some((alpha, m_img.width as usize, m_img.height as usize));
                    }
                }
                _ => {}
            }
        }
    }

    // Check if an embedded JPX opacity plane applies (when no explicit PDF /SMask or /Mask was given).
    if smask_plane.is_none() {
        if let Some(alpha) = samples.embedded_alpha {
            smask_plane = Some((alpha, width, height));
        }
    }

    // 4. Fast bulk path for 8-bit ICCBased images with identity /Decode and no /Matte.
    let is_default_unit_decode = decode.len() == 2 * n
        && (0..n).all(|i| (decode[2 * i] - 0.0).abs() < 1e-9 && (decode[2 * i + 1] - 1.0).abs() < 1e-9);
    if bpc == 8 && matte.is_none() && color_key.is_none() && is_default_unit_decode {
        if let ColorSpace::ICCBased { n: icc_n, profile: Some(prof), .. } = &cs {
            if *icc_n == n && samples.data.len() >= width * height * n {
                let mut rgb_buf = vec![0u8; width * height * 3];
                if colors.convert_icc_u8_slice(
                    prof,
                    n,
                    &samples.data[..width * height * n],
                    &mut rgb_buf,
                    intent,
                    bpc_active,
                ) {
                    let mut rgba = Vec::with_capacity(width * height * 4);
                    for (idx, rgb) in rgb_buf.chunks_exact(3).enumerate() {
                        let a = match &smask_plane {
                            Some((plane, mw, mh)) => sample_mask(plane, *mw, *mh, idx % width, idx / width, width, height),
                            None => 255,
                        };
                        rgba.extend_from_slice(&[rgb[0], rgb[1], rgb[2], a]);
                    }
                    return Ok(DecodedImage {
                        width: samples.width,
                        height: samples.height,
                        rgba,
                        interpolate: interpolate_flag,
                    });
                }
            }
        }
    }

    // 5. Precompute Indexed palette once through ColorContext (avoids per-pixel ICC/tint work).
    let palette: Option<Vec<[u8; 3]>> = match &cs {
        ColorSpace::Indexed { hival, .. } if matte.is_none() => Some(
            (0..=*hival)
                .map(|i| {
                    let rgb = colors.to_srgb(&cs, &[i as f64], intent, bpc_active);
                    [
                        (rgb[0].clamp(0.0, 1.0) * 255.0).round() as u8,
                        (rgb[1].clamp(0.0, 1.0) * 255.0).round() as u8,
                        (rgb[2].clamp(0.0, 1.0) * 255.0).round() as u8,
                    ]
                })
                .collect(),
        ),
        _ => None,
    };

    // 6. General per-pixel decoding: unpack -> color-key check -> /Decode -> /Matte un-matting -> color convert.
    let stride = (width * n * bpc).div_ceil(8);
    let mut rgba = Vec::with_capacity(width * height * 4);
    let mut comps = vec![0.0f64; n];
    let mut raw_s = vec![0u32; n];

    for y in 0..height {
        let row = samples.data.get(y * stride..).unwrap_or(&[]);
        for x in 0..width {
            for c in 0..n {
                raw_s[c] = read_sample(row, x * n + c, bpc);
                comps[c] = interpolate(raw_s[c] as f64, 0.0, max_sample, decode[2 * c], decode[2 * c + 1]);
            }

            // Alpha from color-key mask (ISO 32000-2 §8.9.6.4: compares raw integer samples before /Decode)
            // or from /SMask / explicit /Mask stream.
            let mut alpha = if let Some(ref k) = color_key {
                if k.len() >= 2 * n
                    && (0..n).all(|c| k[2 * c] <= raw_s[c] as i64 && raw_s[c] as i64 <= k[2 * c + 1])
                {
                    0u8
                } else {
                    255u8
                }
            } else {
                255u8
            };

            if let Some((ref plane, mw, mh)) = smask_plane {
                let m = sample_mask(plane, mw, mh, x, y, width, height);
                alpha = ((alpha as u16 * m as u16 + 127) / 255) as u8;
            }

            // ISO 32000-2 §11.6.5.2: /Matte pre-blending inversion in decoded component space:
            //   c' = m + α * (c - m)  ==>  c = m + (c' - m) / α   for α > 0.
            if let Some(ref m_vals) = matte {
                if alpha > 0 {
                    let a_f = alpha as f64 / 255.0;
                    for (c, (cv, &mv)) in comps.iter_mut().zip(m_vals.iter()).enumerate() {
                        let unmatted = mv + (*cv - mv) / a_f;
                        // Clamp to the decoded component's valid range.
                        let lo = decode[2 * c].min(decode[2 * c + 1]);
                        let hi = decode[2 * c].max(decode[2 * c + 1]);
                        *cv = unmatted.clamp(lo, hi);
                    }
                }
            }

            let rgb = match &palette {
                Some(p) => p[(comps[0].round().max(0.0) as usize).min(p.len() - 1)],
                None => {
                    let c_rgb = colors.to_srgb(&cs, &comps, intent, bpc_active);
                    [
                        (c_rgb[0].clamp(0.0, 1.0) * 255.0).round() as u8,
                        (c_rgb[1].clamp(0.0, 1.0) * 255.0).round() as u8,
                        (c_rgb[2].clamp(0.0, 1.0) * 255.0).round() as u8,
                    ]
                }
            };
            rgba.extend_from_slice(&[rgb[0], rgb[1], rgb[2], alpha]);
        }
    }

    Ok(DecodedImage {
        width: samples.width,
        height: samples.height,
        rgba,
        interpolate: interpolate_flag,
    })
}

fn sample_mask(plane: &[u8], mw: usize, mh: usize, x: usize, y: usize, w: usize, h: usize) -> u8 {
    if mw == 0 || mh == 0 || w == 0 || h == 0 {
        return 255;
    }
    let mx = (x * mw / w).min(mw - 1);
    let my = (y * mh / h).min(mh - 1);
    plane.get(my * mw + mx).copied().unwrap_or(255)
}

/// Read sample `i` (counting along the row) of `bits` bits (1, 2, 4, 8, or 16).
#[inline]
fn read_sample(row: &[u8], i: usize, bits: usize) -> u32 {
    match bits {
        8 => row.get(i).copied().unwrap_or(0) as u32,
        16 => {
            let j = 2 * i;
            u16::from_be_bytes([
                row.get(j).copied().unwrap_or(0),
                row.get(j + 1).copied().unwrap_or(0),
            ]) as u32
        }
        _ => {
            let bit = i * bits;
            let byte = row.get(bit / 8).copied().unwrap_or(0) as u32;
            let shift = 8 - bits - bit % 8;
            (byte >> shift) & ((1 << bits) - 1)
        }
    }
}

// ----------------------------------------------------------------- codecs

fn decode_codec(
    doc: &Document,
    step: &FilterStep,
    data: &[u8],
    dict_w: u32,
    dict_h: u32,
    is_pdf_indexed: bool,
) -> Result<DecodedSamples, String> {
    match step.filter {
        Filter::Dct => decode_dct(data, step.parms.as_ref()),
        Filter::Jpx => decode_jpx(data, is_pdf_indexed),
        Filter::CcittFax => decode_ccitt(data, step.parms.as_ref(), dict_w, dict_h),
        Filter::Jbig2 => decode_jbig2(doc, data, step.parms.as_ref()),
        other => Err(format!("unexpected non-image filter {other:?}")),
    }
}

/// Decode a JPEG (`DCTDecode`) stream using `zune-jpeg`, respecting ISO 32000-2
/// §7.4.8 Table 13 (`/ColorTransform` vs. Adobe APP14 precedence) and keeping
/// 4-channel CMYK/YCCK samples intact for PDF `/Decode` and ICC color management.
fn decode_dct(data: &[u8], parms: Option<&Dictionary>) -> Result<DecodedSamples, String> {
    let hdr = jpeg_header(data);
    let adobe_transform = hdr.as_ref().and_then(|h| h.adobe_transform);
    let parms_ct = parms.and_then(|p| p.get("ColorTransform")).and_then(Object::as_i64);

    // Work around zune-jpeg's APP14 transform=0 handling on 3-component RGB JPEGs
    // (where zune-jpeg assumes CMYK instead of RGB when Adobe transform is 0).
    let owned_patched: Option<Vec<u8>> = if hdr.as_ref().is_some_and(|h| h.components == 3 && h.adobe_transform == Some(0)) {
        Some(strip_adobe_app14(data))
    } else {
        None
    };
    let jpeg_bytes = owned_patched.as_deref().unwrap_or(data);

    let opts = DecoderOptions::default()
        .set_max_width(32768)
        .set_max_height(32768);
    let mut dec = JpegDecoder::new_with_options(ZCursor::new(jpeg_bytes), opts);
    dec.decode_headers().map_err(|e| format!("JPEG header error: {e:?}"))?;

    let info = dec.info().ok_or("JPEG header missing image info")?;
    let width = info.width as u32;
    let height = info.height as u32;
    check_dimensions(width, height)?;

    let components = info.components as usize;
    let input_cs = dec.input_colorspace().unwrap_or(ZuneColorSpace::YCbCr);

    // ISO 32000-2 §7.4.8 Table 13 precedence:
    // Adobe APP14 > /DecodeParms /ColorTransform > default (1 for 3-comp, 0 otherwise).
    let effective_ct: u8 = if let Some(t) = adobe_transform {
        t
    } else if let Some(ct) = parms_ct {
        if ct != 0 { 1 } else { 0 }
    } else if components == 3 {
        1
    } else {
        0
    };

    let (out_cs, post_ycbcr_to_rgb, post_ycck_to_cmyk) = match components {
        1 => (ZuneColorSpace::Luma, false, false),
        3 => match (input_cs, effective_ct != 0) {
            (ZuneColorSpace::YCbCr, true) => (ZuneColorSpace::RGB, false, false),
            (ZuneColorSpace::YCbCr, false) => (ZuneColorSpace::YCbCr, false, false),
            (ZuneColorSpace::RGB, true) => (ZuneColorSpace::RGB, true, false),
            (ZuneColorSpace::RGB, false) => (ZuneColorSpace::RGB, false, false),
            _ => (ZuneColorSpace::RGB, false, false),
        },
        4 => {
            // Request raw untouched 4-channel output (CMYK or YCCK) from zune-jpeg,
            // then perform YCCK -> CMYK ourselves when ColorTransform is active.
            let raw_cs = match input_cs {
                ZuneColorSpace::YCCK => ZuneColorSpace::YCCK,
                _ => ZuneColorSpace::CMYK,
            };
            (raw_cs, false, effective_ct != 0)
        }
        other => return Err(format!("JPEG with unsupported component count {other}")),
    };

    let new_opts = dec.options().jpeg_set_out_colorspace(out_cs);
    dec.set_options(new_opts);
    let mut pixels = dec.decode().map_err(|e| format!("JPEG decode error: {e:?}"))?;

    if post_ycbcr_to_rgb {
        for px in pixels.chunks_exact_mut(3) {
            let (r, g, b) = ycbcr_to_rgb_u8(px[0], px[1], px[2]);
            px[0] = r;
            px[1] = g;
            px[2] = b;
        }
    } else if post_ycck_to_cmyk {
        // Adobe Tech Note #5116 / ISO 32000-2 §7.4.8: YCbCrK -> CMYK.
        // Y, Cb, Cr encode (255 - C, 255 - M, 255 - Y); K passes through unchanged.
        for px in pixels.chunks_exact_mut(4) {
            let (r, g, b) = ycbcr_to_rgb_u8(px[0], px[1], px[2]);
            px[0] = 255 - r;
            px[1] = 255 - g;
            px[2] = 255 - b;
        }
    }

    Ok(DecodedSamples {
        width,
        height,
        bpc: 8,
        components,
        data: pixels,
        embedded_alpha: None,
        jpx_color_space: None,
    })
}

#[inline]
fn ycbcr_to_rgb_u8(y: u8, cb: u8, cr: u8) -> (u8, u8, u8) {
    let yf = y as f64;
    let cbf = cb as f64 - 128.0;
    let crf = cr as f64 - 128.0;
    let r = (yf + 1.402 * crf).round().clamp(0.0, 255.0) as u8;
    let g = (yf - 0.344136 * cbf - 0.714136 * crf).round().clamp(0.0, 255.0) as u8;
    let b = (yf + 1.772 * cbf).round().clamp(0.0, 255.0) as u8;
    (r, g, b)
}

/// Remove any Adobe APP14 (`0xFF 0xEE "Adobe"`) marker segment before the first SOS.
fn strip_adobe_app14(data: &[u8]) -> Vec<u8> {
    if !data.starts_with(&[0xFF, 0xD8]) {
        return data.to_vec();
    }
    let mut out = Vec::with_capacity(data.len());
    out.extend_from_slice(&[0xFF, 0xD8]);
    let mut i = 2;
    while i + 4 <= data.len() {
        if data[i] != 0xFF {
            out.extend_from_slice(&data[i..]);
            return out;
        }
        let marker = data[i + 1];
        if marker == 0xFF {
            out.push(0xFF);
            i += 1;
            continue;
        }
        if marker == 0xDA || marker == 0xD9 {
            out.extend_from_slice(&data[i..]);
            return out;
        }
        let len = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
        let end = i + 2 + len;
        if end > data.len() || len < 2 {
            out.extend_from_slice(&data[i..]);
            return out;
        }
        let payload = &data[i + 4..end];
        if !(marker == 0xEE && payload.starts_with(b"Adobe")) {
            out.extend_from_slice(&data[i..end]);
        }
        i = end;
    }
    out.extend_from_slice(&data[i..]);
    out
}

/// Decode a JPEG 2000 (`JPXDecode`) stream using `hayro-jpeg2000`.
fn decode_jpx(data: &[u8], is_pdf_indexed: bool) -> Result<DecodedSamples, String> {
    let settings = hayro_jpeg2000::DecodeSettings {
        resolve_palette_indices: !is_pdf_indexed,
        strict: false,
        target_resolution: None,
    };
    let img = hayro_jpeg2000::Image::new(data, &settings)
        .map_err(|e| format!("JPEG 2000 header error: {e:?}"))?;
    let width = img.width();
    let height = img.height();
    check_dimensions(width, height)?;

    let has_alpha = img.has_alpha();
    let jpx_cs = match img.color_space() {
        hayro_jpeg2000::ColorSpace::Gray => ColorSpace::DeviceGray,
        hayro_jpeg2000::ColorSpace::RGB => ColorSpace::DeviceRGB,
        hayro_jpeg2000::ColorSpace::CMYK => ColorSpace::DeviceCMYK,
        hayro_jpeg2000::ColorSpace::Icc { profile, num_channels } => {
            let n = *num_channels as usize;
            let alt = match n {
                1 => ColorSpace::DeviceGray,
                4 => ColorSpace::DeviceCMYK,
                _ => ColorSpace::DeviceRGB,
            };
            ColorSpace::ICCBased {
                n,
                alternate: Rc::new(alt),
                range: [0.0, 1.0].repeat(n),
                profile: Some(Rc::new(profile.clone())),
            }
        }
        hayro_jpeg2000::ColorSpace::Unknown { num_channels } => match *num_channels {
            1 => ColorSpace::DeviceGray,
            4 => ColorSpace::DeviceCMYK,
            _ => ColorSpace::DeviceRGB,
        },
    };
    let color_channels = img.color_space().num_channels() as usize;
    let decoded = img.decode().map_err(|e| format!("JPEG 2000 decode error: {e:?}"))?;

    if has_alpha {
        let stride = color_channels + 1;
        let pixel_count = (width as usize) * (height as usize);
        let mut color_data = Vec::with_capacity(pixel_count * color_channels);
        let mut alpha_data = Vec::with_capacity(pixel_count);
        for px in decoded.chunks_exact(stride) {
            color_data.extend_from_slice(&px[..color_channels]);
            alpha_data.push(px[color_channels]);
        }
        Ok(DecodedSamples {
            width,
            height,
            bpc: 8,
            components: color_channels,
            data: color_data,
            embedded_alpha: Some(alpha_data),
            jpx_color_space: Some(jpx_cs),
        })
    } else {
        Ok(DecodedSamples {
            width,
            height,
            bpc: 8,
            components: color_channels,
            data: decoded,
            embedded_alpha: None,
            jpx_color_space: Some(jpx_cs),
        })
    }
}

/// Bit-packing receiver for 1-bit bi-level codecs (`hayro-ccitt` and `hayro-jbig2`).
struct PackedBitWriter {
    row_bytes: usize,
    width: u32,
    out: Vec<u8>,
    x: u32,
    cur_byte: u8,
    bit_pos: u8,
}

impl PackedBitWriter {
    fn new(width: u32, height: u32) -> PackedBitWriter {
        let row_bytes = (width as usize).div_ceil(8);
        PackedBitWriter {
            row_bytes,
            width,
            out: Vec::with_capacity(row_bytes * (height as usize)),
            x: 0,
            cur_byte: 0,
            bit_pos: 0,
        }
    }

    #[inline]
    fn push_bit(&mut self, one: bool) {
        if self.x >= self.width {
            return;
        }
        if one {
            self.cur_byte |= 1 << (7 - self.bit_pos);
        }
        self.bit_pos += 1;
        self.x += 1;
        if self.bit_pos == 8 {
            self.out.push(self.cur_byte);
            self.cur_byte = 0;
            self.bit_pos = 0;
        }
    }

    #[inline]
    fn push_byte_chunks(&mut self, one: bool, chunks: u32) {
        let fill = if one { 0xFFu8 } else { 0x00u8 };
        for _ in 0..chunks {
            if self.x + 8 <= self.width && self.bit_pos == 0 {
                self.out.push(fill);
                self.x += 8;
            } else {
                for _ in 0..8 {
                    self.push_bit(one);
                }
            }
        }
    }

    fn finish_row(&mut self) {
        if self.bit_pos > 0 {
            self.out.push(self.cur_byte);
            self.cur_byte = 0;
            self.bit_pos = 0;
        }
        let target_len = self.out.len().div_ceil(self.row_bytes) * self.row_bytes;
        if self.out.len() < target_len {
            self.out.resize(target_len, 0);
        }
        self.x = 0;
    }
}

impl hayro_ccitt::Decoder for PackedBitWriter {
    fn push_pixel(&mut self, white: bool) {
        self.push_bit(white);
    }

    fn push_pixel_chunk(&mut self, white: bool, chunk_count: u32) {
        self.push_byte_chunks(white, chunk_count);
    }

    fn next_line(&mut self) {
        self.finish_row();
    }
}

impl hayro_jbig2::Decoder for PackedBitWriter {
    fn push_pixel(&mut self, black: bool) {
        // ISO 32000-2 §7.4.7: PDF JBIG2Decode outputs 0 = black, 1 = white.
        self.push_bit(!black);
    }

    fn push_pixel_chunk(&mut self, black: bool, chunk_count: u32) {
        self.push_byte_chunks(!black, chunk_count);
    }

    fn next_line(&mut self) {
        self.finish_row();
    }
}

/// Decode a CCITT Group 3 / Group 4 (`CCITTFaxDecode`) stream using `hayro-ccitt`.
fn decode_ccitt(
    data: &[u8],
    parms: Option<&Dictionary>,
    dict_w: u32,
    dict_h: u32,
) -> Result<DecodedSamples, String> {
    let empty = Dictionary::new();
    let p = parms.unwrap_or(&empty);
    let get_int = |k: &str, def: i64| p.get(k).and_then(Object::as_i64).unwrap_or(def);
    let get_bool = |k: &str, def: bool| match p.get(k) {
        Some(Object::Boolean(b)) => *b,
        _ => def,
    };

    let k = get_int("K", 0);
    let columns = get_int("Columns", if dict_w > 0 { dict_w as i64 } else { 1728 }).max(1) as u32;
    let rows_parm = get_int("Rows", 0);
    let rows = if rows_parm > 0 {
        rows_parm as u32
    } else if dict_h > 0 {
        dict_h
    } else {
        return Err("CCITT image has neither /Rows nor /Height".into());
    };
    check_dimensions(columns, rows)?;

    let end_of_line = get_bool("EndOfLine", false);
    let rows_are_byte_aligned = get_bool("EncodedByteAlign", false);
    let end_of_block = get_bool("EndOfBlock", true);
    // Tolerate the common real-world typo "Blackls1" (Arlington model).
    let black_is_1 = match p.get("BlackIs1").or_else(|| p.get("Blackls1")) {
        Some(Object::Boolean(b)) => *b,
        _ => false,
    };

    let encoding = if k < 0 {
        hayro_ccitt::EncodingMode::Group4
    } else if k == 0 {
        hayro_ccitt::EncodingMode::Group3_1D
    } else {
        hayro_ccitt::EncodingMode::Group3_2D { k: k as u32 }
    };

    let settings = hayro_ccitt::DecodeSettings {
        columns,
        rows,
        end_of_block,
        end_of_line,
        rows_are_byte_aligned,
        encoding,
        invert_black: black_is_1,
    };
    let mut ctx = hayro_ccitt::DecoderContext::new(settings);
    let mut writer = PackedBitWriter::new(columns, rows);

    // Tolerate truncated trailing rows if some scanlines already decoded cleanly.
    if let Err(err) = hayro_ccitt::decode(data, &mut writer, &mut ctx) {
        if writer.out.is_empty() {
            return Err(format!("CCITT decode error: {err}"));
        }
    }
    let expected = (columns as usize).div_ceil(8) * (rows as usize);
    writer.out.resize(expected, 0);

    Ok(DecodedSamples {
        width: columns,
        height: rows,
        bpc: 1,
        components: 1,
        data: writer.out,
        embedded_alpha: None,
        jpx_color_space: None,
    })
}

/// Decode a JBIG2 (`JBIG2Decode`) embedded stream using `hayro-jbig2`, resolving
/// any shared `/JBIG2Globals` dictionary stream (ISO 32000-2 §7.4.7 Table 12).
fn decode_jbig2(
    doc: &Document,
    data: &[u8],
    parms: Option<&Dictionary>,
) -> Result<DecodedSamples, String> {
    let globals: Option<Vec<u8>> = match parms.and_then(|p| p.get("JBIG2Globals")) {
        Some(obj) => match doc.resolve(obj).map_err(|e| e.to_string())? {
            Object::Stream(st) => Some(decode_stream(&st).map_err(|e| format!("JBIG2Globals: {e}"))?),
            _ => None,
        },
        None => None,
    };

    let img = hayro_jbig2::Image::new_embedded(data, globals.as_deref())
        .map_err(|e| format!("JBIG2 header error: {e:?}"))?;
    let width = img.width();
    let height = img.height();
    check_dimensions(width, height)?;

    let mut writer = PackedBitWriter::new(width, height);
    img.decode(&mut writer)
        .map_err(|e| format!("JBIG2 decode error: {e:?}"))?;

    let expected = (width as usize).div_ceil(8) * (height as usize);
    writer.out.resize(expected, 0);

    Ok(DecodedSamples {
        width,
        height,
        bpc: 1,
        components: 1,
        data: writer.out,
        embedded_alpha: None,
        jpx_color_space: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_adobe_app14_removes_only_adobe_marker() {
        let mut jpg = vec![0xFF, 0xD8];
        // Adobe APP14 (length 14)
        jpg.extend_from_slice(&[0xFF, 0xEE, 0x00, 0x0E]);
        jpg.extend_from_slice(b"Adobe\x00\x64\x00\x00\x00\x00\x00");
        // Dummy SOF0
        jpg.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x04, 0x08, 0x01]);
        jpg.extend_from_slice(&[0xFF, 0xD9]);
        let stripped = strip_adobe_app14(&jpg);
        assert_eq!(stripped, vec![0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x04, 0x08, 0x01, 0xFF, 0xD9]);
    }

    #[test]
    fn packed_bit_writer_packs_msb_first() {
        let mut w = PackedBitWriter::new(10, 1);
        for bit in [true, false, true, true, false, false, false, true, true, false] {
            w.push_bit(bit);
        }
        w.finish_row();
        assert_eq!(w.out, vec![0b1011_0001, 0b1000_0000]);
    }
}
