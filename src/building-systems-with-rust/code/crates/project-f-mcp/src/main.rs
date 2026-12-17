#![forbid(unsafe_code)]

use mcp::{McpServer, serve_stdio};
use std::process::ExitCode;
use tokio::io::BufReader;
use tokio::sync::watch;

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let mut server = McpServer::with_starter_tools();
    let (_shutdown_tx, mut shutdown_rx) = watch::channel(false);

    let stdin = BufReader::new(tokio::io::stdin());
    let stdout = tokio::io::stdout();

    match serve_stdio(stdin, stdout, &mut server, &mut shutdown_rx).await {
        Ok(stats) => {
            // Diagnostics go strictly to stderr; stdout is reserved for JSON-RPC frames.
            eprintln!(
                "mcp-server exiting: {} requests, {} notifications, {} parse errors",
                stats.requests_handled, stats.notifications_handled, stats.parse_errors
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("mcp-server error: {err}");
            ExitCode::FAILURE
        }
    }
}
