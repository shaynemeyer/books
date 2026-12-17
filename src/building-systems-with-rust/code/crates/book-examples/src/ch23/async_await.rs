//! Section 23.3: Async and Await Syntax (State Machines, Pin, and Send Bounds).

use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

/// Holding a `!Send` `std::sync::MutexGuard` across `.await` fails `tokio::spawn`:
///
/// ```compile_fail
/// use std::sync::{Arc, Mutex};
///
/// fn spawn_bad(counter: Arc<Mutex<u64>>) {
///     tokio::spawn(async move {
///         let mut guard = counter.lock().unwrap();
///         tokio::task::yield_now().await;
///         *guard += 1;
///     });
/// }
/// ```
///
/// Holding an `Rc<String>` across `.await` also makes the future `!Send`:
///
/// ```compile_fail
/// use std::rc::Rc;
///
/// fn spawn_rc() {
///     tokio::spawn(async move {
///         let label = Rc::new(String::from("local"));
///         tokio::task::yield_now().await;
///         assert_eq!(&*label, "local");
///     });
/// }
/// ```
pub fn send_bound_doc_examples() {}

/// An `async fn` that borrows a local buffer across an `.await` point.
///
/// The compiler lowers this into an anonymous `!Unpin` self-referential enum
/// state machine — keeping Chapter 11.5's promise on why `Future::poll` takes
/// `Pin<&mut Self>`.
pub async fn slice_across_await() -> usize {
    let buf = String::from("hello async world");
    let first_word: &str = &buf[..5];
    tokio::task::yield_now().await;
    first_word.len()
}

/// Hand-written equivalent of a two-step `async fn` state machine.
pub enum ManualTwoStep {
    Start { input: u32 },
    Mid { doubled: u32 },
    Done,
}

impl ManualTwoStep {
    pub fn new(input: u32) -> Self {
        Self::Start { input }
    }
}

impl Future for ManualTwoStep {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        match *self {
            Self::Start { input } => {
                *self = Self::Mid { doubled: input * 2 };
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            Self::Mid { doubled } => {
                *self = Self::Done;
                Poll::Ready(doubled + 1)
            }
            Self::Done => panic!("ManualTwoStep polled after completion"),
        }
    }
}

/// Drops the `std::sync::MutexGuard` in a tight block before `.await`, keeping
/// the generated future `Send` and avoiding holding a synchronous lock across
/// a suspension point.
pub async fn increment_safely(counter: Arc<Mutex<u64>>) -> u64 {
    let before = {
        let mut guard = counter.lock().expect("counter lock");
        *guard += 1;
        *guard
    };
    tokio::task::yield_now().await;
    before
}

/// Native async trait method with an explicit `+ Send` bound for multi-threaded
/// executors (desugared `impl Future + Send`, stable since Rust 1.75).
pub trait AsyncFetcher {
    fn fetch(&self, key: &str) -> impl Future<Output = Option<String>> + Send;
}

pub struct StaticFetcher;

impl AsyncFetcher for StaticFetcher {
    async fn fetch(&self, key: &str) -> Option<String> {
        tokio::task::yield_now().await;
        Some(format!("value:{key}"))
    }
}

/// Demonstrates pinning a `!Unpin` async future on the stack with `std::pin::pin!`.
pub fn poll_pinned_on_stack() -> usize {
    let mut fut = pin!(slice_across_await());
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(len) = fut.as_mut().poll(&mut cx) {
            return len;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_pin_drives_self_referential_async_fn() {
        assert_eq!(poll_pinned_on_stack(), 5);
    }

    #[tokio::test]
    async fn manual_state_machine_matches_async_semantics() {
        assert_eq!(ManualTwoStep::new(20).await, 41);
    }

    #[tokio::test]
    async fn scoped_mutex_guard_keeps_future_send() {
        let counter = Arc::new(Mutex::new(0_u64));
        let handle = tokio::spawn(increment_safely(Arc::clone(&counter)));
        assert_eq!(handle.await.expect("join"), 1);
    }

    #[tokio::test]
    async fn async_trait_method_works_inside_tokio_spawn() {
        let fetcher = Arc::new(StaticFetcher);
        let handle = tokio::spawn(async move { fetcher.fetch("alpha").await });
        assert_eq!(handle.await.expect("join"), Some("value:alpha".to_owned()));
    }
}
