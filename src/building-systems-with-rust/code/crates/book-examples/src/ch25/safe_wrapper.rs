//! Section 25.7: Building safe FFI wrappers around opaque C handles.
//!
//! `Counter` is `Send` (moving sole ownership to another thread is sound),
//! but explicitly `!Sync` (sharing `&Counter` across threads would race if C mutated it):
//!
//! ```compile_fail,E0277
//! use book_examples::ch25::safe_wrapper::Counter;
//!
//! fn assert_sync<T: Sync>() {}
//! assert_sync::<Counter>();
//! ```

use core::marker::{PhantomData, PhantomPinned};
use core::ptr::NonNull;

/// Opaque C handle mirroring `typedef struct FfiCounter FfiCounter;` in `c/ffi_lab.h`.
#[repr(C)]
struct FfiCounter {
    _data: (),
    _marker: PhantomData<(*mut u8, PhantomPinned)>,
}

// SAFETY: Signatures match `c/ffi_lab.h` compiled by `build.rs`.
unsafe extern "C" {
    unsafe fn ffi_counter_new(initial: u64) -> *mut FfiCounter;
    unsafe fn ffi_counter_add(counter: *mut FfiCounter, delta: u64) -> u64;
    unsafe fn ffi_counter_value(counter: *const FfiCounter) -> u64;
    unsafe fn ffi_counter_free(counter: *mut FfiCounter);
}

/// Safe RAII wrapper around an opaque C `FfiCounter` handle.
///
/// Invariants:
/// - `raw` is always a valid, non-null pointer allocated by `ffi_counter_new`.
/// - `Counter` holds exclusive ownership of `raw`; no alias exists.
/// - `Drop` frees `raw` exactly once via `ffi_counter_free`.
pub struct Counter {
    raw: NonNull<FfiCounter>,
    // Ensures `Counter` is `!Sync` even after we opt into `Send`.
    _not_sync: PhantomData<core::cell::Cell<()>>,
}

// SAFETY: `FfiCounter` holds no thread-local state; moving exclusive ownership
// (`&mut self` required for mutation) to another thread is sound.
unsafe impl Send for Counter {}

impl Counter {
    /// Allocates a new C-backed counter, returning `None` if C allocation fails.
    pub fn new(initial: u64) -> Option<Self> {
        // SAFETY: `ffi_counter_new` accepts any `u64` and returns either NULL or a fresh handle.
        let ptr = unsafe { ffi_counter_new(initial) };
        NonNull::new(ptr).map(|raw| Self {
            raw,
            _not_sync: PhantomData,
        })
    }

    /// Adds `delta` using `&mut self`, statically ruling out concurrent mutation.
    pub fn add(&mut self, delta: u64) -> u64 {
        // SAFETY: `self.raw` is valid and uniquely owned because `&mut self` is exclusive.
        unsafe { ffi_counter_add(self.raw.as_ptr(), delta) }
    }

    /// Reads the current value through `&self`.
    pub fn value(&self) -> u64 {
        // SAFETY: `self.raw` is valid and no mutable alias exists while `&self` is borrowed.
        unsafe { ffi_counter_value(self.raw.as_ptr()) }
    }
}

impl Drop for Counter {
    fn drop(&mut self) {
        // SAFETY: `self.raw` came from `ffi_counter_new` and is freed exactly once here.
        unsafe { ffi_counter_free(self.raw.as_ptr()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opaque_counter_wrapper_is_raii_and_send() {
        let mut counter = Counter::new(10).expect("counter allocated");
        assert_eq!(counter.value(), 10);
        assert_eq!(counter.add(32), 42);

        // Proves `Counter: Send` by moving it across an OS thread boundary.
        let final_value = std::thread::spawn(move || counter.add(8)).join().unwrap();
        assert_eq!(final_value, 50);
    }
}
