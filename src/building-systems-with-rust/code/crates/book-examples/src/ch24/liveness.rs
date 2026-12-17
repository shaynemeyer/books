//! Section 24.6: Deadlock, livelock and starvation.
//!
//! Holding a `std::sync::MutexGuard` across an `.await` point inside `tokio::spawn`
//! is rejected at compile time because `MutexGuard` is `!Send`:
//!
//! ```compile_fail
//! use std::sync::{Arc, Mutex};
//!
//! async fn broken(lock: Arc<Mutex<u64>>) {
//!     tokio::spawn(async move {
//!         let mut guard = lock.lock().unwrap();
//!         *guard += 1;
//!         tokio::task::yield_now().await;
//!         *guard += 1;
//!     });
//! }
//! ```

use std::sync::Mutex;

/// Account with a unique canonical `id` used to enforce a global lock ordering.
pub struct Account {
    pub id: u64,
    balance: Mutex<i64>,
}

impl Account {
    pub fn new(id: u64, balance: i64) -> Self {
        Self {
            id,
            balance: Mutex::new(balance),
        }
    }

    pub fn balance(&self) -> i64 {
        *self.balance.lock().unwrap()
    }
}

/// Transfers `amount` from `from` to `to` without AB-BA deadlock by always
/// acquiring the lower-`id` mutex first.
pub fn transfer_ordered(from: &Account, to: &Account, amount: i64) -> bool {
    if from.id == to.id {
        return true;
    }

    if from.id < to.id {
        let mut a = from.balance.lock().unwrap();
        let mut b = to.balance.lock().unwrap();
        if *a < amount {
            return false;
        }
        *a -= amount;
        *b += amount;
    } else {
        let mut b = to.balance.lock().unwrap();
        let mut a = from.balance.lock().unwrap();
        if *a < amount {
            return false;
        }
        *a -= amount;
        *b += amount;
    }
    true
}

/// Runs a long loop cooperatively inside an async task by yielding every
/// `chunk` iterations so peer tasks on a `current_thread` runtime never starve.
pub async fn cooperative_work(total_iters: u64, yield_every: u64) -> u64 {
    let step = yield_every.max(1);
    let mut acc = 0_u64;
    for i in 1..=total_iters {
        acc = acc.wrapping_add(i);
        if i % step == 0 {
            tokio::task::yield_now().await;
        }
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn canonical_lock_order_prevents_abba_deadlock() {
        let a = Arc::new(Account::new(1, 10_000));
        let b = Arc::new(Account::new(2, 10_000));

        let (a1, b1) = (Arc::clone(&a), Arc::clone(&b));
        let t1 = thread::spawn(move || {
            for _ in 0..2_000 {
                transfer_ordered(&a1, &b1, 1);
            }
        });

        let (a2, b2) = (Arc::clone(&a), Arc::clone(&b));
        let t2 = thread::spawn(move || {
            for _ in 0..2_000 {
                transfer_ordered(&b2, &a2, 1);
            }
        });

        t1.join().unwrap();
        t2.join().unwrap();
        assert_eq!(a.balance() + b.balance(), 20_000);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn cooperative_yield_lets_peer_task_make_progress() {
        let peer_done = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = Arc::clone(&peer_done);

        let peer = tokio::spawn(async move {
            flag.store(true, std::sync::atomic::Ordering::Release);
        });

        let sum = cooperative_work(500, 50).await;
        peer.await.unwrap();

        assert!(peer_done.load(std::sync::atomic::Ordering::Acquire));
        assert_eq!(sum, 125_250);
    }
}
