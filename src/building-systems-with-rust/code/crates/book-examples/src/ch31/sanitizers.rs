//! Section 31.5: Sanitizers (ASan, TSan, MSan).
//!
//! Includes clean concurrent and FFI stress tests suitable for running under
//! `-Zsanitizer=address` and `-Zsanitizer=thread`, plus an `#[ignore]`
//! intentional data-race reproducer for capturing live TSan reports.

use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

/// Synchronized parallel counter incrementer (clean under ThreadSanitizer).
pub fn parallel_atomic_sum(threads: usize, iters_per_thread: u64) -> u64 {
    let total = AtomicU64::new(0);
    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let mut local = 0u64;
                for i in 1..=iters_per_thread {
                    local += i;
                }
                total.fetch_add(local, Ordering::Relaxed);
            });
        }
    });
    total.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::UnsafeCell;

    #[test]
    fn synchronized_parallel_sum_is_tsan_clean() {
        let got = parallel_atomic_sum(4, 1_000);
        assert_eq!(got, 4 * (1_000 * 1_001 / 2));
    }

    #[test]
    fn project_e_ffi_round_trip_is_asan_clean() {
        let payload = b"sanitizer audit across Rust and C libzstd\n".repeat(256);
        let compressed = archive::compress_bytes(&payload, 3).unwrap();
        let restored = archive::decompress_bytes(&compressed).unwrap();
        assert_eq!(restored, payload);
    }

    struct UnsyncedCounter(UnsafeCell<u64>);
    // SAFETY: Intentionally unsound! Used only in the ignored TSan demo below.
    unsafe impl Sync for UnsyncedCounter {}
    impl UnsyncedCounter {
        fn ptr(&self) -> *mut u64 {
            self.0.get()
        }
    }

    /// Intentional unsynchronized data race to demonstrate ThreadSanitizer.
    /// Run explicitly with:
    /// `RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test -Zbuild-std --target aarch64-apple-darwin -p book-examples ch31::sanitizers::tests::intentional_data_race_for_tsan -- --ignored`
    #[test]
    #[ignore = "intentional data race demo: run explicitly under TSan"]
    fn intentional_data_race_for_tsan() {
        let shared = UnsyncedCounter(UnsafeCell::new(0));
        thread::scope(|scope| {
            for _ in 0..2 {
                let s = &shared;
                scope.spawn(move || {
                    for _ in 0..10_000 {
                        // UB: unsynchronized concurrent read-modify-write!
                        unsafe {
                            *s.ptr() += 1;
                        }
                    }
                });
            }
        });
        let _ = unsafe { *shared.ptr() };
    }
}
