//! Section 24.3: Hybrid sync/async architectures.

use rusqlite::Connection;
use std::thread;
use tokio::sync::{mpsc, oneshot};

enum DbCommand {
    Insert {
        key: String,
        value: i64,
        reply: oneshot::Sender<Result<(), String>>,
    },
    Get {
        key: String,
        reply: oneshot::Sender<Result<Option<i64>, String>>,
    },
}

/// Async handle to a dedicated synchronous SQLite worker thread.
///
/// Keeps the `!Sync` `rusqlite::Connection` confined to a single OS thread while
/// exposing a cloneable, backpressure-bounded async API to Tokio tasks.
#[derive(Clone)]
pub struct SqliteActor {
    tx: mpsc::Sender<DbCommand>,
}

impl SqliteActor {
    /// Spawns one dedicated OS thread owning an in-memory SQLite database.
    pub fn spawn_in_memory(queue_capacity: usize) -> Self {
        let (tx, mut rx) = mpsc::channel::<DbCommand>(queue_capacity.max(1));

        thread::Builder::new()
            .name("sqlite-actor".into())
            .spawn(move || {
                let conn = Connection::open_in_memory().expect("open in-memory SQLite");
                conn.execute(
                    "CREATE TABLE kv (k TEXT PRIMARY KEY, v INTEGER NOT NULL)",
                    [],
                )
                .expect("create kv table");

                // `blocking_recv()` parks this dedicated OS thread cleanly until work arrives.
                while let Some(cmd) = rx.blocking_recv() {
                    match cmd {
                        DbCommand::Insert { key, value, reply } => {
                            let res = conn
                                .execute(
                                    "INSERT OR REPLACE INTO kv (k, v) VALUES (?1, ?2)",
                                    (&key, value),
                                )
                                .map(|_| ())
                                .map_err(|e| e.to_string());
                            let _ = reply.send(res);
                        }
                        DbCommand::Get { key, reply } => {
                            let res =
                                conn.query_row("SELECT v FROM kv WHERE k = ?1", [&key], |r| {
                                    r.get(0)
                                });
                            let out = match res {
                                Ok(v) => Ok(Some(v)),
                                Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
                                Err(e) => Err(e.to_string()),
                            };
                            let _ = reply.send(out);
                        }
                    }
                }
            })
            .expect("spawn sqlite actor");

        Self { tx }
    }

    pub async fn insert(&self, key: impl Into<String>, value: i64) -> Result<(), String> {
        let (reply_tx, reply_rx) = oneshot::channel();
        self.tx
            .send(DbCommand::Insert {
                key: key.into(),
                value,
                reply: reply_tx,
            })
            .await
            .map_err(|_| "sqlite actor stopped".to_owned())?;
        reply_rx
            .await
            .map_err(|_| "sqlite actor dropped reply".to_owned())?
    }

    pub async fn get(&self, key: impl Into<String>) -> Result<Option<i64>, String> {
        let (reply_tx, reply_rx) = oneshot::channel();
        self.tx
            .send(DbCommand::Get {
                key: key.into(),
                reply: reply_tx,
            })
            .await
            .map_err(|_| "sqlite actor stopped".to_owned())?;
        reply_rx
            .await
            .map_err(|_| "sqlite actor dropped reply".to_owned())?
    }
}

/// Offloads a CPU-intensive closure onto a Rayon pool and awaits the result via `oneshot`.
pub async fn offload_to_rayon<F, R>(pool: &rayon::ThreadPool, work: F) -> Result<R, &'static str>
where
    F: FnOnce() -> R + Send + 'static,
    R: Send + 'static,
{
    let (tx, rx) = oneshot::channel();
    pool.spawn(move || {
        let _ = tx.send(work());
    });
    rx.await.map_err(|_| "rayon worker dropped result")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sqlite_actor_serves_concurrent_async_tasks_safely() {
        let db = SqliteActor::spawn_in_memory(16);

        let mut handles = Vec::new();
        for i in 0..20_i64 {
            let db = db.clone();
            handles.push(tokio::spawn(async move {
                db.insert(format!("k{i}"), i * 10).await.unwrap();
            }));
        }
        for h in handles {
            h.await.unwrap();
        }

        assert_eq!(db.get("k19").await.unwrap(), Some(190));
        assert_eq!(db.get("missing").await.unwrap(), None);
    }

    #[tokio::test]
    async fn rayon_oneshot_bridge_runs_cpu_work_off_tokio_workers() {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(2)
            .build()
            .unwrap();
        let sum = offload_to_rayon(&pool, || (1_u64..=1_000).sum::<u64>())
            .await
            .unwrap();
        assert_eq!(sum, 500_500);
    }

    #[test]
    fn sync_thread_can_call_handle_block_on_safely() {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let handle = rt.handle().clone();

        // Safe because this is an external OS thread, NOT a Tokio worker thread.
        let value = thread::spawn(move || handle.block_on(async { 42_u32 }))
            .join()
            .unwrap();
        assert_eq!(value, 42);
    }

    #[tokio::test]
    #[should_panic(expected = "Cannot start a runtime from within a runtime")]
    async fn calling_block_on_inside_tokio_worker_panics() {
        let handle = tokio::runtime::Handle::current();
        let _ = handle.block_on(async { 1_u32 });
    }
}
