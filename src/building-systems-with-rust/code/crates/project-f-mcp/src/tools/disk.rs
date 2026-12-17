//! Project C, the disk scanner, as the tool `disk_usage`.

use super::{count, text};
use crate::cancel::CancelFlag;
use crate::mcp::{CallToolResult, ToolRegistry, ToolSpec};
use crate::validate::InputSchema;
use diskmap::{ConfinedRoot, ScanControl, walk_dir_parallel_cancellable};
use serde_json::{Value, json};
use std::cmp::Reverse;

/// Threads for one scan. Several scans may run at the same time.
const WORKERS: usize = 4;

pub fn register(tools: &mut ToolRegistry, root: &ConfinedRoot) {
    let root = root.clone();
    tools.register_cancellable(
        ToolSpec {
            name: "disk_usage",
            description: "Measures the space used by a directory, and lists the directories \
                whose own files are largest.",
            schema: InputSchema::strict()
                .string_field(
                    "path",
                    "A directory, relative to the served one (default `.`)",
                    1,
                    1024,
                    false,
                )
                .integer_field(
                    "top",
                    "How many directories to list (default 10)",
                    1,
                    100,
                    false,
                ),
            read_only: true,
        },
        move |args, cancel| disk_usage(&root, &args, cancel),
    );
}

fn disk_usage(
    root: &ConfinedRoot,
    args: &Value,
    cancel: &CancelFlag,
) -> Result<CallToolResult, String> {
    let start = root
        .resolve_existing(text(args, "path").unwrap_or("."))
        .map_err(|error| error.to_string())?;
    let control = ScanControl::with_cancel_flag(cancel.shared());
    let scan = walk_dir_parallel_cancellable(&start, WORKERS, &control)
        .map_err(|error| error.to_string())?;
    if scan.cancelled {
        return Err("canceled".to_owned());
    }

    let mut dirs: Vec<_> = scan.per_dir.iter().collect();
    dirs.sort_by_key(|(_, dir)| Reverse(dir.deduplicated_physical_bytes));
    dirs.truncate(count(args, "top", 10));
    let largest: Vec<Value> = dirs
        .into_iter()
        .map(|(path, dir)| {
            let relative = path.strip_prefix(root.root()).unwrap_or(path);
            json!({
                "path": format!("./{}", relative.display()),
                "files": dir.files,
                "bytes_on_disk": dir.deduplicated_physical_bytes,
            })
        })
        .collect();
    Ok(CallToolResult::json(json!({
        "files": scan.report.files,
        "directories": scan.report.dirs,
        "bytes": scan.report.logical_bytes,
        "bytes_on_disk": scan.report.deduplicated_physical_bytes,
        "unreadable": scan.report.errors,
        "largest": largest,
    })))
}
