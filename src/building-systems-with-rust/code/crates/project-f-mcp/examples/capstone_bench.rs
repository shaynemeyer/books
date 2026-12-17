#![forbid(unsafe_code)]
//! The measurements in Chapter 33, as CSV. Build the servers first:
//!
//! ```text
//! cargo build --release -p project-f-mcp --bin mcp-server --example sdk_server
//! cargo run --release -p project-f-mcp --example capstone_bench
//! ```

use mcp::tools::Store;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const RUNS: usize = 7;
const ROWS: usize = 2_000;
const CALLS: u32 = 5_000;

fn median(mut run: impl FnMut() -> Duration) -> Duration {
    let mut times: Vec<_> = (0..RUNS).map(|_| run()).collect();
    times.sort();
    times[RUNS / 2]
}

/// Writes `ROWS` rows to a new store, syncing after every `batch` rows.
fn import(dir: &Path, batch: usize) -> Duration {
    let rows: Vec<_> = (0..ROWS)
        .map(|i| (format!("row:{i}").into_bytes(), vec![b'v'; 100]))
        .collect();
    let store = Store::open(dir).unwrap();
    let started = Instant::now();
    for rows in rows.chunks(batch) {
        store.with(|engine| engine.put_batch(rows)).unwrap();
    }
    let elapsed = started.elapsed();
    store.close().unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    elapsed
}

/// Calls a tool again and again, waiting for each reply, and returns the time of one call.
fn round_trip(mut server: Command, tool: &str, arguments: &str) -> Duration {
    let mut child = server
        .env("RUST_LOG", "off")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("build the servers first");
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    let hello = r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"bench","version":"0"}}}"#;
    writeln!(stdin, "{hello}").unwrap();
    stdout.read_line(&mut line).unwrap();
    writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","method":"notifications/initialized"}}"#
    )
    .unwrap();

    let started = Instant::now();
    for id in 1..=CALLS {
        let call = format!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/call","params":{{"name":"{tool}","arguments":{arguments}}}}}"#
        );
        writeln!(stdin, "{call}").unwrap();
        line.clear();
        stdout.read_line(&mut line).unwrap();
        assert!(line.contains(r#""text":"hi""#), "{line}");
    }
    let elapsed = started.elapsed();
    drop(stdin);
    child.wait().unwrap();
    elapsed / CALLS
}

fn main() {
    let dir = std::env::temp_dir().join(format!("capstone-bench-{}", std::process::id()));
    println!("case,micros");
    for batch in [1, 16, 256] {
        let per_row = median(|| import(&dir, batch)) / ROWS as u32;
        println!(
            "import batch {batch},{:.1}",
            per_row.as_secs_f64() * 1_000_000.0
        );
    }

    let store = Store::open(&dir).unwrap();
    store.with(|engine| engine.put(b"k", b"hi")).unwrap();
    store.close().unwrap();
    let exe = std::env::current_exe().unwrap();
    let examples = exe.parent().unwrap();
    let ours = || {
        let mut server = Command::new(examples.with_file_name("mcp-server"));
        server.arg("--data").arg(&dir);
        server
    };
    let sdk = || {
        let mut server = Command::new(examples.join("sdk_server"));
        server.arg(&dir);
        server
    };
    for (tool, arguments) in [
        ("echo", r#"{"message":"hi"}"#),
        ("kv_get", r#"{"key":"k"}"#),
    ] {
        let time = median(|| round_trip(ours(), tool, arguments));
        println!("ours {tool},{:.1}", time.as_secs_f64() * 1_000_000.0);
        let time = median(|| round_trip(sdk(), tool, arguments));
        println!("sdk {tool},{:.1}", time.as_secs_f64() * 1_000_000.0);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
