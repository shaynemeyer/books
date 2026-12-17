//! Section 24.1: Thread pools and work scheduling.
//!
//! Attempting to submit a non-`Send` closure (such as one capturing `Rc`) to a
//! thread pool fails to compile at the `F: Send + 'static` boundary:
//!
//! ```compile_fail,E0277
//! use book_examples::ch24::pools::FixedThreadPool;
//! use std::rc::Rc;
//!
//! let pool = FixedThreadPool::new(2, 4);
//! let local = Rc::new(42_u32);
//! pool.submit(move || {
//!     let _ = *local;
//! }).unwrap();
//! ```

use crossbeam_channel::{Sender, TrySendError, bounded};
use rayon::prelude::*;
use std::thread::{self, JoinHandle};

type Job = Box<dyn FnOnce() + Send + 'static>;

/// A fixed-size thread pool backed by a bounded work queue and RAII shutdown.
pub struct FixedThreadPool {
    sender: Option<Sender<Job>>,
    workers: Vec<JoinHandle<()>>,
}

impl FixedThreadPool {
    /// Spawns `num_workers` OS threads pulling jobs from a `queue_capacity`-bounded channel.
    pub fn new(num_workers: usize, queue_capacity: usize) -> Self {
        let count = num_workers.max(1);
        let (tx, rx) = bounded::<Job>(queue_capacity.max(1));
        let mut workers = Vec::with_capacity(count);

        for idx in 0..count {
            let rx = rx.clone();
            let handle = thread::Builder::new()
                .name(format!("pool-worker-{idx}"))
                .spawn(move || {
                    for job in rx {
                        job();
                    }
                })
                .expect("failed to spawn pool worker");
            workers.push(handle);
        }

        Self {
            sender: Some(tx),
            workers,
        }
    }

    /// Blocks if the bounded queue is full (pushing backpressure onto the caller).
    pub fn submit<F>(&self, job: F) -> Result<(), &'static str>
    where
        F: FnOnce() + Send + 'static,
    {
        let tx = self.sender.as_ref().ok_or("pool is shutting down")?;
        tx.send(Box::new(job)).map_err(|_| "all workers exited")
    }

    /// Nonblocking submission that immediately sheds load when the queue is full.
    pub fn try_submit<F>(&self, job: F) -> Result<(), &'static str>
    where
        F: FnOnce() + Send + 'static,
    {
        let tx = self.sender.as_ref().ok_or("pool is shutting down")?;
        tx.try_send(Box::new(job)).map_err(|err| match err {
            TrySendError::Full(_) => "work queue is full",
            TrySendError::Disconnected(_) => "all workers exited",
        })
    }
}

impl Drop for FixedThreadPool {
    fn drop(&mut self) {
        // Closing the sender wakes every idle worker with channel EOF.
        drop(self.sender.take());
        for handle in self.workers.drain(..) {
            let _ = handle.join();
        }
    }
}

/// Computes the sum of squares over `values` on a dedicated Rayon work-stealing pool.
pub fn rayon_sum_of_squares(values: &[u64], threads: usize) -> u64 {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads.max(1))
        .build()
        .expect("failed to build rayon thread pool");
    pool.install(|| values.par_iter().map(|&x| x * x).sum())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn fixed_pool_executes_all_jobs_and_joins_on_drop() {
        let completed = Arc::new(AtomicUsize::new(0));
        {
            let pool = FixedThreadPool::new(4, 8);
            for _ in 0..32 {
                let c = Arc::clone(&completed);
                pool.submit(move || {
                    c.fetch_add(1, Ordering::Relaxed);
                })
                .unwrap();
            }
        } // Drop closes the queue and joins all 4 workers.
        assert_eq!(completed.load(Ordering::Relaxed), 32);
    }

    #[test]
    fn rayon_work_stealing_pool_matches_sequential_sum() {
        let data: Vec<u64> = (1..=10_000).collect();
        let seq: u64 = data.iter().map(|&x| x * x).sum();
        let par = rayon_sum_of_squares(&data, 4);
        assert_eq!(par, seq);
    }
}
