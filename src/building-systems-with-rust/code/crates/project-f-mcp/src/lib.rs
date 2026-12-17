#![forbid(unsafe_code)]
//! Project F (`mcp`): hand-rolled asynchronous Model Context Protocol (MCP)
//! server over newline-delimited JSON-RPC 2.0 stdio, with concurrent request
//! limits, timeouts, and bounded-queue backpressure (Chapter 24), a span, a log
//! event and metrics for every request (Chapter 32), and Projects B, C and D as
//! tools that can be canceled (Chapter 33).

pub mod cancel;
pub mod config;
pub mod era;
pub mod jsonrpc;
pub mod limits;
pub mod mcp;
pub mod metrics;
pub mod observe;
pub mod tools;
pub mod transport;
pub mod validate;

pub use cancel::{ActiveCalls, CancelFlag};
pub use config::{Config, USAGE};
pub use era::{Era, LEGACY_VERSION, MODERN_VERSION};
pub use jsonrpc::{
    INTERNAL_ERROR, INVALID_PARAMS, INVALID_REQUEST, JSONRPC_VERSION, METHOD_NOT_FOUND,
    PARSE_ERROR, REQUEST_TIMEOUT, RequestId, RpcError, RpcRequest, RpcResponse, SERVER_OVERLOADED,
    UNSUPPORTED_PROTOCOL_VERSION, parse_request,
};
pub use limits::{ConcurrentStats, OverloadPolicy, ServerLimits, serve_stdio_limited};
pub use mcp::{
    CallToolResult, MCP_PROTOCOL_VERSION, McpServer, ServerInfo, ToolContent, ToolDefinition,
    ToolRegistry, ToolSpec,
};
pub use metrics::{Histogram, Operation, Outcome, ServerMetrics};
pub use observe::{RequestObserver, TraceParent};
pub use transport::{MAX_FRAME_BYTES, ServerStats, TransportError, read_bounded_line, serve_stdio};
pub use validate::{
    FieldSpec, FieldType, InputSchema, ValidationError, ValidationPolicy, validate_json_value,
    validate_tool_name,
};
