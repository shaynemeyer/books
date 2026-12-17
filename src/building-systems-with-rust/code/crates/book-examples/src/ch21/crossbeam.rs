//! Section 21.3: Bounded vs unbounded channels and `crossbeam-channel`.

use crossbeam_channel::{SendTimeoutError, TrySendError, after, bounded, select_biased};
use std::thread;
use std::time::Duration;

/// Demonstrates `crossbeam_channel::bounded` backpressure, `len()`, `is_full()`,
/// and `send_timeout` (unavailable on `std::sync::mpsc::SyncSender`).
pub fn bounded_backpressure_and_timeout() -> (usize, bool, u32) {
    let (tx, rx) = bounded(2);
    tx.send(1).unwrap();
    tx.send(2).unwrap();

    assert!(tx.is_full());
    let queued = tx.len();

    let timed_out = matches!(
        tx.send_timeout(3, Duration::from_millis(5)),
        Err(SendTimeoutError::Timeout(3))
    );

    assert_eq!(tx.try_send(4), Err(TrySendError::Full(4)));
    let first = rx.recv().unwrap();
    tx.send(3).unwrap();
    assert_eq!(rx.recv().unwrap(), 2);
    assert_eq!(rx.recv().unwrap(), 3);

    (queued, timed_out, first)
}

/// Demonstrates `select_biased!` giving a control/shutdown channel strict
/// priority over a busy data channel, plus `after(timeout)` for deadlines.
pub fn priority_select_drain(data_items: &[u32], send_stop_first: bool) -> (Vec<u32>, bool) {
    let (data_tx, data_rx) = bounded(data_items.len().max(1));
    let (stop_tx, stop_rx) = bounded(1);

    for &item in data_items {
        data_tx.send(item).unwrap();
    }
    if send_stop_first {
        stop_tx.send(()).unwrap();
    }

    let mut processed = Vec::new();
    let mut stopped_early = false;
    let deadline = after(Duration::from_millis(50));

    loop {
        select_biased! {
            recv(stop_rx) -> msg => {
                if msg.is_ok() {
                    stopped_early = true;
                    break;
                }
            }
            recv(data_rx) -> msg => match msg {
                Ok(v) => {
                    processed.push(v);
                    if processed.len() == data_items.len() {
                        break;
                    }
                }
                Err(_) => break,
            },
            recv(deadline) -> _ => break,
        }
    }

    (processed, stopped_early)
}

/// True MPMC work-sharing: multiple threads clone `Receiver<T>` directly without a `Mutex`.
pub fn mpmc_sum(jobs: &[u64], workers: usize) -> u64 {
    let (job_tx, job_rx) = bounded(16);
    let (sum_tx, sum_rx) = bounded(workers.max(1));

    thread::scope(|s| {
        for _ in 0..workers.max(1) {
            let rx = job_rx.clone();
            let tx = sum_tx.clone();
            s.spawn(move || {
                let mut local = 0_u64;
                for job in rx {
                    local += job;
                }
                tx.send(local).expect("aggregator alive");
            });
        }
        drop(job_rx);
        drop(sum_tx);

        for &job in jobs {
            job_tx.send(job).expect("workers alive");
        }
        drop(job_tx);

        sum_rx.iter().sum()
    })
}

/// Compile-time check: both `crossbeam_channel::Sender<T>` and `Receiver<T>`
/// are `Send + Sync` whenever `T: Send`.
pub const fn verify_crossbeam_traits() {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<crossbeam_channel::Sender<String>>();
    assert_send_sync::<crossbeam_channel::Receiver<String>>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_backpressure_and_send_timeout() {
        let (queued, timed_out, first) = bounded_backpressure_and_timeout();
        assert_eq!(queued, 2);
        assert!(timed_out);
        assert_eq!(first, 1);
        verify_crossbeam_traits();
    }

    #[test]
    fn select_biased_honors_shutdown_before_queued_data() {
        let (processed, stopped) = priority_select_drain(&[10, 20, 30], true);
        assert!(stopped);
        assert!(processed.is_empty());

        let (processed_all, stopped_all) = priority_select_drain(&[10, 20, 30], false);
        assert!(!stopped_all);
        assert_eq!(processed_all, vec![10, 20, 30]);
    }

    #[test]
    fn mpmc_workers_process_every_job_exactly_once() {
        let jobs: Vec<u64> = (1..=100).collect();
        assert_eq!(mpmc_sum(&jobs, 4), 5_050);
    }
}
