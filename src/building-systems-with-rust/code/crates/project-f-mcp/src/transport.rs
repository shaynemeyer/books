#![forbid(unsafe_code)]
//! Async newline-delimited JSON-RPC 2.0 stdio transport with bounded framing
//! and cooperative `watch` shutdown.

use crate::jsonrpc::{RpcResponse, parse_request};
use crate::mcp::McpServer;
use std::io;
use thiserror::Error;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt};
use tokio::sync::watch;

/// Defensive upper bound on a single newline-delimited JSON-RPC frame (1 MiB).
pub const MAX_FRAME_BYTES: usize = 1024 * 1024;

/// Errors returned by the async stdio transport loop.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum TransportError {
    #[error("stdio I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("incoming JSON-RPC frame exceeded {limit} bytes")]
    FrameTooLarge { limit: usize },
    #[error("failed to serialize JSON-RPC response: {0}")]
    Serialize(#[from] serde_json::Error),
}

/// Summary counters returned when [`serve_stdio`] exits cleanly.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ServerStats {
    pub requests_handled: usize,
    pub notifications_handled: usize,
    pub parse_errors: usize,
}

/// Cancel-safe, memory-bounded newline reader.
///
/// Accumulates raw bytes in caller-owned `buf` until `\n` or EOF. If this future
/// is dropped inside `tokio::select!`, any partially read bytes stay intact in
/// `buf` — unlike `AsyncBufReadExt::read_line`.
pub async fn read_bounded_line<R>(
    reader: &mut R,
    buf: &mut Vec<u8>,
    max_bytes: usize,
) -> Result<Option<String>, TransportError>
where
    R: AsyncBufRead + Unpin,
{
    loop {
        let available = reader.fill_buf().await?;
        if available.is_empty() {
            if buf.is_empty() {
                return Ok(None);
            }
            let raw = std::mem::take(buf);
            let line = String::from_utf8(raw)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            return Ok(Some(line));
        }

        if let Some(newline_pos) = available.iter().position(|&b| b == b'\n') {
            let take_len = newline_pos + 1;
            if buf.len().saturating_add(take_len) > max_bytes {
                reader.consume(take_len);
                buf.clear();
                return Err(TransportError::FrameTooLarge { limit: max_bytes });
            }
            buf.extend_from_slice(&available[..newline_pos]);
            reader.consume(take_len);
            if buf.last() == Some(&b'\r') {
                buf.pop();
            }
            let raw = std::mem::take(buf);
            let line = String::from_utf8(raw)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            return Ok(Some(line));
        }

        let chunk_len = available.len();
        if buf.len().saturating_add(chunk_len) > max_bytes {
            reader.consume(chunk_len);
            buf.clear();
            return Err(TransportError::FrameTooLarge { limit: max_bytes });
        }
        buf.extend_from_slice(available);
        reader.consume(chunk_len);
    }
}

pub(crate) async fn write_response<W>(
    writer: &mut W,
    response: &RpcResponse,
) -> Result<(), TransportError>
where
    W: AsyncWrite + Unpin,
{
    // Compact single-line JSON: MCP stdio messages MUST NOT contain embedded newlines.
    let mut encoded = serde_json::to_vec(response)?;
    encoded.push(b'\n');
    writer.write_all(&encoded).await?;
    writer.flush().await?;
    Ok(())
}

