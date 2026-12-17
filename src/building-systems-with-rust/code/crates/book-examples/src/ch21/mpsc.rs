//! Section 21.2: `std::sync::mpsc` — multi-producer, single-consumer channels.
//!
//! Compile-fail doctests verifying `Receiver<T>` is `!Sync` and not `Clone`:
//!
//! ```compile_fail,E0277
//! use std::sync::mpsc;
//! use std::thread;
//!
//! let (_tx, rx) = mpsc::channel::<u32>();
//! thread::scope(|s| {
//!     s.spawn(|| { let _ = rx.recv(); });
//!     s.spawn(|| { let _ = rx.recv(); });
//! });
//! ```
//!
//! ```compile_fail,E0599
//! use std::sync::mpsc;
//!
//! let (_tx, rx) = mpsc::channel::<u32>();
//! let _rx2 = rx.clone();
//! ```

use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError, TrySendError};
use std::thread;
use std::time::Duration;

/// Multi-producer fan-in with the dropped-sender shutdown idiom:
/// the template `tx` MUST be dropped before iterating `rx`, otherwise `rx` hangs forever.
pub fn fan_in_collect(worker_count: usize, items_per_worker: u32) -> Vec<(usize, u32)> {
    let (tx, rx) = mpsc::channel();

    thread::scope(|s| {
        for worker_id in 0..worker_count {
            let worker_tx = tx.clone();
            s.spawn(move || {
                for seq in 0..items_per_worker {
                    worker_tx.send((worker_id, seq)).expect("receiver alive");
                }
            });
        }
        // Crucial: drop the original template sender so EOF triggers when all workers finish.
        drop(tx);

        let mut results: Vec<(usize, u32)> = rx.iter().collect();
        results.sort_unstable();
        results
    })
}

/// Demonstrates non-blocking draining (`try_recv` / `try_iter`) and `recv_timeout`.
pub fn nonblocking_and_timeout_demo() -> (Vec<&'static str>, bool) {
    let (tx, rx) = mpsc::channel();
    assert_eq!(rx.try_recv(), Err(TryRecvError::Empty));

    tx.send("alpha").unwrap();
    tx.send("beta").unwrap();
    let batch: Vec<&'static str> = rx.try_iter().collect();

    let timed_out = matches!(
        rx.recv_timeout(Duration::from_millis(5)),
        Err(RecvTimeoutError::Timeout)
    );
    drop(tx);
    assert_eq!(rx.try_recv(), Err(TryRecvError::Disconnected));

    (batch, timed_out)
}

/// Bounded `sync_channel` with `try_send` (`Full` vs `Disconnected`) and
/// zero-capacity rendezvous handoff (`sync_channel(0)`).
pub fn bounded_and_rendezvous_demo() -> (u32, u32) {
    // Bounded capacity = 1: second `try_send` returns `Full(value)`.
    let (tx, rx) = mpsc::sync_channel(1);
    tx.try_send(100).unwrap();
    let rejected = match tx.try_send(200) {
        Err(TrySendError::Full(v)) => v,
        other => panic!("expected Full(200), got {other:?}"),
    };
    assert_eq!(rx.recv().unwrap(), 100);

    // Zero-capacity rendezvous: `send` blocks until `recv` meets it directly.
    let (rtx, rrx) = mpsc::sync_channel(0);
    let sender = thread::spawn(move || {
        rtx.send(42).unwrap();
    });
    let handoff = rrx.recv().unwrap();
    sender.join().unwrap();

    (rejected, handoff)
}

/// Compile-time check: in Rust 1.100, `Sender<T>` and `SyncSender<T>` are `Send + Sync`,
/// while `Receiver<T>` is `Send` (but `!Sync`).
pub const fn verify_mpsc_traits() {
    const fn assert_send<T: Send>() {}
    const fn assert_sync<T: Sync>() {}

    assert_send::<mpsc::Sender<String>>();
    assert_sync::<mpsc::Sender<String>>();
    assert_send::<mpsc::SyncSender<String>>();
    assert_sync::<mpsc::SyncSender<String>>();
    assert_send::<mpsc::Receiver<String>>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fan_in_collects_all_worker_messages() {
        let out = fan_in_collect(4, 5);
        assert_eq!(out.len(), 20);
        assert_eq!(out[0], (0, 0));
        assert_eq!(out[19], (3, 4));
    }

    #[test]
    fn nonblocking_drain_and_timeout_work() {
        let (batch, timed_out) = nonblocking_and_timeout_demo();
        assert_eq!(batch, vec!["alpha", "beta"]);
        assert!(timed_out);
    }

    #[test]
    fn bounded_try_send_and_rendezvous_handoff() {
        let (rejected, handoff) = bounded_and_rendezvous_demo();
        assert_eq!(rejected, 200);
        assert_eq!(handoff, 42);
        verify_mpsc_traits();
    }
}
