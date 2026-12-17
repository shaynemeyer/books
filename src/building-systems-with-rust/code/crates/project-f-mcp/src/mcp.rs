#![forbid(unsafe_code)]
//! Hand-rolled Model Context Protocol (MCP) skeleton pinned to revision `2025-11-25`.

use crate::jsonrpc::{RpcError, RpcRequest, RpcResponse};
use crate::metrics::{OTHER, Operation, ServerMetrics};
use crate::observe::{known_method, requested_tool};
use crate::validate::{
    InputSchema, ValidationError, ValidationPolicy, validate_json_value, validate_tool_name,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tracing::info_span;

/// Pinned MCP specification revision implemented by this Chapter 23 skeleton.
pub const MCP_PROTOCOL_VERSION: &str = "2025-11-25";

/// Identifying metadata returned during the `initialize` handshake.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerInfo {
    pub name: String,
    pub version: String,
}

/// Public schema metadata returned for each tool in `tools/list`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    #[serde(rename = "inputSchema")]
    pub input_schema: Value,
}

/// Single content item in a `tools/call` result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolContent {
    #[serde(rename = "type")]
    pub kind: String,
    pub text: String,
}

impl ToolContent {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            kind: "text".to_owned(),
            text: text.into(),
        }
    }
}

/// Result payload returned by `tools/call`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CallToolResult {
    pub content: Vec<ToolContent>,
    #[serde(
        rename = "isError",
        default,
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub is_error: bool,
}

impl CallToolResult {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            content: vec![ToolContent::text(text)],
            is_error: false,
        }
    }

    pub fn error_text(text: impl Into<String>) -> Self {
        Self {
            content: vec![ToolContent::text(text)],
            is_error: true,
        }
    }
}

type ToolFn = Box<dyn Fn(Value) -> Result<CallToolResult, String> + Send + Sync>;

struct RegisteredTool {
    definition: ToolDefinition,
    validator: Option<InputSchema>,
    handler: ToolFn,
}

/// Pluggable registry of MCP tools (extended with Projects B, C, and D in Chapter 33).
#[derive(Default)]
pub struct ToolRegistry {
    tools: BTreeMap<String, RegisteredTool>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<F>(&mut self, definition: ToolDefinition, handler: F)
    where
        F: Fn(Value) -> Result<CallToolResult, String> + Send + Sync + 'static,
    {
        self.tools.insert(
            definition.name.clone(),
            RegisteredTool {
                definition,
                validator: None,
                handler: Box::new(handler),
            },
        );
    }

    /// Registers a tool with a strict runtime [`InputSchema`] validator whose
    /// JSON Schema is also advertised directly in `tools/list`.
    pub fn register_validated<F>(
        &mut self,
        name: impl Into<String>,
        description: impl Into<String>,
        schema: InputSchema,
        handler: F,
    ) where
        F: Fn(Value) -> Result<CallToolResult, String> + Send + Sync + 'static,
    {
        let name = name.into();
        let definition = ToolDefinition {
            name: name.clone(),
            description: description.into(),
            input_schema: schema.to_json_schema(),
        };
        self.tools.insert(
            name,
            RegisteredTool {
                definition,
                validator: Some(schema),
                handler: Box::new(handler),
            },
        );
    }

    pub fn definitions(&self) -> Vec<ToolDefinition> {
        self.tools
            .values()
            .map(|entry| entry.definition.clone())
            .collect()
    }

    pub fn contains(&self, name: &str) -> bool {
        self.tools.contains_key(name)
    }

    pub fn validate(
        &self,
        name: &str,
        arguments: &Value,
        policy: &ValidationPolicy,
    ) -> Option<Result<(), ValidationError>> {
        let entry = self.tools.get(name)?;
        match &entry.validator {
            Some(schema) => Some(schema.validate(arguments, policy)),
            None => Some(validate_json_value(arguments, policy)),
        }
    }

    pub fn call(&self, name: &str, arguments: Value) -> Option<Result<CallToolResult, String>> {
        self.tools.get(name).map(|entry| (entry.handler)(arguments))
    }
}

