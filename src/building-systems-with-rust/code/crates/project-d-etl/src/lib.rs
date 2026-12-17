//! Project D: a constant-memory streaming ETL pipeline (`etl`).
//!
//! Chapter 21 launches Project D with typed [`Record`]s, trait-based
//! [`Source`], [`Transform`] and [`Sink`] stages, and [`run_pipeline`] wiring
//! Extract -> Transform -> Load across bounded `crossbeam-channel` queues with
//! automatic backpressure and zero-deadlock error teardown.
//!
//! Chapter 24 completes Project D with streaming CSV, JSON Lines
//! ([`JsonlSource`]), and Apache Parquet ([`ParquetSource`]) sources feeding
//! batched parameterized SQLite ([`SqliteSink`]) and Project B
//! ([`KvStoreSink`]) sinks in constant memory.

#![forbid(unsafe_code)]

pub mod columnar;
pub mod error;
pub mod jsonl;
pub mod kv_sink;
pub mod parquet_source;
pub mod pipeline;
pub mod record;
pub mod sqlite_sink;
pub mod stage;
pub mod zstd_source;

pub use columnar::{ColumnarBatch, MetricRow, sum_latency_aos};
pub use error::EtlError;
pub use jsonl::JsonlSource;
pub use kv_sink::{KvStoreSink, encode_row};
pub use parquet_source::ParquetSource;
pub use pipeline::{PipelineConfig, PipelineStats, run_pipeline, run_pipeline_batched};
pub use record::{Record, Value};
pub use sqlite_sink::{SqliteSink, SqliteSinkConfig, validate_identifier};
pub use stage::{
    CountingSink, CsvLinesSource, FilterTransform, MapTransform, MemorySink, Sink, Source,
    Transform, VecSource,
};
pub use zstd_source::{ZstdCsvSource, ZstdJsonlSource};
