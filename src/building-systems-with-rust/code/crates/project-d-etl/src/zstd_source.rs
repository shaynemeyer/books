//! Chapter 26 integration: streaming `.csv.zst` and `.jsonl.zst` ETL sources
//! powered by Project E (`archive::Decoder`) with zero `unsafe` in Project D.

use std::io::{BufReader, Read};

use archive::Decoder;

use crate::error::EtlError;
use crate::jsonl::JsonlSource;
use crate::record::Record;
use crate::stage::{CsvLinesSource, Source};

/// Streams a Zstandard-compressed CSV archive into the ETL pipeline in constant memory.
pub struct ZstdCsvSource<R: Read + Send> {
    inner: CsvLinesSource<BufReader<Decoder<R>>>,
}

impl<R: Read + Send> ZstdCsvSource<R> {
    /// Wraps any compressed byte reader in Project E's `archive::Decoder` and parses CSV rows.
    pub fn new(reader: R) -> Result<Self, EtlError> {
        let decoder =
            Decoder::new(reader).map_err(|err| EtlError::Extract(format!("zstd init: {err}")))?;
        Ok(Self {
            inner: CsvLinesSource::new(BufReader::new(decoder)),
        })
    }
}

impl<R: Read + Send> Source for ZstdCsvSource<R> {
    fn next_record(&mut self) -> Option<Result<Record, EtlError>> {
        self.inner.next_record()
    }
}

/// Streams a Zstandard-compressed JSON Lines (`.jsonl.zst`) archive in constant memory.
pub struct ZstdJsonlSource<R: Read + Send> {
    inner: JsonlSource<BufReader<Decoder<R>>>,
}

impl<R: Read + Send> ZstdJsonlSource<R> {
    /// Wraps any compressed byte reader in Project E's `archive::Decoder` and parses JSONL rows.
    pub fn new(reader: R) -> Result<Self, EtlError> {
        let decoder =
            Decoder::new(reader).map_err(|err| EtlError::Extract(format!("zstd init: {err}")))?;
        Ok(Self {
            inner: JsonlSource::new(BufReader::new(decoder)),
        })
    }
}

impl<R: Read + Send> Source for ZstdJsonlSource<R> {
    fn next_record(&mut self) -> Option<Result<Record, EtlError>> {
        self.inner.next_record()
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;
    use crate::kv_sink::KvStoreSink;
    use crate::pipeline::{PipelineConfig, run_pipeline};
    use crate::stage::{FilterTransform, MemorySink, Transform};
    use kvstore::SyncMode;

    #[test]
    fn streams_zstd_jsonl_through_etl_into_project_b_kvstore() {
        let jsonl = "\
{\"id\":\"req-1\",\"service\":\"auth\",\"ok\":true}\n\
{\"id\":\"req-2\",\"service\":\"billing\",\"ok\":false}\n\
{\"id\":\"req-3\",\"service\":\"edge\",\"ok\":true}\n";
        let compressed = archive::compress_bytes(jsonl.as_bytes(), 3).unwrap();

        let source = ZstdJsonlSource::new(Cursor::new(compressed)).unwrap();
        let transforms: Vec<Box<dyn Transform>> =
            vec![Box::new(FilterTransform::new(|rec: &Record| {
                rec.get("ok").and_then(|v| v.as_bool()) == Some(true)
            }))];

        let dir = std::env::temp_dir().join(format!(
            "etl-zstd-kv-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let sink = KvStoreSink::open(&dir, SyncMode::Data, "id").unwrap();

        let (stats, sink) =
            run_pipeline(source, transforms, sink, PipelineConfig::default()).unwrap();
        assert_eq!(stats.extracted, 3);
        assert_eq!(stats.loaded, 2);

        // Verify Project B persisted both filtered rows from Project E's compressed archive.
        assert!(sink.engine().get(b"req-1").unwrap().is_some());
        assert!(sink.engine().get(b"req-2").unwrap().is_none());
        assert!(sink.engine().get(b"req-3").unwrap().is_some());
        sink.close().unwrap();

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn streams_zstd_csv_through_etl_into_memory_sink() {
        let csv = "id,role\n10,admin\n11,reader\n";
        let compressed = archive::compress_bytes(csv.as_bytes(), 3).unwrap();

        let source = ZstdCsvSource::new(Cursor::new(compressed)).unwrap();
        let (stats, sink) = run_pipeline(
            source,
            Vec::new(),
            MemorySink::new(),
            PipelineConfig::default(),
        )
        .unwrap();
        assert_eq!(stats.extracted, 2);
        assert_eq!(stats.loaded, 2);
        assert_eq!(sink.records().len(), 2);
    }
}
