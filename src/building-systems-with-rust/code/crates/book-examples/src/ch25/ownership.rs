//! Section 25.4: Ownership across language boundaries (matching allocators).

use core::ffi::{CStr, c_char};
use core::ptr::NonNull;
use std::ffi::CString;

// SAFETY: Signatures match `c/ffi_lab.h` compiled by `build.rs`.
unsafe extern "C" {
    unsafe fn ffi_alloc_greeting(name: *const c_char) -> *mut c_char;
    unsafe fn ffi_free_string(ptr: *mut c_char);
}

/// Owns a NUL-terminated string allocated by C's `malloc`, freeing it via C's `ffi_free_string`.
pub struct CAllocatedString {
    ptr: NonNull<c_char>,
}

impl CAllocatedString {
    /// Asks C to allocate `"hello, <name>"` on C's heap.
    pub fn greeting(name: &CStr) -> Option<Self> {
        // SAFETY: `name.as_ptr()` is a valid NUL-terminated C string for this call.
        let raw = unsafe { ffi_alloc_greeting(name.as_ptr()) };
        NonNull::new(raw).map(|ptr| Self { ptr })
    }

    /// Borrows the underlying C string without transferring ownership.
    pub fn as_c_str(&self) -> &CStr {
        // SAFETY: `self.ptr` is non-null, NUL-terminated by `ffi_alloc_greeting`,
        // and remains allocated until `Drop` runs.
        unsafe { CStr::from_ptr(self.ptr.as_ptr()) }
    }
}

impl Drop for CAllocatedString {
    fn drop(&mut self) {
        // SAFETY: `self.ptr` was allocated by `ffi_alloc_greeting` and is freed exactly once
        // by its matching C deallocator `ffi_free_string` (never Rust's global allocator!).
        unsafe { ffi_free_string(self.ptr.as_ptr()) };
    }
}

/// Transfers ownership of a Rust-allocated `Box<T>` out to a foreign caller as a raw pointer.
pub fn box_into_opaque<T>(value: T) -> *mut T {
    Box::into_raw(Box::new(value))
}

/// Reclaims a raw pointer previously created by `box_into_opaque` on Rust's allocator.
///
/// # Safety
/// `ptr` must have been returned by `box_into_opaque::<T>` and must not have been
/// reclaimed already or aliased elsewhere.
pub unsafe fn box_from_opaque<T>(ptr: *mut T) -> Option<Box<T>> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: Caller guarantees `ptr` came from `Box::into_raw` and is uniquely owned.
    Some(unsafe { Box::from_raw(ptr) })
}

/// Round-trips a `CString` across a raw `*mut c_char` boundary using matching Rust methods.
pub fn round_trip_rust_cstring(text: &str) -> Option<String> {
    let owned = CString::new(text).ok()?;
    let raw: *mut c_char = owned.into_raw();
    // SAFETY: `raw` was just produced by `CString::into_raw` and has not been mutated
    // in length or freed elsewhere.
    let reclaimed = unsafe { CString::from_raw(raw) };
    reclaimed.into_string().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_allocated_string_borrows_and_frees_on_c_allocator() {
        let greeting = CAllocatedString::greeting(c"Rust").expect("C malloc succeeded");
        assert_eq!(greeting.as_c_str().to_str().unwrap(), "hello, Rust");
        drop(greeting);
    }

    #[test]
    fn rust_box_and_cstring_reclaim_on_rust_allocator() {
        let raw = box_into_opaque(vec![10_u32, 20, 30]);
        let reclaimed = unsafe { box_from_opaque(raw) }.unwrap();
        assert_eq!(*reclaimed, vec![10, 20, 30]);

        assert_eq!(
            round_trip_rust_cstring("owned by rust").as_deref(),
            Some("owned by rust")
        );
    }
}
