//! Section 12.3: Data layout, alignment and padding.

/// The start of a record in a log file, in the compiler's own layout.
pub struct Header {
    pub deleted: bool,
    pub timestamp: u64,
    pub key_length: u16,
}

/// The same fields, kept in the order they were written (12.4 explains `repr(C)`).
#[repr(C)]
pub struct WrittenOrder {
    pub deleted: bool,
    pub timestamp: u64,
    pub key_length: u16,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ch05::Rules;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn small_primitives_are_aligned_to_their_size() {
        assert_eq!((size_of::<bool>(), align_of::<bool>()), (1, 1));
        assert_eq!((size_of::<u16>(), align_of::<u16>()), (2, 2));
        assert_eq!((size_of::<u32>(), align_of::<u32>()), (4, 4));
        assert_eq!((size_of::<char>(), align_of::<char>()), (4, 4));
        assert_eq!((size_of::<()>(), align_of::<()>()), (0, 1));
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn rules_has_seven_bytes_of_padding_at_the_end() {
        assert_eq!((size_of::<Rules>(), align_of::<Rules>()), (24, 8));
        assert_eq!(offset_of!(Rules, skip_comments), 16);
        assert_eq!(size_of::<[Rules; 2]>(), 48);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn the_compiler_reorders_the_header() {
        assert_eq!(size_of::<Header>(), 16);
        assert_eq!(offset_of!(Header, timestamp), 0);
        assert_eq!(offset_of!(Header, key_length), 8);
        assert_eq!(offset_of!(Header, deleted), 10);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn the_written_order_needs_more_room() {
        assert_eq!(size_of::<WrittenOrder>(), 24);
        assert_eq!(offset_of!(WrittenOrder, deleted), 0);
        assert_eq!(offset_of!(WrittenOrder, timestamp), 8);
        assert_eq!(offset_of!(WrittenOrder, key_length), 16);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn a_tuple_of_the_same_types_has_another_order() {
        type Same = (bool, u64, u16);
        assert_eq!(size_of::<Same>(), 16);
        assert_eq!(offset_of!(Same, 0), 8);
        assert_eq!(offset_of!(Same, 1), 0);
        assert_eq!(offset_of!(Same, 2), 10);
    }

    #[test]
    fn every_field_starts_at_a_multiple_of_its_alignment() {
        assert_eq!(offset_of!(Header, timestamp) % align_of::<u64>(), 0);
        assert_eq!(offset_of!(Header, key_length) % align_of::<u16>(), 0);
        assert_eq!(size_of::<Header>() % align_of::<Header>(), 0);
    }
}
