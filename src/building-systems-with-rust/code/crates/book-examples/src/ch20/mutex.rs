//! Section 20.4: Mutex, Mutex Guards and Shared Mutable State.

use std::ptr;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

/// Increments a shared `Arc<Mutex<usize>>` counter from `workers` threads.
pub fn concurrent_increment(workers: usize, per_worker: usize) -> usize {
    let counter = Arc::new(Mutex::new(0_usize));
    let mut handles = Vec::with_capacity(workers);

    for _ in 0..workers {
        let shared = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..per_worker {
                let mut guard = shared.lock().expect("counter mutex poisoned");
                *guard += 1;
            }
        }));
    }

    for h in handles {
        h.join().expect("worker panicked");
    }

    let final_count = *counter.lock().expect("counter mutex poisoned");
    drop(counter);
    final_count
}

/// Acquires the lock only long enough to take a snapshot, then drops the guard
/// before doing slower work outside the critical section.
pub fn snapshot_and_format(lock: &Mutex<Vec<String>>) -> String {
    let items = {
        let guard = lock.lock().expect("list mutex poisoned");
        guard.clone()
    }; // `MutexGuard` drops and unlocks here — before formatting.

    items.join(", ")
}

/// Transfers `amount` from `from` to `to` using a total lock order by memory
/// address so concurrent opposite-direction transfers can never AB-BA deadlock.
pub fn ordered_transfer(from: &Mutex<u64>, to: &Mutex<u64>, amount: u64) -> bool {
    if ptr::eq(from, to) {
        return true;
    }

    let from_addr = ptr::from_ref(from).addr();
    let to_addr = ptr::from_ref(to).addr();

    if from_addr < to_addr {
        let mut src = from.lock().expect("from poisoned");
        let mut dst = to.lock().expect("to poisoned");
        if *src < amount {
            return false;
        }
        *src -= amount;
        *dst += amount;
        true
    } else {
        let mut dst = to.lock().expect("to poisoned");
        let mut src = from.lock().expect("from poisoned");
        if *src < amount {
            return false;
        }
        *src -= amount;
        *dst += amount;
        true
    }
}

/// Demonstrates poisoning recovery: when a thread panics while holding a lock,
/// callers can inspect the corrupted state via `PoisonError::into_inner`, repair
/// invariants, and call `Mutex::clear_poison`.
pub fn recover_after_panic() -> (bool, usize, bool) {
    let lock = Arc::new(Mutex::new(vec![1_u32, 2, 3]));
    let poisoned_clone = Arc::clone(&lock);

    let _ = thread::spawn(move || {
        let mut guard = poisoned_clone.lock().unwrap();
        guard.push(999);
        panic!("simulated crash mid-update");
    })
    .join();

    let was_poisoned = lock.is_poisoned();
    let repaired_len = {
        let mut guard = lock.lock().unwrap_or_else(PoisonError::into_inner);
        guard.retain(|&v| v != 999);
        guard.len()
    };
    lock.clear_poison();
    let still_poisoned = lock.is_poisoned();

    (was_poisoned, repaired_len, still_poisoned)
}

/// Demonstrates zero-lock access when the caller owns `&mut Mutex<T>` or `Mutex<T>`.
pub fn exclusive_unwrap(mut lock: Mutex<Vec<u32>>) -> Vec<u32> {
    lock.get_mut().expect("unpoisoned").push(42);
    lock.into_inner().expect("unpoisoned")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent_increment_reaches_exact_total() {
        assert_eq!(concurrent_increment(4, 1_000), 4_000);
    }

    #[test]
    fn snapshot_formats_after_unlock() {
        let lock = Mutex::new(vec![String::from("a"), String::from("b")]);
        assert_eq!(snapshot_and_format(&lock), "a, b");
    }

    #[test]
    fn ordered_transfers_never_deadlock_and_preserve_total() {
        let a = Mutex::new(1_000_u64);
        let b = Mutex::new(1_000_u64);

        thread::scope(|s| {
            s.spawn(|| {
                for _ in 0..500 {
                    ordered_transfer(&a, &b, 1);
                }
            });
            s.spawn(|| {
                for _ in 0..500 {
                    ordered_transfer(&b, &a, 1);
                }
            });
        });

        let total = *a.lock().unwrap() + *b.lock().unwrap();
        assert_eq!(total, 2_000);
    }

    #[test]
    fn poison_recovery_restores_clean_state() {
        let (was_poisoned, repaired_len, still_poisoned) = recover_after_panic();
        assert!(was_poisoned);
        assert_eq!(repaired_len, 3);
        assert!(!still_poisoned);
    }

    #[test]
    fn exclusive_access_avoids_locking() {
        let v = exclusive_unwrap(Mutex::new(vec![10, 20]));
        assert_eq!(v, vec![10, 20, 42]);
    }
}
