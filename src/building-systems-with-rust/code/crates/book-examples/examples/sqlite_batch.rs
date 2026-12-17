//! Real-data SQLite batching benchmark for Chapter 24 (Section 24.5).
//!
//! Measures inserting `ROWS` records into an on-disk SQLite file across five
//! durability/batching configurations and emits CSV to stdout.
//!
//! Run with:
//!   cargo run --release --manifest-path src/building-systems-with-rust/code/Cargo.toml \
//!       -p book-examples --example sqlite_batch

use rusqlite::{Connection, params};
use std::fs;
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const ROWS: usize = 500;
const RUNS: usize = 7;

fn temp_db_path(tag: &str, run: usize) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "bswr_ch24_sqlite_{}_{}_{}_{}.db",
        tag,
        std::process::id(),
        run,
        nanos
    ))
}

fn cleanup_db(path: &PathBuf) {
    let _ = fs::remove_file(path);
    let mut wal = path.as_os_str().to_os_string();
    wal.push("-wal");
    let _ = fs::remove_file(wal);
    let mut shm = path.as_os_str().to_os_string();
    shm.push("-shm");
    let _ = fs::remove_file(shm);
}

fn measure_mode(tag: &str, pragmas: &str, batch_size: usize) -> f64 {
    let mut times_ms = Vec::with_capacity(RUNS);
    for run in 0..RUNS {
        let path = temp_db_path(tag, run);
        let mut conn = Connection::open(&path).unwrap();
        conn.execute_batch(pragmas).unwrap();
        conn.execute(
            "CREATE TABLE events (id INTEGER PRIMARY KEY, service TEXT NOT NULL, latency_ms INTEGER NOT NULL)",
            [],
        )
        .unwrap();

        let start = Instant::now();
        if batch_size == 0 {
            // Autocommit: every INSERT is its own implicit transaction + fsync.
            let mut stmt = conn
                .prepare("INSERT INTO events (id, service, latency_ms) VALUES (?1, ?2, ?3)")
                .unwrap();
            for i in 0..ROWS {
                stmt.execute(params![i as i64, "billing", (i % 500) as i64])
                    .unwrap();
            }
        } else {
            let mut i = 0;
            while i < ROWS {
                let end = (i + batch_size).min(ROWS);
                let tx = conn.transaction().unwrap();
                {
                    let mut stmt = tx
                        .prepare_cached(
                            "INSERT INTO events (id, service, latency_ms) VALUES (?1, ?2, ?3)",
                        )
                        .unwrap();
                    for row_id in i..end {
                        stmt.execute(params![row_id as i64, "billing", (row_id % 500) as i64])
                            .unwrap();
                    }
                }
                tx.commit().unwrap();
                i = end;
            }
        }
        let elapsed_ms = start.elapsed().as_secs_f64() * 1_000.0;
        drop(conn);
        cleanup_db(&path);
        times_ms.push(elapsed_ms);
    }

    times_ms.sort_by(|a, b| a.total_cmp(b));
    times_ms[RUNS / 2]
}

fn main() {
    let modes: [(&str, &str, &str, usize); 5] = [
        (
            "delete_autocommit",
            "DELETE + autocommit (1 row/tx)",
            "PRAGMA journal_mode = DELETE; PRAGMA synchronous = FULL;",
            0,
        ),
        (
            "wal_autocommit",
            "WAL + NORMAL (1 row/tx)",
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;",
            0,
        ),
        (
            "wal_batch_10",
            "WAL + NORMAL (10 rows/tx)",
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;",
            10,
        ),
        (
            "wal_batch_100",
            "WAL + NORMAL (100 rows/tx)",
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;",
            100,
        ),
        (
            "wal_batch_500",
            "WAL + NORMAL (500 rows/tx)",
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;",
            500,
        ),
    ];

    println!("id,label,rows,median_ms,rows_per_sec");
    for (id, label, pragmas, batch_size) in modes {
        let median_ms = measure_mode(id, pragmas, batch_size);
        let rows_per_sec = (ROWS as f64) / (median_ms / 1_000.0);
        println!("{id},{label},{ROWS},{median_ms:.3},{rows_per_sec:.0}");
    }
}
