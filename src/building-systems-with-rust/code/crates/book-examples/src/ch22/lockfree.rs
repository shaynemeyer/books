//! Section 22.3: Building lock-free data structures — a bounded wait-free SPSC
//! ring buffer (`Acquire`/`Release` indices) and a lock-free Treiber stack
//! (`AtomicPtr` + `compare_exchange_weak`).

#![warn(clippy::undocumented_unsafe_blocks)]

use crate::ch22::types::CachePadded;
use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::ptr;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

/// Fixed-capacity bounded single-producer, single-consumer (SPSC) lock-free ring
/// buffer storing up to `N - 1` items (1 sentinel slot distinguishes full vs empty).
///
/// `head` (consumer-owned) and `tail` (producer-owned) live on separate 128-byte
/// cache lines so pushing and popping never cause false sharing.
pub struct SpscRing<T, const N: usize> {
    head: CachePadded<AtomicUsize>,
    tail: CachePadded<AtomicUsize>,
    buf: [UnsafeCell<MaybeUninit<T>>; N],
}

// SAFETY: `SpscRing<T, N>` transfers `T` values between one producer and one
// consumer using `Acquire`/`Release` synchronization on `head` and `tail`.
unsafe impl<T: Send, const N: usize> Sync for SpscRing<T, N> {}

/// Exclusive producer half borrowing an [`SpscRing`]. `!Clone` enforces single producer.
pub struct Producer<'a, T, const N: usize> {
    ring: &'a SpscRing<T, N>,
}

/// Exclusive consumer half borrowing an [`SpscRing`]. `!Clone` enforces single consumer.
pub struct Consumer<'a, T, const N: usize> {
    ring: &'a SpscRing<T, N>,
}

impl<T, const N: usize> Default for SpscRing<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const N: usize> SpscRing<T, N> {
    /// Creates an empty ring buffer. `N` must be at least 2 (capacity is `N - 1`).
    pub fn new() -> Self {
        const { assert!(N >= 2, "SpscRing requires N >= 2") };
        Self {
            head: CachePadded(AtomicUsize::new(0)),
            tail: CachePadded(AtomicUsize::new(0)),
            buf: std::array::from_fn(|_| UnsafeCell::new(MaybeUninit::uninit())),
        }
    }

    /// Splits exclusive mutable access into one [`Producer`] and one [`Consumer`].
    ///
    /// Requiring `&mut self` guarantees at compile time that only one producer
    /// and one consumer exist simultaneously!
    pub fn split(&mut self) -> (Producer<'_, T, N>, Consumer<'_, T, N>) {
        (Producer { ring: self }, Consumer { ring: self })
    }

    pub const fn capacity(&self) -> usize {
        N - 1
    }
}

impl<T, const N: usize> Producer<'_, T, N> {
    /// Attempts to enqueue `value` without blocking. Returns `Err(value)` if full.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        // Producer is the sole writer of `tail`, so a `Relaxed` load sees our exact value.
        let tail = self.ring.tail.0.load(Ordering::Relaxed);
        let next_tail = (tail + 1) % N;
        // Acquire `head` so we synchronize with the consumer's `Release` after reading this slot.
        if next_tail == self.ring.head.0.load(Ordering::Acquire) {
            return Err(value);
        }
        // SAFETY: `tail != head` (with `next_tail != head`), so slot `tail` is
        // uninitialized and owned exclusively by the single producer until `tail` advances.
        unsafe {
            (*self.ring.buf[tail].get()).write(value);
        }
        // Release publishes the initialized slot to the consumer.
        self.ring.tail.0.store(next_tail, Ordering::Release);
        Ok(())
    }
}

impl<T, const N: usize> Consumer<'_, T, N> {
    /// Attempts to dequeue the next item without blocking. Returns `None` if empty.
    pub fn pop(&mut self) -> Option<T> {
        // Consumer is the sole writer of `head`, so `Relaxed` suffices.
        let head = self.ring.head.0.load(Ordering::Relaxed);
        // Acquire `tail` so we synchronize with the producer's `Release` after writing this slot.
        if head == self.ring.tail.0.load(Ordering::Acquire) {
            return None;
        }
        // SAFETY: `head != tail` and the `Acquire` load of `tail` happened-after
        // the producer's write + `Release` store, so slot `head` is initialized.
        let value = unsafe { (*self.ring.buf[head].get()).assume_init_read() };
        let next_head = (head + 1) % N;
        // Release notifies the producer that slot `head` is free for reuse.
        self.ring.head.0.store(next_head, Ordering::Release);
        Some(value)
    }
}

impl<T, const N: usize> Drop for SpscRing<T, N> {
    fn drop(&mut self) {
        // Exclusive `&mut self` guarantees no producer/consumer threads are active.
        let mut head = *self.head.0.get_mut();
        let tail = *self.tail.0.get_mut();
        while head != tail {
            // SAFETY: Every slot in `head..tail (mod N)` was initialized and never popped.
            unsafe {
                (*self.buf[head].get()).assume_init_drop();
            }
            head = (head + 1) % N;
        }
    }
}

