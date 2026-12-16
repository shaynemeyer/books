//! Section 15.3: Drop guards and scoped resources.
//!
//! Moving a field directly out of a struct that implements `Drop` fails with
//! E0509 (resolving the question deferred from Chapter 11.6):
//!
//! ```compile_fail,E0509
//! struct Guarded(String);
//! impl Drop for Guarded {
//!     fn drop(&mut self) {}
//! }
//! impl Guarded {
//!     fn into_inner(self) -> String {
//!         self.0
//!     }
//! }
//! ```

#![warn(clippy::undocumented_unsafe_blocks)]

use std::mem::{self, ManuallyDrop};
use std::ops::{Deref, DerefMut};

/// A 100% safe scope guard backed by `Option<(T, F)>`.
///
/// Runs `on_drop(value)` when dropped unless `into_inner` disarms it first.
pub struct SafeScopeGuard<T, F: FnOnce(T)> {
    inner: Option<(T, F)>,
}

impl<T, F: FnOnce(T)> SafeScopeGuard<T, F> {
    pub fn new(value: T, on_drop: F) -> Self {
        Self {
            inner: Some((value, on_drop)),
        }
    }

    /// Disarms the guard and returns the wrapped value without running `on_drop`.
    pub fn into_inner(mut self) -> T {
        let (value, _on_drop) = self.inner.take().expect("guard is active until consumed");
        value
    }
}

impl<T, F: FnOnce(T)> Deref for SafeScopeGuard<T, F> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.inner.as_ref().expect("guard is active").0
    }
}

impl<T, F: FnOnce(T)> DerefMut for SafeScopeGuard<T, F> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.inner.as_mut().expect("guard is active").0
    }
}

impl<T, F: FnOnce(T)> Drop for SafeScopeGuard<T, F> {
    fn drop(&mut self) {
        if let Some((value, on_drop)) = self.inner.take() {
            on_drop(value);
        }
    }
}

/// Zero-overhead `ScopeGuard` backed by `ManuallyDrop`, avoiding `Option`'s
/// discriminant tag while still solving E0509 in `into_inner`.
pub struct ScopeGuard<T, F: FnOnce(T)> {
    value: ManuallyDrop<T>,
    on_drop: ManuallyDrop<F>,
}

impl<T, F: FnOnce(T)> ScopeGuard<T, F> {
    pub fn new(value: T, on_drop: F) -> Self {
        Self {
            value: ManuallyDrop::new(value),
            on_drop: ManuallyDrop::new(on_drop),
        }
    }

    /// Disarms the guard, drops the cleanup closure cleanly, and returns `T`.
    pub fn into_inner(mut self) -> T {
        // SAFETY: `self` is consumed by value and forgotten right after, so
        // `Drop::drop` will never run on these taken/dropped fields.
        let value = unsafe {
            let v = ManuallyDrop::take(&mut self.value);
            ManuallyDrop::drop(&mut self.on_drop);
            v
        };
        mem::forget(self);
        value
    }
}

impl<T, F: FnOnce(T)> Deref for ScopeGuard<T, F> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T, F: FnOnce(T)> DerefMut for ScopeGuard<T, F> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

impl<T, F: FnOnce(T)> Drop for ScopeGuard<T, F> {
    fn drop(&mut self) {
        // SAFETY: `Drop::drop` runs at most once, and `into_inner` forgets
        // `self`, so both `value` and `on_drop` are still initialized here.
        let (value, on_drop) = unsafe {
            (
                ManuallyDrop::take(&mut self.value),
                ManuallyDrop::take(&mut self.on_drop),
            )
        };
        on_drop(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn safe_scope_guard_runs_on_drop_and_skips_on_into_inner() {
        let rolled_back = Cell::new(false);
        {
            let mut guard = SafeScopeGuard::new(vec![1_u32, 2], |v| {
                assert_eq!(v, vec![1, 2, 3]);
                rolled_back.set(true);
            });
            guard.push(3);
        }
        assert!(rolled_back.get());

        let rolled_back = Cell::new(false);
        let mut guard = SafeScopeGuard::new(vec![10_u32], |_| rolled_back.set(true));
        guard.push(20);
        let committed = guard.into_inner();
        assert_eq!(committed, vec![10, 20]);
        assert!(!rolled_back.get());
    }

    #[test]
    fn manually_drop_scope_guard_runs_or_defuses_without_leaking_closure() {
        let closure_dropped = Cell::new(false);
        struct DropFlag<'a>(&'a Cell<bool>);
        impl Drop for DropFlag<'_> {
            fn drop(&mut self) {
                self.0.set(true);
            }
        }

        let flag = DropFlag(&closure_dropped);
        let ran = Cell::new(false);
        let ran_ref = &ran;
        let guard = ScopeGuard::new(String::from("ok"), move |_s| {
            let _keep = &flag;
            ran_ref.set(true);
        });
        let value = guard.into_inner();
        assert_eq!(value, "ok");
        assert!(!ran.get());
        assert!(closure_dropped.get());
    }
}
