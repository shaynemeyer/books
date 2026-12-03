//! Chapter 5: read one indirect object, `N G obj … endobj`, at a known
//! offset, including stream data.
//!
//! Until Chapter 6 parses the cross-reference table, callers pass the
//! offset themselves.

use crate::lexer::Token;
use crate::object::{Dictionary, LengthSource, ObjRef, Object, Stream};
use crate::parser::{ParseError, Parser};
use crate::source::ByteSource;
use std::fmt;
use std::io;

/// First read size. Doubled until the object fits.
const FIRST_WINDOW: usize = 4096;

/// An indirect object and where it sits in the file.
#[derive(Debug, Clone, PartialEq)]
pub struct IndirectObject {
    pub id: ObjRef,
    pub object: Object,
    /// Byte range `start..end` of `N G obj … endobj`, relative to the start
    /// of the PDF data. Part IX uses it for incremental saves.
    pub span: (u64, u64),
}

#[derive(Debug)]
pub enum ReadError {
    Io(io::Error),
    Parse { at: u64, err: ParseError },
    NotAnObjectHeader { at: u64 },
    MissingEndobj { at: u64 },
    BadStream { at: u64, why: &'static str },
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadError::Io(e) => write!(f, "I/O error: {e}"),
            ReadError::Parse { at, err } => write!(f, "object at {at}: {err}"),
            ReadError::NotAnObjectHeader { at } => write!(f, "no `N G obj` at {at}"),
            ReadError::MissingEndobj { at } => write!(f, "object at {at} has no endobj"),
            ReadError::BadStream { at, why } => write!(f, "stream in object at {at}: {why}"),
        }
    }
}

impl std::error::Error for ReadError {}

impl From<io::Error> for ReadError {
    fn from(e: io::Error) -> Self {
        ReadError::Io(e)
    }
}

/// Supplies the value of an indirect `/Length`. Chapter 6 implements it
/// with the cross-reference table; until then, pass `None`.
pub type LengthResolver<'r> = &'r dyn Fn(ObjRef) -> Option<i64>;

/// Read the indirect object at `offset`. `base` is the header's offset
/// (Chapter 2): every position inside the PDF is relative to it.
pub fn read_indirect_at(
    src: &dyn ByteSource,
    base: u64,
    offset: u64,
    resolve: Option<LengthResolver>,
) -> Result<IndirectObject, ReadError> {
    let file_start = base + offset;
    let remaining = src.len().saturating_sub(file_start) as usize;
    let mut window = FIRST_WINDOW.min(remaining);
    loop {
        let bytes = src.read_vec(file_start, window)?;
        match parse_indirect(&bytes, offset, resolve) {
            Err(ReadError::Parse { err: ParseError::UnexpectedEof, .. }) if window < remaining => {
                window = (window * 2).min(remaining);
            }
            other => return other,
        }
    }
}

