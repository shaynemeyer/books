//! Section 25.5: Callbacks and function pointers (`extern "C" fn` + `*mut c_void` trampoline).

use core::ffi::{c_int, c_void};
use core::slice;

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

/// Calls C's `ffi_visit_chunks`, bridging a stateful Rust closure via a `void *user_data` trampoline.
pub fn visit_chunks<F, E>(data: &[u8], chunk_size: usize, mut on_chunk: F) -> Result<(), E>
where
    F: FnMut(&[u8]) -> Result<(), E>,
{
    struct TrampolineState<'a, F, E> {
        callback: &'a mut F,
        error: Option<E>,
    }

    unsafe extern "C" fn trampoline<F, E>(
        chunk: *const u8,
        len: usize,
        user_data: *mut c_void,
    ) -> c_int
    where
        F: FnMut(&[u8]) -> Result<(), E>,
    {
        // SAFETY: `user_data` points to the live `TrampolineState` on `visit_chunks`'s stack,
        // and `ffi_visit_chunks` invokes this callback synchronously on the same thread.
        let state = unsafe { &mut *user_data.cast::<TrampolineState<'_, F, E>>() };
        // SAFETY: `ffi_visit_chunks` guarantees `chunk` is valid for `len` bytes during the call.
        let bytes = if len == 0 {
            &[]
        } else {
            unsafe { slice::from_raw_parts(chunk, len) }
        };
        match (state.callback)(bytes) {
            Ok(()) => 0,
            Err(err) => {
                state.error = Some(err);
                1
            }
        }
    }

    assert!(chunk_size > 0, "chunk_size must be positive");
    let mut state = TrampolineState {
        callback: &mut on_chunk,
        error: None,
    };

    // SAFETY: `data.as_ptr()` is valid for `data.len()` bytes (or ignored when `len == 0`);
    // `state` outlives the synchronous C call; `trampoline::<F, E>` matches `FfiChunkCallback`.
    let rc = unsafe {
        ffi_visit_chunks(
            data.as_ptr(),
            data.len(),
            chunk_size,
            trampoline::<F, E>,
            (&raw mut state).cast::<c_void>(),
        )
    };

    if let Some(err) = state.error {
        return Err(err);
    }
    debug_assert_eq!(rc, 0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trampoline_forwards_chunks_to_stateful_closure_and_stops_on_error() {
        let mut seen = Vec::new();
        visit_chunks::<_, ()>(b"abcdefgh", 3, |chunk| {
            seen.push(chunk.to_vec());
            Ok(())
        })
        .unwrap();
        assert_eq!(seen, vec![b"abc".to_vec(), b"def".to_vec(), b"gh".to_vec()]);

        let mut count = 0usize;
        let err = visit_chunks(b"0123456789", 2, |chunk| {
            count += 1;
            if chunk == b"45" {
                Err("stopped at 45")
            } else {
                Ok(())
            }
        })
        .unwrap_err();
        assert_eq!(err, "stopped at 45");
        assert_eq!(count, 3);
    }
}