/// Stateful hand-rolled MCP server dispatching JSON-RPC 2.0 requests.
///
/// Uses an [`AtomicBool`] for the `initialized` flag so `&McpServer` can be
/// shared via `Arc<McpServer>` across concurrent request tasks (Chapter 24),
/// and enforces [`ValidationPolicy`] + per-tool [`InputSchema`] validation on
/// every `tools/call` request (Chapter 28).
pub struct McpServer {
    info: ServerInfo,
    tools: ToolRegistry,
    policy: ValidationPolicy,
    initialized: AtomicBool,
    metrics: Arc<ServerMetrics>,
}

impl McpServer {
    pub fn new(info: ServerInfo, tools: ToolRegistry) -> Self {
        Self {
            info,
            tools,
            policy: ValidationPolicy::default(),
            initialized: AtomicBool::new(false),
            metrics: Arc::default(),
        }
    }

    /// Overrides the global [`ValidationPolicy`] enforced on `tools/call`.
    pub fn with_policy(mut self, policy: ValidationPolicy) -> Self {
        self.policy = policy;
        self
    }

    /// Creates the starter server with strictly validated `echo` and `server_info` tools.
    pub fn with_starter_tools() -> Self {
        let info = ServerInfo {
            name: "systems-rust-mcp".to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
        };
        let mut tools = ToolRegistry::new();

        tools.register_validated(
            "echo",
            "Echoes a text message back to the caller.",
            InputSchema::strict().string_field("message", "Text to echo back", 1, 4_096, true),
            |args| {
                let message = args
                    .get("message")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "missing required string field `message`".to_owned())?;
                Ok(CallToolResult::text(message))
            },
        );

        let info_copy = info.clone();
        tools.register_validated(
            "server_info",
            "Returns the server name, crate version, and MCP protocol revision.",
            InputSchema::strict(),
            move |_args| {
                Ok(CallToolResult::text(format!(
                    "{} {} (MCP {})",
                    info_copy.name, info_copy.version, MCP_PROTOCOL_VERSION
                )))
            },
        );

