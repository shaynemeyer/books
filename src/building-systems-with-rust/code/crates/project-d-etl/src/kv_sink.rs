//! Project B (`kvstore`) [`Sink`] for Project D (`etl`).
//!
//! Connects Project D's streaming ETL pipeline directly to Project B's
//! crash-safe embedded key-value storage engine (`kvstore::KvEngine`), storing
//! each record under a configured key field with compact JSON-encoded fields.

use crate::error::EtlError;
use crate::record::{Record, Value};
use crate::stage::Sink;
use kvstore::{KvEngine, SyncMode};
use serde_json::{Map, Value as JsonValue};
use std::path::Path;

/// Streams ETL [`Record`]s directly into a Project B [`kvstore::KvEngine`].
pub struct KvStoreSink {
    engine: KvEngine,
    key_field: String,
    rows_written: u64,
}

impl KvStoreSink {
    /// Opens a [`KvEngine`] at `dir` and prepares to index incoming records by `key_field`.
    pub fn open(
        dir: impl AsRef<Path>,
        sync_mode: SyncMode,
        key_field: impl Into<String>,
    ) -> Result<Self, EtlError> {
        let engine = KvEngine::open(dir, sync_mode)
            .map_err(|e| EtlError::Load(format!("kvstore open failed: {e}")))?;
        Ok(Self::from_engine(engine, key_field))
    }

    /// Wraps an already-open [`KvEngine`].
    pub fn from_engine(engine: KvEngine, key_field: impl Into<String>) -> Self {
        Self {
            engine,
            key_field: key_field.into(),
            rows_written: 0,
        }
    }

    /// Number of records persisted to the key-value engine so far.
    pub fn rows_written(&self) -> u64 {
        self.rows_written
    }

    /// Borrows the underlying [`KvEngine`] (for point lookups after pipeline completion).
    pub fn engine(&self) -> &KvEngine {
        &self.engine
    }

    /// Explicitly closes and syncs the underlying [`KvEngine`], surfacing any durability
    /// error instead of swallowing it in `Drop` (Chapter 15 two-phase teardown).
    pub fn close(self) -> Result<(), EtlError> {
        self.engine
            .close()
            .map_err(|e| EtlError::Load(format!("kvstore close failed: {e}")))
    }
}

fn value_to_json(val: &Value) -> JsonValue {
    match val {
        Value::Null => JsonValue::Null,
        Value::Bool(b) => JsonValue::Bool(*b),
        Value::Int(n) => JsonValue::from(*n),
        Value::Float(f) => JsonValue::from(*f),
        Value::Text(s) => JsonValue::String(s.clone()),
    }
}

fn extract_key(record: &Record, key_field: &str) -> Result<String, EtlError> {
    match record.get(key_field) {
        Some(Value::Text(s)) if !s.is_empty() => Ok(s.clone()),
        Some(Value::Int(n)) => Ok(n.to_string()),
        Some(Value::Bool(b)) => Ok(b.to_string()),
        Some(Value::Float(f)) => Ok(f.to_string()),
        _ => Err(EtlError::Load(format!(
            "record missing non-null key field `{key_field}`"
        ))),
    }
}

/// Turns a record into the key and the JSON value that the store keeps for it.
pub fn encode_row(record: &Record, key_field: &str) -> Result<(String, Vec<u8>), EtlError> {
    let key = extract_key(record, key_field)?;
    let fields: Map<String, JsonValue> = record
        .fields()
        .iter()
        .map(|(name, value)| (name.clone(), value_to_json(value)))
        .collect();
    let payload = serde_json::to_vec(&fields)
        .map_err(|e| EtlError::Load(format!("JSON encode failed: {e}")))?;
    Ok((key, payload))
}

impl Sink for KvStoreSink {
    fn write(&mut self, record: Record) -> Result<(), EtlError> {
        let (key, payload) = encode_row(&record, &self.key_field)?;
        self.engine
            .put(key.as_bytes(), &payload)
            .map_err(|e| EtlError::Load(format!("kvstore put failed: {e}")))?;
        self.rows_written += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::{PipelineConfig, run_pipeline};
    use crate::stage::CsvLinesSource;
    use std::io::Cursor;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn csv_streams_into_project_b_kvstore_sink() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("etl_kvstore_sink_{}_{}", std::process::id(), nanos));

        let csv = "id,service,latency_ms\nreq-1,auth,14\nreq-2,billing,320\n";
        let sink = KvStoreSink::open(&dir, SyncMode::Data, "id").unwrap();

        let (stats, sink) = run_pipeline(
            CsvLinesSource::new(Cursor::new(csv.as_bytes())),
            Vec::new(),
            sink,
            PipelineConfig {
                channel_capacity: 4,
            },
        )
        .unwrap();

        assert_eq!(stats.loaded, 2);
        assert_eq!(sink.rows_written(), 2);

        let raw = sink.engine().get(b"req-2").unwrap().unwrap();
        let decoded: JsonValue = serde_json::from_slice(&raw).unwrap();
        assert_eq!(decoded["service"], "billing");
        assert_eq!(decoded["latency_ms"], 320);

        sink.close().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
