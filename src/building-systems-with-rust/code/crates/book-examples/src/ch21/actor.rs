//! Section 21.4: Actor pattern implementation with typed commands,
//! request-reply oneshot channels, an ergonomic handle facade, and clean shutdown.

use std::collections::HashMap;
use std::sync::mpsc::{self, SyncSender};
use std::thread::{self, JoinHandle};

enum MetricsCommand {
    Increment {
        key: String,
        delta: i64,
    },
    Get {
        key: String,
        reply: SyncSender<i64>,
    },
    Snapshot {
        reply: SyncSender<Vec<(String, i64)>>,
    },
    Shutdown {
        reply: SyncSender<()>,
    },
}

/// Cloneable client handle hiding the actor's bounded mailbox behind plain methods.
#[derive(Clone)]
pub struct MetricsHandle {
    tx: SyncSender<MetricsCommand>,
}

/// Owns the actor thread handle so the caller can join it deterministically on shutdown.
pub struct MetricsActor {
    handle: MetricsHandle,
    join: Option<JoinHandle<()>>,
}

impl MetricsActor {
    /// Spawns a dedicated thread that exclusively owns the `HashMap<String, i64>`
    /// (zero `Mutex`es!) and processes commands sequentially from a bounded mailbox.
    pub fn spawn(mailbox_capacity: usize) -> Self {
        let (tx, rx) = mpsc::sync_channel::<MetricsCommand>(mailbox_capacity.max(1));

        let join = thread::Builder::new()
            .name("metrics-actor".into())
            .spawn(move || {
                let mut counts: HashMap<String, i64> = HashMap::new();
                while let Ok(cmd) = rx.recv() {
                    match cmd {
                        MetricsCommand::Increment { key, delta } => {
                            *counts.entry(key).or_insert(0) += delta;
                        }
                        MetricsCommand::Get { key, reply } => {
                            let val = counts.get(&key).copied().unwrap_or(0);
                            let _ = reply.send(val);
                        }
                        MetricsCommand::Snapshot { reply } => {
                            let mut items: Vec<(String, i64)> =
                                counts.iter().map(|(k, &v)| (k.clone(), v)).collect();
                            items.sort_by(|a, b| a.0.cmp(&b.0));
                            let _ = reply.send(items);
                        }
                        MetricsCommand::Shutdown { reply } => {
                            let _ = reply.send(());
                            break;
                        }
                    }
                }
            })
            .expect("failed to spawn metrics actor");

        Self {
            handle: MetricsHandle { tx },
            join: Some(join),
        }
    }

    pub fn handle(&self) -> MetricsHandle {
        self.handle.clone()
    }

    /// Requests an orderly shutdown and joins the actor thread.
    pub fn shutdown(mut self) {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        let _ = self
            .handle
            .tx
            .send(MetricsCommand::Shutdown { reply: reply_tx });
        let _ = reply_rx.recv();
        if let Some(join) = self.join.take() {
            join.join().expect("metrics actor panicked");
        }
    }
}

impl Drop for MetricsActor {
    fn drop(&mut self) {
        if let Some(join) = self.join.take() {
            let (reply_tx, reply_rx) = mpsc::sync_channel(1);
            let _ = self
                .handle
                .tx
                .send(MetricsCommand::Shutdown { reply: reply_tx });
            let _ = reply_rx.recv();
            let _ = join.join();
        }
    }
}

impl MetricsHandle {
    pub fn increment(&self, key: impl Into<String>, delta: i64) -> bool {
        self.tx
            .send(MetricsCommand::Increment {
                key: key.into(),
                delta,
            })
            .is_ok()
    }

    pub fn get(&self, key: impl Into<String>) -> Option<i64> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        self.tx
            .send(MetricsCommand::Get {
                key: key.into(),
                reply: reply_tx,
            })
            .ok()?;
        reply_rx.recv().ok()
    }

    pub fn snapshot(&self) -> Option<Vec<(String, i64)>> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        self.tx
            .send(MetricsCommand::Snapshot { reply: reply_tx })
            .ok()?;
        reply_rx.recv().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actor_handles_concurrent_clients_with_zero_locks() {
        let actor = MetricsActor::spawn(16);

        thread::scope(|s| {
            for _ in 0..4 {
                let h = actor.handle();
                s.spawn(move || {
                    for _ in 0..50 {
                        assert!(h.increment("requests", 1));
                        assert!(h.increment("bytes", 128));
                    }
                });
            }
        });

        let h = actor.handle();
        assert_eq!(h.get("requests"), Some(200));
        assert_eq!(h.get("bytes"), Some(25_600));
        assert_eq!(h.get("missing"), Some(0));
        assert_eq!(
            h.snapshot(),
            Some(vec![
                ("bytes".to_owned(), 25_600),
                ("requests".to_owned(), 200),
            ])
        );

        actor.shutdown();
    }
}
