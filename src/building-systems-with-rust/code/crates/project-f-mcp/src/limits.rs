#![forbid(unsafe_code)]
//! Limits, timeouts and cancellation for the calls that Project F (`mcp`) runs.
//!
//! Chapter 24 added the limits, and Chapter 33 made them hold for calls that don't stop:
//! - Only tool calls count against the limit. Everything else is answered at once, so a busy
//!   server still answers a ping.
//! - Calls wait for a permit in a short queue, while the server goes on reading. Otherwise a
//!   full server couldn't hear that a call was canceled.
//! - A permit is held until the tool has really stopped, not until its request has timed out.
//! - One task writes every reply, so lines on stdout never mix.

use crate::cancel::{ActiveCalls, CancelFlag, CancelOnDrop};
use crate::jsonrpc::{RequestId, RpcError, RpcRequest, RpcResponse, parse_request};
use crate::mcp::McpServer;
use crate::observe::RequestObserver;
use crate::transport::{MAX_FRAME_BYTES, TransportError, read_bounded_line, write_response};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufRead, AsyncWrite};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, mpsc, watch};
use tokio::task::JoinSet;
use tracing::{error, info, warn};

/// What the server should do when `max_in_flight` requests are already active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverloadPolicy {
    /// Let up to `max_waiting` calls wait while the server goes on reading, and refuse the rest.
    Queue { max_waiting: usize },
    /// Pause reading new frames from stdin until an in-flight permit is released.
    /// Cancellations aren't read either.
    Backpressure,
    /// Immediately refuse the call with the error `SERVER_OVERLOADED`.
    ShedLoad,
}

/// Resource bounds protecting the MCP server from overload and runaway tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerLimits {
    /// Maximum number of tool calls that run at the same time (`>= 1`).
    pub max_in_flight: usize,
    /// How long a client waits for one call, including the time in the queue.
    pub request_timeout: Duration,
    /// After the client closes stdin, how long running calls may take to finish.
    pub drain_timeout: Duration,
    /// Maximum incoming newline-delimited JSON-RPC frame size in bytes.
    pub max_frame_bytes: usize,
    /// Bounded outbound reply channel capacity (`>= 1`).
    pub reply_queue_capacity: usize,
    /// Strategy when `max_in_flight` permits are exhausted.
    pub overload_policy: OverloadPolicy,
}

impl Default for ServerLimits {
    fn default() -> Self {
        Self {
            max_in_flight: 16,
            request_timeout: Duration::from_secs(30),
            drain_timeout: Duration::from_secs(2),
            max_frame_bytes: MAX_FRAME_BYTES,
            reply_queue_capacity: 32,
            overload_policy: OverloadPolicy::Queue { max_waiting: 64 },
        }
    }
}

/// Telemetry returned when [`serve_stdio_limited`] finishes cleanly.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ConcurrentStats {
    pub requests_handled: usize,
    pub notifications_handled: usize,
    pub parse_errors: usize,
    pub rejected_overloaded: usize,
    pub timed_out: usize,
    pub canceled: usize,
    pub peak_in_flight: usize,
}

