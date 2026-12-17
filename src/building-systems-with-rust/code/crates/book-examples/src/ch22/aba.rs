//! Section 22.5: The ABA problem and versioned/tagged atomic slots.

#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// Packs a 32-bit monotonic generation `tag` and a 32-bit slot `index` into one `u64`.
pub const fn pack_tagged(tag: u32, index: u32) -> u64 {
    ((tag as u64) << 32) | (index as u64)
}

/// Unpacks `(tag, index)` from a tagged 64-bit word.
pub const fn unpack_tagged(raw: u64) -> (u32, u32) {
    ((raw >> 32) as u32, raw as u32)
}

/// A naive untagged atomic head index vulnerable to ABA: if the head changes
/// `A -> B -> A` while Thread 1 is paused, Thread 1's CAS still sees `A` and
/// succeeds with a stale `next` value!
pub struct NaiveHead(AtomicU32);

impl NaiveHead {
    pub const fn new(index: u32) -> Self {
        Self(AtomicU32::new(index))
    }

    pub fn load(&self) -> u32 {
        self.0.load(Ordering::Acquire)
    }

    pub fn cas(&self, expected: u32, new: u32) -> Result<u32, u32> {
        self.0
            .compare_exchange(expected, new, Ordering::AcqRel, Ordering::Acquire)
    }
}

/// Versioned atomic head storing `(tag: u32, index: u32)` in one `AtomicU64`.
///
/// Every mutation increments `tag` (wrapping modulo 2^32), so changing
/// `(0, A) -> (1, B) -> (2, A)` produces a distinct 64-bit word and causes a
/// paused thread's stale CAS expecting `(0, A)` to fail cleanly!
pub struct TaggedHead(AtomicU64);

impl TaggedHead {
    pub const fn new(index: u32) -> Self {
        Self(AtomicU64::new(pack_tagged(0, index)))
    }

    pub fn load(&self) -> (u32, u32) {
        unpack_tagged(self.0.load(Ordering::Acquire))
    }

    pub fn cas(&self, expected: (u32, u32), new_index: u32) -> Result<(u32, u32), (u32, u32)> {
        let old_raw = pack_tagged(expected.0, expected.1);
        let next_tag = expected.0.wrapping_add(1);
        let new_raw = pack_tagged(next_tag, new_index);
        self.0
            .compare_exchange(old_raw, new_raw, Ordering::AcqRel, Ordering::Acquire)
            .map(unpack_tagged)
            .map_err(unpack_tagged)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn naive_head_falls_for_aba_transition() {
        let head = NaiveHead::new(10); // Node A = 10, originally pointing to B = 20

        // Thread 1 reads head = 10 (and records stale next = 20), then is preempted.
        let t1_seen = head.load();
        assert_eq!(t1_seen, 10);

        // Thread 2 pops A (head -> 20), pops B (head -> 30), then pushes A back (head -> 10, next = 30).
        assert_eq!(head.cas(10, 20), Ok(10));
        assert_eq!(head.cas(20, 30), Ok(20));
        assert_eq!(head.cas(30, 10), Ok(30));

        // Thread 1 resumes! Value is 10 again, so naive CAS SUCCEEDS and corrupts head to freed B = 20!
        assert_eq!(head.cas(t1_seen, 20), Ok(10));
        assert_eq!(head.load(), 20); // Corrupted: points to stale/freed slot B!
    }

    #[test]
    fn tagged_head_defeats_aba_deterministically() {
        let head = TaggedHead::new(10); // (tag=0, idx=10)

        // Thread 1 reads (tag=0, idx=10) and is preempted.
        let t1_seen = head.load();
        assert_eq!(t1_seen, (0, 10));

        // Thread 2 performs A -> B -> C -> A: tag advances 0 -> 1 -> 2 -> 3.
        assert_eq!(head.cas((0, 10), 20), Ok((0, 10)));
        assert_eq!(head.cas((1, 20), 30), Ok((1, 20)));
        assert_eq!(head.cas((2, 30), 10), Ok((2, 30)));
        assert_eq!(head.load(), (3, 10));

        // Thread 1 resumes and tries CAS expecting (0, 10): REJECTED with actual (3, 10)!
        assert_eq!(head.cas(t1_seen, 20), Err((3, 10)));
        // Head remains intact at (3, 10).
        assert_eq!(head.load(), (3, 10));
    }
}
