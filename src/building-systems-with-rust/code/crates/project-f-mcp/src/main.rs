#![forbid(unsafe_code)]

use diskmap::ConfinedRoot;
use mcp::tools::{self, Store};
use mcp::transport::TransportError;
use mcp::{Config, McpServer, ServerLimits, USAGE, serve_stdio_limited};
use std::error::Error;
use std::io::IsTerminal;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::BufReader;
use tokio::sync::watch;
use tracing::{error, info, level_filters::LevelFilter};
use tracing_appender::non_blocking::{NonBlockingBuilder, WorkerGuard};
use tracing_subscriber::EnvFilter;

const MAX_QUEUED_LINES: usize = 10_000;
const STOP_TIMEOUT: Duration = Duration::from_secs(2);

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

async fn serve(server: McpServer) -> Result<(), TransportError> {
    let (_shutdown_tx, mut shutdown_rx) = watch::channel(false);
    let stats = serve_stdio_limited(
        BufReader::new(tokio::io::stdin()),
        tokio::io::stdout(),
        Arc::new(server),
        ServerLimits::default(),
        &mut shutdown_rx,
    )
    .await?;
    info!(
        requests = stats.requests_handled,
        notifications = stats.notifications_handled,
        parse_errors = stats.parse_errors,
        overloaded = stats.rejected_overloaded,
        timed_out = stats.timed_out,
        canceled = stats.canceled,
        peak_in_flight = stats.peak_in_flight,
        "server stopped"
    );
    Ok(())
}

fn run(config: &Config) -> Result<(), Box<dyn Error>> {
    let root = config.root.as_ref().map(ConfinedRoot::new).transpose()?;
    let store = config.data.as_deref().map(Store::open).transpose()?;
    let store = store.map(Arc::new);
    let mut server = McpServer::with_starter_tools().with_metrics_tool();
    tools::register(server.tools_mut(), store.as_ref(), root.as_ref());

    info!(version = env!("CARGO_PKG_VERSION"), "server started");
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let served = runtime.block_on(serve(server));
    // A tool that ignores its cancel flag must not keep the process alive.
    runtime.shutdown_timeout(STOP_TIMEOUT);
    if let Some(store) = store {
        store.close()?;
    }
    Ok(served?)
}

fn main() -> ExitCode {
    let config = match Config::from_args(std::env::args_os().skip(1)) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let _log_guard = init_logging();
    match run(&config) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            error!(error = error.to_string(), "server failed");
            ExitCode::FAILURE
        }
    }
}
