//! Section 26.6: Writing and using procedural macros (`book-macros` crate).
//!
//! Deriving `FieldNames` on an enum emits a spanned compile error from our macro:
//!
//! ```compile_fail
//! use book_macros::FieldNames;
//!
//! #[derive(FieldNames)]
//! enum BadTarget {
//!     A,
//!     B,
//! }
//! ```

use book_macros::{FieldNames, audit_tag, make_status_codes};

/// Demonstrates our custom derive macro with a `#[field_name(skip)]` helper attribute.
#[derive(Debug, FieldNames)]
pub struct ArchiveHeader {
    pub path: String,
    pub compressed_bytes: u64,
    pub uncompressed_bytes: Option<u64>,
    #[field_name(skip)]
    pub internal_cache: u32,
}

/// Demonstrates our custom attribute macro emitting `VALIDATE_FRAME_AUDIT_TAG`.
#[audit_tag("ch26-ffi-boundary")]
pub fn validate_frame(len: usize) -> bool {
    len >= 4
}

// Demonstrates our function-like procedural macro generating typed constants.
make_status_codes! {
    STATUS_OK = 0,
    STATUS_INVALID_HEADER = 1,
    STATUS_OVERFLOW = 2,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_attribute_and_function_like_proc_macros_expand_cleanly() {
        assert_eq!(
            ArchiveHeader::FIELD_NAMES,
            &["path", "compressed_bytes", "uncompressed_bytes"]
        );

        let header = ArchiveHeader {
            path: "events.jsonl.zst".to_owned(),
            compressed_bytes: 512,
            uncompressed_bytes: Some(4096),
            internal_cache: 0,
        };
        assert_eq!(header.internal_cache, 0);

        assert_eq!(VALIDATE_FRAME_AUDIT_TAG, "ch26-ffi-boundary");
        assert!(validate_frame(8));
        assert!(!validate_frame(2));

        assert_eq!(STATUS_OK, 0);
        assert_eq!(STATUS_INVALID_HEADER, 1);
        assert_eq!(STATUS_OVERFLOW, 2);
    }
}