struct Node<T> {
    value: T,
    next: *mut Node<T>,
}

/// Lock-free multi-producer Treiber stack built on `AtomicPtr` + CAS.
///
/// Concurrent `push` calls are completely safe and lock-free. Notice why `pop`
/// takes `&mut self` (quiescent drain) here: exposing `&self` concurrent `pop`
/// that frees popped nodes immediately would suffer from use-after-free and the
/// ABA problem — which Section 22.5 analyzes in full!
pub struct TreiberStack<T> {
    head: AtomicPtr<Node<T>>,
}

impl<T> Default for TreiberStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> TreiberStack<T> {
    pub const fn new() -> Self {
        Self {
            head: AtomicPtr::new(ptr::null_mut()),
        }
    }

    /// Pushes `value` concurrently from any thread using a lock-free CAS loop.
    pub fn push(&self, value: T) {
        let node = Box::into_raw(Box::new(Node {
            value,
            next: ptr::null_mut(),
        }));

        let mut head = self.head.load(Ordering::Relaxed);
        loop {
            // SAFETY: `node` is freshly allocated and exclusively owned by this thread
            // until the `compare_exchange_weak` succeeds.
            unsafe {
                (*node).next = head;
            }
            match self
                .head
                .compare_exchange_weak(head, node, Ordering::Release, Ordering::Relaxed)
            {
                Ok(_) => break,
                Err(actual) => head = actual,
            }
        }
    }

    /// Pops the top item once concurrent pushers have finished (`&mut self` guarantees
    /// quiescence, avoiding concurrent-free UAF and ABA).
    pub fn pop_quiescent(&mut self) -> Option<T> {
        let head = *self.head.get_mut();
        if head.is_null() {
            return None;
        }
        // SAFETY: `&mut self` guarantees no concurrent thread can observe or free `head`,
        // and `head` was allocated by `Box::into_raw` in `push`.
        let boxed = unsafe { Box::from_raw(head) };
        *self.head.get_mut() = boxed.next;
        Some(boxed.value)
    }
}

impl<T> Drop for TreiberStack<T> {
    fn drop(&mut self) {
        while self.pop_quiescent().is_some() {}
    }
}

/// Trying to clone a `Producer` to violate single-producer safety fails to compile:
///
/// ```compile_fail,E0599
/// use book_examples::ch22::lockfree::SpscRing;
///
/// let mut ring = SpscRing::<u32, 8>::new();
/// let (prod, _cons) = ring.split();
/// let _second = prod.clone();
/// ```
pub fn spsc_single_producer_doc() {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hint;
    use std::sync::Arc;
    use std::sync::atomic::AtomicUsize;
    use std::thread;

    #[test]
    fn spsc_ring_transfers_100k_items_in_strict_fifo_order() {
        let mut ring = SpscRing::<u64, 64>::new();
        assert_eq!(ring.capacity(), 63);
        let (mut prod, mut cons) = ring.split();

        const COUNT: u64 = 100_000;
        thread::scope(|s| {
            s.spawn(move || {
                for i in 0..COUNT {
                    while prod.push(i).is_err() {
                        hint::spin_loop();
                    }
                }
            });

            for expected in 0..COUNT {
                let got = loop {
                    if let Some(v) = cons.pop() {
                        break v;
                    }
                    hint::spin_loop();
                };
                assert_eq!(got, expected);
            }
        });
    }

    #[test]
    fn spsc_ring_drop_frees_unconsumed_elements() {
        struct CountDrop(Arc<AtomicUsize>);
        impl Drop for CountDrop {
            fn drop(&mut self) {
                self.0.fetch_add(1, Ordering::Relaxed);
            }
        }

        let drops = Arc::new(AtomicUsize::new(0));
        {
            let mut ring = SpscRing::<CountDrop, 8>::new();
            let (mut prod, mut cons) = ring.split();
            for _ in 0..5 {
                prod.push(CountDrop(Arc::clone(&drops))).ok().unwrap();
            }
            // Pop 2, leave 3 inside when `ring` drops.
            drop(cons.pop());
            drop(cons.pop());
            assert_eq!(drops.load(Ordering::Relaxed), 2);
        }
        assert_eq!(drops.load(Ordering::Relaxed), 5);
    }

    #[test]
    fn treiber_stack_collects_concurrent_pushes_losslessly() {
        let mut stack = TreiberStack::new();
        thread::scope(|s| {
            for t in 0..4_u64 {
                let stack_ref = &stack;
                s.spawn(move || {
                    for i in 0..1_000_u64 {
                        stack_ref.push(t * 1_000 + i);
                    }
                });
            }
        });

        let mut drained = Vec::new();
        while let Some(v) = stack.pop_quiescent() {
            drained.push(v);
        }
        drained.sort_unstable();
        let expected: Vec<u64> = (0..4_000).collect();
        assert_eq!(drained, expected);
    }
}
