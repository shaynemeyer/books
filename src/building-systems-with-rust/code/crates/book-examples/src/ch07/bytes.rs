//! Section 7.5: bytes that may or may not be text.
//!
//! Bytes aren't accepted as text without a check:
//!
//! ```compile_fail,E0308
//! let data: &[u8] = b"ERROR";
//! let text: &str = data;
//! ```
//!
//! A byte string literal can hold only ASCII characters and escapes:
//!
//! ```compile_fail
//! let data = b"café";
//! ```

/// Says how many characters there are, or where the data stops being UTF-8.
pub fn describe(data: &[u8]) -> String {
    match str::from_utf8(data) {
        Ok(text) => format!("{} characters", text.chars().count()),
        Err(error) => format!("not UTF-8 after {} bytes", error.valid_up_to()),
    }
}

/// Counts the line endings in any data that uses ASCII line endings.
pub fn line_endings(data: &[u8]) -> usize {
    let mut count = 0;
    for byte in data {
        if *byte == b'\n' {
            count += 1;
        }
    }
    count
}

/// Reads data as Latin-1, where every byte is one character.
pub fn from_latin1(data: &[u8]) -> String {
    let mut text = String::new();
    for byte in data {
        text.push(char::from(*byte));
    }
    text
}

/// Returns the text without a byte order mark at the start.
pub fn without_mark(text: &str) -> &str {
    text.strip_prefix('\u{FEFF}').unwrap_or(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::borrow::Cow;

    const LATIN1: &[u8] = b"caf\xE9 closed\n";

    #[test]
    fn a_text_is_valid_bytes() {
        assert_eq!("café".as_bytes(), b"caf\xC3\xA9");
        assert_eq!(b"ERROR", &[69, 82, 82, 79, 82]);
        assert_eq!(b'E', 69);
    }

    #[test]
    fn bytes_are_checked_before_they_become_text() {
        assert_eq!(describe("café closed".as_bytes()), "11 characters");
        assert_eq!(describe(LATIN1), "not UTF-8 after 3 bytes");
        let data = LATIN1.to_vec();
        let error = str::from_utf8(&data).unwrap_err();
        let message = "invalid utf-8 sequence of 1 bytes from index 3";
        assert_eq!(error.to_string(), message);
    }

    #[test]
    fn making_a_string_from_a_vec_does_not_copy() {
        let data = b"ERROR disk full".to_vec();
        let before = data.as_ptr();
        let text = String::from_utf8(data).unwrap();
        assert_eq!(text.as_ptr(), before);
    }

    #[test]
    fn a_failed_conversion_gives_the_bytes_back() {
        let error = String::from_utf8(LATIN1.to_vec()).unwrap_err();
        assert_eq!(error.into_bytes(), LATIN1);
    }

    #[test]
    fn the_lossy_conversion_copies_only_if_it_has_to() {
        let fixed = String::from_utf8_lossy(LATIN1);
        assert_eq!(fixed, "caf\u{FFFD} closed\n");
        assert!(matches!(fixed, Cow::Owned(_)));
        let valid = String::from_utf8_lossy(b"closed");
        assert!(matches!(valid, Cow::Borrowed("closed")));
    }

    #[test]
    fn the_lossy_conversion_cannot_be_undone() {
        let fixed = String::from_utf8_lossy(LATIN1);
        assert_ne!(fixed.as_bytes(), LATIN1);
    }

    #[test]
    fn line_endings_can_be_counted_without_decoding() {
        assert_eq!(line_endings(LATIN1), 1);
        assert_eq!(line_endings("café\nclosed\n".as_bytes()), 2);
    }

    #[test]
    fn the_encoding_decides_what_the_bytes_mean() {
        assert_eq!(from_latin1(LATIN1), "café closed\n");
        assert_eq!(from_latin1("café".as_bytes()), "cafÃ©");
    }

    #[test]
    fn utf_16_has_its_own_functions() {
        let data = b"c\0a\0f\0\xE9\0";
        assert_eq!(String::from_utf16le(data).unwrap(), "café");
        assert_eq!(str::from_utf8(b"O\0K\0"), Ok("O\0K\0"));
    }

    #[test]
    fn a_byte_order_mark_hides_the_first_word() {
        let text = "\u{FEFF}ERROR disk full";
        assert_eq!(&text.as_bytes()[..3], b"\xEF\xBB\xBF");
        assert!(!text.starts_with("ERROR"));
        assert!(!text.trim().starts_with("ERROR"));
        assert!(without_mark(text).starts_with("ERROR"));
        assert_eq!(without_mark("ERROR"), "ERROR");
    }
}
