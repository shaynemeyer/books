//! Section 22.2: Memory ordering explained (`Relaxed`, `Release`, `Acquire`,
//! `AcqRel`, `SeqCst`, `fence`, and `compiler_fence`).

#![warn(clippy::undocumented_unsafe_blocks)]

use std::cell::UnsafeCell;
use std::hint;
use std::mem::MaybeUninit;
use std::sync::Barrier;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering, compiler_fence, fence};
use std::thread;

/// One-shot handoff slot demonstrating a textbook `Release` -> `Acquire`
/// happens-before edge publishing non-atomic data across threads.
pub struct ReleaseAcquireSlot<T> {
    data: UnsafeCell<MaybeUninit<T>>,
    ready: AtomicBool,
}

// SAFETY: `ReleaseAcquireSlot<T>` transfers ownership of a single `T` from one
// producer to one consumer synchronized by `ready` (`Release` store -> `Acquire` load).
unsafe impl<T: Send> Sync for ReleaseAcquireSlot<T> {}

impl<T> Default for ReleaseAcquireSlot<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> ReleaseAcquireSlot<T> {
    pub const fn new() -> Self {
        Self {
            data: UnsafeCell::new(MaybeUninit::uninit()),
            ready: AtomicBool::new(false),
        }
    }

    /// Writes `value` into the non-atomic payload and publishes it with `Release`.
    ///
    /// # Safety
    /// Must be called at most once before any consumer calls `take_blocking`.
    pub unsafe fn publish(&self, value: T) {
        // SAFETY: Caller guarantees exclusive access prior to `ready = true`.
        unsafe {
            (*self.data.get()).write(value);
        }
        // Release: forbids the compiler and CPU from moving the payload write
        // after this store.
        self.ready.store(true, Ordering::Release);
    }

    /// Waits for `ready` with `Acquire`, establishing happens-before with `publish`,
    /// then reads the non-atomic payload safely.
    ///
    /// # Safety
    /// Must be called at most once; takes ownership of the published `T`.
    pub unsafe fn take_blocking(&self) -> T {
        while !self.ready.load(Ordering::Acquire) {
            hint::spin_loop();
        }
        // SAFETY: The `Acquire` load synchronized with `publish`'s `Release`
        // store, so the write to `self.data` happens-before this read.
        unsafe { (*self.data.get()).assume_init_read() }
    }
}

/// Demonstrates `fence(Release)` + `fence(Acquire)` paired with `Relaxed` atomics:
/// identical happens-before guarantee to a direct `Release`/`Acquire` atomic pair.
pub fn publish_with_fences(payload: u64) -> u64 {
    let slot = UnsafeCell::new(0_u64);
    let ready = AtomicBool::new(false);

    struct SyncCell<'a>(&'a UnsafeCell<u64>);
    impl SyncCell<'_> {
        fn ptr(&self) -> *mut u64 {
            self.0.get()
        }
    }
    // SAFETY: Producer writes before `fence(Release) + store(Relaxed)` and
    // consumer reads only after `load(Relaxed) + fence(Acquire)`.
    unsafe impl Sync for SyncCell<'_> {}

    let shared = SyncCell(&slot);

    thread::scope(|s| {
        s.spawn(|| {
            // SAFETY: Sole writer before `ready` becomes `true`.
            unsafe { *shared.ptr() = payload };
            fence(Ordering::Release);
            ready.store(true, Ordering::Relaxed);
        });

        while !ready.load(Ordering::Relaxed) {
            hint::spin_loop();
        }
        fence(Ordering::Acquire);
        // SAFETY: `fence(Acquire)` synchronized with producer's `fence(Release)`.
        unsafe { *shared.ptr() }
    })
}

