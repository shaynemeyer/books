//! Section 24.5: Writing to a database (SQLite parameterized queries, transactions, batching).

use rusqlite::{Connection, Result, params};

/// Initializes an events table with WAL mode and `synchronous = NORMAL`.
pub fn init_events_db(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         CREATE TABLE IF NOT EXISTS events (
             id INTEGER PRIMARY KEY,
             service TEXT NOT NULL,
             latency_ms INTEGER NOT NULL CHECK (latency_ms >= 0)
         );",
    )
}

/// Inserts rows in explicit transactional batches using a cached parameterized statement.
///
/// Every chunk is atomic: if a row violates a constraint (such as `latency_ms < 0`),
/// dropping the uncommitted `Transaction` rolls back the entire failing batch.
pub fn insert_events_batched(
    conn: &mut Connection,
    rows: &[(i64, &str, i64)],
    batch_size: usize,
) -> Result<usize> {
    let mut batches = 0_usize;
    for chunk in rows.chunks(batch_size.max(1)) {
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare_cached(
                "INSERT INTO events (id, service, latency_ms) VALUES (?1, ?2, ?3)",
            )?;
            for &(id, service, latency_ms) in chunk {
                stmt.execute(params![id, service, latency_ms])?;
            }
        }
        tx.commit()?;
        batches += 1;
    }
    Ok(batches)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parameterized_insert_neutralizes_sql_injection() {
        let mut conn = Connection::open_in_memory().unwrap();
        init_events_db(&conn).unwrap();

        let hostile = "auth', 0); DROP TABLE events; --";
        let batches = insert_events_batched(&mut conn, &[(1, hostile, 12)], 10).unwrap();
        assert_eq!(batches, 1);

        let stored: String = conn
            .query_row("SELECT service FROM events WHERE id = ?1", [1], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(stored, hostile);
    }

    #[test]
    fn failing_batch_rolls_back_atomically_while_prior_batch_persists() {
        let mut conn = Connection::open_in_memory().unwrap();
        init_events_db(&conn).unwrap();

        // Batch 1 (rows 1..=2) succeeds; Batch 2 (rows 3..=4) fails CHECK(latency_ms >= 0) on row 4.
        let rows = [
            (1, "auth", 10),
            (2, "billing", 25),
            (3, "search", 15),
            (4, "bad", -5),
        ];
        assert!(insert_events_batched(&mut conn, &rows, 2).is_err());

        // Row 3 was rolled back along with Row 4; only Batch 1's 2 rows were committed.
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 2);
    }
}
