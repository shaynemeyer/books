//! Section 21.1: Channel semantics, ownership transfer, FIFO ordering, and disconnection.
//!
//! Compile-fail doctests verifying ownership transfer and `Send` enforcement:
//!
//! ```compile_fail,E0382
//! use std::sync::mpsc;
//!
//! let (tx, _rx) = mpsc::channel();
//! let message = String::from("log entry");
//! tx.send(message).unwrap();
//! println!("{message}");
//! ```
//!
//! ```compile_fail,E0277
//! use std::rc::Rc;
//! use std::sync::mpsc;
//! use std::thread;
//!
//! let (tx, rx) = mpsc::channel::<Rc<String>>();
//! thread::spawn(move || {
//!     let _ = tx.send(Rc::new(String::from("nope")));
//! });
//! let _ = rx.recv();
//! ```

use std::sync::mpsc;
use std::thread;

/// Transfers ownership of heap buffers from a producer thread to a consumer
/// without copying the bytes, preserving FIFO order per sender.
pub fn transfer_in_order(items: Vec<String>) -> Vec<String> {
    let (tx, rx) = mpsc::channel();

    let producer = thread::spawn(move || {
        for item in items {
            // Moves ownership of `String` (pointer + len + cap); zero byte copy.
            tx.send(item).expect("receiver still alive");
        }
        // `tx` drops here, signaling EOF once buffered messages are drained.
    });

    let received: Vec<String> = rx.iter().collect();
    producer.join().expect("producer panicked");
    received
}

/// Demonstrates both disconnection directions:
/// 1. Dropping all senders lets the receiver drain buffered items before `Err(RecvError)`.
/// 2. Dropping the receiver makes `send` return `Err(SendError(value))` carrying the unsent value back.
pub fn disconnection_round_trip() -> (Vec<u32>, String) {
    // 1. Senders drop while items are still buffered.
    let (tx, rx) = mpsc::channel();
    tx.send(10).unwrap();
    tx.send(20).unwrap();
    drop(tx);

    let mut drained = Vec::new();
    while let Ok(v) = rx.recv() {
        drained.push(v);
    }
    assert!(rx.recv().is_err());

    // 2. Receiver drops before send: `SendError` hands the owned value back.
    let (tx2, rx2) = mpsc::channel();
    drop(rx2);
    let err = tx2
        .send(String::from("recovered payload"))
        .expect_err("receiver already dropped");
    let recovered = err.0;

    (drained, recovered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ownership_transfer_preserves_fifo_order() {
        let input = vec!["first".into(), "second".into(), "third".into()];
        assert_eq!(transfer_in_order(input.clone()), input);
    }

    #[test]
    fn disconnection_drains_buffer_and_returns_unsent_value() {
        let (drained, recovered) = disconnection_round_trip();
        assert_eq!(drained, vec![10, 20]);
        assert_eq!(recovered, "recovered payload");
    }
}
