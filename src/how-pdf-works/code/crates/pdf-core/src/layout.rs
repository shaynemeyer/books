//! The two ends of a PDF file: the header at the front and the
//! `startxref` pointer at the back.
//!
//! Chapter 2 only finds these landmarks. Chapter 6 parses what they point to.

use crate::source::ByteSource;
use std::fmt;
use std::io;

/// How far into the file we look for `%PDF-`. This is our tolerance choice,
/// not a number from the specification: it lets us open files that carry
/// a little non-PDF data in front, like the PDF Association's
/// "offset start" example.
pub const HEADER_SEARCH_WINDOW: u64 = 1024;

/// How far back from the end we look for `startxref`. Also our choice.
pub const TRAILER_SEARCH_WINDOW: u64 = 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    /// Byte offset of the `%` in `%PDF-`. Usually 0.
    pub offset: u64,
    /// Version text after `%PDF-`, for example "2.0".
    pub version: String,
    /// True when the next line is a comment holding at least four bytes
    /// of 128 or above (the "binary marker").
    pub has_binary_marker: bool,
}

#[derive(Debug)]
pub enum LayoutError {
    Io(io::Error),
    NoHeader,
    NoStartXref,
    BadStartXref(String),
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LayoutError::Io(e) => write!(f, "I/O error: {e}"),
            LayoutError::NoHeader => write!(f, "no %PDF- header in the first {HEADER_SEARCH_WINDOW} bytes"),
            LayoutError::NoStartXref => write!(f, "no startxref in the last {TRAILER_SEARCH_WINDOW} bytes"),
            LayoutError::BadStartXref(s) => write!(f, "startxref is not followed by a number: {s:?}"),
        }
    }
}

impl std::error::Error for LayoutError {}

impl From<io::Error> for LayoutError {
    fn from(e: io::Error) -> Self {
        LayoutError::Io(e)
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn rfind(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).rposition(|w| w == needle)
}

fn is_eol(b: u8) -> bool {
    b == b'\r' || b == b'\n'
}

/// PDF white space: NUL, tab, line feed, form feed, carriage return, space.
pub fn is_whitespace(b: u8) -> bool {
    matches!(b, 0x00 | 0x09 | 0x0A | 0x0C | 0x0D | 0x20)
}

/// Find the `%PDF-x.y` header near the start of the file.
pub fn find_header(src: &dyn ByteSource) -> Result<Header, LayoutError> {
    let window = src.read_vec(0, (HEADER_SEARCH_WINDOW + 64) as usize)?;
    let search = &window[..window.len().min(HEADER_SEARCH_WINDOW as usize + 5)];
    let at = find(search, b"%PDF-").ok_or(LayoutError::NoHeader)?;

    // The version runs until the first byte that is not a digit or a dot.
    let rest = &window[at + 5..];
    let vlen = rest.iter().take_while(|b| b.is_ascii_digit() || **b == b'.').count();
    let version = String::from_utf8_lossy(&rest[..vlen]).into_owned();

    // Skip to the start of the next line, then check for the binary marker.
    let mut i = vlen;
    while i < rest.len() && !is_eol(rest[i]) {
        i += 1;
    }
    while i < rest.len() && is_eol(rest[i]) {
        i += 1;
    }
    let has_binary_marker = rest.get(i) == Some(&b'%')
        && rest[i + 1..]
            .iter()
            .take_while(|b| !is_eol(**b))
            .filter(|b| **b >= 128)
            .count()
            >= 4;

    Ok(Header { offset: at as u64, version, has_binary_marker })
}

/// Find the number after the last `startxref` keyword near the end of the file.
///
/// The number is an offset measured from the start of the PDF data, which is
/// the header offset, not necessarily byte 0 of the file.
pub fn find_startxref(src: &dyn ByteSource) -> Result<u64, LayoutError> {
    let len = src.len();
    let start = len.saturating_sub(TRAILER_SEARCH_WINDOW);
    let tail = src.read_vec(start, (len - start) as usize)?;
    let at = rfind(&tail, b"startxref").ok_or(LayoutError::NoStartXref)?;

    let after = &tail[at + b"startxref".len()..];
    let digits: Vec<u8> = after
        .iter()
        .copied()
        .skip_while(|b| is_whitespace(*b))
        .take_while(|b| b.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        let shown = String::from_utf8_lossy(&after[..after.len().min(16)]).into_owned();
        return Err(LayoutError::BadStartXref(shown));
    }
    let text = std::str::from_utf8(&digits).expect("ASCII digits");
    text.parse::<u64>()
        .map_err(|_| LayoutError::BadStartXref(text.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::MemSource;

    #[test]
    fn header_at_zero() {
        let src = MemSource::new(b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n1 0 obj".to_vec());
        let h = find_header(&src).unwrap();
        assert_eq!(h, Header { offset: 0, version: "1.7".into(), has_binary_marker: true });
    }

    #[test]
    fn header_without_marker() {
        let src = MemSource::new(b"%PDF-1.4\n1 0 obj".to_vec());
        assert!(!find_header(&src).unwrap().has_binary_marker);
    }

    #[test]
    fn missing_header() {
        let src = MemSource::new(b"hello".to_vec());
        assert!(matches!(find_header(&src), Err(LayoutError::NoHeader)));
    }

    #[test]
    fn startxref_takes_the_last_one() {
        let src = MemSource::new(b"startxref\n10\n%%EOF\nstartxref\r\n 42\r\n%%EOF\r\n".to_vec());
        assert_eq!(find_startxref(&src).unwrap(), 42);
    }

    #[test]
    fn startxref_without_number() {
        let src = MemSource::new(b"startxref\n%%EOF\n".to_vec());
        assert!(matches!(find_startxref(&src), Err(LayoutError::BadStartXref(_))));
    }
}
