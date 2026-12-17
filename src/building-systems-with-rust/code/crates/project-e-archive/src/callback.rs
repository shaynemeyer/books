use core::ffi::{c_int, c_void};
use core::slice;
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::error::ArchiveError;
use crate::stream::Decompressor;

/// C-ABI pull callback: fills up to `cap` compressed bytes into `buf`.
///
/// Returns `> 0` for bytes read, `0` for EOF, or `< 0` for error (`-1` reserved for caught panic).
pub type ReadCallback =
    unsafe extern "C" fn(buf: *mut u8, cap: usize, user_data: *mut c_void) -> isize;

/// C-ABI sink callback: receives `len` decompressed bytes from `data`.
///
/// Returns `0` to continue, or nonzero to abort (`-1` reserved for caught panic).
pub type WriteCallback =
    unsafe extern "C" fn(data: *const u8, len: usize, user_data: *mut c_void) -> c_int;

/// Drives streaming Zstandard decompression purely through C-ABI read/write callbacks.
///
/// # Safety
/// - `read_cb` must write at most `cap` bytes into `buf` and return a value in `..=cap as isize`.
/// - `write_cb` must read at most `len` bytes from `data` and must not unwind across `extern "C"`.
/// - `read_ctx` and `write_ctx` must remain valid for the duration of this call.
pub unsafe fn decompress_via_callbacks(
    read_cb: ReadCallback,
    read_ctx: *mut c_void,
    write_cb: WriteCallback,
    write_ctx: *mut c_void,
) -> Result<u64, ArchiveError> {
    let mut decompressor = Decompressor::new()?;
    let mut in_buf = vec![0u8; Decompressor::recommended_in_size()];
    let mut out_buf = vec![0u8; Decompressor::recommended_out_size()];
    let mut total_written = 0u64;
    let mut in_frame = false;

    loop {
        // SAFETY: Caller guarantees `read_cb` and `read_ctx` uphold the callback contract.
        let n = unsafe { read_cb(in_buf.as_mut_ptr(), in_buf.len(), read_ctx) };
        if n < 0 {
            return Err(ArchiveError::CallbackAborted { code: n as i32 });
        }
        let n = (n as usize).min(in_buf.len());
        if n == 0 {
            if in_frame {
                return Err(ArchiveError::TruncatedFrame);
            }
            return Ok(total_written);
        }

        let mut offset = 0usize;
        while offset < n {
            let progress = decompressor.decompress_chunk(&in_buf[offset..n], &mut out_buf)?;
            offset += progress.consumed;
            in_frame = progress.remaining != 0;

            if progress.written > 0 {
                // SAFETY: `out_buf` holds `progress.written` initialized bytes; caller guarantees
                // `write_cb` and `write_ctx` uphold the callback contract.
                let rc = unsafe { write_cb(out_buf.as_ptr(), progress.written, write_ctx) };
                if rc != 0 {
                    return Err(ArchiveError::CallbackAborted { code: rc });
                }
                total_written += progress.written as u64;
            }
        }
    }
}

/// Safe Rust API over `decompress_via_callbacks`, bridging closures through panic-guarded
/// `extern "C"` trampolines so panics never cross the C ABI boundary.
pub fn decompress_with_closures<R, W>(mut on_read: R, mut on_write: W) -> Result<u64, ArchiveError>
where
    R: FnMut(&mut [u8]) -> Result<usize, std::io::Error>,
    W: FnMut(&[u8]) -> Result<(), std::io::Error>,
{
    struct ReadState<'a, R> {
        cb: &'a mut R,
        io_err: Option<std::io::Error>,
        panic_msg: Option<String>,
    }

    struct WriteState<'a, W> {
        cb: &'a mut W,
        io_err: Option<std::io::Error>,
        panic_msg: Option<String>,
    }

    fn panic_payload_to_string(payload: Box<dyn std::any::Any + Send>) -> String {
        if let Some(s) = payload.downcast_ref::<&str>() {
            (*s).to_owned()
        } else if let Some(s) = payload.downcast_ref::<String>() {
            s.clone()
        } else {
            "non-string panic payload".to_owned()
        }
    }

    unsafe extern "C" fn read_trampoline<R>(
        buf: *mut u8,
        cap: usize,
        user_data: *mut c_void,
    ) -> isize
    where
        R: FnMut(&mut [u8]) -> Result<usize, std::io::Error>,
    {
        // SAFETY: `user_data` points to live `ReadState` on `decompress_with_closures`'s stack.
        let state = unsafe { &mut *user_data.cast::<ReadState<'_, R>>() };
        // SAFETY: `buf` is valid for `cap` writable bytes during this callback.
        let slice = unsafe { slice::from_raw_parts_mut(buf, cap) };

        match catch_unwind(AssertUnwindSafe(|| (state.cb)(slice))) {
            Ok(Ok(n)) => n.min(cap) as isize,
            Ok(Err(err)) => {
                state.io_err = Some(err);
                -2
            }
            Err(payload) => {
                state.panic_msg = Some(panic_payload_to_string(payload));
                -1
            }
        }
    }

    unsafe extern "C" fn write_trampoline<W>(
        data: *const u8,
        len: usize,
        user_data: *mut c_void,
    ) -> c_int
    where
        W: FnMut(&[u8]) -> Result<(), std::io::Error>,
    {
        // SAFETY: `user_data` points to live `WriteState` on `decompress_with_closures`'s stack.
        let state = unsafe { &mut *user_data.cast::<WriteState<'_, W>>() };
        // SAFETY: `data` is valid for `len` initialized bytes during this callback.
        let slice = unsafe { slice::from_raw_parts(data, len) };

        match catch_unwind(AssertUnwindSafe(|| (state.cb)(slice))) {
            Ok(Ok(())) => 0,
            Ok(Err(err)) => {
                state.io_err = Some(err);
                2
            }
            Err(payload) => {
                state.panic_msg = Some(panic_payload_to_string(payload));
                -1
            }
        }
    }

    let mut read_state = ReadState {
        cb: &mut on_read,
        io_err: None,
        panic_msg: None,
    };
    let mut write_state = WriteState {
        cb: &mut on_write,
        io_err: None,
        panic_msg: None,
    };

    // SAFETY: Both trampolines uphold `ReadCallback` / `WriteCallback`, catch panics before
    // crossing `extern "C"`, and both state structs outlive this synchronous call.
    let result = unsafe {
        decompress_via_callbacks(
            read_trampoline::<R>,
            (&raw mut read_state).cast::<c_void>(),
            write_trampoline::<W>,
            (&raw mut write_state).cast::<c_void>(),
        )
    };

    if let Some(msg) = read_state.panic_msg.or(write_state.panic_msg) {
        return Err(ArchiveError::CallbackPanicked(msg));
    }
    if let Some(err) = read_state.io_err.or(write_state.io_err) {
        return Err(ArchiveError::Io(err));
    }
    result
}
