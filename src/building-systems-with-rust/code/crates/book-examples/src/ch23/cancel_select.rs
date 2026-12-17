//! Section 23.7: Task Cancellation, `join!`, and `select!`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{mpsc, watch};

struct DropFlag(Arc<AtomicBool>);

impl Drop for DropFlag {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}

/// Dropping a future cancels it at its current `.await` point and runs
/// destructors of all live locals inside the state machine.
pub async fn drop_runs_cleanup_guard() -> bool {
    let cleaned_up = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&cleaned_up);

    let timed = tokio::time::timeout(Duration::from_millis(10), async move {
        let _guard = DropFlag(flag);
        std::future::pending::<()>().await;
    })
    .await;

    assert!(timed.is_err());
    cleaned_up.load(Ordering::Acquire)
}

/// Contrasts `tokio::join!` (waits for both) and `tokio::try_join!` (cancels
/// the sibling immediately on the first `Err`).
pub async fn join_and_try_join_demo() -> ((u32, u32), Result<(u32, u32), &'static str>) {
    let both = tokio::join!(async { 10_u32 }, async { 32_u32 });

    let failed = tokio::try_join!(async { Err::<u32, _>("upstream failed") }, async {
        tokio::time::sleep(Duration::from_secs(60)).await;
        Ok::<u32, &'static str>(99)
    });

    (both, failed)
}

/// Demonstrates cancel-safe `Lines::next_line()` inside a `tokio::select!` loop
/// multiplexed with a `watch` shutdown signal (using `biased;` priority).
pub async fn read_lines_until_shutdown(
    chunks: &[&[u8]],
    shutdown_after_lines: usize,
) -> Vec<String> {
    let (mut writer, reader) = tokio::io::duplex(256);
    let (stop_tx, mut stop_rx) = watch::channel(false);

    let owned_chunks: Vec<Vec<u8>> = chunks.iter().map(|c| c.to_vec()).collect();
    let producer = tokio::spawn(async move {
        for chunk in owned_chunks {
            let _ = writer.write_all(&chunk).await;
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let _ = writer.shutdown().await;
    });

    // `Lines::next_line()` retains partially buffered bytes across cancellations
    // inside `select!`, unlike `AsyncBufReadExt::read_line(&mut buf)`.
    let mut lines = BufReader::new(reader).lines();
    let mut collected = Vec::new();
    let mut tick = tokio::time::interval(Duration::from_millis(2));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            biased;
            _ = stop_rx.changed() => {
                if *stop_rx.borrow_and_update() {
                    break;
                }
            }
            next = lines.next_line() => {
                match next {
                    Ok(Some(line)) => {
                        collected.push(line);
                        if collected.len() >= shutdown_after_lines {
                            let _ = stop_tx.send(true);
                        }
                    }
                    Ok(None) | Err(_) => break,
                }
            }
            // Frequent unrelated arm proves partial UTF-8/line bytes are never lost!
            _ = tick.tick() => {}
        }
    }

    let _ = producer.await;
    collected
}

/// Demonstrates preserving a non-cancel-safe async operation across `select!`
/// iterations by pinning it *outside* the loop (`tokio::pin!`) and polling `&mut`.
pub async fn pinned_future_survives_select_ticks() -> (u32, usize) {
    let (tx, mut rx) = mpsc::channel::<u32>(4);
    tokio::spawn(async move {
        for i in 1..=3 {
            tokio::time::sleep(Duration::from_millis(5)).await;
            let _ = tx.send(i).await;
        }
    });

    let work = async {
        tokio::time::sleep(Duration::from_millis(25)).await;
        42_u32
    };
    tokio::pin!(work);

    let mut received = 0_usize;
    loop {
        tokio::select! {
            res = &mut work => return (res, received),
            Some(_) = rx.recv() => {
                received += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn timeout_drop_runs_drop_guards() {
        assert!(drop_runs_cleanup_guard().await);
    }

    #[tokio::test]
    async fn join_handle_abort_cancels_task() {
        let handle = tokio::spawn(async {
            std::future::pending::<()>().await;
        });
        handle.abort();
        let err = handle.await.expect_err("aborted task returns JoinError");
        assert!(err.is_cancelled());
    }

    #[tokio::test]
    async fn join_and_try_join_work_as_documented() {
        let (both, failed) = join_and_try_join_demo().await;
        assert_eq!(both, (10, 32));
        assert_eq!(failed, Err("upstream failed"));
    }

    #[tokio::test]
    async fn lines_next_line_is_cancel_safe_across_split_chunks() {
        // Split each line across two chunks while a 2 ms timer repeatedly cancels `next_line`.
        let chunks: &[&[u8]] = &[b"hel", b"lo\n", b"wor", b"ld\n", b"ignored\n"];
        let got = read_lines_until_shutdown(chunks, 2).await;
        assert_eq!(got, vec!["hello", "world"]);
    }

    #[tokio::test]
    async fn pinned_future_resumes_across_select_iterations() {
        let (result, msgs) = pinned_future_survives_select_ticks().await;
        assert_eq!(result, 42);
        assert!(msgs >= 1);
    }
}
