//! Section 25.1: FFI basics and `unsafe extern "C"` blocks (Rust 2024 edition).
//!
//! In Rust 2024, writing `extern "C"` without `unsafe` is a compile error:
//!
//! ```compile_fail
//! extern "C" {
//!     fn ffi_add_u32(a: u32, b: u32) -> u32;
//! }
//! ```
//!
//! Likewise, `#[no_mangle]` without `unsafe(...)` is rejected in Rust 2024:
//!
//! ```compile_fail
//! #[no_mangle]
//! pub extern "C" fn exported_sum(a: u32, b: u32) -> u32 {
//!     a.wrapping_add(b)
//! }
//! ```

use core::ffi::{CStr, c_char};

// SAFETY: `ffi_lab.c` is compiled and linked into this crate by `build.rs`
// with exact C signatures matching `c/ffi_lab.h`.
unsafe extern "C" {
    /// Pure integer addition in C: sound for every pair of `u32` inputs,
    /// so we can declare it `safe fn` inside the `unsafe extern "C"` block.
    pub safe fn ffi_add_u32(a: u32, b: u32) -> u32;

    /// Expects either NULL or a valid NUL-terminated C string; remains `unsafe`.
    pub unsafe fn ffi_cstr_len(s: *const c_char) -> usize;
}

/// Calls the `safe fn` C import with zero `unsafe` block at the call site.
pub fn add_in_c(a: u32, b: u32) -> u32 {
    ffi_add_u32(a, b)
}

/// Safe Rust wrapper over `ffi_cstr_len` accepting a borrowed `&CStr`.
pub fn c_string_len(text: &CStr) -> usize {
    // SAFETY: `CStr::as_ptr` returns a valid, non-null pointer to a
    // NUL-terminated byte sequence that remains alive for the call.
    unsafe { ffi_cstr_len(text.as_ptr()) }
}

/// Example of exporting a Rust symbol for C callers using Rust 2024 syntax.
// SAFETY: Symbol name `book_ch25_rust_mul_u32` is unique in this crate's link graph.
#[unsafe(no_mangle)]
pub extern "C" fn book_ch25_rust_mul_u32(a: u32, b: u32) -> u32 {
    a.wrapping_mul(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_safe_and_unsafe_c_imports_and_rust_export() {
        assert_eq!(add_in_c(19, 23), 42);
        assert_eq!(c_string_len(c"systems"), 7);
        assert_eq!(c_string_len(c""), 0);
        assert_eq!(book_ch25_rust_mul_u32(6, 7), 42);
    }
}
