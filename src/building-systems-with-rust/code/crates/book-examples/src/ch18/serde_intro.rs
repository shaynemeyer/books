//! 18.3 Serde and serialization frameworks.
//!
//! `serde_json::from_reader` requires `T: DeserializeOwned` (no borrowed
//! references into the input), so a struct borrowing `&'a str` will not
//! compile with `from_reader`:
//!
//! ```compile_fail
//! use serde::Deserialize;
//! use std::io::Cursor;
//!
//! #[derive(Deserialize)]
//! struct Borrowed<'a> {
//!     host: &'a str,
//! }
//!
//! fn load(bytes: &[u8]) -> Result<Borrowed<'_>, serde_json::Error> {
//!     serde_json::from_reader(Cursor::new(bytes))
//! }
//! ```

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::io::Read;

/// Configuration struct demonstrating common `serde` attributes for schema
/// stability and strict validation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct EngineConfig {
    pub data_dir: String,
    #[serde(default = "default_sync_interval_ms")]
    pub sync_interval_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_log_bytes: Option<u64>,
}

fn default_sync_interval_ms() -> u64 {
    250
}

/// Externally tagged (Serde's default) vs internally tagged enum layouts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum CommandFrame {
    Put { key: String, value: String },
    Delete { key: String },
    Compact,
}

/// Generic helper that loads any `DeserializeOwned` type from any `Read`
/// stream — works with files, sockets and byte cursors alike.
pub fn load_json_reader<T: DeserializeOwned>(reader: impl Read) -> Result<T, serde_json::Error> {
    serde_json::from_reader(reader)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn serde_defaults_skip_and_deny_unknown_fields() {
        let minimal = r#"{"data_dir":"/var/lib/kv"}"#;
        let cfg: EngineConfig = load_json_reader(Cursor::new(minimal.as_bytes())).unwrap();
        assert_eq!(cfg.data_dir, "/var/lib/kv");
        assert_eq!(cfg.sync_interval_ms, 250);
        assert_eq!(cfg.max_log_bytes, None);

        let serialized = serde_json::to_string(&cfg).unwrap();
        assert!(!serialized.contains("max_log_bytes"));

        let typo = r#"{"data_dir":"/tmp","sync_intervl_ms":100}"#;
        assert!(serde_json::from_str::<EngineConfig>(typo).is_err());
    }

    #[test]
    fn internally_tagged_enum_round_trips() {
        let cmd = CommandFrame::Put {
            key: "host".into(),
            value: "alpha".into(),
        };
        let json = serde_json::to_string(&cmd).unwrap();
        assert_eq!(json, r#"{"op":"put","key":"host","value":"alpha"}"#);
        let decoded: CommandFrame = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, cmd);

        let compact = serde_json::to_string(&CommandFrame::Compact).unwrap();
        assert_eq!(compact, r#"{"op":"compact"}"#);
    }
}
