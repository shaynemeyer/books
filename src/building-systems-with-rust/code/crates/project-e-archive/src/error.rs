use core::ffi::CStr;
use thiserror::Error;

/// Errors returned by Project E's safe Zstandard FFI wrapper.
#[derive(Debug, Error)]
pub enum ArchiveError {
    #[error("zstd error (code {code}): {message}")]
    Zstd { code: usize, message: String },

    #[error("zstd context allocation returned NULL")]
    AllocationFailed,

    #[error("invalid or truncated zstd frame header")]
    InvalidFrameHeader,

    #[error("unexpected end of compressed stream before frame completion")]
    TruncatedFrame,

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("C callback aborted stream with status code {code}")]
    CallbackAborted { code: i32 },

    #[error("Rust callback panicked before crossing extern \"C\": {0}")]
    CallbackPanicked(String),
}

/// Inspects a raw `usize` status returned by a `ZSTD_*` C function.
///
/// Zstandard encodes errors in the high end of `size_t` and exposes
/// `ZSTD_isError` and `ZSTD_getErrorName` so callers never depend on raw numeric codes.
pub(crate) fn check_zstd(code: usize) -> Result<usize, ArchiveError> {
    // SAFETY: `ZSTD_isError` is a pure integer check valid for every `usize`.
    if unsafe { zstd_sys::ZSTD_isError(code) } != 0 {
        // SAFETY: `ZSTD_getErrorName` always returns a valid `'static` NUL-terminated
        // ASCII string literal inside libzstd.
        let name_ptr = unsafe { zstd_sys::ZSTD_getErrorName(code) };
        let message = if name_ptr.is_null() {
            "unknown zstd error".to_owned()
        } else {
            // SAFETY: `name_ptr` is non-null and points to a static NUL-terminated C string.
            unsafe { CStr::from_ptr(name_ptr) }
                .to_string_lossy()
                .into_owned()
        };
        Err(ArchiveError::Zstd { code, message })
    } else {
        Ok(code)
    }
}
