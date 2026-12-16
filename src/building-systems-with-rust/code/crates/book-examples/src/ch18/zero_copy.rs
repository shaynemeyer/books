//! 18.6 Memory-efficient deserialization: zero-copy borrowing with `serde`
//! (`#[serde(borrow)]` + `Cow<'de, str>`) and buffer reuse.

use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// Log entry that borrows strings straight from the input buffer whenever no
/// JSON escape decoding is needed, falling back to an owned `String` only
/// when escapes (such as `\"` or `\n`) appear.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZeroCopyLog<'a> {
    pub seq: u64,
    #[serde(borrow)]
    pub host: &'a str,
    #[serde(borrow)]
    pub message: Cow<'a, str>,
}

/// Parses a single JSON log line while borrowing unescaped slices directly
/// from `input`.
pub fn parse_zero_copy_log(input: &str) -> Result<ZeroCopyLog<'_>, serde_json::Error> {
    serde_json::from_str(input)
}

/// Parses a `postcard` binary log record with guaranteed zero-copy borrowing
/// (binary strings never require JSON unescaping).
pub fn parse_zero_copy_postcard(input: &[u8]) -> Result<ZeroCopyLog<'_>, postcard::Error> {
    postcard::from_bytes(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serde_borrows_unescaped_json_and_allocates_only_for_escapes() {
        let plain = r#"{"seq":1,"host":"edge-01","message":"cache hit"}"#;
        let parsed = parse_zero_copy_log(plain).unwrap();
        assert_eq!(parsed.host, "edge-01");
        assert!(matches!(parsed.message, Cow::Borrowed("cache hit")));

        // Verify `host` literally points inside `plain`'s memory!
        let start = plain.as_ptr() as usize;
        let end = start + plain.len();
        let host_ptr = parsed.host.as_ptr() as usize;
        assert!(host_ptr >= start && host_ptr < end);

        // Escaped JSON string seamlessly falls back to `Cow::Owned`.
        let escaped = r#"{"seq":2,"host":"edge-01","message":"line1\nline2"}"#;
        let parsed_esc = parse_zero_copy_log(escaped).unwrap();
        assert!(matches!(parsed_esc.message, Cow::Owned(ref s) if s == "line1\nline2"));
    }

    #[test]
    fn postcard_borrows_directly_from_binary_buffer() {
        let orig = ZeroCopyLog {
            seq: 99,
            host: "db-02",
            message: Cow::Borrowed("line1\nline2"),
        };
        let bytes = postcard::to_allocvec(&orig).unwrap();
        let decoded = parse_zero_copy_postcard(&bytes).unwrap();
        assert_eq!(decoded, orig);
        // Binary format doesn't need unescaping, so even newlines stay Borrowed!
        assert!(matches!(decoded.message, Cow::Borrowed("line1\nline2")));
    }
}
