//! Batched, parameterized SQLite [`Sink`] for Project D (`etl`).
//!
//! Demonstrates the three rules of writing to an embedded database inside a
//! streaming pipeline:
//! 1. **Validate SQL identifiers** (`table`, `columns`) before constructing DDL/DML.
//! 2. **Bind every record value with `?1, ?2, ...` parameters** — never string interpolation.
//! 3. **Amortize `fsync` cost across explicit transactions** of `batch_size` rows so
//!    memory stays `O(batch_size)` while throughput scales by orders of magnitude.

use crate::error::EtlError;
use crate::record::{Record, Value};
use crate::stage::Sink;
use rusqlite::types::Value as SqlValue;
use rusqlite::{Connection, params_from_iter};
use std::path::Path;

/// Configuration for [`SqliteSink`].
#[derive(Debug, Clone)]
pub struct SqliteSinkConfig {
    /// Target SQLite table name (validated as an ASCII SQL identifier).
    pub table: String,
    /// Ordered list of record fields / SQLite columns to insert.
    pub columns: Vec<String>,
    /// Maximum number of rows buffered before committing a single SQLite transaction.
    pub batch_size: usize,
}

impl SqliteSinkConfig {
    pub fn new(table: impl Into<String>, columns: Vec<String>, batch_size: usize) -> Self {
        Self {
            table: table.into(),
            columns,
            batch_size: batch_size.max(1),
        }
    }
}

/// Validates that `name` is a safe ASCII SQL identifier (`[A-Za-z_][A-Za-z0-9_]*`).
///
/// Parameter placeholders (`?1, ?2`) protect *values*, never table or column names,
/// so identifiers from configuration must always be allow-listed before building SQL.
pub fn validate_identifier(name: &str) -> Result<(), EtlError> {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return Err(EtlError::Load("SQL identifier must not be empty".into()));
    };
    if !(first.is_ascii_alphabetic() || first == '_')
        || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(EtlError::Load(format!("invalid SQL identifier `{name}`")));
    }
    Ok(())
}

/// Constant-memory batched SQLite sink backed by `rusqlite` (bundled SQLite).
pub struct SqliteSink {
    conn: Connection,
    columns: Vec<String>,
    insert_sql: String,
    batch_size: usize,
    pending: Vec<Record>,
    batches_committed: u64,
    rows_committed: u64,
}

impl SqliteSink {
    /// Opens (or creates) a SQLite database at `path`, enables WAL mode and
    /// `synchronous = NORMAL`, and creates the target table if absent.
    pub fn open(path: impl AsRef<Path>, config: SqliteSinkConfig) -> Result<Self, EtlError> {
        let conn = Connection::open(path)
            .map_err(|e| EtlError::Load(format!("SQLite open failed: {e}")))?;
        Self::from_connection(conn, config)
    }

    /// Creates an in-memory SQLite sink (useful for fast unit tests).
    pub fn open_in_memory(config: SqliteSinkConfig) -> Result<Self, EtlError> {
        let conn = Connection::open_in_memory()
            .map_err(|e| EtlError::Load(format!("SQLite open_in_memory failed: {e}")))?;
        Self::from_connection(conn, config)
    }

    /// Wraps an existing [`rusqlite::Connection`], configures pragmas, and ensures the table exists.
    pub fn from_connection(conn: Connection, config: SqliteSinkConfig) -> Result<Self, EtlError> {
        validate_identifier(&config.table)?;
        if config.columns.is_empty() {
            return Err(EtlError::Load(
                "SqliteSink requires at least one column".into(),
            ));
        }
        for col in &config.columns {
            validate_identifier(col)?;
        }

        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA busy_timeout = 5000;",
        )
        .map_err(|e| EtlError::Load(format!("SQLite pragma failed: {e}")))?;

        let col_defs = config.columns.join(", ");
        let create_sql = format!("CREATE TABLE IF NOT EXISTS {} ({})", config.table, col_defs);
        conn.execute(&create_sql, [])
            .map_err(|e| EtlError::Load(format!("CREATE TABLE failed: {e}")))?;

        let placeholders: Vec<String> = (1..=config.columns.len())
            .map(|i| format!("?{i}"))
            .collect();
        let insert_sql = format!(
            "INSERT INTO {} ({}) VALUES ({})",
            config.table,
            config.columns.join(", "),
            placeholders.join(", ")
        );

