//! Section 12.4: Repr attributes and ABI control.
//!
//! Even printing a field of a packed struct borrows it, which is refused:
//!
//! ```compile_fail,E0793
//! #[repr(C, packed)]
//! struct Packed {
//!     deleted: bool,
//!     timestamp: u64,
//!     key_length: u16,
//! }
//!
//! let header = Packed { deleted: false, timestamp: 1_700_000_000, key_length: 5 };
//! println!("{} {} {}", header.timestamp, header.deleted, header.key_length);
//! ```
//!
//! `as` turns an enum into a number, but not a number into an enum:
//!
//! ```compile_fail,E0605
//! use book_examples::ch12::reprs::Kind;
//!
//! let byte = 2_u8;
//! let kind = byte as Kind;
//! ```

/// The start of a record, with its fields in a fixed order.
#[repr(C)]
pub struct Header {
    pub timestamp: u64,
    pub key_length: u16,
    pub deleted: bool,
}

/// The same fields in the order of 12.3, with no padding at all.
#[repr(C, packed)]
pub struct Packed {
    pub deleted: bool,
    pub timestamp: u64,
    pub key_length: u16,
}

/// What a record does.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Put = 1,
    Delete = 2,
}

impl TryFrom<u8> for Kind {
    type Error = u8;

    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        match byte {
            1 => Ok(Kind::Put),
            2 => Ok(Kind::Delete),
            other => Err(other),
        }
    }
}

/// A position in the log file.
#[repr(transparent)]
pub struct Offset(pub u64);

/// A counter that gets a 64-byte block to itself.
#[repr(align(64))]
pub struct Slot {
    pub hits: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn the_largest_fields_first_leave_no_gaps() {
        assert_eq!(size_of::<Header>(), 16);
        assert_eq!(offset_of!(Header, timestamp), 0);
        assert_eq!(offset_of!(Header, key_length), 8);
        assert_eq!(offset_of!(Header, deleted), 10);
    }

    #[test]
    fn packed_has_no_padding() {
        assert_eq!((size_of::<Packed>(), align_of::<Packed>()), (11, 1));
        assert_eq!(offset_of!(Packed, timestamp), 1);
        assert_eq!(offset_of!(Packed, key_length), 9);
        let header = Packed {
            deleted: false,
            timestamp: 1_700_000_000,
            key_length: 5,
        };
        let timestamp = header.timestamp;
        assert_eq!(timestamp, 1_700_000_000);
    }

    #[test]
    fn a_kind_is_one_byte_and_comes_back() {
        assert_eq!(size_of::<Kind>(), 1);
        assert_eq!(Kind::Delete as u8, 2);
        assert_eq!(Kind::try_from(2), Ok(Kind::Delete));
        assert_eq!(Kind::try_from(7), Err(7));
    }

    #[test]
    fn transparent_and_aligned_types() {
        assert_eq!((size_of::<Offset>(), align_of::<Offset>()), (8, 8));
        assert_eq!((size_of::<Slot>(), align_of::<Slot>()), (64, 64));
        assert_eq!(size_of::<[Slot; 4]>(), 256);
        assert_eq!(Offset(7).0 + Slot { hits: 1 }.hits, 8);
    }
}
