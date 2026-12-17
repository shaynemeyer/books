#![forbid(unsafe_code)]
//! Concurrent request limits, per-request timeouts, and backpressure for Project F (`mcp`).
//!
//! Chapter 24 upgrades the sequential Chapter 23 stdio loop with:
//! - A bounded [`tokio::sync::Semaphore`] capping live in-flight tool calls.
//! - Configurable [`OverloadPolicy::Backpressure`] (suspend reading stdin until a
//!   permit frees up) vs [`OverloadPolicy::ShedLoad`] (immediately reply with
//!   `-32001` `SERVER_OVERLOADED`).
//! - Hybrid `tokio::task::spawn_blocking` dispatch wrapped in `tokio::time::timeout`
//!   so synchronous tools never stall the async runtime and runaway tools emit
//!   `-32002` `REQUEST_TIMEOUT`.
//! - A dedicated writer task fed by a bounded `tokio::sync::mpsc` channel so
//!   stdout frames never interleave and a slow consumer applies backpressure.

use crate::jsonrpc::{RpcError, RpcResponse, parse_request};
use crate::mcp::McpServer;
use crate::observe::RequestObserver;
use crate::transport::{MAX_FRAME_BYTES, TransportError, read_bounded_line, write_response};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufRead, AsyncWrite};
use tokio::sync::{Semaphore, mpsc, watch};
use tokio::task::JoinSet;
use tracing::{error, warn};

/// What the server should do when `max_in_flight` requests are already active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverloadPolicy {
    /// Pause reading new frames from stdin until an in-flight permit is released.
    Backpressure,
    /// Immediately reject the incoming request with JSON-RPC error `-32001`.
    ShedLoad,
}

/// Resource bounds protecting the MCP server from overload and runaway tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerLimits {
    /// Maximum number of concurrent in-flight requests allowed (`>= 1`).
    pub max_in_flight: usize,
    /// Maximum wall-clock duration allowed for a single tool invocation.
    pub request_timeout: Duration,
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
            max_frame_bytes: MAX_FRAME_BYTES,
            reply_queue_capacity: 32,
            overload_policy: OverloadPolicy::Backpressure,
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
    pub peak_in_flight: usize,
}

