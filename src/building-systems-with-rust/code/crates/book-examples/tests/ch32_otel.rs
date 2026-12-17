//! Section 32.6: the same `tracing` spans, exported as OpenTelemetry spans that join a
//! trace started by another process.

use opentelemetry::propagation::TextMapPropagator;
use opentelemetry::trace::TracerProvider;
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::{InMemorySpanExporter, Sampler, SdkTracerProvider};
use std::collections::HashMap;
use tracing::{info, info_span};
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::layer::SubscriberExt;

fn handle_request(traceparent: &str) {
    let headers = HashMap::from([("traceparent".to_owned(), traceparent.to_owned())]);
    let caller = TraceContextPropagator::new().extract(&headers);
    let request = info_span!("request");
    request.set_parent(caller).unwrap();
    request.in_scope(|| {
        info!("accepted");
        info_span!("query").in_scope(|| {});
    });
}

fn export(sampler: Sampler, traceparent: &str) -> Vec<opentelemetry_sdk::trace::SpanData> {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .with_sampler(sampler)
        .build();
    let layer = tracing_opentelemetry::layer().with_tracer(provider.tracer("book"));
    let subscriber = tracing_subscriber::registry().with(layer);
    tracing::subscriber::with_default(subscriber, || handle_request(traceparent));
    exporter.get_finished_spans().unwrap()
}

#[test]
fn spans_join_the_callers_trace() {
    let spans = export(
        Sampler::AlwaysOn,
        "00-0af7651916cd43dd8448eb211c80319c-00f067aa0ba902b7-01",
    );
    let [query, request] = spans.as_slice() else {
        panic!("expected two spans, children first");
    };
    assert_eq!((&*query.name, &*request.name), ("query", "request"));
    for span in [query, request] {
        assert_eq!(
            span.span_context.trace_id().to_string(),
            "0af7651916cd43dd8448eb211c80319c"
        );
    }
    assert_eq!(request.parent_span_id.to_string(), "00f067aa0ba902b7");
    assert_eq!(query.parent_span_id, request.span_context.span_id());
    assert_eq!(request.events.len(), 1);
}

#[test]
fn a_parent_based_sampler_follows_the_callers_decision() {
    let sampler = || Sampler::ParentBased(Box::new(Sampler::AlwaysOn));
    let sampled = "00-0af7651916cd43dd8448eb211c80319c-00f067aa0ba902b7-01";
    let not_sampled = "00-0af7651916cd43dd8448eb211c80319c-00f067aa0ba902b7-00";
    assert_eq!(export(sampler(), sampled).len(), 2);
    assert_eq!(export(sampler(), not_sampled).len(), 0);
}
