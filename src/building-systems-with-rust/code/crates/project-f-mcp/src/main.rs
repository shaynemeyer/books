#![forbid(unsafe_code)]

use mcp::{McpServer, ServerLimits, serve_stdio_limited};
use std::io::IsTerminal;
use std::process::ExitCode;
use std::sync::Arc;
use tokio::io::BufReader;
use tokio::sync::watch;
use tracing::{error, info, level_filters::LevelFilter};
use tracing_appender::non_blocking::{NonBlockingBuilder, WorkerGuard};
use tracing_subscriber::EnvFilter;

const MAX_QUEUED_LINES: usize = 10_000;

/// Sends logs to stderr, because stdout carries only JSON-RPC messages.
///
/// `RUST_LOG` sets the filter (default `info`), and `MCP_LOG_FORMAT=json` selects JSON lines.
/// A separate thread does the writing. If the client doesn't read stderr, the queue fills up
/// and new lines are dropped, so logging never blocks a request.
///
/// Keep the returned guard until the end of `main`: dropping it writes the lines still queued.
fn init_logging() -> WorkerGuard {
    let (writer, guard) = NonBlockingBuilder::default()
        .buffered_lines_limit(MAX_QUEUED_LINES)
        .lossy(true)
        .finish(std::io::stderr());
    let filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .from_env_lossy();
    let logs = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(std::io::stderr().is_terminal())
        .with_writer(writer);
    if std::env::var("MCP_LOG_FORMAT").is_ok_and(|format| format == "json") {
        logs.json().with_current_span(false).init();
    } else {
        logs.init();
    }
    std::panic::set_hook(Box::new(|panic| {
        // A string field is escaped, but `%panic` would not be.
        error!(panic = panic.to_string(), "panicked");
    }));
    guard
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> ExitCode {
    let _log_guard = init_logging();
    let server = Arc::new(McpServer::with_starter_tools().with_metrics_tool());
    let (_shutdown_tx, mut shutdown_rx) = watch::channel(false);

    let stdin = BufReader::new(tokio::io::stdin());
    let stdout = tokio::io::stdout();

    info!(version = env!("CARGO_PKG_VERSION"), "server started");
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
            info!(
                requests = stats.requests_handled,
                notifications = stats.notifications_handled,
                parse_errors = stats.parse_errors,
                overloaded = stats.rejected_overloaded,
                timed_out = stats.timed_out,
                peak_in_flight = stats.peak_in_flight,
                "server stopped"
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            error!(error = error.to_string(), "server failed");
            ExitCode::FAILURE
        }
    }
}
