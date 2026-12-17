#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::io::Write;
use std::process::{Command, Stdio};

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
    assert_eq!(by_id[&2]["result"]["tools"].as_array().unwrap().len(), 2);
    assert!(
        by_id[&3]["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("systems-rust-mcp")
    );
}