        let batch_size = config.batch_size.max(1);
        Ok(Self {
            conn,
            columns: config.columns,
            insert_sql,
            batch_size,
            pending: Vec::with_capacity(batch_size),
            batches_committed: 0,
            rows_committed: 0,
        })
    }

    /// Number of committed SQLite transactions so far.
    pub fn batches_committed(&self) -> u64 {
        self.batches_committed
    }

    /// Total rows committed to SQLite so far.
    pub fn rows_committed(&self) -> u64 {
        self.rows_committed
    }

    /// Consumes the sink and returns the underlying SQLite [`Connection`].
    pub fn into_connection(self) -> Connection {
        self.conn
    }

    fn commit_batch(&mut self) -> Result<(), EtlError> {
        if self.pending.is_empty() {
            return Ok(());
        }

        let tx = self
            .conn
            .transaction()
            .map_err(|e| EtlError::Load(format!("BEGIN transaction failed: {e}")))?;
        {
            let mut stmt = tx
                .prepare_cached(&self.insert_sql)
                .map_err(|e| EtlError::Load(format!("prepare_cached failed: {e}")))?;

            let mut params = Vec::with_capacity(self.columns.len());
            for record in &self.pending {
                params.clear();
                for col in &self.columns {
                    params.push(record_value_to_sql(record.get(col)));
                }
                stmt.execute(params_from_iter(params.iter()))
                    .map_err(|e| EtlError::Load(format!("INSERT failed: {e}")))?;
            }
        }
        tx.commit()
            .map_err(|e| EtlError::Load(format!("COMMIT failed: {e}")))?;

        self.rows_committed += self.pending.len() as u64;
        self.batches_committed += 1;
        self.pending.clear();
        Ok(())
    }
}

fn record_value_to_sql(val: Option<&Value>) -> SqlValue {
    match val {
        None | Some(Value::Null) => SqlValue::Null,
        Some(Value::Bool(b)) => SqlValue::Integer(i64::from(*b)),
        Some(Value::Int(n)) => SqlValue::Integer(*n),
        Some(Value::Float(f)) => SqlValue::Real(*f),
        Some(Value::Text(s)) => SqlValue::Text(s.clone()),
    }
}

impl Sink for SqliteSink {
    fn write(&mut self, record: Record) -> Result<(), EtlError> {
        self.pending.push(record);
        if self.pending.len() >= self.batch_size {
            self.commit_batch()?;
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<(), EtlError> {
        self.commit_batch()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jsonl::JsonlSource;
    use crate::pipeline::{PipelineConfig, run_pipeline};
    use std::io::Cursor;

    #[test]
    fn jsonl_to_batched_sqlite_sink_is_injection_safe() {
        let jsonl = "\
{\"service\":\"auth\",\"latency_ms\":12,\"note\":\"normal\"}
{\"service\":\"billing\",\"latency_ms\":45,\"note\":\"'); DROP TABLE events; --\"}
{\"service\":\"search\",\"latency_ms\":19,\"note\":\"ok\"}
";
        let config = SqliteSinkConfig::new(
            "events",
            vec!["service".into(), "latency_ms".into(), "note".into()],
            2, // 3 rows -> 2 committed batches (2 + 1)
        );
        let sink = SqliteSink::open_in_memory(config).unwrap();

        let (stats, sink) = run_pipeline(
            JsonlSource::new(Cursor::new(jsonl.as_bytes())),
            Vec::new(),
            sink,
            PipelineConfig {
                channel_capacity: 4,
            },
        )
        .unwrap();

        assert_eq!(stats.loaded, 3);
        assert_eq!(sink.rows_committed(), 3);
        assert_eq!(sink.batches_committed(), 2);

        let conn = sink.into_connection();
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM events", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 3);

        // The injection payload was stored verbatim as plain text, not executed!
        let note: String = conn
            .query_row(
                "SELECT note FROM events WHERE service = ?1",
                ["billing"],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(note, "'); DROP TABLE events; --");
    }

    #[test]
    fn rejects_invalid_sql_identifiers() {
        let bad = SqliteSinkConfig::new("events; DROP TABLE users", vec!["a".into()], 10);
        assert!(SqliteSink::open_in_memory(bad).is_err());

        let bad_col = SqliteSinkConfig::new("events", vec!["1bad".into()], 10);
        assert!(SqliteSink::open_in_memory(bad_col).is_err());
    }
}
