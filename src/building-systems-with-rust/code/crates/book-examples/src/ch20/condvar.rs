//! Section 20.6: Condition Variables and Synchronization.

use std::collections::VecDeque;
use std::sync::{Barrier, Condvar, Mutex};
use std::thread;
use std::time::Duration;

struct QueueState<T> {
    items: VecDeque<T>,
    closed: bool,
}

/// A thread-safe FIFO work queue built from `Mutex<QueueState<T>>` + `Condvar`.
///
/// Uses `Condvar::wait_while` so callers are automatically immune to spurious
/// wakeups and missed-condition races.
pub struct WorkQueue<T> {
    state: Mutex<QueueState<T>>,
    not_empty: Condvar,
}

impl<T> WorkQueue<T> {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(QueueState {
                items: VecDeque::new(),
                closed: false,
            }),
            not_empty: Condvar::new(),
        }
    }

    /// Pushes one work item and wakes a single sleeping consumer.
    pub fn push(&self, item: T) {
        let mut guard = self.state.lock().expect("queue poisoned");
        if guard.closed {
            return;
        }
        guard.items.push_back(item);
        drop(guard);
        self.not_empty.notify_one();
    }

    /// Blocks at 0% CPU until an item is available or the queue is closed and drained.
    pub fn pop(&self) -> Option<T> {
        let guard = self.state.lock().expect("queue poisoned");
        let mut guard = self
            .not_empty
            .wait_while(guard, |s| s.items.is_empty() && !s.closed)
            .expect("queue poisoned");
        guard.items.pop_front()
    }

    /// Marks the queue closed and wakes *every* waiting consumer (`notify_all`).
    pub fn close(&self) {
        let mut guard = self.state.lock().expect("queue poisoned");
        guard.closed = true;
        drop(guard);
        self.not_empty.notify_all();
    }
}

impl<T> Default for WorkQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Waits on a condition variable with a bounded timeout, returning `true` if
/// the predicate became ready before `timeout` elapsed.
pub fn wait_until_ready(pair: &(Mutex<bool>, Condvar), timeout: Duration) -> bool {
    let (lock, cvar) = pair;
    let guard = lock.lock().expect("ready mutex poisoned");
    let (guard, _wait_res) = cvar
        .wait_timeout_while(guard, timeout, |ready| !*ready)
        .expect("ready mutex poisoned");
    *guard
}

/// Synchronizes `workers` threads at a `Barrier` and returns how many threads
/// observed `is_leader() == true` (always exactly `1`).
pub fn synchronized_phase_leaders(workers: usize) -> usize {
    let workers = workers.max(1);
    let barrier = Barrier::new(workers);

    thread::scope(|s| {
        let handles: Vec<_> = (0..workers)
            .map(|_| s.spawn(|| usize::from(barrier.wait().is_leader())))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_queue_delivers_all_items_and_exits_on_close() {
        let queue = WorkQueue::new();
        let total_sum: u64 = thread::scope(|s| {
            let workers: Vec<_> = (0..4)
                .map(|_| {
                    s.spawn(|| {
                        let mut local = 0_u64;
                        while let Some(v) = queue.pop() {
                            local += v;
                        }
                        local
                    })
                })
                .collect();

            for n in 1..=200 {
                queue.push(n);
            }
            queue.close();

            workers.into_iter().map(|h| h.join().unwrap()).sum()
        });

        assert_eq!(total_sum, 20_100);
    }

    #[test]
    fn wait_timeout_while_returns_false_on_timeout_and_true_when_notified() {
        let pair = (Mutex::new(false), Condvar::new());
        assert!(!wait_until_ready(&pair, Duration::from_millis(5)));

        thread::scope(|s| {
            s.spawn(|| {
                let mut ready = pair.0.lock().unwrap();
                *ready = true;
                drop(ready);
                pair.1.notify_one();
            });
            assert!(wait_until_ready(&pair, Duration::from_secs(1)));
        });
    }

    #[test]
    fn barrier_elects_exactly_one_leader() {
        assert_eq!(synchronized_phase_leaders(4), 1);
    }
}
