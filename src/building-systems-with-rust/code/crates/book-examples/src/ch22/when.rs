//! Section 22.6: When lock-free is worth it — sharded cache-padded atomic
//! counters vs contended atomics vs mutexes, and a minimal educational spinlock.

#![warn(clippy::undocumented_unsafe_blocks)]

use crate::ch22::types::CachePadded;
use std::cell::UnsafeCell;
use std::hint;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// A minimal educational test-and-test-and-set (TTAS) spinlock showing why
/// atomics alone are not a general replacement for `std::sync::Mutex`: under
/// OS preemption or oversubscription, spinning burns 100% CPU instead of parking.
pub struct SpinLock<T> {
    locked: AtomicBool,
    value: UnsafeCell<T>,
}

// SAFETY: `SpinLock<T>` enforces mutual exclusion using `Acquire`/`Release`
// on `locked`, mirroring `std::sync::Mutex<T>`.
unsafe impl<T: Send> Sync for SpinLock<T> {}

pub struct SpinGuard<'a, T> {
    lock: &'a SpinLock<T>,
}

impl<T> SpinLock<T> {
    pub const fn new(value: T) -> Self {
        Self {
            locked: AtomicBool::new(false),
            value: UnsafeCell::new(value),
        }
    }

    pub fn lock(&self) -> SpinGuard<'_, T> {
        loop {
            // Test-and-test-and-set: spin on cheap shared reads until lock looks free,
            // avoiding cache-line write invalidations on every spin iteration.
            while self.locked.load(Ordering::Relaxed) {
                hint::spin_loop();
            }
            if self
                .locked
                .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
                .is_ok()
            {
                return SpinGuard { lock: self };
            }
        }
    }
}

impl<T> Deref for SpinGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: Holding `SpinGuard` guarantees exclusive access.
        unsafe { &*self.lock.value.get() }
    }
}

impl<T> DerefMut for SpinGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: Holding `&mut SpinGuard` guarantees exclusive mutable access.
        unsafe { &mut *self.lock.value.get() }
    }
}

impl<T> Drop for SpinGuard<'_, T> {
    fn drop(&mut self) {
        self.lock.locked.store(false, Ordering::Release);
    }
}

/// Cache-line-sharded counter: each worker updates its own 128-byte-isolated
/// `AtomicU64` with zero cross-core cache-line bouncing; readers sum shards on demand.
pub struct ShardedCounter<const SHARDS: usize> {
    shards: [CachePadded<AtomicU64>; SHARDS],
}

impl<const SHARDS: usize> Default for ShardedCounter<SHARDS> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const SHARDS: usize> ShardedCounter<SHARDS> {
    pub fn new() -> Self {
        Self {
            shards: std::array::from_fn(|_| CachePadded(AtomicU64::new(0))),
        }
    }

    pub fn add(&self, shard: usize, n: u64) {
        self.shards[shard % SHARDS]
            .0
            .fetch_add(n, Ordering::Relaxed);
    }

    pub fn total(&self) -> u64 {
        self.shards
            .iter()
            .map(|s| s.0.load(Ordering::Relaxed))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn spinlock_protects_shared_vec() {
        let shared = SpinLock::new(Vec::new());
        let shared_ref = &shared;
        thread::scope(|s| {
            for t in 0..4_u32 {
                s.spawn(move || {
                    for i in 0..50_u32 {
                        shared_ref.lock().push(t * 100 + i);
                    }
                });
            }
        });
        assert_eq!(shared.lock().len(), 200);
    }

    #[test]
    fn sharded_counter_sums_concurrent_updates_accurately() {
        let counter = ShardedCounter::<4>::new();
        let counter_ref = &counter;
        thread::scope(|s| {
            for shard in 0..4 {
                s.spawn(move || {
                    for _ in 0..10_000 {
                        counter_ref.add(shard, 1);
                    }
                });
            }
        });
        assert_eq!(counter.total(), 40_000);
    }
}
