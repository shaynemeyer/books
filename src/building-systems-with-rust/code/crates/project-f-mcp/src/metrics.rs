#![forbid(unsafe_code)]
//! Request metrics for Project F (`mcp`), added in Chapter 32.
//!
//! Names follow the OpenTelemetry conventions for MCP servers, and
//! [`ServerMetrics::render`] writes the Prometheus text format.

use crate::jsonrpc::{INVALID_PARAMS, INVALID_REQUEST, METHOD_NOT_FOUND, PARSE_ERROR, RpcResponse};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

/// Upper bounds of the histogram buckets, in seconds.
///
/// These are the bounds OpenTelemetry recommends for
/// `mcp.server.operation.duration`, plus 1 ms for fast local tools.
pub const BUCKET_BOUNDS: [f64; 15] = [
    0.001, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0, 30.0, 60.0, 120.0, 300.0,
];

/// Label value for anything outside the fixed set of names.
pub const OTHER: &str = "_OTHER";

/// What a request asks for. Every value comes from a fixed set, never from the client.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Operation {
    pub method: &'static str,
    pub tool: Option<String>,
}

/// How a request ended. Both fields are `None` for a success.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Outcome {
    /// The JSON-RPC error code, if the reply has one.
    pub status_code: Option<i32>,
    /// Set only when the server or the tool failed, not when the request was wrong.
    pub error_type: Option<String>,
}

impl Outcome {
    pub fn of(reply: &RpcResponse) -> Self {
        if let Some(error) = &reply.error {
            let callers_mistake = [
                PARSE_ERROR,
                INVALID_REQUEST,
                METHOD_NOT_FOUND,
                INVALID_PARAMS,
            ]
            .contains(&error.code);
            return Self {
                status_code: Some(error.code),
                error_type: (!callers_mistake).then(|| error.code.to_string()),
            };
        }
        let tool_failed = reply
            .result
            .as_ref()
            .is_some_and(|result| result["isError"] == true);
        Self {
            status_code: None,
            error_type: tool_failed.then(|| OTHER.to_owned()),
        }
    }
}

/// Request durations counted into buckets.
#[derive(Debug, Default)]
pub struct Histogram {
    /// One count per bound, then one for everything slower.
    buckets: [AtomicU64; BUCKET_BOUNDS.len() + 1],
    sum_nanos: AtomicU64,
}

impl Histogram {
    pub fn observe(&self, duration: Duration) {
        let seconds = duration.as_secs_f64();
        let bucket = BUCKET_BOUNDS.partition_point(|&bound| bound < seconds);
        self.buckets[bucket].fetch_add(1, Ordering::Relaxed);
        self.sum_nanos
            .fetch_add(duration.as_nanos() as u64, Ordering::Relaxed);
    }

    pub fn count(&self) -> u64 {
        self.buckets.iter().map(|b| b.load(Ordering::Relaxed)).sum()
    }
}

/// A number that goes up and down, such as the requests in flight.
#[derive(Debug, Clone, Default)]
pub struct Gauge(Arc<AtomicU64>);

impl Gauge {
    /// Adds one until the returned guard is dropped, even by a panic.
    pub fn enter(&self) -> GaugeGuard {
        self.0.fetch_add(1, Ordering::Relaxed);
        GaugeGuard(self.clone())
    }

    pub fn get(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }
}

/// Subtracts one from its [`Gauge`] when dropped.
#[derive(Debug)]
pub struct GaugeGuard(Gauge);

impl Drop for GaugeGuard {
    fn drop(&mut self) {
        self.0.0.fetch_sub(1, Ordering::Relaxed);
    }
}

type Series = (Operation, Outcome);

/// Every metric of one server.
#[derive(Debug, Default)]
pub struct ServerMetrics {
    durations: RwLock<BTreeMap<Series, Arc<Histogram>>>,
    /// Requests whose client is still waiting for a reply.
    pub in_flight: Gauge,
    /// Handlers running on a blocking thread, including any that have timed out.
    pub handlers_running: Gauge,
    pub parse_errors: AtomicU64,
}

impl ServerMetrics {
    /// Records one finished request.
    pub fn observe(&self, operation: &Operation, outcome: &Outcome, duration: Duration) {
        let series = (operation.clone(), outcome.clone());
        let known = self
            .durations
            .read()
            .expect("metrics lock")
            .get(&series)
            .cloned();
        let histogram = known.unwrap_or_else(|| {
            let mut durations = self.durations.write().expect("metrics lock");
            Arc::clone(durations.entry(series).or_default())
        });
        histogram.observe(duration);
    }

