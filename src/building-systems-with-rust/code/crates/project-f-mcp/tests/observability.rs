#![forbid(unsafe_code)]
//! What the log and the metrics say when a tool is slow or panics (Chapter 32).
//!
//! These tests share one global subscriber, so each one looks only at its own request id.

use mcp::{CallToolResult, McpServer, ServerLimits, ToolDefinition, serve_stdio_limited};
use serde_json::{Value, json};
use std::io::Write;
use std::sync::{Arc, Mutex, Once, mpsc};
use std::time::Duration;
use tokio::io::{AsyncWriteExt, BufReader};
use tokio::sync::watch;

static LOG: Mutex<Vec<u8>> = Mutex::new(Vec::new());
static INIT: Once = Once::new();

struct SharedLog;

impl Write for SharedLog {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        LOG.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The log events recorded inside the span of request `id`.
fn events_of_request(id: &str) -> Vec<Value> {
    let log = String::from_utf8(LOG.lock().unwrap().clone()).unwrap();
    log.lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|event| event["spans"][0]["jsonrpc.request.id"] == id)
        .collect()
}

fn server_with(name: &str, tool: impl Fn() + Send + Sync + 'static) -> Arc<McpServer> {
    INIT.call_once(|| {
        tracing_subscriber::fmt()
            .json()
            .with_writer(|| SharedLog)
            .init();
    });
    let mut server = McpServer::with_starter_tools();
    let definition = ToolDefinition {
        name: name.into(),
        description: "Test tool.".into(),
        input_schema: json!({ "type": "object" }),
        annotations: None,
    };
    server.tools_mut().register(definition, move |_| {
        tracing::info!("inside the tool");
        tool();
        Ok(CallToolResult::text("done"))
    });
    Arc::new(server)
}

/// Sends one `tools/call` and returns the replies as text.
async fn call(server: Arc<McpServer>, tool: &str, id: u32, timeout: Duration) -> String {
    let (mut client, input) = tokio::io::duplex(4096);
    let (output, mut replies) = tokio::io::duplex(4096);
    let request =
        json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": tool}});
    client
        .write_all(format!("{request}\n").as_bytes())
        .await
        .unwrap();
    drop(client);

    let limits = ServerLimits {
        request_timeout: timeout,
        ..ServerLimits::default()
    };
    let (_stop, mut stop) = watch::channel(false);
    serve_stdio_limited(BufReader::new(input), output, server, limits, &mut stop)
        .await
        .unwrap();
    let mut text = String::new();
    tokio::io::AsyncReadExt::read_to_string(&mut replies, &mut text)
        .await
        .unwrap();
    text
}

#[tokio::test]
async fn a_timed_out_handler_is_still_running_and_the_gauge_shows_it() {
    let (release, wait) = mpsc::channel::<()>();
    let wait = Mutex::new(wait);
    let server = server_with("stuck", move || {
        wait.lock().unwrap().recv().unwrap();
    });
    let reply = call(Arc::clone(&server), "stuck", 101, Duration::from_millis(20)).await;
    assert!(reply.contains(r#""code":504"#));

    // The client has its answer and nothing is in flight, but the thread is still busy.
    assert_eq!(server.metrics().in_flight.get(), 0);
    assert_eq!(server.metrics().handlers_running.get(), 1);

    release.send(()).unwrap();
    while server.metrics().handlers_running.get() > 0 {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    let messages: Vec<_> = events_of_request("101")
        .iter()
        .map(|event| event["fields"]["message"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        messages,
        [
            "inside the tool",
            "request failed",
            "handler finished after its request timed out"
        ]
    );
}

#[tokio::test]
async fn a_panic_is_detailed_in_the_log_but_not_in_the_reply() {
    let server = server_with("broken", || panic!("secret path /srv/db"));
    let reply = call(Arc::clone(&server), "broken", 202, Duration::from_secs(5)).await;
    assert!(reply.contains("-32603") && !reply.contains("secret path"));
    assert_eq!(server.metrics().handlers_running.get(), 0);

    let events = events_of_request("202");
    let failure = events
        .iter()
        .find(|event| event["fields"]["message"] == "handler failed")
        .expect("the panic is logged");
    assert!(
        failure["fields"]["error"]
            .as_str()
            .unwrap()
            .contains("secret path /srv/db")
    );
}

#[tokio::test]
async fn events_inside_a_tool_carry_the_request_span() {
    let server = server_with("quick", || {});
    call(server, "quick", 303, Duration::from_secs(5)).await;
    let events = events_of_request("303");
    let inside = &events[0];
    assert_eq!(inside["fields"]["message"], "inside the tool");
    let names: Vec<_> = inside["spans"]
        .as_array()
        .unwrap()
        .iter()
        .map(|span| span["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["mcp.server", "execute_tool"]);
}
