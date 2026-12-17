use core::ffi::{CStr, c_void};

use crate::error::{ArchiveError, check_zstd};
use crate::stream::{Compressor, Decompressor, EndDirective};

/// Uncompressed content size declared in a Zstandard frame header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentSize {
    Known(u64),
    Unknown,
}

/// Summary metadata parsed from a Zstandard frame without decompressing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameInfo {
    pub compressed_size: usize,
    pub content_size: ContentSize,
}

/// Returns the linked Zstandard library version string (e.g. `"1.5.7"`).
pub fn zstd_version() -> &'static str {
    // SAFETY: `ZSTD_versionString` returns a pointer to a static NUL-terminated ASCII string.
    let ptr = unsafe { zstd_sys::ZSTD_versionString() };
    debug_assert!(!ptr.is_null());
    // SAFETY: `ptr` is a static, valid UTF-8 C string compiled into libzstd.
    unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .expect("zstd version string is valid ASCII/UTF-8")
}

/// Returns the linked Zstandard library version as `MAJOR*10000 + MINOR*100 + RELEASE`.
pub fn zstd_version_number() -> u32 {
    // SAFETY: `ZSTD_versionNumber` takes no arguments and reads a compile-time constant.
    unsafe { zstd_sys::ZSTD_versionNumber() }
}

/// Inspects only the leading frame header bytes (up to 18 bytes suffice per RFC 8878)
/// to determine the declared uncompressed content size in O(1) time without reading the full file.
pub fn inspect_frame_header(header: &[u8]) -> Result<ContentSize, ArchiveError> {
    if header.is_empty() {
        return Err(ArchiveError::InvalidFrameHeader);
    }

    // SAFETY: `header.as_ptr()` is valid for `header.len()` bytes for this synchronous call.
    let raw_content = unsafe {
        zstd_sys::ZSTD_getFrameContentSize(header.as_ptr().cast::<c_void>(), header.len())
    };

    // In C, these sentinels are `(0ULL - 1)` and `(0ULL - 2)`. Bindgen emits `i32`
    // (`-1` and `-2`), so casting via `i32 as u64` sign-extends to `u64::MAX` / `u64::MAX - 1`.
    let unknown_sentinel = zstd_sys::ZSTD_CONTENTSIZE_UNKNOWN as u64;
    let error_sentinel = zstd_sys::ZSTD_CONTENTSIZE_ERROR as u64;

    if raw_content == error_sentinel {
        Err(ArchiveError::InvalidFrameHeader)
    } else if raw_content == unknown_sentinel {
        Ok(ContentSize::Unknown)
    } else {
        Ok(ContentSize::Known(raw_content))
    }
}

/// Inspects a complete Zstandard frame's compressed size and header-declared content size.
pub fn inspect_frame(frame: &[u8]) -> Result<FrameInfo, ArchiveError> {
    let content_size = inspect_frame_header(frame)?;

    // SAFETY: `frame.as_ptr()` is valid for `frame.len()` bytes.
    let compressed_size = check_zstd(unsafe {
        zstd_sys::ZSTD_findFrameCompressedSize(frame.as_ptr().cast::<c_void>(), frame.len())
    })?;

    Ok(FrameInfo {
        compressed_size,
        content_size,
    })
}

/// Compresses `input` into a single Zstandard frame with known content size in the header.
pub fn compress_bytes(input: &[u8], level: i32) -> Result<Vec<u8>, ArchiveError> {
    let mut compressor = Compressor::new(level)?;
    compressor.set_pledged_src_size(Some(input.len() as u64))?;

    // SAFETY: `ZSTD_compressBound` is a pure size calculation valid for any `usize`.
    let bound = unsafe { zstd_sys::ZSTD_compressBound(input.len()) };
    let mut out = vec![0u8; bound.max(64)];
    let mut total_written = 0usize;
    let mut read_offset = 0usize;

    loop {
        if total_written == out.len() {
            out.resize(out.len() * 2, 0);
        }
        let progress = compressor.compress_chunk(
            &input[read_offset..],
            &mut out[total_written..],
            EndDirective::End,
        )?;
        read_offset += progress.consumed;
        total_written += progress.written;
        if read_offset == input.len() && progress.remaining == 0 {
            break;
        }
    }

    out.truncate(total_written);
    Ok(out)
}

/// Decompresses one or more concatenated Zstandard frames using streaming decompression.
pub fn decompress_bytes(input: &[u8]) -> Result<Vec<u8>, ArchiveError> {
    let mut decompressor = Decompressor::new()?;
    let mut out = Vec::new();
    let mut scratch = vec![0u8; Decompressor::recommended_out_size()];
    let mut offset = 0usize;

    while offset < input.len() {
        let progress = decompressor.decompress_chunk(&input[offset..], &mut scratch)?;
        offset += progress.consumed;
        out.extend_from_slice(&scratch[..progress.written]);

        if progress.consumed == 0 && progress.written == 0 && progress.remaining != 0 {
            return Err(ArchiveError::TruncatedFrame);
        }
        if offset == input.len() && progress.remaining != 0 {
            return Err(ArchiveError::TruncatedFrame);
        }
    }

    Ok(out)
}
