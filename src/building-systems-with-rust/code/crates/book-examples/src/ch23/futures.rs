//! Section 23.2: Futures and Poll Semantics.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::Duration;

/// Demonstrates that Rust futures are lazy and marked `#[must_use]`.
///
/// ```compile_fail
/// #![deny(unused_must_use)]
/// async fn do_work() -> u32 {
///     42
/// }
///
/// fn main() {
///     do_work();
/// }
/// ```
///
/// Polling a future directly without pinning it fails to compile:
///
/// ```compile_fail,E0599
/// use std::future::Future;
/// use std::task::{Context, Waker};
///
/// fn poll_unpinned<F: Future>(mut fut: F) {
///     let mut cx = Context::from_waker(Waker::noop());
///     let _ = fut.poll(&mut cx);
/// }
/// ```
pub fn doc_examples() {}

/// A lazy future that counts down `remaining` polls before returning `Ready`.
///
/// Each `Pending` return re-schedules itself via `cx.waker().wake_by_ref()`.
pub struct CountdownFuture {
    remaining: usize,
    polls: usize,
}

impl CountdownFuture {
    pub fn new(remaining: usize) -> Self {
        Self {
            remaining,
            polls: 0,
        }
    }

    pub fn poll_count(&self) -> usize {
        self.polls
    }
}

impl Future for CountdownFuture {
    type Output = usize;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.polls += 1;
        if self.remaining == 0 {
            Poll::Ready(self.polls)
        } else {
            self.remaining -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

/// Polls an `Unpin` future exactly once with a no-op waker (`Waker::noop()`, Rust 1.85+).
pub fn poll_once<F: Future + Unpin>(fut: &mut F) -> Poll<F::Output> {
    let mut cx = Context::from_waker(Waker::noop());
    Pin::new(fut).poll(&mut cx)
}

struct TimerState {
    completed: bool,
    waker: Option<Waker>,
}

/// A real asynchronous leaf future driven by a background timer thread.
pub struct TimerFuture {
    shared: Arc<Mutex<TimerState>>,
}

impl TimerFuture {
    pub fn new(duration: Duration) -> Self {
        let shared = Arc::new(Mutex::new(TimerState {
            completed: false,
            waker: None,
        }));

        let thread_shared = Arc::clone(&shared);
        thread::spawn(move || {
            thread::sleep(duration);
            let waker = {
                let mut state = thread_shared.lock().expect("timer lock");
                state.completed = true;
                state.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        });

        Self { shared }
    }
}

impl Future for TimerFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut state = self.shared.lock().expect("timer lock");
        if state.completed {
            Poll::Ready(())
        } else {
            // Prefer clone_from over unconditional clone (avoids atomic clone if unchanged).
            match &mut state.waker {
                Some(existing) => existing.clone_from(cx.waker()),
                None => state.waker = Some(cx.waker().clone()),
            }
            Poll::Pending
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn futures_are_lazy_until_polled() {
        let mut fut = CountdownFuture::new(2);
        assert_eq!(fut.poll_count(), 0);
        assert_eq!(poll_once(&mut fut), Poll::Pending);
        assert_eq!(fut.poll_count(), 1);
        assert_eq!(poll_once(&mut fut), Poll::Pending);
        assert_eq!(poll_once(&mut fut), Poll::Ready(3));
    }

    #[tokio::test]
    async fn timer_future_wakes_task_when_deadline_elapses() {
        let timer = TimerFuture::new(Duration::from_millis(15));
        timer.await;
    }
}