/// Reads requests until the client closes stdin, and runs its tool calls concurrently.
pub async fn serve_stdio_limited<R, W>(
    mut reader: R,
    mut writer: W,
    server: Arc<McpServer>,
    limits: ServerLimits,
    shutdown_rx: &mut watch::Receiver<bool>,
) -> Result<ConcurrentStats, TransportError>
where
    R: AsyncBufRead + Unpin,
    W: AsyncWrite + Unpin + Send + 'static,
{
    let max_in_flight = limits.max_in_flight.max(1);
    let (reply_tx, mut reply_rx) = mpsc::channel::<RpcResponse>(limits.reply_queue_capacity.max(1));

    // One task writes every reply. If the client reads slowly, the queue fills up and waits.
    let writer_handle = tokio::spawn(async move {
        while let Some(response) = reply_rx.recv().await {
            write_response(&mut writer, &response).await?;
        }
        Ok::<(), TransportError>(())
    });

    let permits = Arc::new(Semaphore::new(max_in_flight));
    let calls = ActiveCalls::default();
    let _stop_tools = CancelOnDrop(calls.clone());
    let counters = Arc::new(Counters::default());
    let mut stats = ConcurrentStats::default();
    let mut line_buf = Vec::with_capacity(4096);
    let mut tasks: JoinSet<()> = JoinSet::new();

    loop {
        // Forget the tasks that have finished.
        while tasks.try_join_next().is_some() {}

        let line = tokio::select! {
            biased;
            () = shutdown_requested(shutdown_rx) => break,
            line = read_bounded_line(&mut reader, &mut line_buf, limits.max_frame_bytes) => line?,
        };
        let Some(line) = line else {
            break; // The client closed stdin.
        };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let req = match parse_request(line) {
            Ok(req) => req,
            Err(err_reply) => {
                stats.parse_errors += 1;
                server
                    .metrics()
                    .parse_errors
                    .fetch_add(1, Ordering::Relaxed);
                warn!(
                    bytes = line.len(),
                    "rejected a line that isn't a valid request"
                );
                if reply_tx.send(*err_reply).await.is_err() {
                    break;
                }
                continue;
            }
        };

        let Some(id) = req.id.clone() else {
            stats.notifications_handled += 1;
            if req.method == "notifications/cancelled" {
                cancel_call(&calls, &req);
            } else {
                server.handle_request(req);
            }
            continue;
        };

        let observer =
            RequestObserver::start(server.operation(&req), &req, Arc::clone(server.metrics()));

        // Only tools can be slow. Everything else is answered right here.
        if req.method != "tools/call" {
            let reply = server
                .handle_request(req)
                .expect("a request with an id has a reply");
            stats.requests_handled += 1;
            observer.finish(&reply);
            if reply_tx.send(reply).await.is_err() {
                break;
            }
            continue;
        }

        let admission = match limits.overload_policy {
            OverloadPolicy::Queue { max_waiting } => {
                (tasks.len() < max_in_flight + max_waiting).then_some(None)
            }
            OverloadPolicy::ShedLoad => Arc::clone(&permits).try_acquire_owned().ok().map(Some),
            OverloadPolicy::Backpressure => tokio::select! {
                biased;
                () = shutdown_requested(shutdown_rx) => break,
                permit = acquire(&permits) => Some(Some(permit)),
            },
        };
        let Some(permit) = admission else {
            stats.rejected_overloaded += 1;
            let busy = RpcError::overloaded(format!("{max_in_flight} tool calls are running"));
            let reply = RpcResponse::err(Some(id), busy);
            observer.finish(&reply);
            if reply_tx.send(reply).await.is_err() {
                break;
            }
            continue;
        };

        let call = Call {
            server: Arc::clone(&server),
            permits: Arc::clone(&permits),
            permit,
            calls: calls.clone(),
            counters: Arc::clone(&counters),
            timeout: limits.request_timeout,
        };
        let cancel = calls.start(id.clone());
        let reply_tx = reply_tx.clone();
        tasks.spawn(async move {
            if let Some(reply) = call.run(id, req, cancel, observer).await {
                let _ = reply_tx.send(reply).await;
            }
        });
    }

    // The client is gone. Give running calls a moment, and then stop them.
    let all_done = async { while tasks.join_next().await.is_some() {} };
    if tokio::time::timeout(limits.drain_timeout, all_done)
        .await
        .is_err()
    {
        warn!(calls = tasks.len(), "cancelling the calls that still run");
        calls.cancel_all();
        while tasks.join_next().await.is_some() {}
    }
    drop(reply_tx);
    writer_handle
        .await
        .map_err(|e| std::io::Error::other(format!("writer task failed: {e}")))??;

    stats.requests_handled += counters.handled.load(Ordering::Relaxed);
    stats.timed_out = counters.timed_out.load(Ordering::Relaxed);
    stats.canceled = counters.canceled.load(Ordering::Relaxed);
    stats.peak_in_flight = counters.peak.load(Ordering::Relaxed);
    Ok(stats)
}

/// Completes when a shutdown is requested. If nobody can request one any more, it never does.
async fn shutdown_requested(shutdown_rx: &mut watch::Receiver<bool>) {
    if shutdown_rx.wait_for(|stop| *stop).await.is_err() {
        std::future::pending::<()>().await;
    }
}

async fn acquire(permits: &Arc<Semaphore>) -> OwnedSemaphorePermit {
    Arc::clone(permits)
        .acquire_owned()
        .await
        .expect("the semaphore is never closed")
}

fn cancel_call(calls: &ActiveCalls, req: &RpcRequest) {
    let params = req.params.as_ref();
    let id = params
        .and_then(|params| params.get("requestId"))
        .and_then(|id| serde_json::from_value::<RequestId>(id.clone()).ok());
    let found = id.is_some_and(|id| calls.cancel(&id));
    info!(found, "the client canceled a request");
}

#[derive(Default)]
struct Counters {
    handled: AtomicUsize,
    timed_out: AtomicUsize,
    canceled: AtomicUsize,
    peak: AtomicUsize,
}

