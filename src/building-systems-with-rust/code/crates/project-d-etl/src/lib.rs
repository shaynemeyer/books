//! Project D: a constant-memory streaming ETL pipeline (`etl`).
//!
//! Chapter 21 launches Project D with typed [`Record`]s, trait-based
//! [`Source`], [`Transform`] and [`Sink`] stages, and [`run_pipeline`] wiring
//! Extract -> Transform -> Load across bounded `crossbeam-channel` queues with
//! automatic backpressure and zero-deadlock error teardown.
//!
//! Chapter 24 completes Project D with CSV/JSONL/Parquet streaming sources and
//! batched SQLite / Project B (`kvstore`) sinks.

#![forbid(unsafe_code)]

pub mod error;
pub mod pipeline;
pub mod record;
pub mod stage;

pub use error::EtlError;
pub use pipeline::{PipelineConfig, PipelineStats, run_pipeline};
pub use record::{Record, Value};
pub use stage::{
    CountingSink, CsvLinesSource, FilterTransform, MapTransform, MemorySink, Sink, Source,
    Transform, VecSource,
};
