#![forbid(unsafe_code)]

use mcp::{McpServer, ServerLimits, serve_stdio_limited};
use std::process::ExitCode;
use std::sync::Arc;
use tokio::io::BufReader;
use tokio::sync::watch;

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> ExitCode {
    let server = Arc::new(McpServer::with_starter_tools());
    let (_shutdown_tx, mut shutdown_rx) = watch::channel(false);

    let stdin = BufReader::new(tokio::io::stdin());
    let stdout = tokio::io::stdout();

    match serve_stdio_limited(
        stdin,
        stdout,
        server,
        ServerLimits::default(),
        &mut shutdown_rx,
    )
    .await
    {
        Ok(stats) => {
            // Diagnostics go strictly to stderr; stdout is reserved for JSON-RPC frames.
            eprintln!(
                "mcp-server exiting: {} requests, {} notifications, {} parse errors, {} overloaded, {} timed out (peak in-flight: {})",
                stats.requests_handled,
                stats.notifications_handled,
                stats.parse_errors,
                stats.rejected_overloaded,
                stats.timed_out,
                stats.peak_in_flight,
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("mcp-server error: {err}");
            ExitCode::FAILURE
        }
    }
}
