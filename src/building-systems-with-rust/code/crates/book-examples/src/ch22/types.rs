//! Section 22.1: Atomic types, basic operations, CAS loops, `update`/`try_update`,
//! `spin_loop`, and cache-line padding.

#![forbid(unsafe_code)]

use std::hint;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::thread;

/// Wraps a value on its own 128-byte cache-line boundary to avoid false sharing
/// on both 64-byte x86-64 (spatial prefetcher pairs) and 128-byte AArch64 cores.
#[repr(align(128))]
#[derive(Debug, Default)]
pub struct CachePadded<T>(pub T);

/// Increments a counter across `threads` scoped workers using lock-free `fetch_add`.
pub fn parallel_relaxed_sum(threads: usize, per_thread: u64) -> u64 {
    let total = AtomicU64::new(0);
    thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                for _ in 0..per_thread {
                    total.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    total.into_inner()
}

/// Atomically raises `peak` to at least `sample` using a `compare_exchange_weak` loop.
///
/// Using `compare_exchange_weak` inside a loop avoids an extra inner retry loop on
/// LL/SC architectures (such as AArch64 without LSE) where spurious failures can occur.
pub fn record_peak_cas(peak: &AtomicU64, sample: u64) -> u64 {
    let mut current = peak.load(Ordering::Relaxed);
    while sample > current {
        match peak.compare_exchange_weak(current, sample, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return sample,
            Err(observed) => current = observed,
        }
    }
    current
}

/// Decrements a remaining quota atomically without underflowing below `0`, using
/// Rust 1.95+'s `try_update` (which replaced deprecated `fetch_update` in 1.99).
///
/// Returns `Ok(previous)` when a unit was claimed, or `Err(0)` when exhausted.
pub fn try_claim_quota(remaining: &AtomicUsize) -> Result<usize, usize> {
    remaining.try_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
        cur.checked_sub(1)
    })
}

/// Demonstrates `spin_loop()` in a bounded wait on an `AtomicBool` flag.
pub fn wait_flag_with_spin(flag: &AtomicBool) -> usize {
    let mut spins = 0_usize;
    while !flag.load(Ordering::Acquire) {
        spins += 1;
        hint::spin_loop();
    }
    spins
}

/// Atomic operations must never accept a non-`Sync` type; `AtomicU64` itself is
/// `Send + Sync` so `&AtomicU64` can be shared across scoped threads safely.
///
/// Trying to mutate a plain `u64` from two scoped threads fails to compile
/// with `E0499`; `AtomicU64` uses interior mutability (`&self`) safely:
///
/// ```compile_fail,E0499
/// use std::thread;
///
/// let mut count = 0_u64;
/// thread::scope(|s| {
///     s.spawn(|| count += 1);
///     s.spawn(|| count += 1);
/// });
/// ```
///
/// Passing `Ordering::Release` to `load()` is caught at compile time by
/// Rust's deny-by-default `invalid_atomic_ordering` lint:
///
/// ```compile_fail
/// use std::sync::atomic::{AtomicBool, Ordering};
///
/// let flag = AtomicBool::new(false);
/// let _ = flag.load(Ordering::Release);
/// ```
///
/// Passing `Ordering::Acquire` to `store()` is likewise rejected at compile time:
///
/// ```compile_fail
/// use std::sync::atomic::{AtomicBool, Ordering};
///
/// let flag = AtomicBool::new(false);
/// flag.store(true, Ordering::Acquire);
/// ```
pub fn atomic_sync_note() {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, size_of};

    #[test]
    fn parallel_relaxed_sum_counts_every_increment() {
        assert_eq!(parallel_relaxed_sum(4, 25_000), 100_000);
    }

    #[test]
    fn fetch_add_wraps_around_on_overflow() {
        let counter = AtomicU64::new(u64::MAX);
        let prev = counter.fetch_add(1, Ordering::Relaxed);
        assert_eq!(prev, u64::MAX);
        assert_eq!(counter.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn record_peak_cas_and_fetch_max_agree() {
        let peak = AtomicU64::new(10);
        assert_eq!(record_peak_cas(&peak, 4), 10);
        assert_eq!(record_peak_cas(&peak, 42), 42);
        assert_eq!(record_peak_cas(&peak, 30), 42);
        assert_eq!(peak.load(Ordering::Relaxed), 42);

        // Standard library shortcut for the exact same operation:
        let prev = peak.fetch_max(99, Ordering::Relaxed);
        assert_eq!(prev, 42);
        assert_eq!(peak.load(Ordering::Relaxed), 99);
    }

    #[test]
    fn try_claim_quota_never_underflows_under_contention() {
        let quota = AtomicUsize::new(100);
        let claimed = AtomicUsize::new(0);

        thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    while try_claim_quota(&quota).is_ok() {
                        claimed.fetch_add(1, Ordering::Relaxed);
                    }
                });
            }
        });

        assert_eq!(quota.into_inner(), 0);
        assert_eq!(claimed.into_inner(), 100);
    }

    #[test]
    fn cache_padded_isolates_adjacent_atomics() {
        assert_eq!(align_of::<CachePadded<AtomicU64>>(), 128);
        assert_eq!(size_of::<CachePadded<AtomicU64>>(), 128);
        let pair = [
            CachePadded(AtomicU64::new(1)),
            CachePadded(AtomicU64::new(2)),
        ];
        let a = (&raw const pair[0]).addr();
        let b = (&raw const pair[1]).addr();
        assert!(b - a >= 128);
    }

    #[test]
    fn spin_loop_observes_release_flag() {
        let ready = AtomicBool::new(false);
        thread::scope(|s| {
            s.spawn(|| {
                thread::yield_now();
                ready.store(true, Ordering::Release);
            });
            let _spins = wait_flag_with_spin(&ready);
        });
        assert!(ready.load(Ordering::Relaxed));
    }

    #[test]
    #[should_panic(expected = "there is no such thing as a release load")]
    fn invalid_dynamic_load_ordering_panics() {
        let flag = AtomicBool::new(false);
        let order = std::hint::black_box(Ordering::Release);
        let _ = flag.load(order);
    }

    #[test]
    #[should_panic(expected = "there is no such thing as an acquire store")]
    fn invalid_dynamic_store_ordering_panics() {
        let flag = AtomicBool::new(false);
        let order = std::hint::black_box(Ordering::Acquire);
        flag.store(true, order);
    }
}
