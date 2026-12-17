use core::cell::Cell;
use core::ffi::c_void;
use core::marker::PhantomData;
use core::ptr::NonNull;
use std::io::{self, Read, Write};

use crate::error::{ArchiveError, check_zstd};

/// Streaming directive mapped directly to `ZSTD_EndDirective`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndDirective {
    Continue,
    Flush,
    End,
}

impl EndDirective {
    fn into_raw(self) -> zstd_sys::ZSTD_EndDirective {
        match self {
            Self::Continue => zstd_sys::ZSTD_EndDirective::ZSTD_e_continue,
            Self::Flush => zstd_sys::ZSTD_EndDirective::ZSTD_e_flush,
            Self::End => zstd_sys::ZSTD_EndDirective::ZSTD_e_end,
        }
    }
}

/// Byte counts returned by one streaming compression or decompression step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamProgress {
    pub consumed: usize,
    pub written: usize,
    /// Minimum bytes remaining to flush (compression) or hint for next input (decompression).
    /// Zero indicates the frame is complete or the flush finished.
    pub remaining: usize,
}

/// Safe RAII wrapper owning an opaque `ZSTD_CCtx` compression context.
///
/// Invariants:
/// - `raw` is always a valid, uniquely owned `ZSTD_CCtx` pointer.
/// - `Drop` frees `raw` via `ZSTD_freeCCtx` exactly once.
/// - Any `ZSTD_compressStream2` error immediately resets the session so safe callers
///   can never trigger Zstandard's documented UB from reusing an errored context.
///
/// `Compressor` is `Send` but intentionally `!Sync`:
///
/// ```compile_fail,E0277
/// use archive::Compressor;
///
/// fn assert_sync<T: Sync>() {}
/// assert_sync::<Compressor>();
/// ```
pub struct Compressor {
    raw: NonNull<zstd_sys::ZSTD_CCtx>,
    _not_sync: PhantomData<Cell<()>>,
}

// SAFETY: A `ZSTD_CCtx` has no thread affinity and may be moved between threads as long as
// it is not used concurrently (`Compressor` is `!Sync` and requires `&mut self` to operate).
unsafe impl Send for Compressor {}

impl Compressor {
    /// Allocates a new `ZSTD_CCtx` and configures its compression level.
    pub fn new(level: i32) -> Result<Self, ArchiveError> {
        // SAFETY: `ZSTD_createCCtx` takes no arguments and returns NULL on OOM.
        let ptr = unsafe { zstd_sys::ZSTD_createCCtx() };
        let raw = NonNull::new(ptr).ok_or(ArchiveError::AllocationFailed)?;
        let mut this = Self {
            raw,
            _not_sync: PhantomData,
        };
        this.set_level(level)?;
        Ok(this)
    }

    /// Sets the compression level before starting a frame.
    pub fn set_level(&mut self, level: i32) -> Result<(), ArchiveError> {
        // SAFETY: `self.raw` is uniquely owned via `&mut self`.
        check_zstd(unsafe {
            zstd_sys::ZSTD_CCtx_setParameter(
                self.raw.as_ptr(),
                zstd_sys::ZSTD_cParameter::ZSTD_c_compressionLevel,
                level,
            )
        })?;
        Ok(())
    }

    /// Declares the exact uncompressed byte count for the next frame (or `None` for unknown).
    pub fn set_pledged_src_size(&mut self, size: Option<u64>) -> Result<(), ArchiveError> {
        let pledged = size.unwrap_or(zstd_sys::ZSTD_CONTENTSIZE_UNKNOWN as u64);
        // SAFETY: `self.raw` is uniquely owned via `&mut self`.
        check_zstd(unsafe { zstd_sys::ZSTD_CCtx_setPledgedSrcSize(self.raw.as_ptr(), pledged) })?;
        Ok(())
    }

