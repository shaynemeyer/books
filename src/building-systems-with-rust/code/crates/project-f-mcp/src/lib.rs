#![forbid(unsafe_code)]
//! Project F (`mcp`): hand-rolled asynchronous Model Context Protocol (MCP)
//! server skeleton over newline-delimited JSON-RPC 2.0 stdio.

pub mod jsonrpc;
pub mod mcp;
pub mod transport;

pub use jsonrpc::{
    INTERNAL_ERROR, INVALID_PARAMS, INVALID_REQUEST, JSONRPC_VERSION, METHOD_NOT_FOUND,
    PARSE_ERROR, RequestId, RpcError, RpcRequest, RpcResponse, parse_request,
};
pub use mcp::{
    CallToolResult, MCP_PROTOCOL_VERSION, McpServer, ServerInfo, ToolContent, ToolDefinition,
    ToolRegistry,
};
pub use transport::{MAX_FRAME_BYTES, ServerStats, TransportError, read_bounded_line, serve_stdio};
