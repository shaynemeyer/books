#![forbid(unsafe_code)]
//! Projects B, C and D through the finished server, called by the official Rust SDK's client
//! (Chapter 33). The SDK wasn't written by us, so it also checks our reading of the protocol.

use rmcp::model::{CallToolRequestParams, CallToolResult, ProtocolVersion};
use rmcp::service::RunningService;
use rmcp::transport::TokioChildProcess;
use rmcp::{ClientLifecycleMode, ClientServiceExt, RoleClient};
use serde_json::{Value, json};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

const SERVER: &str = env!("CARGO_BIN_EXE_mcp-server");

type Client = RunningService<RoleClient, ()>;

/// A fresh directory with files to scan and import, deleted at the end of the test.
struct Files(PathBuf);

impl Files {
    fn new(test: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("mcp-{test}-{}", std::process::id()));
        fs::create_dir_all(dir.join("root/logs")).unwrap();
        fs::write(dir.join("root/logs/app.log"), vec![b'x'; 10_000]).unwrap();
        fs::write(
            dir.join("root/requests.csv"),
            "id,service,ms\nr1,auth,14\nr2,billing,320\n",
        )
        .unwrap();
        fs::write(dir.join("secret.csv"), "id\nhidden\n").unwrap();
        Self(dir)
    }

    fn server(&self) -> Command {
        let mut command = Command::new(SERVER);
        command
            .arg("--root")
            .arg(self.0.join("root"))
            .arg("--data")
            .arg(self.0.join("data"));
        command
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

async fn connect(files: &Files, mode: ClientLifecycleMode) -> Client {
    let command = tokio::process::Command::from(files.server());
    let transport = TokioChildProcess::new(command).unwrap();
    ().serve_with_lifecycle(transport, mode).await.unwrap()
}

async fn call(client: &Client, tool: &'static str, args: Value) -> CallToolResult {
    let args = args.as_object().unwrap().clone();
    let params = CallToolRequestParams::new(tool).with_arguments(args);
    client.call_tool(params).await.unwrap()
}

fn text(result: &CallToolResult) -> &str {
    &result.content[0].as_text().unwrap().text
}

/// Uses every project, and returns the number of tools.
async fn tour(files: &Files, mode: ClientLifecycleMode) -> usize {
    let client = connect(files, mode).await;
    let tools = client.list_all_tools().await.unwrap();

    let args = json!({"path": "requests.csv", "key_field": "id", "prefix": "req:"});
    let imported = call(&client, "import_file", args).await;
    assert_eq!(imported.structured_content, Some(json!({"rows": 2})));

    let keys = call(&client, "kv_list", json!({"prefix": "req:"})).await;
    let expected = json!({"total": 2, "keys": ["req:r1", "req:r2"]});
    assert_eq!(keys.structured_content, Some(expected));

    let row = call(&client, "kv_get", json!({"key": "req:r2"})).await;
    let row: Value = serde_json::from_str(text(&row)).unwrap();
    assert_eq!(row, json!({"id": "r2", "service": "billing", "ms": 320}));

    let usage = call(&client, "disk_usage", json!({})).await;
    let usage = usage.structured_content.unwrap();
    assert_eq!(usage["files"], 2);
    assert_eq!(
        Path::new(usage["largest"][0]["path"].as_str().unwrap()),
        Path::new("./logs")
    );

    client.cancel().await.unwrap();
    tools.len()
}

#[tokio::test]
async fn a_client_of_either_era_can_use_every_project() {
    let files = Files::new("eras");
    assert_eq!(tour(&files, ClientLifecycleMode::Initialize).await, 8);
    let modern = ClientLifecycleMode::Discover {
        preferred_versions: vec![ProtocolVersion::V_2026_07_28],
    };
    assert_eq!(tour(&files, modern).await, 8);
}

#[tokio::test]
async fn mistakes_come_back_as_errors_that_a_model_can_read() {
    let files = Files::new("mistakes");
    let client = connect(&files, ClientLifecycleMode::Initialize).await;
    let outside = json!({"path": "../secret.csv", "key_field": "id"});
    let no_column = json!({"path": "requests.csv", "key_field": "nope"});
    for (tool, args, expected) in [
        ("import_file", outside, "escapes"),
        ("import_file", no_column, "key field `nope`"),
        ("kv_get", json!({"key": "missing"}), "`kv_list` shows"),
        ("kv_put", json!({"key": "k"}), "missing required field"),
    ] {
        let result = call(&client, tool, args).await;
        assert_eq!(result.is_error, Some(true));
        assert!(text(&result).contains(expected), "{}", text(&result));
    }
    client.cancel().await.unwrap();
}

/// Sends one `kv_put` and waits for its reply, so the server has promised to keep the value.
fn put_and_wait(child: &mut Child) {
    let put = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": "kv_put", "arguments": {"key": "promised", "value": "kept"}}});
    writeln!(child.stdin.as_mut().unwrap(), "{put}").unwrap();
    let mut reply = String::new();
    let mut stdout = BufReader::new(child.stdout.as_mut().unwrap());
    stdout.read_line(&mut reply).unwrap();
    assert!(reply.contains("stored"), "{reply}");
}

#[tokio::test]
async fn a_killed_server_loses_nothing_that_it_confirmed() {
    let files = Files::new("killed");
    let mut command = files.server();
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    put_and_wait(&mut child);

    // While one server uses the store, a second one must refuse to start.
    let second = files.server().stdin(Stdio::null()).output().unwrap();
    assert!(!second.status.success());
    assert!(String::from_utf8_lossy(&second.stderr).contains("in use by another process"));

    child.kill().unwrap(); // SIGKILL on Unix, so nothing is closed or cleaned up.
    child.wait().unwrap();
    let client = connect(&files, ClientLifecycleMode::Initialize).await;
    let value = call(&client, "kv_get", json!({"key": "promised"})).await;
    assert_eq!(text(&value), "kept");
    client.cancel().await.unwrap();
}