/// Concurrent, backpressure-aware MCP stdio server loop.
///
/// Dispatches synchronous tool handlers onto Tokio's blocking pool while
/// enforcing [`ServerLimits`] over concurrency, frame size, outbound reply
/// buffering, and per-request timeouts.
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
    let reply_cap = limits.reply_queue_capacity.max(1);

    let semaphore = Arc::new(Semaphore::new(max_in_flight));
    let (reply_tx, mut reply_rx) = mpsc::channel::<RpcResponse>(reply_cap);

    // Dedicated writer task: serializes stdout writes and applies bounded-queue backpressure.
    let writer_handle = tokio::spawn(async move {
        while let Some(response) = reply_rx.recv().await {
            write_response(&mut writer, &response).await?;
        }
        Ok::<(), TransportError>(())
    });

    let active = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let handled = Arc::new(AtomicUsize::new(0));
    let timed_out = Arc::new(AtomicUsize::new(0));

    let mut notifications_handled = 0_usize;
    let mut parse_errors = 0_usize;
    let mut rejected_overloaded = 0_usize;
    let mut line_buf = Vec::with_capacity(4096);
    let mut in_flight: JoinSet<()> = JoinSet::new();

    loop {
        // Reap any completed worker tasks without blocking.
        while in_flight.try_join_next().is_some() {}

        if *shutdown_rx.borrow_and_update() {
            break;
        }

        let maybe_line = tokio::select! {
            biased;
            changed = shutdown_rx.changed() => {
                match changed {
                    Ok(()) if *shutdown_rx.borrow_and_update() => break,
                    Ok(()) | Err(_) => continue,
                }
            }
            res = read_bounded_line(&mut reader, &mut line_buf, limits.max_frame_bytes) => res?,
        };

        let Some(line) = maybe_line else {
            break; // Clean EOF on stdin.
        };

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let req = match parse_request(trimmed) {
            Ok(req) => req,
            Err(err_reply) => {
                parse_errors += 1;
                server
                    .metrics()
                    .parse_errors
                    .fetch_add(1, Ordering::Relaxed);
                warn!(
                    bytes = trimmed.len(),
                    "rejected a line that isn't a valid request"
                );
                if reply_tx.send(*err_reply).await.is_err() {
                    break;
                }
                continue;
            }
        };

        if req.is_notification() {
            // Notifications produce no response and update state quickly.
            let _ = server.handle_request(req);
            notifications_handled += 1;
            continue;
        }

        let observer =
            RequestObserver::start(server.operation(&req), &req, Arc::clone(server.metrics()));

        let permit = match limits.overload_policy {
            OverloadPolicy::ShedLoad => match Arc::clone(&semaphore).try_acquire_owned() {
                Ok(p) => p,
                Err(_) => {
                    rejected_overloaded += 1;
                    let busy = RpcResponse::err(
                        req.id,
                        RpcError::overloaded(format!(
                            "limit of {max_in_flight} concurrent requests reached"
                        )),
                    );
                    observer.finish(&busy);
                    if reply_tx.send(busy).await.is_err() {
                        break;
                    }
                    continue;
                }
            },
            OverloadPolicy::Backpressure => {
                let acquire = Arc::clone(&semaphore).acquire_owned();
                tokio::select! {
                    biased;
                    changed = shutdown_rx.changed() => {
                        match changed {
                            Ok(()) if *shutdown_rx.borrow_and_update() => break,
                            Ok(()) | Err(_) => continue,
                        }
                    }
                    res = acquire => match res {
                        Ok(p) => p,
                        Err(_) => break,
                    }
                }
            }
        };

        let server = Arc::clone(&server);
        let reply_tx = reply_tx.clone();
        let active = Arc::clone(&active);
        let peak = Arc::clone(&peak);
        let handled = Arc::clone(&handled);
        let timed_out = Arc::clone(&timed_out);
        let req_timeout = limits.request_timeout;
        let req_id = req.id.clone();

        in_flight.spawn(async move {
            let _permit = permit; // Released automatically on completion or cancellation.
            let cur = active.fetch_add(1, Ordering::AcqRel) + 1;
            peak.fetch_max(cur, Ordering::AcqRel);

            // The current span belongs to a thread, so the blocking thread must enter it again.
            let span = observer.span().clone();
            let blocking = tokio::task::spawn_blocking(move || {
                let _running = server.metrics().handlers_running.enter();
                let started = Instant::now();
                span.in_scope(|| {
                    let reply = server.handle_request(req);
                    if started.elapsed() > req_timeout {
                        warn!("handler finished after its request timed out");
                    }
                    reply
                })
            });
            let outcome = tokio::time::timeout(req_timeout, blocking).await;

            active.fetch_sub(1, Ordering::AcqRel);

            let reply = match outcome {
                Ok(Ok(Some(resp))) => {
                    handled.fetch_add(1, Ordering::Relaxed);
                    Some(resp)
                }
                Ok(Ok(None)) => None,
                Ok(Err(join_err)) => {
                    handled.fetch_add(1, Ordering::Relaxed);
                    // The details go to the log, not to the client.
                    observer
                        .span()
                        .in_scope(|| error!(error = join_err.to_string(), "handler failed"));
                    Some(RpcResponse::err(
                        req_id,
                        RpcError::internal("the request handler failed"),
                    ))
                }
                Err(_) => {
                    timed_out.fetch_add(1, Ordering::Relaxed);
                    Some(RpcResponse::err(
                        req_id,
                        RpcError::timeout(format!("exceeded {} ms", req_timeout.as_millis())),
                    ))
                }
            };

            if let Some(resp) = reply {
                observer.finish(&resp);
                let _ = reply_tx.send(resp).await;
            }
        });
    }

    // Drain in-flight requests cleanly before closing the outbound reply channel.
    while in_flight.join_next().await.is_some() {}
    drop(reply_tx);
    writer_handle
        .await
        .map_err(|e| std::io::Error::other(format!("writer task failed: {e}")))??;

    Ok(ConcurrentStats {
        requests_handled: handled.load(Ordering::Relaxed),
        notifications_handled,
        parse_errors,
        rejected_overloaded,
        timed_out: timed_out.load(Ordering::Relaxed),
        peak_in_flight: peak.load(Ordering::Relaxed),
    })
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

        // Request 2 arrives while the single permit is occupied -> immediately shed with -32001!
        client_to_srv
            .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"ping\"}\n")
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