/// Parse `N G obj … endobj` from the start of `bytes`. `offset` is where
/// `bytes` begins, relative to the PDF data, so positions can be reported.
pub fn parse_indirect(
    bytes: &[u8],
    offset: u64,
    resolve: Option<LengthResolver>,
) -> Result<IndirectObject, ReadError> {
    let perr = |err: ParseError| ReadError::Parse { at: offset, err };
    let mut p = Parser::new(bytes);

    // The header: two integers and the keyword `obj`.
    let header = (|| {
        let a = p.lexer().next_token().map_err(ParseError::from)?;
        let b = p.lexer().next_token().map_err(ParseError::from)?;
        let c = p.lexer().next_token().map_err(ParseError::from)?;
        Ok::<_, ParseError>((a, b, c))
    })()
    .map_err(perr)?;
    let id = match header {
        (Some(Token::Integer(n)), Some(Token::Integer(g)), Some(Token::Keyword(k)))
            if k == b"obj" && n > 0 && n <= u32::MAX as i64 && (0..=u16::MAX as i64).contains(&g) =>
        {
            ObjRef::new(n as u32, g as u16)
        }
        (_, _, None) | (_, None, _) | (None, _, _) => return Err(perr(ParseError::UnexpectedEof)),
        _ => return Err(ReadError::NotAnObjectHeader { at: offset }),
    };

    let mut object = p.parse_object().map_err(perr)?;

    // A dictionary followed by `stream` is a stream.
    let after_value = p.pos();
    match p.lexer().next_token().map_err(|e| perr(e.into()))? {
        Some(Token::Keyword(k)) if k == b"stream" => {
            let Object::Dictionary(dict) = object else {
                return Err(ReadError::BadStream { at: offset, why: "`stream` after a non-dictionary" });
            };
            let (stream, end) = read_stream_body(bytes, p.pos(), offset, dict, resolve)?;
            object = Object::Stream(stream);
            p.lexer().set_pos(end);
        }
        Some(_) | None => p.lexer().set_pos(after_value),
    }

    match p.lexer().next_token().map_err(|e| perr(e.into()))? {
        Some(Token::Keyword(k)) if k == b"endobj" => {}
        None => return Err(perr(ParseError::UnexpectedEof)),
        Some(_) => return Err(ReadError::MissingEndobj { at: offset }),
    }
    Ok(IndirectObject { id, object, span: (offset, offset + p.pos() as u64) })
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// Read stream data. `pos` is just after the `stream` keyword. Returns the
/// stream and the position just after `endstream`.
fn read_stream_body(
    bytes: &[u8],
    pos: usize,
    offset: u64,
    dict: Dictionary,
    resolve: Option<LengthResolver>,
) -> Result<(Stream, usize), ReadError> {
    let eof = || ReadError::Parse { at: offset, err: ParseError::UnexpectedEof };

    // `stream` must be followed by CR LF or LF. A lone CR is not allowed,
    // but some writers produce it, so we accept it (our leniency choice).
    let data_start = match (bytes.get(pos), bytes.get(pos + 1)) {
        (Some(b'\r'), Some(b'\n')) => pos + 2,
        (Some(b'\n'), _) => pos + 1,
        (Some(b'\r'), Some(_)) => pos + 1,
        (None, _) | (Some(b'\r'), None) => return Err(eof()),
        _ => return Err(ReadError::BadStream { at: offset, why: "no end-of-line after `stream`" }),
    };

    // What does /Length say?
    let (claimed, source) = match dict.get("Length") {
        Some(Object::Integer(n)) if *n >= 0 => (Some(*n as usize), LengthSource::Direct),
        Some(Object::Reference(r)) => match resolve.and_then(|f| f(*r)) {
            Some(n) if n >= 0 => (Some(n as usize), LengthSource::Resolved),
            _ => (None, LengthSource::Searched),
        },
        _ => (None, LengthSource::Searched),
    };

    // Trust the length only if `endstream` follows it (after optional EOL).
    if let Some(len) = claimed {
        let end = data_start + len;
        if end > bytes.len() {
            return Err(eof());
        }
        let mut k = end;
        while k < bytes.len() && matches!(bytes[k], b'\r' | b'\n' | b' ') {
            k += 1;
        }
        if bytes.len() < k + 9 {
            return Err(eof());
        }
        if &bytes[k..k + 9] == b"endstream" {
            let stream = Stream {
                dict,
                data: bytes[data_start..end].to_vec(),
                data_offset: offset + data_start as u64,
                length_source: source,
            };
            return Ok((stream, k + 9));
        }
    }

    // Fallback: search for `endstream` and drop the EOL just before it.
    let rel = find(&bytes[data_start..], b"endstream").ok_or_else(eof)?;
    let kw = data_start + rel;
    let mut end = kw;
    if end > data_start && bytes[end - 1] == b'\n' {
        end -= 1;
    }
    if end > data_start && bytes[end - 1] == b'\r' {
        end -= 1;
    }
    let stream = Stream {
        dict,
        data: bytes[data_start..end].to_vec(),
        data_offset: offset + data_start as u64,
        length_source: LengthSource::Searched,
    };
    Ok((stream, kw + 9))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::MemSource;

    #[test]
    fn plain_object() {
        let o = parse_indirect(b"12 0 obj\n<< /A 1 >>\nendobj\n", 100, None).unwrap();
        assert_eq!(o.id, ObjRef::new(12, 0));
        assert_eq!(o.span, (100, 126));
        assert_eq!(o.object.as_dict().unwrap().get("A"), Some(&Object::Integer(1)));
    }

    #[test]
    fn stream_with_direct_length() {
        let src = b"5 0 obj\r\n<< /Length 5 >>\r\nstream\r\nHello\r\nendstream\r\nendobj";
        let o = parse_indirect(src, 0, None).unwrap();
        let Object::Stream(s) = o.object else { panic!() };
        assert_eq!(s.data, b"Hello");
        assert_eq!(s.length_source, LengthSource::Direct);
        assert_eq!(s.data_offset, 34);
    }

    #[test]
    fn stream_with_indirect_length() {
        let src = b"5 0 obj << /Length 9 0 R >> stream\nHello\nendstream endobj";
        let resolve = |r: ObjRef| (r == ObjRef::new(9, 0)).then_some(5);
        let o = parse_indirect(src, 0, Some(&resolve)).unwrap();
        let Object::Stream(s) = o.object else { panic!() };
        assert_eq!((s.data.as_slice(), s.length_source), (&b"Hello"[..], LengthSource::Resolved));

        // Without a resolver we fall back to searching.
        let o = parse_indirect(src, 0, None).unwrap();
        let Object::Stream(s) = o.object else { panic!() };
        assert_eq!((s.data.as_slice(), s.length_source), (&b"Hello"[..], LengthSource::Searched));
    }

    #[test]
    fn wrong_length_is_repaired_by_search() {
        let src = b"5 0 obj << /Length 3 >> stream\nHello\nendstream endobj";
        let o = parse_indirect(src, 0, None).unwrap();
        let Object::Stream(s) = o.object else { panic!() };
        assert_eq!((s.data.as_slice(), s.length_source), (&b"Hello"[..], LengthSource::Searched));
    }

    #[test]
    fn not_an_object() {
        assert!(matches!(parse_indirect(b"xref\n0 1", 0, None), Err(ReadError::NotAnObjectHeader { .. })));
        assert!(matches!(parse_indirect(b"1 0 obj 5 6", 0, None), Err(ReadError::MissingEndobj { .. })));
    }

    #[test]
    fn window_grows_for_big_objects() {
        let mut big = b"1 0 obj [".to_vec();
        for _ in 0..3000 {
            big.extend_from_slice(b"1 2 3 ");
        }
        big.extend_from_slice(b"] endobj");
        let src = MemSource::new(big);
        let o = read_indirect_at(&src, 0, 0, None).unwrap();
        let Object::Array(items) = o.object else { panic!() };
        assert_eq!(items.len(), 9000);
    }
}
