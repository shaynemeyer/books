//! Structured errors for Project D (`etl`).

use thiserror::Error;

/// Errors that can occur in any stage of the ETL pipeline.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum EtlError {
    /// Failed while reading or extracting a record from the [`crate::Source`].
    #[error("extract error: {0}")]
    Extract(String),
    /// Failed while parsing a record (for example, malformed CSV columns).
    #[error("parse error on row {row}: {message}")]
    Parse { row: usize, message: String },
    /// Failed while transforming a record in a [`crate::Transform`] stage.
    #[error("transform error: {0}")]
    Transform(String),
    /// Failed while writing or flushing a [`crate::Sink`].
    #[error("load error: {0}")]
    Load(String),
    /// Underlying I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
