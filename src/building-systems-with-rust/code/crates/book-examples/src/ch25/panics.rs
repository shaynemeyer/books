//! Section 25.6: Panics across the FFI boundary (`catch_unwind` vs `extern "C"` vs `extern "C-unwind"`).

use core::ffi::{c_int, c_void};
use core::slice;
use std::panic::{AssertUnwindSafe, catch_unwind};

type FfiChunkCallback =
    unsafe extern "C" fn(chunk: *const u8, len: usize, user_data: *mut c_void) -> c_int;

// SAFETY: Signature matches `c/ffi_lab.h` compiled by `build.rs`.
unsafe extern "C" {
    unsafe fn ffi_visit_chunks(
        data: *const u8,
        len: usize,
        chunk_size: usize,
        cb: FfiChunkCallback,
        user_data: *mut c_void,
    ) -> c_int;
}

/// Outcome of driving a Rust callback from C with a `catch_unwind` boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallbackOutcome {
    Completed,
    Panicked(String),
}

/// Demonstrates catching a Rust panic *before* it reaches the `extern "C"` ABI boundary,
/// converting it into a nonzero C return code instead of aborting the process.
pub fn visit_chunks_catching_panic<F>(
    data: &[u8],
    chunk_size: usize,
    mut on_chunk: F,
) -> CallbackOutcome
where
    F: FnMut(&[u8]),
{
    struct PanicGuardState<'a, F> {
        callback: &'a mut F,
        panic_msg: Option<String>,
    }

    unsafe extern "C" fn guarded_trampoline<F>(
        chunk: *const u8,
        len: usize,
        user_data: *mut c_void,
    ) -> c_int
    where
        F: FnMut(&[u8]),
    {
        // SAFETY: `user_data` points to the live `PanicGuardState` for this synchronous call.
        let state = unsafe { &mut *user_data.cast::<PanicGuardState<'_, F>>() };
        // SAFETY: `chunk` is valid for `len` bytes for the duration of this C callback.
        let bytes = if len == 0 {
            &[]
        } else {
            unsafe { slice::from_raw_parts(chunk, len) }
        };

        // Never let a Rust panic cross `extern "C"` (which aborts the process!).
        match catch_unwind(AssertUnwindSafe(|| (state.callback)(bytes))) {
            Ok(()) => 0,
            Err(payload) => {
                let msg = if let Some(s) = payload.downcast_ref::<&str>() {
                    (*s).to_owned()
                } else if let Some(s) = payload.downcast_ref::<String>() {
                    s.clone()
                } else {
                    "non-string panic payload".to_owned()
                };
                state.panic_msg = Some(msg);
                -1
            }
        }
    }

    let mut state = PanicGuardState {
        callback: &mut on_chunk,
        panic_msg: None,
    };

    // SAFETY: `data` and `state` outlive the synchronous C call.
    let rc = unsafe {
        ffi_visit_chunks(
            data.as_ptr(),
            data.len(),
            chunk_size,
            guarded_trampoline::<F>,
            (&raw mut state).cast::<c_void>(),
        )
    };

    match state.panic_msg {
        Some(msg) => {
            debug_assert_eq!(rc, -1);
            CallbackOutcome::Panicked(msg)
        }
        None => {
            debug_assert_eq!(rc, 0);
            CallbackOutcome::Completed
        }
    }
}

/// Example of an unwinding-aware ABI function (`extern "C-unwind"`),
/// used when foreign frames (such as C++ with exceptions) support stack unwinding.
pub extern "C-unwind" fn unwind_aware_divide(a: u64, b: u64) -> u64 {
    assert!(b != 0, "division by zero across C-unwind");
    a / b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catch_unwind_stops_panic_before_extern_c_boundary() {
        let mut processed = 0usize;
        let outcome = visit_chunks_catching_panic(b"abcdef", 2, |chunk| {
            processed += 1;
            if chunk == b"cd" {
                panic!("boom inside C callback");
            }
        });
        assert_eq!(processed, 2);
        assert_eq!(
            outcome,
            CallbackOutcome::Panicked("boom inside C callback".to_owned())
        );

        let ok = visit_chunks_catching_panic(b"abcd", 2, |_| {});
        assert_eq!(ok, CallbackOutcome::Completed);

        assert_eq!(unwind_aware_divide(42, 6), 7);
    }
}
