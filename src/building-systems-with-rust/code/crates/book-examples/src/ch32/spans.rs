//! Sections 32.3 and 32.4: spans, `#[instrument]`, and two ways to lose the context.

use super::structured::Secret;
use tracing::{Instrument, Span, debug, info, info_span, instrument};

#[instrument(skip(body, token), fields(bytes = body.len()))]
pub fn store(key: &str, body: &[u8], token: &Secret) {
    let checksum = checksum(body);
    debug!(checksum, authorized = !token.expose().is_empty(), "stored");
}

#[instrument(level = "debug", skip_all)]
fn checksum(body: &[u8]) -> u32 {
    debug!("summing");
    body.iter().map(|&b| u32::from(b)).sum()
}

/// WRONG: the guard is still alive while another task runs.
pub async fn job_with_guard(id: u32) {
    let span = info_span!("job", id);
    let _guard = span.enter();
    info!("start");
    tokio::task::yield_now().await;
    info!("end");
}

/// Just as wrong, but the guard from `entered` isn't `Send`, so `tokio::spawn` refuses it:
///
/// ```compile_fail,E0277
/// tokio::spawn(book_examples::ch32::spans::job_with_owned_guard(1));
/// ```
///
/// The guard from `enter` gets through:
///
/// ```no_run
/// tokio::spawn(book_examples::ch32::spans::job_with_guard(1));
/// ```
pub async fn job_with_owned_guard(id: u32) {
    let _guard = info_span!("job", id).entered();
    info!("start");
    tokio::task::yield_now().await;
    info!("end");
}

/// Right: the span is entered for each poll and left at each `.await`.
pub async fn job_instrumented(id: u32) {
    async {
        info!("start");
        tokio::task::yield_now().await;
        info!("end");
    }
    .instrument(info_span!("job", id))
    .await;
}

/// `spawn_blocking` runs on another thread, which has its own current span.
pub async fn hash_on_blocking_pool(carry_span: bool) {
    let span = if carry_span {
        Span::current()
    } else {
        Span::none()
    };
    tokio::task::spawn_blocking(move || span.in_scope(|| info!("hashing")))
        .await
        .unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ch32::capture::{Buffer, take_turn, text_log};
    use std::future::Future;

    fn run_on_one_thread(work: impl Future<Output = ()>) {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(work);
    }

    #[test]
    fn events_show_every_enclosing_span() {
        let token = Secret::new("t");
        let log = text_log("debug", || store("a.txt", b"hi", &token));
        assert_eq!(
            log,
            "DEBUG store{key=\"a.txt\" bytes=2}:checksum: summing\n\
             DEBUG store{key=\"a.txt\" bytes=2}: stored checksum=209 authorized=true\n"
        );
    }

    #[test]
    fn a_filter_can_select_by_span() {
        let token = Secret::new("t");
        let log = text_log("info,[checksum]=debug", || store("a.txt", b"hi", &token));
        assert_eq!(log.lines().count(), 1);
        assert!(log.contains("summing"));
    }

    #[test]
    fn a_guard_across_await_mixes_up_the_tasks() {
        let log = text_log("info", || {
            run_on_one_thread(async {
                tokio::join!(job_with_guard(1), job_with_guard(2));
            });
        });
        assert_eq!(
            log.lines().collect::<Vec<_>>(),
            [
                " INFO job{id=1}: start",
                " INFO job{id=1}:job{id=2}: start",
                " INFO job{id=1}:job{id=2}: end",
                " INFO job{id=1}: end",
            ]
        );
    }

    #[test]
    fn instrument_keeps_them_apart() {
        let log = text_log("info", || {
            run_on_one_thread(async {
                tokio::join!(job_instrumented(1), job_instrumented(2));
            });
        });
        assert_eq!(
            log.lines().collect::<Vec<_>>(),
            [
                " INFO job{id=1}: start",
                " INFO job{id=2}: start",
                " INFO job{id=2}: end",
                " INFO job{id=1}: end",
            ]
        );
    }

    /// `with_default` covers one thread, so every thread of this runtime installs the subscriber.
    #[test]
    fn a_blocking_thread_does_not_inherit_the_span() {
        let _turn = take_turn();
        let buffer = Buffer::default();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(buffer.clone())
            .with_ansi(false)
            .without_time()
            .with_target(false)
            .finish();
        let dispatch = tracing::Dispatch::new(subscriber);
        let for_threads = dispatch.clone();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .on_thread_start(move || {
                // Leaked on purpose: it stays the default until the thread ends.
                std::mem::forget(tracing::dispatcher::set_default(&for_threads));
            })
            .build()
            .unwrap();
        tracing::dispatcher::with_default(&dispatch, || {
            runtime.block_on(
                async {
                    hash_on_blocking_pool(false).await;
                    hash_on_blocking_pool(true).await;
                }
                .instrument(info_span!("request", id = 7)),
            );
        });
        assert_eq!(
            buffer.text(),
            " INFO hashing\n INFO request{id=7}: hashing\n"
        );
    }
}
