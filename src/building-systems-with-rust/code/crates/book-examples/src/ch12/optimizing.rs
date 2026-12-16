//! Section 12.6: Measuring and optimizing layout.
//!
//! A compile-time size assertion fails as soon as a type grows past its budget:
//!
//! ```compile_fail,E0080
//! use std::mem::size_of;
//!
//! struct IndexEntry {
//!     key: Box<str>,
//!     offset: u64,
//!     length: u32,
//!     deleted: bool,
//!     extra: u64,
//! }
//!
//! const _: () = assert!(size_of::<IndexEntry>() <= 32);
//! ```

use std::num::NonZero;

/// An index entry written without thinking about layout (64 bytes on 64-bit).
pub struct EntryBefore {
    pub key: String,
    pub offset: u64,
    pub length: usize,
    pub file_id: Option<u64>,
    pub deleted: bool,
}

/// The same information in half the space (32 bytes on 64-bit).
pub struct EntryAfter {
    pub key: Box<str>,
    pub offset: u64,
    pub length: u32,
    pub file_id: Option<NonZero<u16>>,
    pub deleted: bool,
}

/// Sums the lengths of live entries in `EntryBefore`.
pub fn live_bytes_before(entries: &[EntryBefore]) -> u64 {
    let mut total = 0_u64;
    for entry in entries {
        if !entry.deleted {
            total += entry.length as u64;
        }
    }
    total
}

/// Sums the lengths of live entries in `EntryAfter`.
pub fn live_bytes_after(entries: &[EntryAfter]) -> u64 {
    let mut total = 0_u64;
    for entry in entries {
        if !entry.deleted {
            total += u64::from(entry.length);
        }
    }
    total
}

/// A detailed error that would bloat every `Result` if returned by value.
pub struct DetailedError {
    pub message: [u8; 160],
}

#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<EntryAfter>() <= 32);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ch12::reprs::Kind;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn niche_optimization_avoids_a_separate_tag() {
        assert_eq!(size_of::<Option<u64>>(), 16);
        assert_eq!(size_of::<Option<NonZero<u64>>>(), 8);
        assert_eq!(size_of::<Option<u16>>(), 4);
        assert_eq!(size_of::<Option<NonZero<u16>>>(), 2);
        assert_eq!(size_of::<Option<bool>>(), 1);
        assert_eq!(size_of::<Option<Kind>>(), 1);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn pointer_options_also_use_a_niche() {
        assert_eq!(size_of::<Option<&u64>>(), 8);
        assert_eq!(size_of::<Option<Box<u64>>>(), 8);
        assert_eq!(size_of::<Option<&str>>(), 16);
        assert_eq!(size_of::<Option<Box<str>>>(), 16);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn shrinking_an_index_entry_cuts_its_size_in_half() {
        assert_eq!(
            (size_of::<EntryBefore>(), align_of::<EntryBefore>()),
            (64, 8)
        );
        assert_eq!(offset_of!(EntryBefore, file_id), 0);
        assert_eq!(offset_of!(EntryBefore, key), 16);
        assert_eq!(offset_of!(EntryBefore, offset), 40);
        assert_eq!(offset_of!(EntryBefore, length), 48);
        assert_eq!(offset_of!(EntryBefore, deleted), 56);

        assert_eq!((size_of::<EntryAfter>(), align_of::<EntryAfter>()), (32, 8));
        assert_eq!(offset_of!(EntryAfter, key), 0);
        assert_eq!(offset_of!(EntryAfter, offset), 16);
        assert_eq!(offset_of!(EntryAfter, length), 24);
        assert_eq!(offset_of!(EntryAfter, file_id), 28);
        assert_eq!(offset_of!(EntryAfter, deleted), 30);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn boxing_a_large_error_shrinks_every_result() {
        assert_eq!(size_of::<DetailedError>(), 160);
        assert_eq!(size_of::<Result<u64, DetailedError>>(), 168);
        assert_eq!(size_of::<Result<u64, Box<DetailedError>>>(), 16);
    }

    #[test]
    fn both_scans_return_the_same_total() {
        let before = vec![
            EntryBefore {
                key: String::from("alpha"),
                offset: 0,
                length: 120,
                file_id: Some(1),
                deleted: false,
            },
            EntryBefore {
                key: String::from("beta"),
                offset: 120,
                length: 80,
                file_id: None,
                deleted: true,
            },
            EntryBefore {
                key: String::from("gamma"),
                offset: 200,
                length: 45,
                file_id: Some(2),
                deleted: false,
            },
        ];
        let after = vec![
            EntryAfter {
                key: Box::from("alpha"),
                offset: 0,
                length: 120,
                file_id: NonZero::new(1),
                deleted: false,
            },
            EntryAfter {
                key: Box::from("beta"),
                offset: 120,
                length: 80,
                file_id: None,
                deleted: true,
            },
            EntryAfter {
                key: Box::from("gamma"),
                offset: 200,
                length: 45,
                file_id: NonZero::new(2),
                deleted: false,
            },
        ];

        assert_eq!(live_bytes_before(&before), 165);
        assert_eq!(live_bytes_after(&after), 165);
        assert_eq!(before[0].offset + after[2].offset, 200);
        assert_eq!(before[0].key.as_str(), &*after[0].key);
        assert_eq!(
            before[0].file_id,
            after[0].file_id.map(|id| u64::from(id.get()))
        );
    }
}
