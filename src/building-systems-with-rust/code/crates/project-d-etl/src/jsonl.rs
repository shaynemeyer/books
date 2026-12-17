//! Streaming JSON Lines (`.jsonl` / NDJSON) source for Project D (`etl`).
//!
//! Reads one JSON object per line using a single reusable `String` buffer so
//! peak memory depends only on the longest line, never the file size.

use crate::error::EtlError;
use crate::record::{Record, Value};
use crate::stage::Source;
use serde_json::Value as JsonValue;
use std::io::BufRead;

/// Streaming JSON Lines source reading from any [`BufRead`] + `Send` reader.
pub struct JsonlSource<R: BufRead + Send> {
    reader: R,
    line_buf: String,
    row_num: usize,
}

impl<R: BufRead + Send> JsonlSource<R> {
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            line_buf: String::new(),
            row_num: 0,
        }
    }
}

fn json_to_value(val: JsonValue) -> Value {
    match val {
        JsonValue::Null => Value::Null,
        JsonValue::Bool(b) => Value::Bool(b),
        JsonValue::Number(n) => {
            if let Some(i) = n.as_i64() {
                Value::Int(i)
            } else if let Some(f) = n.as_f64() {
                Value::Float(f)
            } else {
                Value::Text(n.to_string())
            }
        }
        JsonValue::String(s) => Value::Text(s),
        // Preserve nested JSON arrays/objects losslessly as compact JSON text.
        other => Value::Text(other.to_string()),
    }
}

impl<R: BufRead + Send> Source for JsonlSource<R> {
    fn next_record(&mut self) -> Option<Result<Record, EtlError>> {
        loop {
            self.line_buf.clear();
            match self.reader.read_line(&mut self.line_buf) {
                Ok(0) => return None,
                Ok(_) => {
                    self.row_num += 1;
                    let trimmed = self.line_buf.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let parsed: JsonValue = match serde_json::from_str(trimmed) {
                        Ok(v) => v,
                        Err(err) => {
                            return Some(Err(EtlError::Parse {
                                row: self.row_num,
                                message: err.to_string(),
                            }));
                        }
                    };
                    let JsonValue::Object(map) = parsed else {
                        return Some(Err(EtlError::Parse {
                            row: self.row_num,
                            message: "JSONL row must be a JSON object".to_owned(),
                        }));
                    };
                    let mut record = Record::new();
                    for (k, v) in map {
                        record.insert(k, json_to_value(v));
                    }
                    return Some(Ok(record));
                }
                Err(err) => return Some(Err(EtlError::Io(err))),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn streams_valid_jsonl_records_and_skips_blank_lines() {
        let input = r#"
{"service":"auth","status":200,"ok":true,"ratio":0.99}

{"service":"billing","status":503,"ok":false,"note":null}
"#;
        let mut src = JsonlSource::new(Cursor::new(input.as_bytes()));

        let r1 = src.next_record().unwrap().unwrap();
        assert_eq!(r1.get_str("service"), Some("auth"));
        assert_eq!(r1.get_int("status"), Some(200));
        assert_eq!(r1.get_bool("ok"), Some(true));
        assert_eq!(r1.get_float("ratio"), Some(0.99));

        let r2 = src.next_record().unwrap().unwrap();
        assert_eq!(r2.get_str("service"), Some("billing"));
        assert_eq!(r2.get_int("status"), Some(503));
        assert_eq!(r2.get_bool("ok"), Some(false));
        assert_eq!(r2.get("note"), Some(&Value::Null));

        assert!(src.next_record().is_none());
    }

    #[test]
    fn rejects_non_object_and_malformed_lines_with_row_numbers() {
        let bad_type = "{\"a\":1}\n[1, 2, 3]\n";
        let mut src = JsonlSource::new(Cursor::new(bad_type.as_bytes()));
        assert!(src.next_record().unwrap().is_ok());
        let err = src.next_record().unwrap().unwrap_err();
        assert!(matches!(err, EtlError::Parse { row: 2, .. }));

        let bad_json = "{not json\n";
        let mut src2 = JsonlSource::new(Cursor::new(bad_json.as_bytes()));
        let err2 = src2.next_record().unwrap().unwrap_err();
        assert!(matches!(err2, EtlError::Parse { row: 1, .. }));
    }
}
