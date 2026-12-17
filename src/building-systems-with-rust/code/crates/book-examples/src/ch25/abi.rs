//! Section 25.2: Calling conventions, ABI compatibility, and `#[repr(C)]`.

use core::mem::{offset_of, size_of};

/// C-ABI compatible mirror of `struct FfiEvent` in `c/ffi_lab.h`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FfiEvent {
    pub id: u32,
    pub level: i32,
    pub latency_ms: f64,
}

/// Fixed-width C-compatible status enum with explicit integer representation.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FfiStatus {
    Ok = 0,
    InvalidInput = 1,
    BufferTooSmall = 2,
}

// SAFETY: Signatures match `c/ffi_lab.h` compiled by `build.rs`.
unsafe extern "C" {
    pub safe fn ffi_make_event(id: u32, level: i32, latency_ms: f64) -> FfiEvent;
    pub safe fn ffi_event_size() -> usize;
    pub safe fn ffi_event_latency_offset() -> usize;
}

/// Constructs an `FfiEvent` across the C ABI boundary by value.
pub fn round_trip_event(id: u32, level: i32, latency_ms: f64) -> FfiEvent {
    ffi_make_event(id, level, latency_ms)
}

/// Verifies Rust's `size_of` and `offset_of!` match C's `sizeof` and `offsetof`.
pub fn layout_matches_c() -> bool {
    size_of::<FfiEvent>() == ffi_event_size()
        && offset_of!(FfiEvent, latency_ms) == ffi_event_latency_offset()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repr_c_struct_layout_and_by_value_return_match_c() {
        assert!(layout_matches_c());
        assert_eq!(size_of::<FfiEvent>(), 16);
        assert_eq!(offset_of!(FfiEvent, latency_ms), 8);

        let ev = round_trip_event(7, -2, 1.25);
        assert_eq!(
            ev,
            FfiEvent {
                id: 7,
                level: -2,
                latency_ms: 1.25,
            }
        );
        assert_eq!(FfiStatus::Ok as i32, 0);
        assert_eq!(FfiStatus::BufferTooSmall as i32, 2);
    }
}
