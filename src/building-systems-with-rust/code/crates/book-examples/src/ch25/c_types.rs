//! Section 25.3: Representing C types in Rust (`core::ffi`, `CString`, `CStr`, opaque types).

use core::ffi::{CStr, c_char, c_int, c_void};
use core::marker::{PhantomData, PhantomPinned};
use std::ffi::{CString, NulError};

/// Recommended Nomicon pattern for an opaque C struct (zero-sized, `!Send`, `!Sync`, `!Unpin`).
#[repr(C)]
pub struct OpaqueHandle {
    _data: (),
    _marker: PhantomData<(*mut u8, PhantomPinned)>,
}

/// Converts a Rust `&str` into an owned NUL-terminated `CString`.
/// Rejects strings containing an interior NUL byte (`\0`).
pub fn to_c_string(input: &str) -> Result<CString, NulError> {
    CString::new(input)
}

/// Reads a NUL-terminated C string pointer into a Rust `String`, replacing invalid UTF-8 lossily.
///
/// # Safety
/// `ptr` must either be null or point to a valid, NUL-terminated byte array
/// remaining valid for the duration of this call.
pub unsafe fn c_ptr_to_lossy_string(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: Caller guarantees `ptr` is non-null and NUL-terminated for this call.
    let cstr = unsafe { CStr::from_ptr(ptr) };
    Some(cstr.to_string_lossy().into_owned())
}

/// Demonstrates type aliases from `core::ffi` without depending on `libc`.
pub fn c_primitive_sizes() -> (usize, usize, usize) {
    (
        core::mem::size_of::<c_char>(),
        core::mem::size_of::<c_int>(),
        core::mem::size_of::<*mut c_void>(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cstring_rejects_interior_nul_and_c_literals_borrow_zero_copy() {
        let ok = to_c_string("archive.zst").unwrap();
        assert_eq!(ok.as_bytes_with_nul(), b"archive.zst\0");

        let err = to_c_string("bad\0name").unwrap_err();
        assert_eq!(err.nul_position(), 3);

        // C-string literal (Rust 1.77+): `&'static CStr` with zero allocation.
        let literal: &'static CStr = c"ready";
        assert_eq!(literal.to_bytes(), b"ready");
        assert_eq!(literal.to_bytes_with_nul(), b"ready\0");

        let recovered = unsafe { c_ptr_to_lossy_string(literal.as_ptr()) };
        assert_eq!(recovered.as_deref(), Some("ready"));
        assert_eq!(unsafe { c_ptr_to_lossy_string(core::ptr::null()) }, None);

        let (char_sz, int_sz, ptr_sz) = c_primitive_sizes();
        assert_eq!(char_sz, 1);
        assert_eq!(int_sz, 4);
        assert!(ptr_sz == 4 || ptr_sz == 8);
        assert_eq!(core::mem::size_of::<OpaqueHandle>(), 0);
    }
}
