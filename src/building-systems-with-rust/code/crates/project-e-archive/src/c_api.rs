use core::ffi::c_int;
use core::slice;
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::frame::{ContentSize, inspect_frame_header, zstd_version_number};

/// How libzstd was linked into this crate by `build.rs` and Cargo features.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkMode {
    /// Bundled Zstandard 1.5.7 C99 compiled via `cc` and statically linked.
    BundledStatic,
    /// System `libzstd` found by `pkg-config` (`--features system-zstd`).
    ///
    /// `zstd-sys` prefers a static library outside system folders such as `/usr`,
    /// and links dynamically otherwise.
    System,
}

/// Reports the active native linking mode configured at build time.
pub const fn link_mode() -> LinkMode {
    #[cfg(archive_link_mode = "system")]
    {
        LinkMode::System
    }
    #[cfg(not(archive_link_mode = "system"))]
    {
        LinkMode::BundledStatic
    }
}

/// C-ABI export returning the linked Zstandard version number (e.g., `10507`).
// SAFETY: Unique C symbol name across the workspace.
#[unsafe(no_mangle)]
pub extern "C" fn archive_c_version_number() -> u32 {
    zstd_version_number()
}

/// C-ABI export inspecting a Zstandard frame header's declared uncompressed size.
///
/// Return codes:
/// - `0`: known size written to `*out_size`
/// - `1`: valid frame header, but content size is unknown (`*out_size` unchanged)
/// - `-1`: invalid/truncated header or null pointer
///
/// # Safety
/// `src` must be valid for `len` readable bytes (or null, returning `-1`), and
/// `out_size` must be valid and aligned for writing a `u64` (or null, returning `-1`).
// SAFETY: Unique C symbol name across the workspace.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn archive_c_frame_content_size(
    src: *const u8,
    len: usize,
    out_size: *mut u64,
) -> c_int {
    if src.is_null() || out_size.is_null() || len == 0 {
        return -1;
    }

    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller guarantees `src` is valid for `len` bytes for this call.
        let bytes = unsafe { slice::from_raw_parts(src, len) };
        inspect_frame_header(bytes)
    }));

    match result {
        Ok(Ok(ContentSize::Known(sz))) => {
            // SAFETY: Caller guarantees `out_size` is non-null, valid, and aligned.
            unsafe { *out_size = sz };
            0
        }
        Ok(Ok(ContentSize::Unknown)) => 1,
        _ => -1,
    }
}