    /// Writes all metrics in the Prometheus text format.
    pub fn render(&self) -> String {
        let mut out = String::new();
        for (name, gauge) in [
            ("mcp_server_requests_in_flight", &self.in_flight),
            ("mcp_server_handlers_running", &self.handlers_running),
        ] {
            let _ = writeln!(out, "# TYPE {name} gauge\n{name} {}", gauge.get());
        }
        let parse_errors = self.parse_errors.load(Ordering::Relaxed);
        let _ = writeln!(
            out,
            "# TYPE mcp_server_parse_errors_total counter\nmcp_server_parse_errors_total {parse_errors}"
        );

        let name = "mcp_server_operation_duration_seconds";
        let _ = writeln!(out, "# TYPE {name} histogram");
        for (series, histogram) in self.durations.read().expect("metrics lock").iter() {
            render_histogram(&mut out, name, &labels(series), histogram);
        }
        out
    }
}

fn labels((operation, outcome): &Series) -> String {
    let mut labels = format!("mcp_method_name=\"{}\"", operation.method);
    if let Some(tool) = &operation.tool {
        let _ = write!(labels, ",gen_ai_tool_name=\"{tool}\"");
    }
    if let Some(code) = outcome.status_code {
        let _ = write!(labels, ",rpc_status_code=\"{code}\"");
    }
    if let Some(error_type) = &outcome.error_type {
        let _ = write!(labels, ",error_type=\"{error_type}\"");
    }
    labels
}

/// Prometheus buckets are cumulative: each one counts everything up to its bound.
fn render_histogram(out: &mut String, name: &str, labels: &str, histogram: &Histogram) {
    let mut total = 0;
    for (i, bucket) in histogram.buckets.iter().enumerate() {
        total += bucket.load(Ordering::Relaxed);
        let bound = BUCKET_BOUNDS
            .get(i)
            .map_or("+Inf".to_owned(), f64::to_string);
        let _ = writeln!(out, "{name}_bucket{{{labels},le=\"{bound}\"}} {total}");
    }
    let sum = Duration::from_nanos(histogram.sum_nanos.load(Ordering::Relaxed)).as_secs_f64();
    let _ = writeln!(out, "{name}_sum{{{labels}}} {sum}");
    let _ = writeln!(out, "{name}_count{{{labels}}} {total}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jsonrpc::{REQUEST_TIMEOUT, RequestId, RpcError};
    use serde_json::json;

    fn echo() -> Operation {
        Operation {
            method: "tools/call",
            tool: Some("echo".to_owned()),
        }
    }

    #[test]
    fn buckets_are_cumulative_and_include_their_upper_bound() {
        let metrics = ServerMetrics::default();
        for millis in [1, 2, 10, 400_000] {
            metrics.observe(&echo(), &Outcome::default(), Duration::from_millis(millis));
        }
        let text = metrics.render();
        let labels = "mcp_method_name=\"tools/call\",gen_ai_tool_name=\"echo\"";
        let name = "mcp_server_operation_duration_seconds";
        for line in [
            format!("{name}_bucket{{{labels},le=\"0.001\"}} 1"),
            format!("{name}_bucket{{{labels},le=\"0.01\"}} 3"),
            format!("{name}_bucket{{{labels},le=\"300\"}} 3"),
            format!("{name}_bucket{{{labels},le=\"+Inf\"}} 4"),
            format!("{name}_sum{{{labels}}} 400.013"),
            format!("{name}_count{{{labels}}} 4"),
        ] {
            assert!(
                text.lines().any(|l| l == line),
                "missing {line} in:\n{text}"
            );
        }
    }

    #[test]
    fn only_the_servers_own_failures_have_an_error_type() {
        let reply = |code| RpcResponse::err(None, RpcError::new(code, "detail"));
        assert_eq!(Outcome::of(&reply(INVALID_PARAMS)).error_type, None);
        assert_eq!(
            Outcome::of(&reply(REQUEST_TIMEOUT)).error_type.as_deref(),
            Some("-32002")
        );
        let failed_tool = RpcResponse::ok(RequestId::Number(1), json!({ "isError": true }));
        assert_eq!(Outcome::of(&failed_tool).error_type.as_deref(), Some(OTHER));
    }

    #[test]
    fn gauge_guard_counts_down_even_after_a_panic() {
        let gauge = Gauge::default();
        let in_thread = gauge.clone();
        let result = std::thread::spawn(move || {
            let _running = in_thread.enter();
            assert_eq!(in_thread.get(), 1);
            panic!("tool failed");
        })
        .join();
        assert!(result.is_err());
        assert_eq!(gauge.get(), 0);
    }

    #[test]
    fn no_count_is_lost_between_threads() {
        let metrics = ServerMetrics::default();
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    for _ in 0..1_000 {
                        metrics.observe(&echo(), &Outcome::default(), Duration::from_micros(50));
                    }
                });
            }
        });
        assert!(
            metrics
                .render()
                .contains("_count{mcp_method_name=\"tools/call\",gen_ai_tool_name=\"echo\"} 4000")
        );
    }
}
