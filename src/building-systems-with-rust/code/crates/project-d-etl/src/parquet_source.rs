//! Streaming Apache Parquet source for Project D (`etl`).
//!
//! Reads a Parquet file one row group at a time using `parquet::file::reader::SerializedFileReader`
//! so memory stays bounded by a single row group rather than the full dataset.

use crate::error::EtlError;
use crate::record::{Record, Value};
use crate::stage::Source;
use parquet::file::reader::{ChunkReader, FileReader, SerializedFileReader};
use parquet::record::Field;
use std::collections::VecDeque;
use std::fs::File;
use std::path::Path;

/// Streaming Apache Parquet [`Source`] reading one row group at a time.
pub struct ParquetSource {
    reader: Box<dyn FileReader>,
    next_row_group: usize,
    total_row_groups: usize,
    buffer: VecDeque<Record>,
}

impl ParquetSource {
    /// Opens a Parquet file from disk for streaming row-group-by-row-group extraction.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, EtlError> {
        let file = File::open(path)?;
        Self::from_chunk_reader(file)
    }

    /// Creates a streaming Parquet source from any [`ChunkReader`] (such as `File` or `Bytes`).
    pub fn from_chunk_reader<R: ChunkReader + 'static>(chunk_reader: R) -> Result<Self, EtlError> {
        let reader = SerializedFileReader::new(chunk_reader)
            .map_err(|e| EtlError::Extract(format!("failed to open Parquet file: {e}")))?;
        let total_row_groups = reader.num_row_groups();
        Ok(Self {
            reader: Box::new(reader),
            next_row_group: 0,
            total_row_groups,
            buffer: VecDeque::new(),
        })
    }

    /// Number of row groups advertised in the Parquet footer metadata.
    pub fn num_row_groups(&self) -> usize {
        self.total_row_groups
    }

    fn load_next_row_group(&mut self) -> Result<bool, EtlError> {
        while self.next_row_group < self.total_row_groups {
            let rg_idx = self.next_row_group;
            self.next_row_group += 1;

            let rg = self
                .reader
                .get_row_group(rg_idx)
                .map_err(|e| EtlError::Extract(format!("row group {rg_idx}: {e}")))?;
            let iter = rg
                .get_row_iter(None)
                .map_err(|e| EtlError::Extract(format!("row group {rg_idx} iter: {e}")))?;

            for row_res in iter {
                let row = row_res
                    .map_err(|e| EtlError::Extract(format!("row group {rg_idx} decode: {e}")))?;
                let mut rec = Record::new();
                for (name, field) in row.into_columns() {
                    rec.insert(name, parquet_field_to_value(field));
                }
                self.buffer.push_back(rec);
            }

            if !self.buffer.is_empty() {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

fn parquet_field_to_value(field: Field) -> Value {
    match field {
        Field::Null => Value::Null,
        Field::Bool(b) => Value::Bool(b),
        Field::Byte(n) => Value::Int(i64::from(n)),
        Field::Short(n) => Value::Int(i64::from(n)),
        Field::Int(n) => Value::Int(i64::from(n)),
        Field::Long(n) => Value::Int(n),
        Field::UByte(n) => Value::Int(i64::from(n)),
        Field::UShort(n) => Value::Int(i64::from(n)),
        Field::UInt(n) => Value::Int(i64::from(n)),
        Field::ULong(n) => i64::try_from(n).map_or_else(|_| Value::Text(n.to_string()), Value::Int),
        Field::Float(n) => Value::Float(f64::from(n)),
        Field::Double(n) => Value::Float(n),
        Field::Str(s) => Value::Text(s),
        Field::Bytes(b) => Value::Text(String::from_utf8_lossy(b.data()).into_owned()),
        other => Value::Text(other.to_string()),
    }
}

impl Source for ParquetSource {
    fn next_record(&mut self) -> Option<Result<Record, EtlError>> {
        if let Some(rec) = self.buffer.pop_front() {
            return Some(Ok(rec));
        }
        match self.load_next_row_group() {
            Ok(true) => self.buffer.pop_front().map(Ok),
            Ok(false) => None,
            Err(err) => Some(Err(err)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::{PipelineConfig, run_pipeline};
    use crate::stage::{FilterTransform, MemorySink, Transform};
    use parquet::basic::Compression;
    use parquet::data_type::{ByteArray, ByteArrayType, Int64Type};
    use parquet::file::properties::WriterProperties;
    use parquet::file::writer::SerializedFileWriter;
    use parquet::schema::parser::parse_message_type;
    use std::sync::Arc;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn write_test_parquet(path: &Path, groups: &[(&[&str], &[i64])]) {
        let schema_str = "
            message metrics {
                REQUIRED BINARY service (UTF8);
                REQUIRED INT64 latency_ms;
            }
        ";
        let schema = Arc::new(parse_message_type(schema_str).unwrap());
        let props = Arc::new(
            WriterProperties::builder()
                .set_compression(Compression::SNAPPY)
                .build(),
        );
        let file = File::create(path).unwrap();
        let mut writer = SerializedFileWriter::new(file, schema, props).unwrap();

        for (services, latencies) in groups {
            let mut rg_writer = writer.next_row_group().unwrap();

            // Column 0: service (UTF8)
            {
                let mut col_writer = rg_writer.next_column().unwrap().unwrap();
                let values: Vec<ByteArray> = services.iter().map(|&s| ByteArray::from(s)).collect();
                col_writer
                    .typed::<ByteArrayType>()
                    .write_batch(&values, None, None)
                    .unwrap();
                col_writer.close().unwrap();
            }

            // Column 1: latency_ms (INT64)
            {
                let mut col_writer = rg_writer.next_column().unwrap().unwrap();
                col_writer
                    .typed::<Int64Type>()
                    .write_batch(latencies, None, None)
                    .unwrap();
                col_writer.close().unwrap();
            }

            rg_writer.close().unwrap();
        }
        writer.close().unwrap();
    }

    #[test]
    fn streams_multi_row_group_snappy_parquet_through_pipeline() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "etl_parquet_test_{}_{}.parquet",
            std::process::id(),
            nanos
        ));

        write_test_parquet(
            &path,
            &[
                (&["auth", "billing"], &[14, 320]),
                (&["search", "billing"], &[22, 480]),
            ],
        );

        let source = ParquetSource::open(&path).unwrap();
        assert_eq!(source.num_row_groups(), 2);

        let transforms: Vec<Box<dyn Transform>> = vec![Box::new(FilterTransform::new(|r| {
            r.get_int("latency_ms").unwrap_or(0) >= 100
        }))];

        let (stats, sink) = run_pipeline(
            source,
            transforms,
            MemorySink::new(),
            PipelineConfig {
                channel_capacity: 2,
            },
        )
        .unwrap();

        let _ = std::fs::remove_file(&path);

        assert_eq!(stats.extracted, 4);
        assert_eq!(stats.filtered_out, 2);
        assert_eq!(stats.loaded, 2);
        assert_eq!(sink.records()[0].get_str("service"), Some("billing"));
        assert_eq!(sink.records()[0].get_int("latency_ms"), Some(320));
        assert_eq!(sink.records()[1].get_int("latency_ms"), Some(480));
    }
}
