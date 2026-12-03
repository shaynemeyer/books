//! Chapter 7: object streams. The decoded data starts with N pairs of
//! integers (object number, offset), then the objects themselves, back to
//! back. Offsets count from /First.

use crate::filters::decode_stream;
use crate::object::{Object, Stream};
use crate::parser::Parser;

#[derive(Debug)]
pub(crate) struct ObjStm {
    /// (object number, start of the object in `data`)
    pub offsets: Vec<(u32, usize)>,
    pub data: Vec<u8>,
}

impl ObjStm {
    /// Decode an object stream and read its header of number pairs.
    pub fn parse(s: &Stream) -> Result<ObjStm, String> {
        if s.dict.type_name().as_deref() != Some("ObjStm") {
            return Err("not /Type /ObjStm".into());
        }
        let n = s.dict.get("N").and_then(Object::as_i64).ok_or("missing /N")?;
        let first = s.dict.get("First").and_then(Object::as_i64).ok_or("missing /First")?;
        if n < 0 || first < 0 {
            return Err("negative /N or /First".into());
        }
        let data = decode_stream(s).map_err(|e| e.to_string())?;
        let mut p = Parser::new(&data);
        // Cap the allocation by what the data could possibly hold.
        let mut offsets = Vec::with_capacity((n as usize).min(data.len() / 4 + 1));
        for _ in 0..n {
            match (p.parse_object(), p.parse_object()) {
                (Ok(Object::Integer(obj)), Ok(Object::Integer(off))) if obj > 0 && obj <= u32::MAX as i64 && off >= 0 => {
                    offsets.push((obj as u32, first as usize + off as usize));
                }
                _ => return Err("bad number pair in the header".into()),
            }
        }
        Ok(ObjStm { offsets, data })
    }

    /// Parse the object at `index`, checking that it is object `num`.
    pub fn object(&self, index: usize, num: u32) -> Result<Object, String> {
        let &(found, start) = self.offsets.get(index).ok_or("index past /N")?;
        if found != num {
            return Err(format!("index {index} holds object {found}, not {num}"));
        }
        let bytes = self.data.get(start..).ok_or("offset past the end of the data")?;
        Parser::new(bytes).parse_object().map_err(|e| e.to_string())
    }
}
