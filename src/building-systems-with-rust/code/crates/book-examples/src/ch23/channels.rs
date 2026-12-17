//! Section 23.6: Async Channels — `mpsc`, `oneshot`, and `watch`.

use std::collections::HashMap;
use tokio::sync::{mpsc, oneshot, watch};

enum StoreCommand {
    Set {
        key: String,
        value: String,
    },
    Get {
        key: String,
        reply: oneshot::Sender<Option<String>>,
    },
}

/// Cloneable client handle for an async key-value actor driven by a bounded
/// `tokio::sync::mpsc` mailbox and `tokio::sync::oneshot` reply channels.
#[derive(Clone)]
pub struct AsyncStoreHandle {
    tx: mpsc::Sender<StoreCommand>,
}

impl AsyncStoreHandle {
    /// Two-phase `reserve().await` + `permit.send(...)` guarantees we only take
    /// ownership / commit the message once bounded capacity is reserved.
    pub async fn set(&self, key: impl Into<String>, value: impl Into<String>) -> bool {
        let Ok(permit) = self.tx.reserve().await else {
            return false;
        };
        permit.send(StoreCommand::Set {
            key: key.into(),
            value: value.into(),
        });
        true
    }

    pub async fn get(&self, key: impl Into<String>) -> Option<String> {
        let (reply_tx, reply_rx) = oneshot::channel();
        self.tx
            .send(StoreCommand::Get {
                key: key.into(),
                reply: reply_tx,
            })
            .await
            .ok()?;
        reply_rx.await.ok().flatten()
    }
}

/// Spawns a lock-free async actor task (no OS thread per actor, zero `Mutex`).
pub fn spawn_async_store(mailbox_cap: usize) -> (AsyncStoreHandle, tokio::task::JoinHandle<usize>) {
    let (tx, mut rx) = mpsc::channel::<StoreCommand>(mailbox_cap);
    let task = tokio::spawn(async move {
        let mut map = HashMap::<String, String>::new();
        let mut handled = 0_usize;

        while let Some(cmd) = rx.recv().await {
            handled += 1;
            match cmd {
                StoreCommand::Set { key, value } => {
                    map.insert(key, value);
                }
                StoreCommand::Get { key, reply } => {
                    // `oneshot::Sender::send` is non-async and ignores closed callers.
                    let _ = reply.send(map.get(&key).cloned());
                }
            }
        }
        handled
    });

    (AsyncStoreHandle { tx }, task)
}

/// Demonstrates `tokio::sync::watch`: multiple subscribers track only the latest
/// configuration value (and mark each update seen via `borrow_and_update`).
pub async fn run_watch_config_demo() -> (Vec<u32>, Vec<u32>) {
    let (tx, rx1) = watch::channel(1_u32);
    let rx2 = tx.subscribe();

    let spawn_watcher = |mut rx: watch::Receiver<u32>| {
        tokio::spawn(async move {
            let mut seen = vec![*rx.borrow_and_update()];
            while rx.changed().await.is_ok() {
                seen.push(*rx.borrow_and_update());
            }
            seen
        })
    };

    let t1 = spawn_watcher(rx1);
    let t2 = spawn_watcher(rx2);

    // Yield briefly so both watchers register, then push two updates and close.
    tokio::task::yield_now().await;
    tx.send_replace(2);
    tokio::task::yield_now().await;
    tx.send_replace(3);
    drop(tx);

    (t1.await.expect("t1"), t2.await.expect("t2"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn async_mpsc_and_oneshot_actor_round_trip() {
        let (handle, actor_task) = spawn_async_store(8);
        assert!(handle.set("mode", "fast").await);
        assert_eq!(handle.get("mode").await.as_deref(), Some("fast"));
        assert_eq!(handle.get("missing").await, None);

        // Dropping the last Sender closes the mailbox and lets the actor exit.
        drop(handle);
        assert_eq!(actor_task.await.expect("actor join"), 3);
    }

    #[tokio::test]
    async fn watch_channel_delivers_latest_value_to_all_subscribers() {
        let (seen1, seen2) = run_watch_config_demo().await;
        assert_eq!(seen1.first(), Some(&1));
        assert_eq!(seen1.last(), Some(&3));
        assert_eq!(seen2.first(), Some(&1));
        assert_eq!(seen2.last(), Some(&3));
    }
}