/// Classic Dekker store-load pattern requiring `SeqCst`: under `SeqCst`, at
/// least one thread MUST observe the other's store (`r1 || r2` is always true).
/// Under plain `Release`/`Acquire`, both threads can legally observe `false`!
pub fn dekker_seq_cst_round() -> (bool, bool) {
    let x = AtomicBool::new(false);
    let y = AtomicBool::new(false);
    let start = Barrier::new(2);

    thread::scope(|s| {
        let t1 = s.spawn(|| {
            start.wait();
            x.store(true, Ordering::SeqCst);
            y.load(Ordering::SeqCst)
        });
        let t2 = s.spawn(|| {
            start.wait();
            y.store(true, Ordering::SeqCst);
            x.load(Ordering::SeqCst)
        });
        (t1.join().unwrap(), t2.join().unwrap())
    })
}

/// Demonstrates `AcqRel` on a shared work-completion countdown: every worker's
/// prior writes happen-before the final worker that observes `prev == 1` (last
/// one out turns off the lights — the exact synchronization pattern inside `Arc::drop`).
pub fn last_worker_aggregates(values: &[u64; 4]) -> u64 {
    let slots = [
        UnsafeCell::new(0_u64),
        UnsafeCell::new(0_u64),
        UnsafeCell::new(0_u64),
        UnsafeCell::new(0_u64),
    ];
    let remaining = AtomicUsize::new(4);
    let final_sum = AtomicUsize::new(0);

    struct SyncSlots<'a>(&'a [UnsafeCell<u64>; 4]);
    impl SyncSlots<'_> {
        fn slot_ptr(&self, idx: usize) -> *mut u64 {
            self.0[idx].get()
        }
    }
    // SAFETY: Each thread `i` writes exclusively to `slots[i]` before
    // `fetch_sub(1, AcqRel)`. Only the single thread observing `prev == 1`
    // reads all four slots after synchronizing with every preceding `Release`.
    unsafe impl Sync for SyncSlots<'_> {}

    let shared = &SyncSlots(&slots);
    let remaining_ref = &remaining;
    let final_sum_ref = &final_sum;

    thread::scope(|s| {
        for (i, &val) in values.iter().enumerate() {
            s.spawn(move || {
                // SAFETY: Disjoint index `i` owned by this worker.
                unsafe { *shared.slot_ptr(i) = val * 10 };
                // Release our write AND Acquire every earlier worker's write if we are last.
                if remaining_ref.fetch_sub(1, Ordering::AcqRel) == 1 {
                    let mut sum = 0_u64;
                    for idx in 0..4 {
                        // SAFETY: `AcqRel` established happens-before with all 4 writes.
                        sum += unsafe { *shared.slot_ptr(idx) };
                    }
                    final_sum_ref.store(sum as usize, Ordering::Release);
                }
            });
        }
    });

    // `compiler_fence` emits zero CPU instructions; shown here to verify API compilation
    // (real use is same-thread signal/interrupt handlers, never cross-thread sync).
    compiler_fence(Ordering::SeqCst);

    final_sum.load(Ordering::Acquire) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_acquire_slot_publishes_owned_string() {
        let slot = ReleaseAcquireSlot::new();
        let received = thread::scope(|s| {
            s.spawn(|| {
                // SAFETY: Called once before consumer takes.
                unsafe { slot.publish(String::from("happens-before")) };
            });
            // SAFETY: Called once, synchronized by `Acquire`.
            unsafe { slot.take_blocking() }
        });
        assert_eq!(received, "happens-before");
    }

    #[test]
    fn fences_synchronize_relaxed_atomics() {
        assert_eq!(publish_with_fences(0xCAFE_BABE), 0xCAFE_BABE);
    }

    #[test]
    fn dekker_seq_cst_never_observes_both_false() {
        for _ in 0..500 {
            let (saw_y, saw_x) = dekker_seq_cst_round();
            assert!(
                saw_y || saw_x,
                "SeqCst forbids both threads observing false"
            );
        }
    }

    #[test]
    fn acq_rel_last_worker_sees_every_write() {
        assert_eq!(last_worker_aggregates(&[1, 2, 3, 4]), 100);
    }
}
