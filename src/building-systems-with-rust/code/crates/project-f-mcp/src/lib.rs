#![forbid(unsafe_code)]
//! Project F (`mcp`): hand-rolled asynchronous Model Context Protocol (MCP)
//! server over newline-delimited JSON-RPC 2.0 stdio, with concurrent request
//! limits, timeouts, and bounded-queue backpressure (Chapter 24), and a span,
//! a log event and metrics for every request (Chapter 32).

pub mod jsonrpc;
pub mod limits;
pub mod mcp;
pub mod metrics;
pub mod observe;
pub mod transport;
pub mod validate;

pub use jsonrpc::{
    INTERNAL_ERROR, INVALID_PARAMS, INVALID_REQUEST, JSONRPC_VERSION, METHOD_NOT_FOUND,
    PARSE_ERROR, REQUEST_TIMEOUT, RequestId, RpcError, RpcRequest, RpcResponse, SERVER_OVERLOADED,
    parse_request,
};
pub use limits::{ConcurrentStats, OverloadPolicy, ServerLimits, serve_stdio_limited};
pub use mcp::{
    CallToolResult, MCP_PROTOCOL_VERSION, McpServer, ServerInfo, ToolContent, ToolDefinition,
    ToolRegistry,
};
pub use metrics::{Histogram, Operation, Outcome, ServerMetrics};
pub use observe::{RequestObserver, TraceParent};
pub use transport::{MAX_FRAME_BYTES, ServerStats, TransportError, read_bounded_line, serve_stdio};
pub use validate::{
    FieldSpec, FieldType, InputSchema, ValidationError, ValidationPolicy, validate_json_value,
    validate_tool_name,
};
