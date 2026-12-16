//! Section 14.6: FFI-safe initialization.

#![warn(clippy::undocumented_unsafe_blocks)]

use std::mem::MaybeUninit;
use std::ptr;

/// A `#[repr(C)]` struct mirroring a C "stat" out-parameter.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CStat {
    pub size: u64,
    pub block_size: u32,
    pub mode: u32,
}

/// A `#[repr(C)]` struct with 3 bytes of internal padding at offsets `1..4`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CPaddedHeader {
    pub tag: u8,
    pub length: u32,
}

/// Simulates a C function that writes into an out-parameter on success (`0`)
/// and leaves `out` untouched on failure (`-1`).
extern "C" fn c_fill_stat(fail: bool, out: *mut CStat) -> i32 {
    if fail || out.is_null() {
        return -1;
    }
    // SAFETY: Caller passes a valid, aligned, writable `CStat` pointer.
    unsafe {
        ptr::write(
            out,
            CStat {
                size: 4_096,
                block_size: 4_096,
                mode: 0o644,
            },
        );
    }
    0
}

/// Safe Rust wrapper over `c_fill_stat`: only calls `assume_init` when the C
/// function reports success (`0`).
pub fn fetch_stat(fail: bool) -> Result<CStat, i32> {
    let mut out = MaybeUninit::<CStat>::uninit();
    let rc = c_fill_stat(fail, out.as_mut_ptr());
    if rc != 0 {
        return Err(rc);
    }
    // SAFETY: `c_fill_stat` returned `0`, which guarantees it wrote every
    // field of `CStat` into `out`.
    Ok(unsafe { out.assume_init() })
}

/// Simulates a POSIX-style `read(fd, dst, cap)` C function that writes up to
/// `cap` bytes into an uninitialized destination buffer and returns the number
/// of bytes written, or `-1` on error.
extern "C" fn c_read_into(src: *const u8, src_len: usize, dst: *mut u8, cap: usize) -> isize {
    if dst.is_null() {
        return -1;
    }
    let count = src_len.min(cap);
    // SAFETY: In this simulated FFI function, the caller passes a valid source
    // slice and a non-overlapping destination buffer of at least `cap` bytes.
    unsafe {
        ptr::copy_nonoverlapping(src, dst, count);
    }
    count as isize
}

/// Safe wrapper that allocates an uninitialized buffer, lets the C function
/// fill a prefix, verifies `0 <= n <= cap`, and returns only the initialized
/// bytes as a `Vec<u8>`.
pub fn read_via_c_buffer(source: &[u8], capacity: usize) -> Result<Vec<u8>, isize> {
    let mut raw = Box::<[u8]>::new_uninit_slice(capacity);
    let n = c_read_into(
        source.as_ptr(),
        source.len(),
        raw.as_mut_ptr().cast::<u8>(),
        raw.len(),
    );
    if n < 0 {
        return Err(n);
    }
    let filled = n as usize;
    assert!(
        filled <= raw.len(),
        "foreign read reported {filled} bytes for {}-byte buffer",
        raw.len()
    );
    // SAFETY: `c_read_into` initialized `raw[..filled]` and `filled <= raw.len()`.
    let init_slice: &[u8] = unsafe { raw[..filled].assume_init_ref() };
    Ok(init_slice.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_out_parameter_checks_return_code_before_assume_init() {
        assert_eq!(
            fetch_stat(false),
            Ok(CStat {
                size: 4_096,
                block_size: 4_096,
                mode: 0o644,
            })
        );
        assert_eq!(fetch_stat(true), Err(-1));
    }

    #[test]
    fn c_read_buffer_returns_only_initialized_prefix() {
        let out = read_via_c_buffer(b"record-bytes", 64).unwrap();
        assert_eq!(out, b"record-bytes");

        let truncated = read_via_c_buffer(b"record-bytes", 6).unwrap();
        assert_eq!(truncated, b"record");
    }

    #[test]
    fn c_padded_header_layout_has_three_padding_bytes() {
        assert_eq!(size_of::<CPaddedHeader>(), 8);
        assert_eq!(align_of::<CPaddedHeader>(), 4);
        assert_eq!(std::mem::offset_of!(CPaddedHeader, tag), 0);
        assert_eq!(std::mem::offset_of!(CPaddedHeader, length), 4);
    }
}
