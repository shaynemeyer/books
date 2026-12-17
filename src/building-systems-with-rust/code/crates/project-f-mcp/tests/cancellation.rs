#![forbid(unsafe_code)]
//! Cancelling, timing out and shutting down while tools are running (Chapter 33).

use mcp::{
    CallToolResult, CancelFlag, InputSchema, McpServer, OverloadPolicy, ServerLimits, ToolSpec,
    serve_stdio_limited,
};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, Lines};
use tokio::sync::watch;
use tokio::task::JoinHandle;

const PATIENCE: Duration = Duration::from_secs(5);

/// A server with one tool, `wait`, which runs until it's canceled. It gives up in the end, so
/// that a failed test doesn't hang.
struct Session {
    input: DuplexStream,
    replies: Lines<BufReader<DuplexStream>>,
    server: Arc<McpServer>,
    served: JoinHandle<()>,
}

impl Session {
    fn start(limits: ServerLimits) -> Self {
        let mut server = McpServer::with_starter_tools();
        server.tools_mut().register_cancellable(
            ToolSpec {
                name: "wait",
                description: "Runs until it is canceled.",
                schema: InputSchema::strict(),
                read_only: true,
            },
            |_, cancel: &CancelFlag| {
                let started = Instant::now();
                while !cancel.is_cancelled() && started.elapsed() < 2 * PATIENCE {
                    std::thread::sleep(Duration::from_millis(1));
                }
                Ok(CallToolResult::text("stopped"))
            },
        );
        let server = Arc::new(server);
        let (input, server_in) = tokio::io::duplex(64 * 1024);
        let (server_out, replies) = tokio::io::duplex(64 * 1024);
        let shared = Arc::clone(&server);
        let served = tokio::spawn(async move {
            let (_stop, mut stop) = watch::channel(false);
            serve_stdio_limited(
                BufReader::new(server_in),
                server_out,
                shared,
                limits,
                &mut stop,
            )
            .await
            .unwrap();
        });
        Self {
            input,
            replies: BufReader::new(replies).lines(),
            server,
            served,
        }
    }

    async fn send(&mut self, message: Value) {
        let line = format!("{message}\n");
        self.input.write_all(line.as_bytes()).await.unwrap();
    }

    async fn call_wait(&mut self, id: u32) {
        let params = json!({"name": "wait"});
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": params}))
            .await;
    }

    async fn cancel(&mut self, id: u32) {
        let params = json!({"requestId": id, "reason": "the user pressed Esc"});
        self.send(json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": params}))
            .await;
    }

    async fn ping(&mut self, id: u32) {
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": "ping"}))
            .await;
    }

    async fn reply(&mut self) -> Value {
        let line = tokio::time::timeout(PATIENCE, self.replies.next_line())
            .await
            .expect("the server replies in time");
        serde_json::from_str(&line.unwrap().expect("the server is running")).unwrap()
    }

    async fn until_running(&self, handlers: u64) {
        let deadline = Instant::now() + PATIENCE;
        while self.server.metrics().handlers_running.get() != handlers {
            assert!(
                Instant::now() < deadline,
                "never reached {handlers} handlers"
            );
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    }
}

#[tokio::test]
async fn a_canceled_call_stops_and_gets_no_reply() {
    let mut session = Session::start(ServerLimits::default());
    session.call_wait(1).await;
    session.until_running(1).await;
    session.cancel(1).await;
    session.cancel(99).await; // An unknown id is ignored.
    session.until_running(0).await;

    // The next message is the answer to the ping, so call 1 was never answered.
    session.ping(2).await;
    assert_eq!(session.reply().await["id"], 2);
}

#[tokio::test]
async fn a_full_server_still_hears_a_cancellation() {
    let mut session = Session::start(ServerLimits {
        max_in_flight: 1,
        ..ServerLimits::default()
    });
    session.call_wait(1).await;
    session.until_running(1).await;
    session.call_wait(2).await; // Has to wait for a permit.
    session.ping(3).await;
    assert_eq!(session.reply().await["id"], 3);

    session.cancel(1).await;
    session.cancel(2).await;
    session.until_running(0).await;
}

#[tokio::test]
async fn a_timeout_stops_the_tool_too() {
    let mut session = Session::start(ServerLimits {
        request_timeout: Duration::from_millis(20),
        ..ServerLimits::default()
    });
    session.call_wait(1).await;
    assert_eq!(session.reply().await["error"]["code"], 504);
    session.until_running(0).await;
}

#[tokio::test]
async fn calls_beyond_the_queue_are_refused() {
    let mut session = Session::start(ServerLimits {
        max_in_flight: 1,
        overload_policy: OverloadPolicy::Queue { max_waiting: 1 },
        ..ServerLimits::default()
    });
    for id in 1..=3 {
        session.call_wait(id).await;
    }
    let refused = session.reply().await;
    assert_eq!(
        (&refused["id"], &refused["error"]["code"]),
        (&json!(3), &json!(503))
    );
    session.cancel(1).await;
    session.cancel(2).await;
}

#[tokio::test]
async fn when_the_client_leaves_running_calls_are_canceled() {
    let mut session = Session::start(ServerLimits {
        drain_timeout: Duration::from_millis(20),
        ..ServerLimits::default()
    });
    session.call_wait(1).await;
    session.until_running(1).await;
    drop(session.input);
    tokio::time::timeout(PATIENCE, session.served)
        .await
        .expect("the server stops")
        .unwrap();
}
