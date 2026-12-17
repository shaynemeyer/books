//! Project B, the key-value store, as the tools `kv_get`, `kv_list` and `kv_put`.

use super::{count, text};
use crate::mcp::{CallToolResult, ToolRegistry, ToolSpec};
use crate::validate::InputSchema;
use kvstore::{KvEngine, LogError, SyncMode};
use serde_json::json;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// The longest value returned to a client. It ends up in the model's context.
const MAX_VALUE_BYTES: usize = 16 * 1024;

/// One store, shared by every tool. It's empty after [`Store::close`].
pub struct Store(Mutex<Option<KvEngine>>);

impl Store {
    pub fn open(dir: &Path) -> Result<Self, LogError> {
        let engine = KvEngine::open(dir, SyncMode::Data)?;
        Ok(Self(Mutex::new(Some(engine))))
    }

    /// Runs `work` while holding the lock, so keep it short.
    pub fn with<T>(
        &self,
        work: impl FnOnce(&mut KvEngine) -> Result<T, LogError>,
    ) -> Result<T, String> {
        let mut guard = self.0.lock().map_err(|_| "the store is unavailable")?;
        let engine = guard.as_mut().ok_or("the store is closed")?;
        work(engine).map_err(|error| error.to_string())
    }

    /// Syncs the store and reports any error, which dropping it could not do.
    pub fn close(&self) -> Result<(), String> {
        let mut guard = self.0.lock().map_err(|_| "the store is unavailable")?;
        let engine = guard.take().ok_or("the store is closed")?;
        engine.close().map_err(|error| error.to_string())
    }
}

pub fn register(tools: &mut ToolRegistry, store: &Arc<Store>) {
    let shared = Arc::clone(store);
    tools.register_cancellable(
        ToolSpec {
            name: "kv_get",
            description: "Returns the value stored under a key.",
            schema: InputSchema::strict().string_field("key", "The exact key", 1, 1024, true),
            read_only: true,
        },
        move |args, _| {
            let key = text(&args, "key").unwrap_or_default();
            let value = shared
                .with(|engine| engine.get(key.as_bytes()))?
                .ok_or_else(|| format!("no value for key `{key}`; `kv_list` shows the keys"))?;
            if value.len() > MAX_VALUE_BYTES {
                return Err(format!("the value has {} bytes, too many", value.len()));
            }
            let value = String::from_utf8(value).map_err(|_| "the value isn't text")?;
            Ok(CallToolResult::text(value))
        },
    );

    let shared = Arc::clone(store);
    tools.register_cancellable(
        ToolSpec {
            name: "kv_list",
            description: "Lists the keys in the store in order, optionally only those with a prefix.",
            schema: InputSchema::strict()
                .string_field("prefix", "Only keys that start with this", 0, 1024, false)
                .integer_field("limit", "Most keys to return (default 50)", 1, 500, false),
            read_only: true,
        },
        move |args, _| {
            let prefix = text(&args, "prefix").unwrap_or_default().as_bytes();
            let mut keys: Vec<String> = shared.with(|engine| {
                let matching = engine.keys().filter(|key| key.starts_with(prefix));
                Ok(matching
                    .map(|key| String::from_utf8_lossy(key).into_owned())
                    .collect())
            })?;
            keys.sort_unstable();
            let total = keys.len();
            keys.truncate(count(&args, "limit", 50));
            Ok(CallToolResult::json(json!({ "total": total, "keys": keys })))
        },
    );

    let shared = Arc::clone(store);
    tools.register_cancellable(
        ToolSpec {
            name: "kv_put",
            description: "Stores a text value under a key, replacing any earlier value.",
            schema: InputSchema::strict()
                .string_field("key", "The key", 1, 1024, true)
                .string_field("value", "The text to store", 0, MAX_VALUE_BYTES, true),
            read_only: false,
        },
        move |args, _| {
            let key = text(&args, "key").unwrap_or_default();
            let value = text(&args, "value").unwrap_or_default();
            shared.with(|engine| engine.put(key.as_bytes(), value.as_bytes()))?;
            Ok(CallToolResult::text(format!("stored `{key}`")))
        },
    );
}
