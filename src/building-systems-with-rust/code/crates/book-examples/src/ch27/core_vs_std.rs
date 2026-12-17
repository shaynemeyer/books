//! Section 27.1: `core`, `alloc`, and `std` — writing `core`-only code that
//! compiles identically in `std` and `no_std` builds.
//!
//! Attempting to use `Vec` inside a `#![no_std]` crate without `extern crate alloc`
//! fails at compile time because `Vec` lives in `alloc`, not `core`:
//!
//! ```compile_fail,E0425
//! #![no_std]
//! pub fn make_bytes() -> Vec<u8> {
//!     Vec::new()
//! }
//! ```

use core::error::Error;
use core::fmt::{self, Write as _};

/// A fixed-capacity UTF-8 formatting buffer backed entirely by a stack array.
///
/// Implements [`core::fmt::Write`], so callers can use `core::write!` in a
/// pure `#![no_std]` environment with zero heap allocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StackBuf<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> StackBuf<N> {
    /// Creates an empty stack buffer of capacity `N` bytes.
    pub const fn new() -> Self {
        Self {
            buf: [0; N],
            len: 0,
        }
    }

    /// Returns the written bytes as a UTF-8 string slice.
    pub fn as_str(&self) -> &str {
        // SAFETY invariant: `write_str` only copies valid `&str` UTF-8 bytes
        // into `self.buf[..self.len]`. Using `from_utf8` stays 100% safe `core`.
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }

    /// Returns how many bytes are currently stored.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when no bytes have been written.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Clears the buffer back to empty without deallocating anything.
    pub fn clear(&mut self) {
        self.len = 0;
    }
}

impl<const N: usize> Default for StackBuf<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> fmt::Write for StackBuf<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let remaining = N - self.len;
        if bytes.len() > remaining {
            return Err(fmt::Error);
        }
        self.buf[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
        Ok(())
    }
}

/// An error type implementing [`core::error::Error`] (stabilized in Rust 1.81)
/// so it works identically in `no_std` firmware and `std` host tools.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameError {
    BufferTooSmall { needed: usize, available: usize },
    BadChecksum { expected: u16, actual: u16 },
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::BufferTooSmall { needed, available } => {
                write!(f, "buffer needs {needed} bytes, only {available} available")
            }
            FrameError::BadChecksum { expected, actual } => {
                write!(
                    f,
                    "checksum mismatch: expected {expected:#06x}, got {actual:#06x}"
                )
            }
        }
    }
}

impl Error for FrameError {}

/// Formats a telemetry reading into a fixed stack buffer without touching any
/// allocator or OS I/O.
pub fn format_sensor_reading<const N: usize>(
    sensor_id: u8,
    millivolts: u16,
) -> Result<StackBuf<N>, FrameError> {
    let mut out = StackBuf::<N>::new();
    if write!(out, "S{sensor_id:02}={millivolts}mV").is_err() {
        return Err(FrameError::BufferTooSmall {
            needed: N + 1,
            available: N,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_buf_formats_without_heap_allocation() {
        let formatted = format_sensor_reading::<32>(7, 3312).unwrap();
        assert_eq!(formatted.as_str(), "S07=3312mV");
        assert_eq!(formatted.len(), 10);
        assert!(!formatted.is_empty());

        let err = format_sensor_reading::<6>(7, 3312).unwrap_err();
        assert_eq!(
            err,
            FrameError::BufferTooSmall {
                needed: 7,
                available: 6,
            }
        );
    }

    #[test]
    fn frame_error_implements_core_error_trait() {
        let err = FrameError::BadChecksum {
            expected: 0x1234,
            actual: 0x1235,
        };
        let dyn_err: &dyn core::error::Error = &err;
        assert!(dyn_err.source().is_none());

        let mut msg = StackBuf::<64>::new();
        write!(msg, "{dyn_err}").unwrap();
        assert_eq!(
            msg.as_str(),
            "checksum mismatch: expected 0x1234, got 0x1235"
        );
    }
}
