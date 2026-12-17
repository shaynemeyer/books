//! Section 27.3: Custom `no_std`-compatible `GlobalAlloc` bump allocator
//! backed by a fixed static byte arena.

use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::mem::MaybeUninit;
use core::ptr;
use core::sync::atomic::{AtomicUsize, Ordering};

/// Rounds `addr` up to the next multiple of `align` (which must be a power of
/// two), returning `None` on overflow.
pub const fn align_up(addr: usize, align: usize) -> Option<usize> {
    let mask = align - 1;
    match addr.checked_add(mask) {
        Some(sum) => Some(sum & !mask),
        None => None,
    }
}

/// A lock-free bump allocator backed by a fixed `N`-byte static buffer.
///
/// - `alloc` is O(1) and lock-free using a CAS loop on `next`.
/// - `dealloc` is a no-op; memory is reclaimed all at once via [`Self::reset`]
///   when no live allocations remain.
/// - Implements [`GlobalAlloc`] using only `core` primitives so it can back
///   `extern crate alloc` in `#![no_std]` firmware.
#[repr(C, align(16))]
pub struct BumpArena<const N: usize> {
    storage: UnsafeCell<[MaybeUninit<u8>; N]>,
    next: AtomicUsize,
}

// SAFETY: `alloc` reserves disjoint byte ranges via an atomic CAS loop on
// `next`, so concurrent callers never receive overlapping slices of `storage`.
unsafe impl<const N: usize> Sync for BumpArena<N> {}

impl<const N: usize> BumpArena<N> {
    /// Creates an empty bump arena usable in a `static` `#[global_allocator]`.
    pub const fn new() -> Self {
        Self {
            storage: UnsafeCell::new([const { MaybeUninit::uninit() }; N]),
            next: AtomicUsize::new(0),
        }
    }

    /// Returns the total byte capacity of the arena.
    pub const fn capacity(&self) -> usize {
        N
    }

    /// Returns the number of bytes reserved so far (including alignment padding).
    pub fn used(&self) -> usize {
        self.next.load(Ordering::Acquire)
    }

    /// Returns how many bytes remain before the arena is exhausted.
    pub fn remaining(&self) -> usize {
        N.saturating_sub(self.used())
    }

    /// Resets the bump cursor to zero so the entire arena can be reused.
    ///
    /// # Safety
    ///
    /// No pointers, references, or heap values (`Box`, `Vec`, `String`, etc.)
    /// previously allocated from this arena may still be live or accessed after
    /// calling `reset`.
    pub unsafe fn reset(&self) {
        self.next.store(0, Ordering::Release);
    }
}

impl<const N: usize> Default for BumpArena<N> {
    fn default() -> Self {
        Self::new()
    }
}

// SAFETY: Every non-null pointer returned by `alloc` points to an aligned,
// disjoint, non-overlapping slice of `layout.size()` bytes inside `self.storage`
// valid until `reset` is called. Out-of-memory returns `ptr::null_mut()`.
unsafe impl<const N: usize> GlobalAlloc for BumpArena<N> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let base_ptr = self.storage.get().cast::<u8>();
        let base_addr = base_ptr.addr();

        let mut current = self.next.load(Ordering::Relaxed);
        loop {
            let Some(raw_addr) = base_addr.checked_add(current) else {
                return ptr::null_mut();
            };
            let Some(aligned_addr) = align_up(raw_addr, layout.align()) else {
                return ptr::null_mut();
            };
            let start_offset = aligned_addr - base_addr;
            let Some(end_offset) = start_offset.checked_add(layout.size()) else {
                return ptr::null_mut();
            };
            if end_offset > N {
                return ptr::null_mut();
            }

            match self.next.compare_exchange_weak(
                current,
                end_offset,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => {
                    // SAFETY: `start_offset <= end_offset <= N` stays inside
                    // `self.storage`, preserving provenance from `base_ptr`.
                    return unsafe { base_ptr.add(start_offset) };
                }
                Err(observed) => current = observed,
            }
        }
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // Bump allocators reclaim memory in bulk via `reset()`.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn bump_arena_honors_alignment_oom_and_reset() {
        let arena = BumpArena::<64>::new();
        assert_eq!(arena.capacity(), 64);
        assert_eq!(arena.used(), 0);

        let l1 = Layout::from_size_align(1, 1).unwrap();
        let l16 = Layout::from_size_align(16, 16).unwrap();
        let l64 = Layout::from_size_align(64, 8).unwrap();

        // SAFETY: `arena` outlives the returned pointers and we never alias them.
        unsafe {
            let p1 = arena.alloc(l1);
            assert!(!p1.is_null());
            p1.write(0xAA);

            let p2 = arena.alloc(l16);
            assert!(!p2.is_null());
            assert_eq!(p2.addr() % 16, 0);
            assert!(arena.used() >= 32);

            // Requesting 64 bytes when fewer than 64 remain returns null (OOM).
            assert!(arena.alloc(l64).is_null());

            // No pointers from `arena` are used past this point.
            arena.reset();
            assert_eq!(arena.used(), 0);
            assert_eq!(arena.remaining(), 64);

            // After reset, the full 64-byte request succeeds.
            let p3 = arena.alloc(l64);
            assert!(!p3.is_null());
            assert_eq!(arena.remaining(), 0);
        }
    }

    #[test]
    fn bump_arena_is_lock_free_and_disjoint_across_threads() {
        let arena = Arc::new(BumpArena::<4096>::new());
        let layout = Layout::from_size_align(16, 8).unwrap();

        let mut handles = Vec::new();
        for tid in 0..4_u8 {
            let arena = Arc::clone(&arena);
            handles.push(thread::spawn(move || {
                let mut addrs = Vec::new();
                for _ in 0..32 {
                    // SAFETY: `arena` lives until all threads join; each slot is disjoint.
                    let ptr = unsafe { arena.alloc(layout) };
                    assert!(!ptr.is_null());
                    assert_eq!(ptr.addr() % 8, 0);
                    unsafe {
                        ptr::write_bytes(ptr, tid, 16);
                    }
                    addrs.push(ptr.addr());
                }
                addrs
            }));
        }

        let mut all_addrs = Vec::new();
        for h in handles {
            all_addrs.extend(h.join().unwrap());
        }
        all_addrs.sort_unstable();
        for pair in all_addrs.windows(2) {
            assert!(
                pair[1] - pair[0] >= 16,
                "overlapping bump allocations detected: {pair:?}"
            );
        }
        assert_eq!(all_addrs.len(), 128);
    }
}
