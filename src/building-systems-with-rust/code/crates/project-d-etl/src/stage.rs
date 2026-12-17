//! Trait-based Extract, Transform, and Load stages for Project D (`etl`).

use crate::error::EtlError;
use crate::record::{Record, Value};
use std::io::BufRead;

/// Produces [`Record`]s one at a time without buffering an entire input dataset.
pub trait Source: Send {
    /// Returns the next record, `None` at clean EOF, or `Some(Err(..))` on failure.
    fn next_record(&mut self) -> Option<Result<Record, EtlError>>;
}

/// Transforms or filters a [`Record`] in flight (`Ok(None)` drops the record).
pub trait Transform: Send {
    fn apply(&mut self, record: Record) -> Result<Option<Record>, EtlError>;
}

/// Consumes transformed [`Record`]s and flushes buffered output at pipeline end.
pub trait Sink: Send {
    fn write(&mut self, record: Record) -> Result<(), EtlError>;
    fn flush(&mut self) -> Result<(), EtlError> {
        Ok(())
    }
}

/// In-memory source backed by a `Vec<Record>` (useful for tests and small batches).
pub struct VecSource {
    iter: std::vec::IntoIter<Record>,
}

impl VecSource {
    pub fn new(records: Vec<Record>) -> Self {
        Self {
            iter: records.into_iter(),
        }
    }
}

impl Source for VecSource {
    fn next_record(&mut self) -> Option<Result<Record, EtlError>> {
        self.iter.next().map(Ok)
    }
}

/// Streaming line-by-line CSV source reading from any [`BufRead`] + `Send` reader.
///
/// The first non-empty line defines column headers; each subsequent line is parsed
/// on demand into a [`Record`] with integer inference where applicable.
pub struct CsvLinesSource<R: BufRead + Send> {
    reader: R,
    headers: Option<Vec<String>>,
    line_buf: String,
    row_num: usize,
}

impl<R: BufRead + Send> CsvLinesSource<R> {
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            headers: None,
            line_buf: String::new(),
            row_num: 0,
        }
    }

    fn fill_next_non_empty_line(&mut self) -> Result<bool, EtlError> {
        loop {
            self.line_buf.clear();
            let n = self.reader.read_line(&mut self.line_buf)?;
            if n == 0 {
                return Ok(false);
            }
            self.row_num += 1;
            let trimmed = self.line_buf.trim_end_matches(['\r', '\n']);
            if !trimmed.is_empty() {
                return Ok(true);
            }
        }
    }
}

impl<R: BufRead + Send> Source for CsvLinesSource<R> {
    fn next_record(&mut self) -> Option<Result<Record, EtlError>> {
        if self.headers.is_none() {
            match self.fill_next_non_empty_line() {
                Ok(true) => {
                    let header_line = self.line_buf.trim_end_matches(['\r', '\n']);
                    let cols: Vec<String> = header_line
                        .split(',')
                        .map(|s| s.trim().to_owned())
                        .collect();
                    self.headers = Some(cols);
                }
                Ok(false) => return None,
                Err(err) => return Some(Err(err)),
            }
        }

        match self.fill_next_non_empty_line() {
            Ok(true) => {}
            Ok(false) => return None,
            Err(err) => return Some(Err(err)),
        }

        let headers = self.headers.as_ref().expect("headers initialized above");
        let line = self.line_buf.trim_end_matches(['\r', '\n']);
        let mut rec = Record::new();
        let mut col_count = 0_usize;

        for raw in line.split(',').map(str::trim) {
            if let Some(name) = headers.get(col_count) {
                let val = if raw.is_empty() {
                    Value::Null
                } else if let Ok(n) = raw.parse::<i64>() {
                    Value::Int(n)
                } else {
                    Value::Text(raw.to_owned())
                };
                rec.insert(name.clone(), val);
            }
            col_count += 1;
        }

        if col_count != headers.len() {
            return Some(Err(EtlError::Parse {
                row: self.row_num,
                message: format!("expected {} columns, found {col_count}", headers.len()),
            }));
        }
        Some(Ok(rec))
    }
}

/// Drops records for which `predicate(&record)` returns `false`.
pub struct FilterTransform<F> {
    predicate: F,
}

impl<F> FilterTransform<F>
where
    F: FnMut(&Record) -> bool + Send,
{
    pub fn new(predicate: F) -> Self {
        Self { predicate }
    }
}

impl<F> Transform for FilterTransform<F>
where
    F: FnMut(&Record) -> bool + Send,
{
    fn apply(&mut self, record: Record) -> Result<Option<Record>, EtlError> {
        if (self.predicate)(&record) {
            Ok(Some(record))
        } else {
            Ok(None)
        }
    }
}

/// Transforms each surviving record in place using a closure.
pub struct MapTransform<F> {
    mapper: F,
}

impl<F> MapTransform<F>
where
    F: FnMut(Record) -> Result<Record, EtlError> + Send,
{
    pub fn new(mapper: F) -> Self {
        Self { mapper }
    }
}

impl<F> Transform for MapTransform<F>
where
    F: FnMut(Record) -> Result<Record, EtlError> + Send,
{
    fn apply(&mut self, record: Record) -> Result<Option<Record>, EtlError> {
        (self.mapper)(record).map(Some)
    }
}

/// Collects every loaded record in memory (for tests and small inspections).
#[derive(Default)]
pub struct MemorySink {
    records: Vec<Record>,
    flushed: bool,
}

impl MemorySink {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn records(&self) -> &[Record] {
        &self.records
    }

    pub fn is_flushed(&self) -> bool {
        self.flushed
    }
}

impl Sink for MemorySink {
    fn write(&mut self, record: Record) -> Result<(), EtlError> {
        self.records.push(record);
        Ok(())
    }

    fn flush(&mut self) -> Result<(), EtlError> {
        self.flushed = true;
        Ok(())
    }
}

/// Constant-memory sink that only counts records (useful for throughput & backpressure tests).
#[derive(Default)]
pub struct CountingSink {
    pub count: u64,
    pub flushed: bool,
}

impl Sink for CountingSink {
    fn write(&mut self, _record: Record) -> Result<(), EtlError> {
        self.count += 1;
        Ok(())
    }

    fn flush(&mut self) -> Result<(), EtlError> {
        self.flushed = true;
        Ok(())
    }
}
