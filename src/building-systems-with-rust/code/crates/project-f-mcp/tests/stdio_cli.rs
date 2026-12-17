#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn mcp_server_binary_speaks_jsonrpc_over_stdio() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mcp-server"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn mcp-server");

    {
        let mut stdin = child.stdin.take().expect("stdin piped");
        let session = concat!(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"0.1"}}}"#,
            "\n",
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"server_info","arguments":{}}}"#,
            "\n"
        );
        stdin.write_all(session.as_bytes()).expect("write stdin");
    }

    let output = child.wait_with_output().expect("wait mcp-server");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).expect("valid utf-8 stdout");
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 3, "stdout lines: {lines:?}");

    // Concurrent workers may finish requests in any order; JSON-RPC 2.0 correlates
    // responses by `id` rather than arrival order.
    let mut by_id: BTreeMap<i64, serde_json::Value> = BTreeMap::new();
    for (idx, line) in lines.iter().enumerate() {
        let resp: serde_json::Value =
            serde_json::from_str(line).unwrap_or_else(|e| panic!("valid json {}: {e}", idx + 1));
        let id = resp["id"].as_i64().expect("integer response id");
        assert!(by_id.insert(id, resp).is_none(), "duplicate id {id}");
    }

    assert_eq!(by_id[&1]["result"]["protocolVersion"], "2025-11-25");
    assert_eq!(by_id[&2]["result"]["tools"].as_array().unwrap().len(), 3);
    assert!(
        by_id[&3]["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("systems-rust-mcp")
    );
}

/// Runs the server on `session` with JSON logs, and returns stdout and the parsed log lines.
fn run_with_json_logs(session: &str) -> (String, Vec<serde_json::Value>) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mcp-server"))
        .env("MCP_LOG_FORMAT", "json")
        .env("RUST_LOG", "trace")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn mcp-server");
    let mut stdin = child.stdin.take().expect("stdin piped");
    stdin.write_all(session.as_bytes()).expect("write stdin");
    drop(stdin);
    let output = child.wait_with_output().expect("wait mcp-server");
    let logs = String::from_utf8(output.stderr).expect("valid utf-8 stderr");
    let logs = logs
        .lines()
        .map(|line| serde_json::from_str(line).unwrap_or_else(|e| panic!("{e} in {line}")))
        .collect();
    (String::from_utf8(output.stdout).unwrap(), logs)
}

fn finished_request(logs: &[serde_json::Value]) -> &serde_json::Value {
    logs.iter()
        .find(|log| log["fields"]["message"] == "request finished")
        .expect("one event per request")
}

#[test]
fn logs_go_to_stderr_with_trace_id_and_without_arguments() {
    let (stdout, logs) = run_with_json_logs(concat!(
        r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"echo","arguments":{"message":"my secret"},"_meta":{"traceparent":"00-0af7651916cd43dd8448eb211c80319c-00f067aa0ba902b7-01"}}}"#,
        "\n"
    ));
    assert_eq!(stdout.lines().count(), 1, "only the reply: {stdout}");

    let span = &finished_request(&logs)["spans"][0];
    assert_eq!(span["gen_ai.tool.name"], "echo");
    assert_eq!(span["jsonrpc.request.id"], "7");
    assert_eq!(span["trace_id"], "0af7651916cd43dd8448eb211c80319c");
    assert!(
        logs.iter()
            .all(|log| !log.to_string().contains("my secret"))
    );
}

#[test]
fn client_text_cannot_forge_a_log_line_or_a_label() {
    // `run_with_json_logs` parses every line, so a forged line would already fail there.
    let (_, logs) = run_with_json_logs(concat!(
        r#"{"jsonrpc":"2.0","id":"a\nERROR forged","method":"evil\nmethod"}"#,
        "\n"
    ));
    let span = &finished_request(&logs)["spans"][0];
    assert_eq!(span["mcp.method.name"], "_OTHER");
    assert_eq!(span["rpc.status_code"], -32601);
}

/// MCP allows a client to ignore stderr. Once the pipe is full, a blocking write would
/// freeze the server.
#[test]
fn a_client_that_never_reads_stderr_still_gets_every_reply() {
    const REQUESTS: usize = 2_000;
    let mut child = Command::new(env!("CARGO_BIN_EXE_mcp-server"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn mcp-server");
    let mut stdin = child.stdin.take().expect("stdin piped");
    let stdout = child.stdout.take().expect("stdout piped");
    std::thread::spawn(move || {
        for id in 0..REQUESTS {
            let ping = format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"ping\"}}\n");
            if stdin.write_all(ping.as_bytes()).is_err() {
                return; // The server was killed below.
            }
        }
    });
    let (count_tx, count_rx) = mpsc::channel();
    std::thread::spawn(move || count_tx.send(BufReader::new(stdout).lines().count()));

    let replies = count_rx.recv_timeout(Duration::from_secs(20));
    child.kill().ok();
    child.wait().expect("wait mcp-server");
    assert_eq!(replies, Ok(REQUESTS));
}
