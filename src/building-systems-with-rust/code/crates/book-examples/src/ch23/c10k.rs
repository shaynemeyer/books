//! Section 23.1: Why Async — The C10K Problem.

use std::mem::size_of_val;
use tokio::sync::oneshot;

/// Returns the byte size of an idle async connection-handler future.
pub fn idle_connection_future_bytes() -> usize {
    let (_tx, rx) = oneshot::channel::<u64>();
    let fut = async move {
        let mut total = 0_u64;
        if let Ok(v) = rx.await {
            total += v;
        }
        total
    };
    size_of_val(&fut)
}

/// Spawns `n` concurrent async tasks on a single-threaded Tokio runtime,
/// wakes all of them through a broadcast/watch-style gate, and sums their IDs.
pub fn run_many_tasks_single_thread(n: usize) -> u64 {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("build current_thread runtime");

    rt.block_on(async move {
        let (gate_tx, gate_rx) = tokio::sync::watch::channel(false);
        let mut handles = Vec::with_capacity(n);

        for i in 0..n {
            let mut rx = gate_rx.clone();
            handles.push(tokio::spawn(async move {
                // Wait until the gate flips to `true`, then return our ID.
                let _ = rx.wait_for(|ready| *ready).await;
                i as u64
            }));
        }

        // Release all N tasks concurrently on the same OS thread.
        gate_tx.send_replace(true);

        let mut sum = 0_u64;
        for h in handles {
            sum += h.await.expect("task completed");
        }
        sum
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn future_state_machine_is_tiny_compared_to_thread_stack() {
        let bytes = idle_connection_future_bytes();
        // A default Rust OS thread stack is 2 MiB (2,097,152 bytes);
        // an idle future holding a oneshot receiver is well under 512 bytes.
        assert!(bytes > 0 && bytes < 512, "unexpected future size: {bytes}");
    }

    #[test]
    fn ten_thousand_tasks_complete_on_one_os_thread() {
        let n = 10_000_usize;
        let expected = (n as u64) * ((n as u64) - 1) / 2;
        assert_eq!(run_many_tasks_single_thread(n), expected);
    }
}
