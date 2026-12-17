#![forbid(unsafe_code)]
//! Projects B, C and D as MCP tools (Chapter 33).
//!
//! Each tool exists only if the person who starts the server allows it: `--data` adds the
//! store's tools, `--root` adds the disk scanner, and the import needs both.

pub mod disk;
pub mod import;
pub mod store;

pub use store::Store;

use crate::mcp::ToolRegistry;
use diskmap::ConfinedRoot;
use serde_json::Value;
use std::sync::Arc;

pub fn register(tools: &mut ToolRegistry, store: Option<&Arc<Store>>, root: Option<&ConfinedRoot>) {
    if let Some(store) = store {
        store::register(tools, store);
    }
    if let Some(root) = root {
        disk::register(tools, root);
    }
    if let (Some(store), Some(root)) = (store, root) {
        import::register(tools, store, root);
    }
}

/// A string argument. The schema has checked the required ones before a tool runs.
fn text<'a>(args: &'a Value, name: &str) -> Option<&'a str> {
    args.get(name)?.as_str()
}

fn count(args: &Value, name: &str, default: usize) -> usize {
    let value = args.get(name).and_then(Value::as_u64);
    value.map_or(default, |n| n as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cancel::CancelFlag;
    use serde_json::json;
    use std::fs;

    /// The scan and the import both stop at the flag, and the import keeps no partial batch.
    #[test]
    fn real_tools_stop_when_canceled() {
        let dir = std::env::temp_dir().join(format!("mcp-tools-{}", std::process::id()));
        fs::create_dir_all(dir.join("root")).unwrap();
        fs::write(dir.join("root/rows.csv"), "id\n1\n2\n").unwrap();
        let store = Arc::new(Store::open(&dir.join("data")).unwrap());
        let root = ConfinedRoot::new(dir.join("root")).unwrap();
        let mut tools = ToolRegistry::new();
        register(&mut tools, Some(&store), Some(&root));

        let canceled = CancelFlag::default();
        canceled.cancel();
        let import = json!({"path": "rows.csv", "key_field": "id"});
        for (tool, args) in [("disk_usage", json!({})), ("import_file", import.clone())] {
            let error = tools.call(tool, args, &canceled).unwrap().unwrap_err();
            assert!(error.contains("canceled"), "{error}");
        }
        assert_eq!(store.with(|engine| Ok(engine.len())), Ok(0));

        let done = tools.call("import_file", import, &CancelFlag::default());
        assert!(done.unwrap().is_ok());
        assert_eq!(store.with(|engine| Ok(engine.len())), Ok(2));
        store.close().unwrap();
        assert!(store.with(|engine| Ok(engine.len())).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn tools_exist_only_for_what_was_shared() {
        let mut tools = ToolRegistry::new();
        register(&mut tools, None, None);
        assert!(tools.definitions().is_empty());
        let root = ConfinedRoot::new(std::env::temp_dir()).unwrap();
        register(&mut tools, None, Some(&root));
        let names: Vec<_> = tools.definitions().into_iter().map(|t| t.name).collect();
        assert_eq!(names, ["disk_usage"]);
    }
}