    /// Runs one streaming compression step across `ZSTD_inBuffer` and `ZSTD_outBuffer`.
    pub fn compress_chunk(
        &mut self,
        input: &[u8],
        output: &mut [u8],
        end: EndDirective,
    ) -> Result<StreamProgress, ArchiveError> {
        let mut in_buf = zstd_sys::ZSTD_inBuffer {
            src: input.as_ptr().cast::<c_void>(),
            size: input.len(),
            pos: 0,
        };
        let mut out_buf = zstd_sys::ZSTD_outBuffer {
            dst: output.as_mut_ptr().cast::<c_void>(),
            size: output.len(),
            pos: 0,
        };

        // SAFETY: `self.raw` is valid and uniquely owned; `in_buf` borrows `input` for
        // `input.len()` bytes and `out_buf` mutably borrows `output` for `output.len()` bytes.
        let rc = unsafe {
            zstd_sys::ZSTD_compressStream2(
                self.raw.as_ptr(),
                &raw mut out_buf,
                &raw mut in_buf,
                end.into_raw(),
            )
        };

        match check_zstd(rc) {
            Ok(remaining) => Ok(StreamProgress {
                consumed: in_buf.pos,
                written: out_buf.pos,
                remaining,
            }),
            Err(err) => {
                // SAFETY: Resetting session only is documented in `zstd.h` as infallible and
                // restores `ZSTD_CCtx` from its post-error undefined state.
                unsafe {
                    zstd_sys::ZSTD_CCtx_reset(
                        self.raw.as_ptr(),
                        zstd_sys::ZSTD_ResetDirective::ZSTD_reset_session_only,
                    );
                }
                Err(err)
            }
        }
    }

    /// Recommended streaming input buffer size from libzstd.
    pub fn recommended_in_size() -> usize {
        // SAFETY: Pure constant query in libzstd.
        unsafe { zstd_sys::ZSTD_CStreamInSize() }
    }

    /// Recommended streaming output buffer size from libzstd.
    pub fn recommended_out_size() -> usize {
        // SAFETY: Pure constant query in libzstd.
        unsafe { zstd_sys::ZSTD_CStreamOutSize() }
    }
}

impl Drop for Compressor {
    fn drop(&mut self) {
        // SAFETY: `self.raw` was allocated by `ZSTD_createCCtx` and is freed exactly once.
        unsafe {
            let _ = zstd_sys::ZSTD_freeCCtx(self.raw.as_ptr());
        }
    }
}

/// Safe RAII wrapper owning an opaque `ZSTD_DCtx` decompression context.
pub struct Decompressor {
    raw: NonNull<zstd_sys::ZSTD_DCtx>,
    _not_sync: PhantomData<Cell<()>>,
}

// SAFETY: A `ZSTD_DCtx` has no thread affinity and requires `&mut self` for all operations.
unsafe impl Send for Decompressor {}

impl Decompressor {
    /// Allocates a new `ZSTD_DCtx`.
    pub fn new() -> Result<Self, ArchiveError> {
        // SAFETY: `ZSTD_createDCtx` takes no arguments and returns NULL on OOM.
        let ptr = unsafe { zstd_sys::ZSTD_createDCtx() };
        let raw = NonNull::new(ptr).ok_or(ArchiveError::AllocationFailed)?;
        Ok(Self {
            raw,
            _not_sync: PhantomData,
        })
    }

    /// Runs one streaming decompression step, resetting the session automatically on error.
    pub fn decompress_chunk(
        &mut self,
        input: &[u8],
        output: &mut [u8],
    ) -> Result<StreamProgress, ArchiveError> {
        let mut in_buf = zstd_sys::ZSTD_inBuffer {
            src: input.as_ptr().cast::<c_void>(),
            size: input.len(),
            pos: 0,
        };
        let mut out_buf = zstd_sys::ZSTD_outBuffer {
            dst: output.as_mut_ptr().cast::<c_void>(),
            size: output.len(),
            pos: 0,
        };

        // SAFETY: `self.raw` is valid and uniquely owned; both buffer slices remain live
        // and non-overlapping for the duration of this C call.
        let rc = unsafe {
            zstd_sys::ZSTD_decompressStream(self.raw.as_ptr(), &raw mut out_buf, &raw mut in_buf)
        };

        match check_zstd(rc) {
            Ok(remaining) => Ok(StreamProgress {
                consumed: in_buf.pos,
                written: out_buf.pos,
                remaining,
            }),
            Err(err) => {
                // SAFETY: Session-only reset restores `ZSTD_DCtx` to a clean state.
                unsafe {
                    zstd_sys::ZSTD_DCtx_reset(
                        self.raw.as_ptr(),
                        zstd_sys::ZSTD_ResetDirective::ZSTD_reset_session_only,
                    );
                }
                Err(err)
            }
        }
    }

    /// Recommended streaming input buffer size from libzstd.
    pub fn recommended_in_size() -> usize {
        // SAFETY: Pure constant query in libzstd.
        unsafe { zstd_sys::ZSTD_DStreamInSize() }
    }

    /// Recommended streaming output buffer size from libzstd.
    pub fn recommended_out_size() -> usize {
        // SAFETY: Pure constant query in libzstd.
        unsafe { zstd_sys::ZSTD_DStreamOutSize() }
    }
}