/// One tool call, from the queue to its reply.
struct Call {
    server: Arc<McpServer>,
    permits: Arc<Semaphore>,
    permit: Option<OwnedSemaphorePermit>,
    calls: ActiveCalls,
    counters: Arc<Counters>,
    timeout: Duration,
}

impl Call {
    /// Returns `None` if the client canceled the call, because it must not get a reply then.
    async fn run(
        self,
        id: RequestId,
        req: RpcRequest,
        cancel: CancelFlag,
        observer: RequestObserver,
    ) -> Option<RpcResponse> {
        let deadline = Instant::now() + self.timeout;
        let work = async {
            let permit = match self.permit {
                Some(permit) => permit,
                None => acquire(&self.permits).await,
            };
            let (server, counters) = (Arc::clone(&self.server), Arc::clone(&self.counters));
            // The current span belongs to a thread, so the blocking thread must enter it again.
            let (span, flag) = (observer.span().clone(), cancel.clone());
            tokio::task::spawn_blocking(move || {
                // Dropped when the tool returns, even if nobody waits for it any more.
                let _permit = permit;
                span.in_scope(|| run_tool(&server, &counters, req, &flag, deadline))
            })
            .await
        };
        let outcome = tokio::time::timeout(self.timeout, work).await;
        self.calls.finish(&id);

        if cancel.is_cancelled() {
            self.counters.canceled.fetch_add(1, Ordering::Relaxed);
            observer.finish_canceled();
            return None;
        }
        let reply = match outcome {
            Ok(Ok(reply)) => {
                self.counters.handled.fetch_add(1, Ordering::Relaxed);
                reply?
            }
            Ok(Err(join_error)) => {
                self.counters.handled.fetch_add(1, Ordering::Relaxed);
                // The details go to the log, not to the client.
                observer
                    .span()
                    .in_scope(|| error!(error = join_error.to_string(), "handler failed"));
                RpcResponse::err(Some(id), RpcError::internal("the request handler failed"))
            }
            Err(_) => {
                self.counters.timed_out.fetch_add(1, Ordering::Relaxed);
                cancel.cancel(); // Nobody wants the result now, so stop the tool as well.
                let limit = format!("exceeded {} ms", self.timeout.as_millis());
                RpcResponse::err(Some(id), RpcError::timeout(limit))
            }
        };
        observer.finish(&reply);
        Some(reply)
    }
}

