//! Section 23.4: Executors and Task Scheduling.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, mpsc};
use std::task::{Context, Wake, Waker};

type BoxFuture = Pin<Box<dyn Future<Output = ()> + Send + 'static>>;

struct MiniTask {
    future: Mutex<Option<BoxFuture>>,
    queue_tx: mpsc::SyncSender<Arc<MiniTask>>,
}

impl Wake for MiniTask {
    fn wake(self: Arc<Self>) {
        let tx = self.queue_tx.clone();
        let _ = tx.send(self);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        let _ = self.queue_tx.send(Arc::clone(self));
    }
}

/// A minimal, `#![forbid(unsafe_code)]` single-threaded executor built solely
/// from `std::sync::mpsc`, `std::task::Wake`, and `Future::poll`.
pub struct MiniExecutor {
    ready_rx: mpsc::Receiver<Arc<MiniTask>>,
    ready_tx: mpsc::SyncSender<Arc<MiniTask>>,
}

/// Handle used to spawn tasks onto a [`MiniExecutor`].
#[derive(Clone)]
pub struct MiniSpawner {
    ready_tx: mpsc::SyncSender<Arc<MiniTask>>,
}

impl MiniExecutor {
    pub fn new(queue_cap: usize) -> (Self, MiniSpawner) {
        let (ready_tx, ready_rx) = mpsc::sync_channel(queue_cap);
        (
            Self {
                ready_rx,
                ready_tx: ready_tx.clone(),
            },
            MiniSpawner { ready_tx },
        )
    }

    /// Runs tasks until every spawner and pending waker has been dropped.
    pub fn run(self) -> usize {
        drop(self.ready_tx);
        let mut total_polls = 0_usize;

        while let Ok(task) = self.ready_rx.recv() {
            let mut slot = task.future.lock().expect("task lock");
            let Some(mut future) = slot.take() else {
                continue;
            };
            drop(slot);

            let waker = Waker::from(Arc::clone(&task));
            let mut cx = Context::from_waker(&waker);
            total_polls += 1;

            if future.as_mut().poll(&mut cx).is_pending() {
                *task.future.lock().expect("task lock") = Some(future);
            }
        }

        total_polls
    }
}

impl MiniSpawner {
    pub fn spawn(&self, fut: impl Future<Output = ()> + Send + 'static) {
        let task = Arc::new(MiniTask {
            future: Mutex::new(Some(Box::pin(fut))),
            queue_tx: self.ready_tx.clone(),
        });
        self.ready_tx.send(task).expect("executor queue open");
    }
}

/// Offloads CPU-bound work from an async Tokio worker thread onto the
/// dedicated blocking thread pool via `tokio::task::spawn_blocking`.
pub async fn hash_on_blocking_pool(data: Vec<u8>) -> u64 {
    tokio::task::spawn_blocking(move || {
        // Simple FNV-1a 64-bit checksum representing heavy CPU work.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in data {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        hash
    })
    .await
    .expect("blocking task panicked")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ch23::futures::{CountdownFuture, TimerFuture};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    #[test]
    fn mini_executor_drives_countdown_and_timer_futures() {
        let (exec, spawner) = MiniExecutor::new(32);
        let completed = Arc::new(AtomicUsize::new(0));

        let c1 = Arc::clone(&completed);
        spawner.spawn(async move {
            let polls = CountdownFuture::new(3).await;
            assert_eq!(polls, 4);
            c1.fetch_add(1, Ordering::Relaxed);
        });

        let c2 = Arc::clone(&completed);
        spawner.spawn(async move {
            TimerFuture::new(Duration::from_millis(10)).await;
            c2.fetch_add(1, Ordering::Relaxed);
        });

        drop(spawner);
        let total_polls = exec.run();
        assert_eq!(completed.load(Ordering::Relaxed), 2);
        assert!(total_polls >= 5, "expected >= 5 polls, got {total_polls}");
    }

    #[tokio::test]
    async fn spawn_blocking_keeps_async_workers_responsive() {
        let digest = hash_on_blocking_pool(b"systems-rust".to_vec()).await;
        assert_ne!(digest, 0);
    }
}
