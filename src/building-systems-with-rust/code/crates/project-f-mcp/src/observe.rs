#![forbid(unsafe_code)]
//! Follows each request from the parsed line to its reply (Chapter 32).
//!
//! A [`RequestObserver`] owns the request's `tracing` span and records the same
//! outcome in the log and in [`ServerMetrics`], so the two can't disagree.

use crate::jsonrpc::{RequestId, RpcRequest, RpcResponse};
use crate::metrics::{GaugeGuard, Operation, Outcome, ServerMetrics};
use serde_json::Value;
use std::sync::Arc;
use std::time::Instant;
use tracing::{Span, field::Empty, info, info_span, warn};

/// Longest request id copied into the log. The client chooses the id.
const MAX_LOGGED_ID: usize = 64;

/// The caller's position in a distributed trace, from a W3C `traceparent` value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceParent<'a> {
    pub trace_id: &'a str,
    pub parent_id: &'a str,
    pub sampled: bool,
}

impl<'a> TraceParent<'a> {
    /// Parses version `00`, and returns `None` for anything else.
    pub fn parse(value: &'a str) -> Option<Self> {
        let mut parts = value.split('-');
        let (version, trace_id, parent_id, flags) =
            (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
        let valid = version == "00"
            && parts.next().is_none()
            && is_id(trace_id, 32)
            && is_id(parent_id, 16)
            && is_lower_hex(flags, 2);
        valid.then(|| Self {
            trace_id,
            parent_id,
            sampled: u8::from_str_radix(flags, 16).is_ok_and(|bits| bits & 1 == 1),
        })
    }
}

fn is_lower_hex(text: &str, len: usize) -> bool {
    text.len() == len && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The specification forbids ids that are all zeros.
fn is_id(text: &str, len: usize) -> bool {
    is_lower_hex(text, len) && text.bytes().any(|b| b != b'0')
}

/// The log span, timer and gauge of one request.
pub struct RequestObserver {
    span: Span,
    operation: Operation,
    started: Instant,
    metrics: Arc<ServerMetrics>,
    _in_flight: GaugeGuard,
}

impl RequestObserver {
    pub fn start(operation: Operation, req: &RpcRequest, metrics: Arc<ServerMetrics>) -> Self {
        let caller = req
            .params
            .as_ref()
            .and_then(|params| params.get("_meta")?.get("traceparent")?.as_str())
            .and_then(TraceParent::parse);
        let span = info_span!(
            "mcp.server",
            mcp.method.name = operation.method,
            gen_ai.tool.name = operation.tool.as_deref(),
            jsonrpc.request.id = req.id.as_ref().map(short_id),
            trace_id = caller.map(|c| c.trace_id),
            parent_id = caller.map(|c| c.parent_id),
            rpc.status_code = Empty,
            "error.type" = Empty,
        );
        Self {
            span,
            operation,
            started: Instant::now(),
            _in_flight: metrics.in_flight.enter(),
            metrics,
        }
    }

    pub fn span(&self) -> &Span {
        &self.span
    }

    /// Records the outcome as one log event and one histogram entry.
    pub fn finish(self, reply: &RpcResponse) {
        let elapsed = self.started.elapsed();
        let duration_us = elapsed.as_micros() as u64;
        let outcome = Outcome::of(reply);
        if let Some(code) = outcome.status_code {
            self.span.record("rpc.status_code", code);
        }
        if let Some(error_type) = outcome.error_type.as_deref() {
            self.span.record("error.type", error_type);
        }
        self.span.in_scope(|| match outcome.error_type {
            None => info!(duration_us, "request finished"),
            Some(_) => warn!(duration_us, "request failed"),
        });
        self.metrics.observe(&self.operation, &outcome, elapsed);
    }

    /// Records that the client canceled the request, so there is no reply.
    pub fn finish_canceled(self) {
        let elapsed = self.started.elapsed();
        let duration_us = elapsed.as_micros() as u64;
        self.span
            .in_scope(|| info!(duration_us, "request canceled"));
        self.metrics.observe(&self.operation, &canceled(), elapsed);
    }
}

/// The outcome of a request whose client stopped waiting for it.
fn canceled() -> Outcome {
    Outcome {
        status_code: None,
        error_type: Some("canceled".to_owned()),
    }
}

fn short_id(id: &RequestId) -> String {
    match id {
        RequestId::Number(n) => n.to_string(),
        RequestId::Text(text) => text.chars().take(MAX_LOGGED_ID).collect(),
    }
}

/// Names of the methods that may appear in logs and metric labels.
pub(crate) fn known_method(method: &str) -> Option<&'static str> {
    [
        "initialize",
        "ping",
        "server/discover",
        "tools/list",
        "tools/call",
    ]
    .into_iter()
    .find(|known| *known == method)
}

/// The tool a `tools/call` request names, exactly as the client sent it.
pub(crate) fn requested_tool(params: Option<&Value>) -> Option<&str> {
    params?.get("name")?.as_str()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traceparent_accepts_only_the_w3c_format() {
        let ok = TraceParent::parse("00-0af7651916cd43dd8448eb211c80319c-00f067aa0ba902b7-01");
        assert_eq!(
            ok,
            Some(TraceParent {
                trace_id: "0af7651916cd43dd8448eb211c80319c",
                parent_id: "00f067aa0ba902b7",
                sampled: true,
            })
        );
        for bad in [
            "",
            "00-0af7651916cd43dd8448eb211c80319c-00f067aa0ba902b7",
            "00-0AF7651916CD43DD8448EB211C80319C-00f067aa0ba902b7-01",
            "00-00000000000000000000000000000000-00f067aa0ba902b7-01",
            "00-0af7651916cd43dd8448eb211c80319c-0000000000000000-01",
            "ff-0af7651916cd43dd8448eb211c80319c-00f067aa0ba902b7-01",
            "00-0af7651916cd43dd8448eb211c80319c-00f067aa0ba902b7-01-extra",
        ] {
            assert_eq!(TraceParent::parse(bad), None, "input: {bad:?}");
        }
    }
}