/// Completes when a shutdown is requested. If nobody can request one any more, it never does.
pub(crate) async fn shutdown_requested(shutdown_rx: &mut watch::Receiver<bool>) {
    if shutdown_rx.wait_for(|stop| *stop).await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// Runs the async JSON-RPC / MCP stdio loop until EOF or `shutdown_rx` becomes `true`.
///
/// Generic over any `AsyncBufRead + Unpin` and `AsyncWrite + Unpin` so production
/// code passes `stdin`/`stdout` while tests drive the exact same loop over
/// `tokio::io::duplex`.
pub async fn serve_stdio<R, W>(
    mut reader: R,
    mut writer: W,
    server: &mut McpServer,
    shutdown_rx: &mut watch::Receiver<bool>,
) -> Result<ServerStats, TransportError>
where
    R: AsyncBufRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let mut stats = ServerStats::default();
    let mut line_buf = Vec::with_capacity(4096);

    loop {
        let maybe_line = tokio::select! {
            biased;
            () = shutdown_requested(shutdown_rx) => break,
            res = read_bounded_line(&mut reader, &mut line_buf, MAX_FRAME_BYTES) => res?,
        };

        let Some(line) = maybe_line else {
            break; // Clean EOF on stdin.
        };

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        match parse_request(trimmed) {
            Ok(req) => {
                let is_notif = req.is_notification();
                if let Some(reply) = server.handle_request(req) {
                    write_response(&mut writer, &reply).await?;
                    stats.requests_handled += 1;
                } else if is_notif {
                    stats.notifications_handled += 1;
                }
            }
            Err(err_reply) => {
                write_response(&mut writer, &err_reply).await?;
                stats.parse_errors += 1;
            }
        }
    }

    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jsonrpc::PARSE_ERROR;
    use tokio::io::BufReader;

    #[tokio::test]
    async fn serve_stdio_handles_full_mcp_session_over_duplex() {
        let (mut client_to_srv, srv_in) = tokio::io::duplex(8192);
        let (srv_out, client_from_srv) = tokio::io::duplex(8192);
        let (_stop_tx, mut stop_rx) = watch::channel(false);

        let server_task = tokio::spawn(async move {
            let mut server = McpServer::with_starter_tools();
            serve_stdio(BufReader::new(srv_in), srv_out, &mut server, &mut stop_rx).await
        });

        let mut client_lines = BufReader::new(client_from_srv).lines();

        // 1. Initialize handshake
        client_to_srv
            .write_all(
                br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"claude","version":"1.0"}}}"#,
            )
            .await
            .unwrap();
        client_to_srv.write_all(b"\n").await.unwrap();

        let line1 = client_lines.next_line().await.unwrap().unwrap();
        let resp1: RpcResponse = serde_json::from_str(&line1).unwrap();
        assert_eq!(resp1.result.unwrap()["protocolVersion"], "2025-11-25");

        // 2. Notification (must NOT emit a response!) + echo tool call + malformed JSON
        client_to_srv
            .write_all(
                b"{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n\
                  {\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"echo\",\"arguments\":{\"message\":\"async works\"}}}\n\
                  {broken json\n",
            )
            .await
            .unwrap();
        client_to_srv.shutdown().await.unwrap();

        let line2 = client_lines.next_line().await.unwrap().unwrap();
        let resp2: RpcResponse = serde_json::from_str(&line2).unwrap();
        assert_eq!(resp2.result.unwrap()["content"][0]["text"], "async works");

        let line3 = client_lines.next_line().await.unwrap().unwrap();
        let resp3: RpcResponse = serde_json::from_str(&line3).unwrap();
        assert_eq!(resp3.error.unwrap().code, PARSE_ERROR);

        let stats = server_task.await.unwrap().unwrap();
        assert_eq!(
            stats,
            ServerStats {
                requests_handled: 2,
                notifications_handled: 1,
                parse_errors: 1,
            }
        );
    }

    #[tokio::test]
    async fn serve_stdio_exits_promptly_on_watch_shutdown() {
        let (_client_write, srv_in) = tokio::io::duplex(1024);
        let (srv_out, _client_read) = tokio::io::duplex(1024);
        let (stop_tx, mut stop_rx) = watch::channel(false);

        let server_task = tokio::spawn(async move {
            let mut server = McpServer::with_starter_tools();
            serve_stdio(BufReader::new(srv_in), srv_out, &mut server, &mut stop_rx).await
        });

        tokio::task::yield_now().await;
        stop_tx.send_replace(true);

        let stats = server_task.await.unwrap().unwrap();
        assert_eq!(stats, ServerStats::default());
    }

    #[tokio::test]
    async fn read_bounded_line_rejects_oversized_frame() {
        let (mut tx, rx) = tokio::io::duplex(1024);
        tx.write_all(&[b'a'; 128]).await.unwrap();
        tx.write_all(b"\n").await.unwrap();
        drop(tx);

        let mut reader = BufReader::new(rx);
        let mut buf = Vec::new();
        let err = read_bounded_line(&mut reader, &mut buf, 64)
            .await
            .unwrap_err();
        assert!(matches!(err, TransportError::FrameTooLarge { limit: 64 }));
    }

    #[tokio::test]
    async fn a_dropped_shutdown_sender_does_not_stop_the_server() {
        let (stop_tx, mut stop_rx) = watch::channel(false);
        drop(stop_tx);
        let input: &[u8] = b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n";
        let mut server = McpServer::with_starter_tools();

        let stats = serve_stdio(input, tokio::io::sink(), &mut server, &mut stop_rx)
            .await
            .unwrap();
        assert_eq!(stats.requests_handled, 1);
    }
}
