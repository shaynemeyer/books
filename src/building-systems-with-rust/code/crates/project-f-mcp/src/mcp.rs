#![forbid(unsafe_code)]
//! Hand-rolled Model Context Protocol (MCP) server for revisions `2025-11-25` and `2026-07-28`.

use crate::cancel::CancelFlag;
use crate::era::{Era, LEGACY_VERSION, MODERN_VERSION};
use crate::jsonrpc::{RequestId, RpcError, RpcRequest, RpcResponse};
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

/// The revision offered to clients that open with an `initialize` handshake.
pub const MCP_PROTOCOL_VERSION: &str = LEGACY_VERSION;

/// Tells Claude when to use these tools. Both eras have a field for it.
const INSTRUCTIONS: &str = "Local tools for one directory and one key-value store. \
    Paths are relative to the served directory. Use `kv_list` to find keys.";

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
    /// Hints about what the tool does, such as `readOnlyHint`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotations: Option<Value>,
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
    /// The same result as JSON, for programs.
    #[serde(
        rename = "structuredContent",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub structured: Option<Value>,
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
            structured: None,
            is_error: false,
        }
    }

    /// A JSON object, sent both as data and as text for clients that only read text.
    pub fn json(value: Value) -> Self {
        Self {
            structured: Some(value.clone()),
            ..Self::text(value.to_string())
        }
    }

    pub fn error_text(text: impl Into<String>) -> Self {
        Self {
            is_error: true,
            ..Self::text(text)
        }
    }
}

type ToolFn = Box<dyn Fn(Value, &CancelFlag) -> Result<CallToolResult, String> + Send + Sync>;

/// Everything a client needs to know about a tool.
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub schema: InputSchema,
    /// `true` if the tool changes nothing, so that a client may run it without asking.
    pub read_only: bool,
}

struct RegisteredTool {
    definition: ToolDefinition,
    validator: Option<InputSchema>,
    handler: ToolFn,
}

/// Pluggable registry of MCP tools.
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
                handler: Box::new(move |args, _| handler(args)),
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
            annotations: None,
        };
        self.tools.insert(
            name,
            RegisteredTool {
                definition,
                validator: Some(schema),
                handler: Box::new(move |args, _| handler(args)),
            },
        );
    }

    /// Registers a tool that can be canceled while it runs.
    pub fn register_cancellable<F>(&mut self, spec: ToolSpec, handler: F)
    where
        F: Fn(Value, &CancelFlag) -> Result<CallToolResult, String> + Send + Sync + 'static,
    {
        let definition = ToolDefinition {
            name: spec.name.to_owned(),
            description: spec.description.to_owned(),
            input_schema: spec.schema.to_json_schema(),
            annotations: Some(json!({ "readOnlyHint": spec.read_only })),
        };
        self.tools.insert(
            spec.name.to_owned(),
            RegisteredTool {
                definition,
                validator: Some(spec.schema),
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

    pub fn call(
        &self,
        name: &str,
        arguments: Value,
        cancel: &CancelFlag,
    ) -> Option<Result<CallToolResult, String>> {
        self.tools
            .get(name)
            .map(|entry| (entry.handler)(arguments, cancel))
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

    /// Answers one request that nobody can cancel. See [`McpServer::dispatch`].
    pub fn handle_request(&self, req: RpcRequest) -> Option<RpcResponse> {
        self.dispatch(req, &CancelFlag::default())
    }

    /// Answers one request, under the rules of the era it belongs to.
    ///
    /// Returns `None` for notifications (per JSON-RPC 2.0, notifications never receive a reply).
    pub fn dispatch(&self, req: RpcRequest, cancel: &CancelFlag) -> Option<RpcResponse> {
        let Some(id) = req.id.clone() else {
            // Notifications produce no response.
            if req.method == "notifications/initialized" {
                self.initialized.store(true, Ordering::Release);
            }
            return None;
        };
        let era = match Era::of(&req) {
            Ok(era) => era,
            Err(error) => return Some(RpcResponse::err(Some(id), error)),
        };

        let mut response = match (era, req.method.as_str()) {
            (Era::Legacy, "initialize") => RpcResponse::ok(
                id,
                json!({
                    "protocolVersion": MCP_PROTOCOL_VERSION,
                    "capabilities": { "tools": {} },
                    "serverInfo": self.info,
                    "instructions": INSTRUCTIONS
                }),
            ),
            (Era::Legacy, "ping") => RpcResponse::ok(id, json!({})),
            (Era::Modern, "server/discover") => RpcResponse::ok(
                id,
                json!({
                    "supportedVersions": [MODERN_VERSION, LEGACY_VERSION],
                    "capabilities": { "tools": {} },
                    "instructions": INSTRUCTIONS
                }),
            ),
            (_, "tools/list") => RpcResponse::ok(id, json!({ "tools": self.tools.definitions() })),
            (_, "tools/call") => self.handle_tool_call(id, req.params, cancel),
            (_, other) => RpcResponse::err(Some(id), RpcError::method_not_found(other)),
        };
        if let Some(result) = &mut response.result {
            era.finish_result(&req.method, &self.info, result);
        }
        Some(response)
    }

    fn handle_tool_call(
        &self,
        id: RequestId,
        params: Option<Value>,
        cancel: &CancelFlag,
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
            // The model can correct its own arguments, so it has to see this message.
            Some(Err(err)) => {
                return tool_reply(id, CallToolResult::error_text(err.to_string()));
            }
            Some(Ok(())) => {}
        }

        let span = info_span!("execute_tool", gen_ai.tool.name = name);
        match span.in_scope(|| self.tools.call(name, arguments, cancel)) {
            None => RpcResponse::err(
                Some(id),
                RpcError::invalid_params(format!("unknown tool `{name}`")),
            ),
            Some(result) => tool_reply(id, result.unwrap_or_else(CallToolResult::error_text)),
        }
    }
}

fn tool_reply(id: RequestId, result: CallToolResult) -> RpcResponse {
    match serde_json::to_value(result) {
        Ok(value) => RpcResponse::ok(id, value),
        Err(error) => RpcResponse::err(Some(id), RpcError::internal(error.to_string())),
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