/// Runs on a blocking thread.
fn run_tool(
    server: &McpServer,
    counters: &Counters,
    req: RpcRequest,
    cancel: &CancelFlag,
    deadline: Instant,
) -> Option<RpcResponse> {
    if cancel.is_cancelled() {
        return None; // Canceled while it was waiting in the queue.
    }
    let running = &server.metrics().handlers_running;
    let _running = running.enter();
    counters
        .peak
        .fetch_max(running.get() as usize, Ordering::Relaxed);
    let reply = server.dispatch(req, cancel);
    if Instant::now() > deadline {
        warn!("handler finished after its request timed out");
    }
    reply
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jsonrpc::{REQUEST_TIMEOUT, SERVER_OVERLOADED};
    use crate::mcp::{CallToolResult, ToolDefinition};
    use serde_json::json;
    use std::sync::Barrier;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

    fn server_with_slow_tool(delay: Duration) -> Arc<McpServer> {
        let mut server = McpServer::with_starter_tools();
        server.tools_mut().register(
            ToolDefinition {
                name: "slow_work".into(),
                description: "Sleeps briefly to simulate blocking I/O or CPU work.".into(),
                input_schema: json!({ "type": "object" }),
                annotations: None,
            },
            move |args| {
                std::thread::sleep(delay);
                let tag = args.get("tag").and_then(|v| v.as_str()).unwrap_or("ok");
                Ok(CallToolResult::text(format!("done:{tag}")))
            },
        );
        Arc::new(server)
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn backpressure_caps_peak_in_flight_at_max_in_flight() {
        let (mut client_to_srv, srv_in) = tokio::io::duplex(16 * 1024);
        let (srv_out, client_from_srv) = tokio::io::duplex(16 * 1024);
        let (_stop_tx, mut stop_rx) = watch::channel(false);

        let server = server_with_slow_tool(Duration::from_millis(25));
        let limits = ServerLimits {
            max_in_flight: 2,
            request_timeout: Duration::from_secs(5),
            overload_policy: OverloadPolicy::Backpressure,
            ..ServerLimits::default()
        };

        let srv_task = tokio::spawn(async move {
            serve_stdio_limited(
                BufReader::new(srv_in),
                srv_out,
                server,
                limits,
                &mut stop_rx,
            )
            .await
        });

        for i in 1..=6 {
            let line = format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{i},\"method\":\"tools/call\",\"params\":{{\"name\":\"slow_work\",\"arguments\":{{\"tag\":\"r{i}\"}}}}}}\n"
            );
            client_to_srv.write_all(line.as_bytes()).await.unwrap();
        }
        client_to_srv.shutdown().await.unwrap();

        let mut lines = BufReader::new(client_from_srv).lines();
        let mut count = 0;
        while let Some(line) = lines.next_line().await.unwrap() {
            let resp: RpcResponse = serde_json::from_str(&line).unwrap();
            assert!(resp.error.is_none());
            count += 1;
        }
        assert_eq!(count, 6);

        let stats = srv_task.await.unwrap().unwrap();
        assert_eq!(stats.requests_handled, 6);
        assert_eq!(stats.rejected_overloaded, 0);
        assert!(stats.peak_in_flight <= 2);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn shed_load_rejects_excess_requests_with_server_overloaded() {
        let (mut client_to_srv, srv_in) = tokio::io::duplex(16 * 1024);
        let (srv_out, client_from_srv) = tokio::io::duplex(16 * 1024);
        let (_stop_tx, mut stop_rx) = watch::channel(false);

        let gate = Arc::new(Barrier::new(2));
        let gate_tool = Arc::clone(&gate);
        let mut server = McpServer::with_starter_tools();
        server.tools_mut().register(
            ToolDefinition {
                name: "gated".into(),
                description: "Blocks until test releases the barrier.".into(),
                input_schema: json!({ "type": "object" }),
                annotations: None,
            },
            move |_| {
                gate_tool.wait();
                Ok(CallToolResult::text("released"))
            },
        );
        let server = Arc::new(server);

        let limits = ServerLimits {
            max_in_flight: 1,
            request_timeout: Duration::from_secs(5),
            overload_policy: OverloadPolicy::ShedLoad,
            ..ServerLimits::default()
        };

        let srv_task = tokio::spawn(async move {
            serve_stdio_limited(
                BufReader::new(srv_in),
                srv_out,
                server,
                limits,
                &mut stop_rx,
            )
            .await
        });

        // Request 1 occupies the single permit on the blocking pool.
        client_to_srv
            .write_all(
                b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"gated\"}}\n",
            )
            .await
            .unwrap();
        // Give the server task a moment to acquire the permit and enter `gated`.
        tokio::time::sleep(Duration::from_millis(25)).await;

        // Request 2 arrives while the single permit is occupied -> refused at once.
        client_to_srv
            .write_all(
                b"{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"gated\"}}\n",
            )
            .await
            .unwrap();

        let mut lines = BufReader::new(client_from_srv).lines();
        let first = lines.next_line().await.unwrap().unwrap();
        let resp_shed: RpcResponse = serde_json::from_str(&first).unwrap();
        assert_eq!(resp_shed.error.unwrap().code, SERVER_OVERLOADED);

        // Now release Request 1 and close stdin.
        gate.wait();
        client_to_srv.shutdown().await.unwrap();

        let second = lines.next_line().await.unwrap().unwrap();
        let resp_ok: RpcResponse = serde_json::from_str(&second).unwrap();
        assert!(resp_ok.result.is_some());

        let stats = srv_task.await.unwrap().unwrap();
        assert_eq!(stats.requests_handled, 1);
        assert_eq!(stats.rejected_overloaded, 1);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn slow_tool_exceeding_deadline_emits_request_timeout() {
        let (mut client_to_srv, srv_in) = tokio::io::duplex(4096);
        let (srv_out, client_from_srv) = tokio::io::duplex(4096);
        let (_stop_tx, mut stop_rx) = watch::channel(false);

        let server = server_with_slow_tool(Duration::from_millis(120));
        let limits = ServerLimits {
            max_in_flight: 2,
            request_timeout: Duration::from_millis(25),
            ..ServerLimits::default()
        };

        let srv_task = tokio::spawn(async move {
            serve_stdio_limited(
                BufReader::new(srv_in),
                srv_out,
                server,
                limits,
                &mut stop_rx,
            )
            .await
        });

        client_to_srv
            .write_all(
                b"{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"tools/call\",\"params\":{\"name\":\"slow_work\"}}\n",
            )
            .await
            .unwrap();
        client_to_srv.shutdown().await.unwrap();

        let mut lines = BufReader::new(client_from_srv).lines();
        let line = lines.next_line().await.unwrap().unwrap();
        let resp: RpcResponse = serde_json::from_str(&line).unwrap();
        assert_eq!(resp.error.unwrap().code, REQUEST_TIMEOUT);

        let stats = srv_task.await.unwrap().unwrap();
        assert_eq!(stats.timed_out, 1);
    }
}
