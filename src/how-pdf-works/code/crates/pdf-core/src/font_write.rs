//! Chapter 30: embedding and subsetting TrueType fonts for writing PDFs.
//!
//! Reads the required OpenType/TrueType tables (`head`, `hhea`, `maxp`, `hmtx`,
//! `loca`, `glyf`, `cmap`, `OS/2`, `post`, `name`), traverses composite glyphs
//! recursively, subsets and remaps glyph IDs to dense indices `0..K`, and emits
//! a complete PDF Type 0 / CIDFontType2 font with `/Encoding /Identity-H`,
//! `/CIDToGIDMap /Identity`, `/W` widths, `/FontDescriptor`, Flate-compressed
//! `/FontFile2`, and a `/ToUnicode` CMap stream.

use crate::document::Document;
use crate::object::{Dictionary, Name, ObjRef, Object, PdfString, Stream};
use crate::writer::compress_stream;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::fmt;
use std::io::Write;

#[derive(Debug)]
pub enum FontWriteError {
    InvalidFont(String),
    UnsupportedFormat(String),
    MissingTable(&'static str),
}

impl fmt::Display for FontWriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FontWriteError::InvalidFont(s) => write!(f, "invalid TrueType font: {s}"),
            FontWriteError::UnsupportedFormat(s) => write!(f, "unsupported font format: {s}"),
            FontWriteError::MissingTable(t) => write!(f, "TrueType font is missing required table '{t}'"),
        }
    }
}

impl std::error::Error for FontWriteError {}

fn read_u16(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_be_bytes([s[0], s[1]]))
}

fn read_i16(b: &[u8], off: usize) -> Option<i16> {
    b.get(off..off + 2).map(|s| i16::from_be_bytes([s[0], s[1]]))
}

