//! Project D, the ETL pipeline, as the tool `import_file`. It writes to Project B.

use super::{Store, text};
use crate::cancel::CancelFlag;
use crate::mcp::{CallToolResult, ToolRegistry, ToolSpec};
use crate::validate::InputSchema;
use diskmap::ConfinedRoot;
use etl::{
    CsvLinesSource, EtlError, JsonlSource, PipelineConfig, Record, Sink, Source, encode_row,
    run_pipeline_batched,
};
use serde_json::{Value, json};
use std::fs::{self, File};
use std::io::BufReader;
use std::path::Path;
use std::sync::Arc;

const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// Rows written with one sync of the store's log.
const ROWS_PER_BATCH: usize = 256;

pub fn register(tools: &mut ToolRegistry, store: &Arc<Store>, root: &ConfinedRoot) {
    let (store, root) = (Arc::clone(store), root.clone());
    tools.register_cancellable(
        ToolSpec {
            name: "import_file",
            description: "Imports a .csv or .jsonl file into the store, one key for each row. \
                Importing the same file again replaces the same keys.",
            schema: InputSchema::strict()
                .string_field(
                    "path",
                    "The file, relative to the served directory",
                    1,
                    1024,
                    true,
                )
                .string_field("key_field", "The column to use as the key", 1, 128, true)
                .string_field("prefix", "Text to put before each key", 0, 128, false),
            read_only: false,
        },
        move |args, cancel| import_file(&store, &root, &args, cancel),
    );
}

fn import_file(
    store: &Store,
    root: &ConfinedRoot,
    args: &Value,
    cancel: &CancelFlag,
) -> Result<CallToolResult, String> {
    let path = root
        .resolve_existing(text(args, "path").unwrap_or_default())
        .map_err(|error| error.to_string())?;
    let sink = StoreSink {
        store,
        key_field: text(args, "key_field").unwrap_or_default(),
        prefix: text(args, "prefix").unwrap_or_default(),
        batch: Vec::with_capacity(ROWS_PER_BATCH),
    };
    let rows = load(&path, sink, cancel).map_err(|error| error.to_string())?;
    Ok(CallToolResult::json(json!({ "rows": rows })))
}

fn load(path: &Path, sink: StoreSink, cancel: &CancelFlag) -> Result<u64, EtlError> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() || metadata.len() > MAX_FILE_BYTES {
        let message = format!("not a regular file of at most {MAX_FILE_BYTES} bytes");
        return Err(EtlError::Extract(message));
    }
    let reader = BufReader::new(File::open(path)?);
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("csv") => run(CsvLinesSource::new(reader), sink, cancel),
        Some("jsonl") => run(JsonlSource::new(reader), sink, cancel),
        _ => Err(EtlError::Extract("expected a .csv or .jsonl file".into())),
    }
}

fn run(source: impl Source, sink: StoreSink, cancel: &CancelFlag) -> Result<u64, EtlError> {
    let source = CancellableSource { source, cancel };
    let config = PipelineConfig::default();
    let (stats, _) = run_pipeline_batched(source, Vec::new(), sink, config, ROWS_PER_BATCH)?;
    Ok(stats.loaded)
}

/// Stops the pipeline at its source. The later stages finish what they have, and then end.
struct CancellableSource<'a, S> {
    source: S,
    cancel: &'a CancelFlag,
}

impl<S: Source> Source for CancellableSource<'_, S> {
    fn next_record(&mut self) -> Option<Result<Record, EtlError>> {
        if self.cancel.is_cancelled() {
            return Some(Err(EtlError::Extract("canceled".into())));
        }
        self.source.next_record()
    }
}

/// Locks the store once for each batch, so other calls can use it during a long import.
struct StoreSink<'a> {
    store: &'a Store,
    key_field: &'a str,
    prefix: &'a str,
    batch: Vec<(Vec<u8>, Vec<u8>)>,
}

impl Sink for StoreSink<'_> {
    fn write(&mut self, record: Record) -> Result<(), EtlError> {
        let (key, value) = encode_row(&record, self.key_field)?;
        self.batch
            .push((format!("{}{key}", self.prefix).into_bytes(), value));
        if self.batch.len() == ROWS_PER_BATCH {
            self.flush()?;
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<(), EtlError> {
        self.store
            .with(|engine| engine.put_batch(&self.batch))
            .map_err(EtlError::Load)?;
        self.batch.clear();
        Ok(())
    }
}