impl Drop for Decompressor {
    fn drop(&mut self) {
        // SAFETY: `self.raw` was allocated by `ZSTD_createDCtx` and is freed exactly once.
        unsafe {
            let _ = zstd_sys::ZSTD_freeDCtx(self.raw.as_ptr());
        }
    }
}

/// Streaming Zstandard encoder implementing `std::io::Write` with explicit `finish()`.
pub struct Encoder<W: Write> {
    compressor: Compressor,
    inner: Option<W>,
    out_buf: Vec<u8>,
    finished: bool,
}

impl<W: Write> Encoder<W> {
    pub fn new(writer: W, level: i32) -> Result<Self, ArchiveError> {
        Ok(Self {
            compressor: Compressor::new(level)?,
            inner: Some(writer),
            out_buf: vec![0u8; Compressor::recommended_out_size()],
            finished: false,
        })
    }

    /// Flushes the Zstandard frame epilogue, surfaces any I/O error, and returns the writer.
    pub fn finish(mut self) -> Result<W, ArchiveError> {
        self.finish_internal()?;
        Ok(self.inner.take().expect("writer still present"))
    }

    fn finish_internal(&mut self) -> Result<(), ArchiveError> {
        if self.finished {
            return Ok(());
        }
        let Some(writer) = self.inner.as_mut() else {
            return Ok(());
        };
        loop {
            let progress =
                self.compressor
                    .compress_chunk(&[], &mut self.out_buf, EndDirective::End)?;
            if progress.written > 0 {
                writer.write_all(&self.out_buf[..progress.written])?;
            }
            if progress.remaining == 0 {
                break;
            }
        }
        writer.flush()?;
        self.finished = true;
        Ok(())
    }
}

impl<W: Write> Write for Encoder<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let writer = self
            .inner
            .as_mut()
            .ok_or_else(|| io::Error::other("encoder already finished"))?;
        let mut consumed = 0usize;
        while consumed < buf.len() {
            let progress = self
                .compressor
                .compress_chunk(&buf[consumed..], &mut self.out_buf, EndDirective::Continue)
                .map_err(io::Error::other)?;
            consumed += progress.consumed;
            if progress.written > 0 {
                writer.write_all(&self.out_buf[..progress.written])?;
            }
        }
        Ok(consumed)
    }

    fn flush(&mut self) -> io::Result<()> {
        let writer = self
            .inner
            .as_mut()
            .ok_or_else(|| io::Error::other("encoder already finished"))?;
        loop {
            let progress = self
                .compressor
                .compress_chunk(&[], &mut self.out_buf, EndDirective::Flush)
                .map_err(io::Error::other)?;
            if progress.written > 0 {
                writer.write_all(&self.out_buf[..progress.written])?;
            }
            if progress.remaining == 0 {
                break;
            }
        }
        writer.flush()
    }
}

impl<W: Write> Drop for Encoder<W> {
    fn drop(&mut self) {
        // Best-effort fallback; callers should call `finish()` so errors are never ignored.
        let _ = self.finish_internal();
    }
}

/// Streaming Zstandard decoder implementing `std::io::Read` in constant memory.
pub struct Decoder<R: Read> {
    decompressor: Decompressor,
    inner: R,
    in_buf: Vec<u8>,
    in_pos: usize,
    in_len: usize,
    eof: bool,
    in_frame: bool,
}

impl<R: Read> Decoder<R> {
    pub fn new(reader: R) -> Result<Self, ArchiveError> {
        Ok(Self {
            decompressor: Decompressor::new()?,
            inner: reader,
            in_buf: vec![0u8; Decompressor::recommended_in_size()],
            in_pos: 0,
            in_len: 0,
            eof: false,
            in_frame: false,
        })
    }

    pub fn into_inner(self) -> R {
        self.inner
    }
}

impl<R: Read> Read for Decoder<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() {
            return Ok(0);
        }

        loop {
            if self.in_pos == self.in_len && !self.eof {
                let n = self.inner.read(&mut self.in_buf)?;
                self.in_pos = 0;
                self.in_len = n;
                if n == 0 {
                    self.eof = true;
                }
            }

            if self.in_pos == self.in_len && self.eof {
                if self.in_frame {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        ArchiveError::TruncatedFrame,
                    ));
                }
                return Ok(0);
            }

            let progress = self
                .decompressor
                .decompress_chunk(&self.in_buf[self.in_pos..self.in_len], out)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            self.in_pos += progress.consumed;
            self.in_frame = progress.remaining != 0;

            if progress.written > 0 {
                return Ok(progress.written);
            }
            if progress.consumed == 0 && self.eof {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    ArchiveError::TruncatedFrame,
                ));
            }
        }
    }
}