        Self::new(info, tools)
    }

    /// Adds a `server_metrics` tool that returns the metrics as Prometheus text.
    pub fn with_metrics_tool(mut self) -> Self {
        let metrics = Arc::clone(&self.metrics);
        self.tools.register_validated(
            "server_metrics",
            "Returns request counts, durations and load for this server.",
            InputSchema::strict(),
            move |_args| Ok(CallToolResult::text(metrics.render())),
        );
        self
    }

    pub fn metrics(&self) -> &Arc<ServerMetrics> {
        &self.metrics
    }

    /// Describes a request using only names that the server knows.
    pub fn operation(&self, req: &RpcRequest) -> Operation {
        let method = known_method(&req.method).unwrap_or(OTHER);
        let tool = (method == "tools/call").then(|| {
            requested_tool(req.params.as_ref())
                .filter(|name| self.tools.contains(name))
                .unwrap_or(OTHER)
                .to_owned()
        });
        Operation { method, tool }
    }

    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::Acquire)
    }

    pub fn tools_mut(&mut self) -> &mut ToolRegistry {
        &mut self.tools
    }

    /// Dispatches one validated JSON-RPC request or notification.
    ///
    /// Returns `None` for notifications (per JSON-RPC 2.0, notifications never receive a reply).
    pub fn handle_request(&self, req: RpcRequest) -> Option<RpcResponse> {
        let Some(id) = req.id else {
            // Notifications produce no response.
            if req.method == "notifications/initialized" {
                self.initialized.store(true, Ordering::Release);
            }
            return None;
        };

        let response = match req.method.as_str() {
            "initialize" => RpcResponse::ok(
                id,
                json!({
                    "protocolVersion": MCP_PROTOCOL_VERSION,
                    "capabilities": {
                        "tools": {}
                    },
                    "serverInfo": self.info
                }),
            ),
            "ping" => RpcResponse::ok(id, json!({})),
            "tools/list" => RpcResponse::ok(
                id,
                json!({
                    "tools": self.tools.definitions()
                }),
            ),
            "tools/call" => self.handle_tool_call(id, req.params),
            other => RpcResponse::err(Some(id), RpcError::method_not_found(other)),
        };

        Some(response)
    }

    fn handle_tool_call(
        &self,
        id: crate::jsonrpc::RequestId,
        params: Option<Value>,
    ) -> RpcResponse {
        let Some(params_obj) = params.as_ref().and_then(Value::as_object) else {
            return RpcResponse::err(
                Some(id),
                RpcError::invalid_params("`params` must be an object with `name`"),
            );
        };

        let Some(name) = params_obj.get("name").and_then(Value::as_str) else {
            return RpcResponse::err(
                Some(id),
                RpcError::invalid_params("missing string `params.name`"),
            );
        };

        if let Err(err) = validate_tool_name(name, &self.policy) {
            return RpcResponse::err(Some(id), RpcError::invalid_params(err.to_string()));
        }

        let arguments = params_obj
            .get("arguments")
            .cloned()
            .unwrap_or_else(|| json!({}));

        match self.tools.validate(name, &arguments, &self.policy) {
            None => {
                return RpcResponse::err(
                    Some(id),
                    RpcError::invalid_params(format!("unknown tool `{name}`")),
                );
            }
            Some(Err(err)) => {
                return RpcResponse::err(Some(id), RpcError::invalid_params(err.to_string()));
            }
            Some(Ok(())) => {}
        }

        let span = info_span!("execute_tool", gen_ai.tool.name = name);
        match span.in_scope(|| self.tools.call(name, arguments)) {
            None => RpcResponse::err(
                Some(id),
                RpcError::invalid_params(format!("unknown tool `{name}`")),
            ),
            Some(Ok(result)) => match serde_json::to_value(result) {
                Ok(val) => RpcResponse::ok(id, val),
                Err(e) => RpcResponse::err(Some(id), RpcError::internal(e.to_string())),
            },
            Some(Err(msg)) => {
                let err_result = CallToolResult::error_text(msg);
                match serde_json::to_value(err_result) {
                    Ok(val) => RpcResponse::ok(id, val),
                    Err(e) => RpcResponse::err(Some(id), RpcError::internal(e.to_string())),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jsonrpc::{INVALID_PARAMS, METHOD_NOT_FOUND, parse_request};

    #[test]
    fn mcp_lifecycle_and_tool_dispatch() {
        let server = McpServer::with_starter_tools();
        assert!(!server.is_initialized());

        let init = parse_request(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"0.1"}}}"#,
        )
        .unwrap();
        let reply = server.handle_request(init).unwrap();
        assert_eq!(
            reply.result.unwrap()["protocolVersion"],
            MCP_PROTOCOL_VERSION
        );

        let notif =
            parse_request(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).unwrap();
        assert!(server.handle_request(notif).is_none());
        assert!(server.is_initialized());

        let list = parse_request(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).unwrap();
        let tools = server.handle_request(list).unwrap().result.unwrap();
        assert_eq!(tools["tools"].as_array().unwrap().len(), 2);

        let call = parse_request(
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"echo","arguments":{"message":"hello mcp"}}}"#,
        )
        .unwrap();
        let res = server.handle_request(call).unwrap().result.unwrap();
        assert_eq!(res["content"][0]["text"], "hello mcp");

        let unknown_tool = parse_request(
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"nope"}}"#,
        )
        .unwrap();
        assert_eq!(
            server
                .handle_request(unknown_tool)
                .unwrap()
                .error
                .unwrap()
                .code,
            INVALID_PARAMS
        );

        let unknown_method =
            parse_request(r#"{"jsonrpc":"2.0","id":5,"method":"resources/unknown"}"#).unwrap();
        assert_eq!(
            server
                .handle_request(unknown_method)
                .unwrap()
                .error
                .unwrap()
                .code,
            METHOD_NOT_FOUND
        );
    }
}