fn read_u32(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

fn read_i32(b: &[u8], off: usize) -> Option<i32> {
    b.get(off..off + 4).map(|s| i32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// A parsed TrueType (`.ttf`) font ready for glyph lookup and subsetting.
#[derive(Debug, Clone)]
pub struct TrueTypeFont {
    raw: Vec<u8>,
    tables: BTreeMap<[u8; 4], (usize, usize)>,
    pub postscript_name: String,
    pub units_per_em: u16,
    pub bbox: [i16; 4],
    pub ascent: i16,
    pub descent: i16,
    pub cap_height: i16,
    pub italic_angle: f64,
    pub is_fixed_pitch: bool,
    pub weight_class: u16,
    pub num_glyphs: u16,
    pub num_h_metrics: u16,
    pub index_to_loc_format: i16,
    /// Per-glyph `(advance_width, left_side_bearing)` in font design units.
    metrics: Vec<(u16, i16)>,
    /// Unicode code point -> original glyph ID.
    cmap: HashMap<u32, u16>,
}

impl TrueTypeFont {
    /// Parse a static TrueType font (`sfntVersion` `0x00010000` or `true`).
    /// OpenType CFF (`OTTO`) and TrueType collections (`ttcf`) return
    /// `FontWriteError::UnsupportedFormat`.
    pub fn parse(data: &[u8]) -> Result<Self, FontWriteError> {
        if data.len() < 12 {
            return Err(FontWriteError::InvalidFont("file shorter than SFNT header".into()));
        }
        let sfnt = &data[0..4];
        if sfnt == b"OTTO" {
            return Err(FontWriteError::UnsupportedFormat(
                "OpenType CFF (OTTO) subsetting is not supported; supply a TrueType (.ttf) font".into(),
            ));
        }
        if sfnt == b"ttcf" {
            return Err(FontWriteError::UnsupportedFormat(
                "TrueType collections (.ttc) are not supported; supply a single-face .ttf".into(),
            ));
        }
        if sfnt != [0x00, 0x01, 0x00, 0x00] && sfnt != b"true" {
            return Err(FontWriteError::InvalidFont("unrecognised SFNT signature".into()));
        }

        let num_tables = read_u16(data, 4).unwrap_or(0) as usize;
        if data.len() < 12 + num_tables * 16 {
            return Err(FontWriteError::InvalidFont("truncated table directory".into()));
        }
        let mut tables = BTreeMap::new();
        for i in 0..num_tables {
            let rec = 12 + i * 16;
            let tag = [data[rec], data[rec + 1], data[rec + 2], data[rec + 3]];
            let offset = read_u32(data, rec + 8).unwrap_or(0) as usize;
            let length = read_u32(data, rec + 12).unwrap_or(0) as usize;
            if offset.checked_add(length).is_none_or(|end| end > data.len()) {
                return Err(FontWriteError::InvalidFont(format!(
                    "table {:?} extends past end of file",
                    String::from_utf8_lossy(&tag)
                )));
            }
            tables.insert(tag, (offset, length));
        }

        let table = |tag: &[u8; 4], name: &'static str| -> Result<&[u8], FontWriteError> {
            let &(off, len) = tables.get(tag).ok_or(FontWriteError::MissingTable(name))?;
            Ok(&data[off..off + len])
        };

        let head = table(b"head", "head")?;
        if head.len() < 54 {
            return Err(FontWriteError::InvalidFont("head table too short".into()));
        }
        let units_per_em = read_u16(head, 18).unwrap_or(0);
        if units_per_em == 0 {
            return Err(FontWriteError::InvalidFont("unitsPerEm is 0".into()));
        }
        let bbox = [
            read_i16(head, 36).unwrap_or(0),
            read_i16(head, 38).unwrap_or(0),
            read_i16(head, 40).unwrap_or(0),
            read_i16(head, 42).unwrap_or(0),
        ];
        let index_to_loc_format = read_i16(head, 50).unwrap_or(0);
        if index_to_loc_format != 0 && index_to_loc_format != 1 {
            return Err(FontWriteError::InvalidFont(format!(
                "invalid head.indexToLocFormat {index_to_loc_format}"
            )));
        }

        let hhea = table(b"hhea", "hhea")?;
        if hhea.len() < 36 {
            return Err(FontWriteError::InvalidFont("hhea table too short".into()));
        }
        let ascent = read_i16(hhea, 4).unwrap_or(0);
        let descent = read_i16(hhea, 6).unwrap_or(0);
        let num_h_metrics = read_u16(hhea, 34).unwrap_or(0);

        let maxp = table(b"maxp", "maxp")?;
        if maxp.len() < 6 {
            return Err(FontWriteError::InvalidFont("maxp table too short".into()));
        }
        let num_glyphs = read_u16(maxp, 4).unwrap_or(0);
        if num_glyphs == 0 || num_h_metrics == 0 {
            return Err(FontWriteError::InvalidFont("font has zero glyphs or metrics".into()));
        }

        // Verify loca and glyf exist.
        let _ = table(b"loca", "loca")?;
        let _ = table(b"glyf", "glyf")?;

        // Parse hmtx into per-glyph (advance, lsb).
        let hmtx = table(b"hmtx", "hmtx")?;
        let mut metrics = Vec::with_capacity(num_glyphs as usize);
        let mut last_adv = 0u16;
        let nhm = (num_h_metrics as usize).min(num_glyphs as usize);
        for i in 0..nhm {
            let adv = read_u16(hmtx, i * 4)
                .ok_or_else(|| FontWriteError::InvalidFont("truncated hmtx".into()))?;
            let lsb = read_i16(hmtx, i * 4 + 2)
                .ok_or_else(|| FontWriteError::InvalidFont("truncated hmtx".into()))?;
            last_adv = adv;
            metrics.push((adv, lsb));
        }
        let lsb_base = nhm * 4;
        for i in nhm..num_glyphs as usize {
            let lsb = read_i16(hmtx, lsb_base + (i - nhm) * 2).unwrap_or(0);
            metrics.push((last_adv, lsb));
        }

        // Optional OS/2 table for weight and cap height.
        let (mut weight_class, mut cap_height) = (400u16, (ascent as f64 * 0.7) as i16);
        if let Some(&(off, len)) = tables.get(b"OS/2") {
            let os2 = &data[off..off + len];
            if let Some(w) = read_u16(os2, 4) {
                weight_class = w;
            }
            let ver = read_u16(os2, 0).unwrap_or(0);
            if ver >= 2 {
                if let Some(ch) = read_i16(os2, 88) {
                    if ch > 0 {
                        cap_height = ch;
                    }
                }
            }
        }

        // Optional post table for italicAngle and isFixedPitch.
        let (mut italic_angle, mut is_fixed_pitch) = (0.0f64, false);
        if let Some(&(off, len)) = tables.get(b"post") {
            let post = &data[off..off + len];
            if let Some(fixed) = read_i32(post, 4) {
                italic_angle = (fixed as f64) / 65536.0;
            }
            if let Some(fp) = read_u32(post, 12) {
                is_fixed_pitch = fp != 0;
            }
        }

        // Optional name table for PostScript name (nameID = 6).
        let postscript_name = tables
            .get(b"name")
            .and_then(|&(off, len)| parse_postscript_name(&data[off..off + len]))
            .unwrap_or_else(|| "EmbeddedTrueType".into());

        // Parse cmap (prefer format 12 full Unicode, fall back to format 4 BMP).
        let cmap_bytes = table(b"cmap", "cmap")?;
        let cmap = parse_cmap(cmap_bytes, num_glyphs)?;

        Ok(TrueTypeFont {
            raw: data.to_vec(),
            tables,
            postscript_name,
            units_per_em,
            bbox,
            ascent,
            descent,
            cap_height,
            italic_angle,
            is_fixed_pitch,
            weight_class,
            num_glyphs,
            num_h_metrics,
            index_to_loc_format,
            metrics,
            cmap,
        })
    }

    pub fn raw_bytes(&self) -> &[u8] {
        &self.raw
    }

    /// Look up the original glyph ID for Unicode scalar `ch` (returns `0` / `.notdef` if absent).
    pub fn glyph_id(&self, ch: char) -> u16 {
        self.cmap.get(&(ch as u32)).copied().unwrap_or(0)
    }

    /// Advance width of `gid` scaled to 1000-unit PDF glyph space.
    pub fn width_1000(&self, gid: u16) -> i64 {
        let adv = self.metrics.get(gid as usize).map(|m| m.0).unwrap_or(0) as f64;
        ((adv * 1000.0) / (self.units_per_em as f64)).round() as i64
    }

    fn scale_1000(&self, val: i16) -> i64 {
        ((val as f64 * 1000.0) / (self.units_per_em as f64)).round() as i64
    }

    fn table_slice(&self, tag: &[u8; 4]) -> Option<&[u8]> {
        self.tables.get(tag).map(|&(off, len)| &self.raw[off..off + len])
    }

    /// Byte range `(start, end)` inside the `glyf` table for `gid`.
    fn glyph_range(&self, gid: u16) -> Result<(usize, usize), FontWriteError> {
        let loca = self.table_slice(b"loca").ok_or(FontWriteError::MissingTable("loca"))?;
        let glyf = self.table_slice(b"glyf").ok_or(FontWriteError::MissingTable("glyf"))?;
        let idx = gid as usize;
        let (start, end) = if self.index_to_loc_format == 0 {
            let s = read_u16(loca, idx * 2)
                .ok_or_else(|| FontWriteError::InvalidFont("loca short out of range".into()))?
                as usize
                * 2;
            let e = read_u16(loca, (idx + 1) * 2)
                .ok_or_else(|| FontWriteError::InvalidFont("loca short out of range".into()))?
                as usize
                * 2;
            (s, e)
        } else {
            let s = read_u32(loca, idx * 4)
                .ok_or_else(|| FontWriteError::InvalidFont("loca long out of range".into()))?
                as usize;
            let e = read_u32(loca, (idx + 1) * 4)
                .ok_or_else(|| FontWriteError::InvalidFont("loca long out of range".into()))?
                as usize;
            (s, e)
        };
        if start > end || end > glyf.len() {
            return Err(FontWriteError::InvalidFont(format!(
                "invalid glyf range {start}..{end} for gid {gid}"
            )));
        }
        Ok((start, end))
    }

    /// Build a standalone subset TrueType font containing `.notdef` (GID 0),
    /// every GID in `requested_gids`, and all transitive composite-glyph
    /// components. Returns `(subset_ttf_bytes, old_gid -> new_gid)`.
    pub fn subset(&self, requested_gids: &BTreeSet<u16>) -> Result<(Vec<u8>, HashMap<u16, u16>), FontWriteError> {
        let glyf = self.table_slice(b"glyf").ok_or(FontWriteError::MissingTable("glyf"))?;

        // 1. Transitive closure over composite glyphs starting from {0} U requested.
        let mut retained: BTreeSet<u16> = BTreeSet::new();
        let mut queue: VecDeque<u16> = VecDeque::new();
        retained.insert(0);
        queue.push_back(0);
        for &g in requested_gids {
            if g < self.num_glyphs && retained.insert(g) {
                queue.push_back(g);
            }
        }
        while let Some(gid) = queue.pop_front() {
            let (start, end) = self.glyph_range(gid)?;
            if end - start >= 10 {
                let slice = &glyf[start..end];
                if read_i16(slice, 0).unwrap_or(0) < 0 {
                    for (_, comp_gid) in composite_components(slice)? {
                        if comp_gid < self.num_glyphs && retained.insert(comp_gid) {
                            queue.push_back(comp_gid);
                        }
                    }
                }
            }
        }

        // 2. Assign dense subset GIDs 0..K in ascending order of original GID (0 -> 0).
        let retained_list: Vec<u16> = retained.into_iter().collect();
        let mut remap: HashMap<u16, u16> = HashMap::with_capacity(retained_list.len());
        for (new_idx, &old_gid) in retained_list.iter().enumerate() {
            remap.insert(old_gid, new_idx as u16);
        }
        let new_count = retained_list.len() as u16;

        // 3. Build new `glyf`, long-format `loca`, and `hmtx`.
        let mut new_glyf: Vec<u8> = Vec::new();
        let mut new_loca: Vec<u8> = Vec::with_capacity((retained_list.len() + 1) * 4);
        let mut new_hmtx: Vec<u8> = Vec::with_capacity(retained_list.len() * 4);

        for &old_gid in &retained_list {
            let (adv, lsb) = self.metrics[old_gid as usize];
            new_hmtx.extend_from_slice(&adv.to_be_bytes());
            new_hmtx.extend_from_slice(&lsb.to_be_bytes());

            new_loca.extend_from_slice(&(new_glyf.len() as u32).to_be_bytes());
            let (start, end) = self.glyph_range(old_gid)?;
            if end > start {
                let mut gbytes = glyf[start..end].to_vec();
                if gbytes.len() >= 10 && read_i16(&gbytes, 0).unwrap_or(0) < 0 {
                    for (field_off, comp_gid) in composite_components(&gbytes)? {
                        let new_comp = remap.get(&comp_gid).copied().unwrap_or(0);
                        gbytes[field_off..field_off + 2].copy_from_slice(&new_comp.to_be_bytes());
                    }
                }
                new_glyf.extend_from_slice(&gbytes);
                while new_glyf.len() % 4 != 0 {
                    new_glyf.push(0);
                }
            }
        }
        // Final loca sentinel offset.
        new_loca.extend_from_slice(&(new_glyf.len() as u32).to_be_bytes());
        // TrueType requires a non-empty glyf table even if all glyphs are blank.
        if new_glyf.is_empty() {
            new_glyf.extend_from_slice(&[0u8; 4]);
        }

        // 4. Patch `head`, `hhea`, `maxp`, and emit minimal `post` v3.0.
        let mut new_head = self.table_slice(b"head").unwrap().to_vec();
        new_head[8..12].copy_from_slice(&[0, 0, 0, 0]); // checkSumAdjustment filled after assembly
        new_head[50..52].copy_from_slice(&1i16.to_be_bytes()); // long loca (format 1)

        let mut new_hhea = self.table_slice(b"hhea").unwrap().to_vec();
        new_hhea[34..36].copy_from_slice(&new_count.to_be_bytes());

        let mut new_maxp = self.table_slice(b"maxp").unwrap().to_vec();
        new_maxp[4..6].copy_from_slice(&new_count.to_be_bytes());

        let mut new_post = vec![0u8; 32];
        new_post[0..4].copy_from_slice(&0x0003_0000u32.to_be_bytes()); // format 3.0 (no glyph names)
        if let Some(old_post) = self.table_slice(b"post") {
            let copy_len = old_post.len().min(32);
            if copy_len > 4 {
                new_post[4..copy_len].copy_from_slice(&old_post[4..copy_len]);
            }
        }

        let mut out_tables: BTreeMap<[u8; 4], Vec<u8>> = BTreeMap::new();
        out_tables.insert(*b"glyf", new_glyf);
        out_tables.insert(*b"head", new_head);
        out_tables.insert(*b"hhea", new_hhea);
        out_tables.insert(*b"hmtx", new_hmtx);
        out_tables.insert(*b"loca", new_loca);
        out_tables.insert(*b"maxp", new_maxp);
        out_tables.insert(*b"post", new_post);
        // Copy TrueType hinting programs verbatim if present.
        for tag in [b"cvt ", b"fpgm", b"prep"] {
            if let Some(bytes) = self.table_slice(tag) {
                out_tables.insert(*tag, bytes.to_vec());
            }
        }

        let sfnt = assemble_sfnt(&out_tables);
        Ok((sfnt, remap))
    }
}

/// Walk a composite `glyf` record and return `(offset_of_glyphIndex, original_comp_gid)` pairs
/// (OpenType `glyf` specification, Composite Glyph Description).
fn composite_components(slice: &[u8]) -> Result<Vec<(usize, u16)>, FontWriteError> {
    const ARG_1_AND_2_ARE_WORDS: u16 = 0x0001;
    const WE_HAVE_A_SCALE: u16 = 0x0008;
    const MORE_COMPONENTS: u16 = 0x0020;
    const WE_HAVE_AN_X_AND_Y_SCALE: u16 = 0x0040;
    const WE_HAVE_A_TWO_BY_TWO: u16 = 0x0080;

    let mut out = Vec::new();
    let mut pos = 10usize;
    loop {
        let flags = read_u16(slice, pos)
            .ok_or_else(|| FontWriteError::InvalidFont("truncated composite glyph flags".into()))?;
        let gid = read_u16(slice, pos + 2)
            .ok_or_else(|| FontWriteError::InvalidFont("truncated composite glyph index".into()))?;
        out.push((pos + 2, gid));
        pos += 4;
        pos += if flags & ARG_1_AND_2_ARE_WORDS != 0 { 4 } else { 2 };
        if flags & WE_HAVE_A_SCALE != 0 {
            pos += 2;
        } else if flags & WE_HAVE_AN_X_AND_Y_SCALE != 0 {
            pos += 4;
        } else if flags & WE_HAVE_A_TWO_BY_TWO != 0 {
            pos += 8;
        }
        if pos > slice.len() {
            return Err(FontWriteError::InvalidFont("composite glyph overflows record".into()));
        }
        if flags & MORE_COMPONENTS == 0 {
            break;
        }
    }
    Ok(out)
}

fn sfnt_checksum(bytes: &[u8]) -> u32 {
    let mut sum = 0u32;
    let mut i = 0;
    while i < bytes.len() {
        let b0 = bytes[i];
        let b1 = bytes.get(i + 1).copied().unwrap_or(0);
        let b2 = bytes.get(i + 2).copied().unwrap_or(0);
        let b3 = bytes.get(i + 3).copied().unwrap_or(0);
        sum = sum.wrapping_add(u32::from_be_bytes([b0, b1, b2, b3]));
        i += 4;
    }
    sum
}

/// Assemble sorted tables into a valid TrueType SFNT binary with table
/// checksums, 4-byte alignment, and `head.checkSumAdjustment`.
fn assemble_sfnt(tables: &BTreeMap<[u8; 4], Vec<u8>>) -> Vec<u8> {
    let n = tables.len() as u16;
    let mut entry_selector = 0u16;
    let mut max_pow2 = 1u16;
    while max_pow2 * 2 <= n {
        max_pow2 *= 2;
        entry_selector += 1;
    }
    let search_range = max_pow2 * 16;
    let range_shift = n * 16 - search_range;

    let mut out = Vec::new();
    out.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    out.extend_from_slice(&n.to_be_bytes());
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&entry_selector.to_be_bytes());
    out.extend_from_slice(&range_shift.to_be_bytes());

    let dir_end = 12 + tables.len() * 16;
    let mut cursor = dir_end;
    let mut head_file_offset = None;

    for (tag, data) in tables {
        if tag == b"head" {
            head_file_offset = Some(cursor);
        }
        let csum = sfnt_checksum(data);
        out.extend_from_slice(tag);
        out.extend_from_slice(&csum.to_be_bytes());
        out.extend_from_slice(&(cursor as u32).to_be_bytes());
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let padded = (data.len() + 3) & !3;
        cursor += padded;
    }

    for data in tables.values() {
        out.extend_from_slice(data);
        while out.len() % 4 != 0 {
            out.push(0);
        }
    }

    if let Some(hoff) = head_file_offset {
        let total = sfnt_checksum(&out);
        let adj = 0xB1B0_AFBAu32.wrapping_sub(total);
        out[hoff + 8..hoff + 12].copy_from_slice(&adj.to_be_bytes());
    }
    out
}

fn parse_postscript_name(name: &[u8]) -> Option<String> {
    let count = read_u16(name, 2)? as usize;
    let str_off = read_u16(name, 4)? as usize;
    let mut fallback = None;
    for i in 0..count {
        let rec = 6 + i * 12;
        let platform = read_u16(name, rec)?;
        let encoding = read_u16(name, rec + 2)?;
        let name_id = read_u16(name, rec + 6)?;
        let length = read_u16(name, rec + 8)? as usize;
        let offset = read_u16(name, rec + 10)? as usize;
        if name_id != 6 {
            continue;
        }
        let bytes = name.get(str_off + offset..str_off + offset + length)?;
        if platform == 3 && (encoding == 1 || encoding == 10) {
            let units: Vec<u16> = bytes
                .chunks_exact(2)
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect();
            let s = String::from_utf16_lossy(&units);
            let clean = sanitise_ps_name(&s);
            if !clean.is_empty() {
                return Some(clean);
            }
        } else if platform == 1 && encoding == 0 {
            let s = String::from_utf8_lossy(bytes);
            let clean = sanitise_ps_name(&s);
            if !clean.is_empty() {
                fallback = Some(clean);
            }
        }
    }
    fallback
}

fn sanitise_ps_name(s: &str) -> String {
    s.bytes()
        .filter(|&b| (b'!'..=b'~').contains(&b) && !crate::lexer::is_delimiter(b))
        .map(|b| b as char)
        .collect()
}

fn parse_cmap(cmap: &[u8], num_glyphs: u16) -> Result<HashMap<u32, u16>, FontWriteError> {
    let num_tables = read_u16(cmap, 2)
        .ok_or_else(|| FontWriteError::InvalidFont("cmap header too short".into()))?
        as usize;
    let mut fmt12_off = None;
    let mut fmt4_off = None;
    for i in 0..num_tables {
        let rec = 4 + i * 8;
        let platform = read_u16(cmap, rec).unwrap_or(0);
        let encoding = read_u16(cmap, rec + 2).unwrap_or(0);
        let offset = read_u32(cmap, rec + 4).unwrap_or(0) as usize;
        let fmt = read_u16(cmap, offset).unwrap_or(0);
        if fmt == 12 && (platform == 0 || (platform == 3 && encoding == 10)) {
            fmt12_off = Some(offset);
        } else if fmt == 4 && (platform == 0 || (platform == 3 && encoding == 1)) {
            fmt4_off.get_or_insert(offset);
        }
    }

    let mut map = HashMap::new();
    if let Some(off) = fmt12_off {
        let num_groups = read_u32(cmap, off + 12).unwrap_or(0) as usize;
        for g in 0..num_groups {
            let base = off + 16 + g * 12;
            let Some(start) = read_u32(cmap, base) else { break };
            let Some(end) = read_u32(cmap, base + 4) else { break };
            let Some(start_gid) = read_u32(cmap, base + 8) else { break };
            if end < start || end - start > 0x11_0000 {
                continue;
            }
            for cp in start..=end {
                let gid = start_gid + (cp - start);
                if gid < num_glyphs as u32 {
                    map.insert(cp, gid as u16);
                }
            }
        }
        return Ok(map);
    }

    if let Some(off) = fmt4_off {
        let seg_count_x2 = read_u16(cmap, off + 6).unwrap_or(0) as usize;
        let seg_count = seg_count_x2 / 2;
        let end_off = off + 14;
        let start_off = end_off + seg_count_x2 + 2;
        let delta_off = start_off + seg_count_x2;
        let range_off = delta_off + seg_count_x2;
        for i in 0..seg_count {
            let Some(end_c) = read_u16(cmap, end_off + i * 2) else { break };
            let Some(start_c) = read_u16(cmap, start_off + i * 2) else { break };
            let Some(id_delta) = read_i16(cmap, delta_off + i * 2) else { break };
            let Some(id_range_off) = read_u16(cmap, range_off + i * 2) else { break };
            if start_c == 0xFFFF && end_c == 0xFFFF {
                break;
            }
            for cp in start_c..=end_c {
                let gid = if id_range_off == 0 {
                    (cp as i32 + id_delta as i32).rem_euclid(65536) as u16
                } else {
                    let glyph_idx_pos =
                        range_off + i * 2 + id_range_off as usize + (cp - start_c) as usize * 2;
                    let raw_gid = read_u16(cmap, glyph_idx_pos).unwrap_or(0);
                    if raw_gid == 0 {
                        0
                    } else {
                        (raw_gid as i32 + id_delta as i32).rem_euclid(65536) as u16
                    }
                };
                if gid < num_glyphs {
                    map.insert(cp as u32, gid);
                }
            }
        }
        return Ok(map);
    }

    Err(FontWriteError::InvalidFont("no Unicode cmap subtable (format 4 or 12) found".into()))
}

// ------------------------------------------ Type 0 / CIDFontType2 embedding

/// Result of embedding a subset TrueType font into a `Document`.
#[derive(Debug, Clone)]
pub struct EmbeddedFont {
    /// Indirect reference to the `/Type0` font dictionary (place in `/Resources /Font`).
    pub font_ref: ObjRef,
    /// Tagged PostScript name written in `/BaseFont`, e.g. `"KLMNOP+DejaVuSans"`.
    pub base_font: String,
    pub full_font_bytes: usize,
    pub subset_font_bytes: usize,
    pub compressed_font_bytes: usize,
    pub original_glyphs: u16,
    pub subset_glyphs: usize,
    /// Unicode scalar -> subset 16-bit glyph ID (CID).
    char_to_cid: HashMap<char, u16>,
    /// Subset CID -> advance width in 1000-unit glyph space.
    cid_widths: Vec<i64>,
}

impl EmbeddedFont {
    /// Encode `text` as a 2-byte big-endian CID byte vector for use with
    /// `PdfString::hex(font.encode_text(text))` and `Tj`.
    pub fn encode_text(&self, text: &str) -> Vec<u8> {
        let mut out = Vec::with_capacity(text.chars().count() * 2);
        for ch in text.chars() {
            let cid = self.char_to_cid.get(&ch).copied().unwrap_or(0);
            out.extend_from_slice(&cid.to_be_bytes());
        }
        out
    }

    /// Format a `Tj` operand `<XXXX...>` for `text` directly as ASCII bytes.
    pub fn hex_operand(&self, text: &str) -> String {
        let bytes = self.encode_text(text);
        let mut s = String::with_capacity(bytes.len() * 2 + 2);
        s.push('<');
        for b in bytes {
            use std::fmt::Write as _;
            let _ = write!(s, "{b:02X}");
        }
        s.push('>');
        s
    }

    /// Approximate horizontal advance of `text` in PDF user-space points at `font_size`.
    pub fn measure_width(&self, text: &str, font_size: f64) -> f64 {
        let sum: i64 = text
            .chars()
            .map(|ch| {
                let cid = self.char_to_cid.get(&ch).copied().unwrap_or(0) as usize;
                self.cid_widths.get(cid).copied().unwrap_or(0)
            })
            .sum();
        (sum as f64) * font_size / 1000.0
    }
}

/// Deterministic 6-letter uppercase subset tag (`ABCDEF+Name`, ISO 32000-2 §9.6.4).
fn subset_tag(ps_name: &str, used_gids: &BTreeSet<u16>) -> String {
    let mut h = Sha256::new();
    h.update(ps_name.as_bytes());
    for &g in used_gids {
        h.update(g.to_be_bytes());
    }
    let digest = h.finalize();
    (0..6).map(|i| (b'A' + (digest[i] % 26)) as char).collect()
}

/// Build a `/ToUnicode` CMap stream mapping 2-byte subset CIDs to UTF-16BE
/// Unicode code units (ISO 32000-2 §9.10.3).
fn build_tounicode_cmap(cid_to_char: &BTreeMap<u16, char>) -> Vec<u8> {
    let mut out = Vec::new();
    let _ = writeln!(out, "/CIDInit /ProcSet findresource begin");
    let _ = writeln!(out, "12 dict begin");
    let _ = writeln!(out, "begincmap");
    let _ = writeln!(out, "/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def");
    let _ = writeln!(out, "/CMapName /Adobe-Identity-UCS def");
    let _ = writeln!(out, "/CMapType 2 def");
    let _ = writeln!(out, "1 begincodespacerange");
    let _ = writeln!(out, "<0000> <FFFF>");
    let _ = writeln!(out, "endcodespacerange");

    let entries: Vec<(u16, char)> = cid_to_char.iter().map(|(&k, &v)| (k, v)).collect();
    // Adobe CMap rules limit each beginbfchar block to at most 100 entries.
    for chunk in entries.chunks(100) {
        let _ = writeln!(out, "{} beginbfchar", chunk.len());
        for &(cid, ch) in chunk {
            let mut u16buf = [0u16; 2];
            let units = ch.encode_utf16(&mut u16buf);
            let _ = write!(out, "<{cid:04X}> <");
            for u in &*units {
                let _ = write!(out, "{u:04X}");
            }
            let _ = writeln!(out, ">");
        }
        let _ = writeln!(out, "endbfchar");
    }

    let _ = writeln!(out, "endcmap");
    let _ = writeln!(out, "CMapName currentdict /CMap defineresource pop");
    let _ = writeln!(out, "end");
    let _ = writeln!(out, "end");
    out
}

/// Subset `font` to the glyphs needed for `used_text` (plus `.notdef` and any
/// composite components) and embed it into `doc` as a `/Type0` / `/CIDFontType2`
/// font with `/ToUnicode`.
pub fn embed_truetype_subset(
    doc: &mut Document,
    font: &TrueTypeFont,
    used_text: &str,
) -> Result<EmbeddedFont, FontWriteError> {
    let mut used_chars: BTreeSet<char> = BTreeSet::new();
    let mut used_gids: BTreeSet<u16> = BTreeSet::new();
    used_gids.insert(0);
    for ch in used_text.chars() {
        used_chars.insert(ch);
        used_gids.insert(font.glyph_id(ch));
    }

    let (subset_bytes, remap) = font.subset(&used_gids)?;
    let subset_font_bytes = subset_bytes.len();
    let subset_glyphs = remap.len();

    let tag = subset_tag(&font.postscript_name, &used_gids);
    let base_font = format!("{tag}+{}", font.postscript_name);

    // Build reverse map new_cid -> old_gid to emit /W widths in order 0..K.
    let mut new_to_old = vec![0u16; subset_glyphs];
    for (&old_g, &new_g) in &remap {
        if (new_g as usize) < new_to_old.len() {
            new_to_old[new_g as usize] = old_g;
        }
    }
    let cid_widths: Vec<i64> = new_to_old.iter().map(|&old| font.width_1000(old)).collect();

    let mut char_to_cid: HashMap<char, u16> = HashMap::with_capacity(used_chars.len());
    let mut cid_to_char: BTreeMap<u16, char> = BTreeMap::new();
    for ch in used_chars {
        let old_g = font.glyph_id(ch);
        if let Some(&new_cid) = remap.get(&old_g) {
            char_to_cid.insert(ch, new_cid);
            if new_cid != 0 {
                cid_to_char.entry(new_cid).or_insert(ch);
            }
        }
    }

    // 1. /FontFile2 stream (Flate-compressed, with /Length1 = uncompressed size).
    let mut ff_dict = Dictionary::new();
    ff_dict.insert(Name::new("Length1"), Object::Integer(subset_font_bytes as i64));
    let mut ff_stream = Stream::new(ff_dict, subset_bytes);
    compress_stream(&mut ff_stream);
    let compressed_font_bytes = ff_stream.data.len();
    let ff_ref = doc.add(Object::Stream(ff_stream));

    // 2. /FontDescriptor (ISO 32000-2 Table 120).
    let mut flags: i64 = 32; // Nonsymbolic (bit 6)
    if font.is_fixed_pitch {
        flags |= 1; // FixedPitch (bit 1)
    }
    if font.italic_angle.abs() > 0.1 {
        flags |= 64; // Italic (bit 7)
    }
    let stem_v: i64 = if font.weight_class >= 700 { 120 } else { 80 };
    let mut fd = Dictionary::new();
    fd.insert(Name::new("Type"), Object::Name(Name::new("FontDescriptor")));
    fd.insert(Name::new("FontName"), Object::Name(Name::new(&base_font)));
    fd.insert(Name::new("Flags"), Object::Integer(flags));
    fd.insert(
        Name::new("FontBBox"),
        Object::Array(
            font.bbox
                .iter()
                .map(|&v| Object::Integer(font.scale_1000(v)))
                .collect(),
        ),
    );
    fd.insert(Name::new("ItalicAngle"), Object::Real(font.italic_angle));
    fd.insert(Name::new("Ascent"), Object::Integer(font.scale_1000(font.ascent)));
    fd.insert(Name::new("Descent"), Object::Integer(font.scale_1000(font.descent)));
    fd.insert(Name::new("CapHeight"), Object::Integer(font.scale_1000(font.cap_height)));
    fd.insert(Name::new("StemV"), Object::Integer(stem_v));
    fd.insert(Name::new("FontFile2"), Object::Reference(ff_ref));
    let fd_ref = doc.add(Object::Dictionary(fd));

    // 3. /CIDFontType2 descendant dictionary (ISO 32000-2 Table 115).
    let mut csi = Dictionary::new();
    csi.insert(Name::new("Registry"), Object::String(PdfString::literal(b"Adobe")));
    csi.insert(Name::new("Ordering"), Object::String(PdfString::literal(b"Identity")));
    csi.insert(Name::new("Supplement"), Object::Integer(0));

    let w_array = Object::Array(vec![
        Object::Integer(0),
        Object::Array(cid_widths.iter().map(|&w| Object::Integer(w)).collect()),
    ]);

    let mut cid_font = Dictionary::new();
    cid_font.insert(Name::new("Type"), Object::Name(Name::new("Font")));
    cid_font.insert(Name::new("Subtype"), Object::Name(Name::new("CIDFontType2")));
    cid_font.insert(Name::new("BaseFont"), Object::Name(Name::new(&base_font)));
    cid_font.insert(Name::new("CIDSystemInfo"), Object::Dictionary(csi));
    cid_font.insert(Name::new("FontDescriptor"), Object::Reference(fd_ref));
    cid_font.insert(Name::new("DW"), Object::Integer(cid_widths.first().copied().unwrap_or(1000)));
    cid_font.insert(Name::new("W"), w_array);
    cid_font.insert(Name::new("CIDToGIDMap"), Object::Name(Name::new("Identity")));
    let cid_ref = doc.add(Object::Dictionary(cid_font));

    // 4. /ToUnicode CMap stream.
    let mut tu_stream = Stream::new(Dictionary::new(), build_tounicode_cmap(&cid_to_char));
    compress_stream(&mut tu_stream);
    let tu_ref = doc.add(Object::Stream(tu_stream));

    // 5. /Type0 composite font dictionary (ISO 32000-2 Table 119).
    let mut type0 = Dictionary::new();
    type0.insert(Name::new("Type"), Object::Name(Name::new("Font")));
    type0.insert(Name::new("Subtype"), Object::Name(Name::new("Type0")));
    type0.insert(Name::new("BaseFont"), Object::Name(Name::new(&base_font)));
    type0.insert(Name::new("Encoding"), Object::Name(Name::new("Identity-H")));
    type0.insert(Name::new("DescendantFonts"), Object::Array(vec![Object::Reference(cid_ref)]));
    type0.insert(Name::new("ToUnicode"), Object::Reference(tu_ref));
    let font_ref = doc.add(Object::Dictionary(type0));

    Ok(EmbeddedFont {
        font_ref,
        base_font,
        full_font_bytes: font.raw.len(),
        subset_font_bytes,
        compressed_font_bytes,
        original_glyphs: font.num_glyphs,
        subset_glyphs,
        char_to_cid,
        cid_widths,
    })
}

/// Build a Unicode PDF 2.0 demonstration document using a subset of `ttf_bytes`
/// (Chapter 30): accented Latin, Greek, and symbols, with exact subset stats.
pub fn build_unicode_font_sample(
    ttf_bytes: &[u8],
    custom_lines: Option<&[&str]>,
) -> Result<(Document, EmbeddedFont), FontWriteError> {
    let font = TrueTypeFont::parse(ttf_bytes)?;
    let default_lines = [
        "Embedded & Subsetted TrueType in PDF 2.0",
        "Accented Latin: café, naïve, résumé, Zürich, São Paulo",
        "Greek & math: α + β = γ, π ≈ 3.14159, ∑ᵢ xᵢ → ∞",
        "Currency & punctuation: €42.00 · £19.99 · ¥3,000 — “quoted”",
    ];
    let lines: &[&str] = custom_lines.unwrap_or(&default_lines);
    let all_text = lines.join("\n");

    let mut doc = Document::new("2.0");
    let embedded = embed_truetype_subset(&mut doc, &font, &all_text)?;

    let mut fonts = Dictionary::new();
    fonts.insert(Name::new("F1"), Object::Reference(embedded.font_ref));
    let mut resources = Dictionary::new();
    resources.insert(Name::new("Font"), Object::Dictionary(fonts));

    let mut content = Vec::new();
    let _ = writeln!(content, "0.953 0.929 0.886 rg 54 670 504 68 re f");
    let _ = writeln!(content, "0.702 0.149 0.118 RG 1.5 w 54 670 504 68 re S");
    for (i, line) in lines.iter().enumerate() {
        let (size, y, rgb) = if i == 0 {
            (18.0, 700.0, "0.118 0.106 0.094")
        } else {
            (12.5, 636.0 - ((i - 1) as f64) * 26.0, "0.15 0.15 0.15")
        };
        let hex = embedded.hex_operand(line);
        let _ = writeln!(content, "{rgb} rg BT /F1 {size:.1} Tf 72 {y:.1} Td {hex} Tj ET");
    }

    crate::writer::add_page(&mut doc, crate::pages::DEFAULT_MEDIA_BOX, resources, content)
        .map_err(|e| FontWriteError::InvalidFont(e.to_string()))?;

    let mut info = Dictionary::new();
    info.insert(Name::new("Title"), Object::String(PdfString::literal(b"Subset TrueType Sample")));
    let info_ref = doc.add(Object::Dictionary(info));
    doc.trailer_mut().insert(Name::new("Info"), Object::Reference(info_ref));

    Ok((doc, embedded))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::writer::WriteOptions;
    use crate::MemSource;

    #[test]
    fn subset_dejavu_round_trips_unicode_and_shrinks_dramatically() {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/DejaVuSans.ttf");
        let ttf_bytes = std::fs::read(&path).expect("DejaVuSans.ttf fixture");
        let (doc, emb) = build_unicode_font_sample(&ttf_bytes, None).unwrap();

        assert!(emb.base_font.ends_with("+DejaVuSans"), "got {}", emb.base_font);
        assert!(
            emb.subset_font_bytes < emb.full_font_bytes / 15,
            "expected dramatic subsetting: {} -> {}",
            emb.full_font_bytes,
            emb.subset_font_bytes
        );

        let pdf_bytes = doc.to_bytes(&WriteOptions::default()).unwrap();
        let reopened = Document::from_source(Box::new(MemSource::new(pdf_bytes))).unwrap();
        assert!(reopened.repaired.is_none());
        let (pages, _) = crate::pages::pages(&reopened).unwrap();
        let mut it = crate::interp::Interpreter::new(&reopened, crate::extract::TextDevice::default());
        it.run_page(&pages[0]).unwrap();
        let extracted = crate::extract::lines(&it.device.chars).join("\n");
        assert!(extracted.contains("café"), "got: {extracted}");
        assert!(extracted.contains("π ≈ 3.14159"), "got: {extracted}");
        assert!(extracted.contains("€42.00"), "got: {extracted}");
    }
}
