//! Section 22.4: Double-checked locking (DCL) — correct `Acquire`/`Release`
//! implementation vs `std::sync::OnceLock`.

#![warn(clippy::undocumented_unsafe_blocks)]

use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

/// Hand-rolled double-checked locking cell showing the exact `Acquire`/`Release`
/// contract needed to make the fast path sound.
///
/// In production Rust, always prefer [`std::sync::OnceLock`] (shown below),
/// which implements this pattern with zero `unsafe` in your crate and handles
/// poisoning and futex parking cleanly.
pub struct DoubleChecked<T> {
    initialized: AtomicBool,
    init_lock: Mutex<()>,
    value: UnsafeCell<MaybeUninit<T>>,
}

// SAFETY: `value` is written once while holding `init_lock` before `initialized`
// is stored `true` with `Release`. All subsequent readers synchronize via
// `initialized.load(Acquire)` and only obtain immutable `&T` references.
unsafe impl<T: Send + Sync> Sync for DoubleChecked<T> {}

impl<T> Default for DoubleChecked<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> DoubleChecked<T> {
    pub const fn new() -> Self {
        Self {
            initialized: AtomicBool::new(false),
            init_lock: Mutex::new(()),
            value: UnsafeCell::new(MaybeUninit::uninit()),
        }
    }

    /// Returns a reference to the value, initializing it at most once via `init`.
    pub fn get_or_init(&self, init: impl FnOnce() -> T) -> &T {
        // 1. Fast path: lock-free `Acquire` load.
        if self.initialized.load(Ordering::Acquire) {
            // SAFETY: `Acquire` synchronized with the `Release` store after
            // writing `self.value`, so `self.value` is initialized and immutable.
            return unsafe { (*self.value.get()).assume_init_ref() };
        }

        // 2. Slow path: serialize concurrent first-time callers.
        let _guard = self.init_lock.lock().expect("init lock poisoned");

        // 3. Second check under the lock: another thread may have initialized
        // while we waited for `init_lock`.
        if !self.initialized.load(Ordering::Relaxed) {
            let val = init();
            // SAFETY: We hold `init_lock` exclusively and `initialized` is `false`.
            unsafe {
                (*self.value.get()).write(val);
            }
            // Release publishes the initialized payload to all future fast-path `Acquire` loads.
            self.initialized.store(true, Ordering::Release);
        }

        // SAFETY: Either we just initialized `self.value` above, or an earlier holder
        // of `init_lock` initialized it before unlocking (which happens-before our lock).
        unsafe { (*self.value.get()).assume_init_ref() }
    }
}

impl<T> Drop for DoubleChecked<T> {
    fn drop(&mut self) {
        if *self.initialized.get_mut() {
            // SAFETY: `&mut self` guarantees exclusive access and `initialized == true`.
            unsafe {
                (*self.value.get()).assume_init_drop();
            }
        }
    }
}

/// Idiomatic zero-`unsafe` standard-library equivalent using [`OnceLock`].
pub fn standard_once_lock_example<'a>(cell: &'a OnceLock<String>, seed: &str) -> &'a str {
    cell.get_or_init(|| format!("config:{seed}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::thread;

    #[test]
    fn double_checked_runs_initializer_exactly_once_across_eight_threads() {
        let cell = DoubleChecked::new();
        let init_calls = AtomicUsize::new(0);

        thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    let v = cell.get_or_init(|| {
                        init_calls.fetch_add(1, Ordering::Relaxed);
                        String::from("compiled-regex-table")
                    });
                    assert_eq!(v, "compiled-regex-table");
                });
            }
        });

        assert_eq!(init_calls.into_inner(), 1);
    }

    #[test]
    fn once_lock_matches_behavior_without_unsafe() {
        let cell = OnceLock::new();
        let init_calls = AtomicUsize::new(0);

        thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    let v = cell.get_or_init(|| {
                        init_calls.fetch_add(1, Ordering::Relaxed);
                        String::from("config:prod")
                    });
                    assert_eq!(v, "config:prod");
                });
            }
        });

        assert_eq!(init_calls.into_inner(), 1);
        assert_eq!(standard_once_lock_example(&cell, "ignored"), "config:prod");
    }
}
