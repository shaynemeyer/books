//! Section 26.5: Designing a C-callable shared library (`cdylib` / `staticlib`) surface.

use core::ffi::c_int;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Opaque Rust state intended to be allocated and freed strictly by Rust exports.
pub struct SharedAccumulator {
    total: i64,
    count: usize,
}

/// Creates a heap-allocated `SharedAccumulator` and transfers an opaque pointer to C.
// SAFETY: Unique C symbol name across the workspace.
#[unsafe(no_mangle)]
pub extern "C" fn book_ch26_acc_new() -> *mut SharedAccumulator {
    match catch_unwind(|| Box::into_raw(Box::new(SharedAccumulator { total: 0, count: 0 }))) {
        Ok(ptr) => ptr,
        Err(_) => core::ptr::null_mut(),
    }
}

/// Adds a sample to the accumulator, returning `0` on success or `-1` on null/overflow/panic.
///
/// # Safety
/// `acc` must either be null or a valid pointer returned by `book_ch26_acc_new`
/// that is not concurrently accessed from another thread.
// SAFETY: Unique C symbol name across the workspace.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn book_ch26_acc_push(acc: *mut SharedAccumulator, value: i64) -> c_int {
    if acc.is_null() {
        return -1;
    }
    match catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller guarantees `acc` is non-null, uniquely accessed, and live.
        let state = unsafe { &mut *acc };
        state.total = state.total.checked_add(value)?;
        state.count += 1;
        Some(())
    })) {
        Ok(Some(())) => 0,
        _ => -1,
    }
}

/// Writes the current sum into `out_sum`, returning `0` on success or `-1` on null pointers.
///
/// # Safety
/// `acc` and `out_sum` must be valid, non-null, aligned pointers (or null, which returns `-1`).
// SAFETY: Unique C symbol name across the workspace.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn book_ch26_acc_sum(
    acc: *const SharedAccumulator,
    out_sum: *mut i64,
) -> c_int {
    if acc.is_null() || out_sum.is_null() {
        return -1;
    }
    // SAFETY: Caller guarantees both pointers are valid and properly aligned.
    unsafe {
        *out_sum = (*acc).total;
    }
    0
}

/// Reclaims and drops a `SharedAccumulator` allocated by `book_ch26_acc_new`.
/// Passing NULL is a safe no-op, matching standard C `free(NULL)` conventions.
///
/// # Safety
/// `acc` must be null or a pointer from `book_ch26_acc_new` not previously freed.
// SAFETY: Unique C symbol name across the workspace.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn book_ch26_acc_free(acc: *mut SharedAccumulator) {
    if acc.is_null() {
        return;
    }
    // SAFETY: Caller transfers sole ownership back to Rust's allocator for destruction.
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        drop(Box::from_raw(acc));
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_callable_shared_library_surface_handles_lifecycle_and_nulls() {
        let acc = book_ch26_acc_new();
        assert!(!acc.is_null());

        unsafe {
            assert_eq!(book_ch26_acc_push(acc, 10), 0);
            assert_eq!(book_ch26_acc_push(acc, 32), 0);
            assert_eq!(book_ch26_acc_push(core::ptr::null_mut(), 5), -1);

            let mut sum = 0i64;
            assert_eq!(book_ch26_acc_sum(acc, &raw mut sum), 0);
            assert_eq!(sum, 42);
            assert_eq!(book_ch26_acc_sum(acc, core::ptr::null_mut()), -1);

            book_ch26_acc_free(acc);
            book_ch26_acc_free(core::ptr::null_mut());
        }
    }
}
