#![forbid(unsafe_code)]
//! Hand-rolled JSON-RPC 2.0 wire types and validation for Project F (`mcp`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Required JSON-RPC protocol version string.
pub const JSONRPC_VERSION: &str = "2.0";

/// Standard JSON-RPC 2.0 error codes.
pub const PARSE_ERROR: i32 = -32700;
pub const INVALID_REQUEST: i32 = -32600;
pub const METHOD_NOT_FOUND: i32 = -32601;
pub const INVALID_PARAMS: i32 = -32602;
pub const INTERNAL_ERROR: i32 = -32603;

/// Defined by MCP revision 2026-07-28.
pub const UNSUPPORTED_PROTOCOL_VERSION: i32 = -32022;

/// Our own error codes, chosen to resemble HTTP's 503 and 504.
///
/// MCP revision 2026-07-28 wants new codes outside the range that JSON-RPC reserves
/// (`-32768` to `-32000`). Until Chapter 33 these were `-32001` and `-32002`.
pub const SERVER_OVERLOADED: i32 = 503;
pub const REQUEST_TIMEOUT: i32 = 504;

/// JSON-RPC 2.0 request identifier (number or string; null is rejected on requests).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RequestId {
    Number(i64),
    Text(String),
}

/// Incoming JSON-RPC 2.0 request or notification.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RpcRequest {
    pub jsonrpc: String,
    #[serde(default)]
    pub id: Option<RequestId>,
    pub method: String,
    #[serde(default)]
    pub params: Option<Value>,
}

impl RpcRequest {
    /// A JSON-RPC message without an `id` is a notification and MUST NOT receive a response.
    pub fn is_notification(&self) -> bool {
        self.id.is_none()
    }
}

/// JSON-RPC 2.0 error object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RpcError {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl RpcError {
    pub fn new(code: i32, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            data: None,
        }
    }

    pub fn parse_error(detail: impl Into<String>) -> Self {
        Self::new(PARSE_ERROR, format!("Parse error: {}", detail.into()))
    }

    pub fn invalid_request(detail: impl Into<String>) -> Self {
        Self::new(
            INVALID_REQUEST,
            format!("Invalid Request: {}", detail.into()),
        )
    }

    pub fn method_not_found(method: &str) -> Self {
        Self::new(METHOD_NOT_FOUND, format!("Method not found: {method}"))
    }

    pub fn invalid_params(detail: impl Into<String>) -> Self {
        Self::new(INVALID_PARAMS, format!("Invalid params: {}", detail.into()))
    }

    pub fn internal(detail: impl Into<String>) -> Self {
        Self::new(INTERNAL_ERROR, format!("Internal error: {}", detail.into()))
    }

    pub fn overloaded(detail: impl Into<String>) -> Self {
        Self::new(
            SERVER_OVERLOADED,
            format!("Server overloaded: {}", detail.into()),
        )
    }

    pub fn timeout(detail: impl Into<String>) -> Self {
        Self::new(
            REQUEST_TIMEOUT,
            format!("Request timeout: {}", detail.into()),
        )
    }
}

/// Outgoing JSON-RPC 2.0 response object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RpcResponse {
    pub jsonrpc: String,
    pub id: Option<RequestId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<RpcError>,
}

impl RpcResponse {
    pub fn ok(id: RequestId, result: Value) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.to_owned(),
            id: Some(id),
            result: Some(result),
            error: None,
        }
    }

    pub fn err(id: Option<RequestId>, error: RpcError) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.to_owned(),
            id,
            result: None,
            error: Some(error),
        }
    }
}

/// Parses and validates a single JSON-RPC 2.0 message line.
///
/// Returns `Err(Box<RpcResponse>)` pre-populated with the exact JSON-RPC error code
/// (`-32700` for malformed JSON, `-32600` for invalid envelope fields).
pub fn parse_request(line: &str) -> Result<RpcRequest, Box<RpcResponse>> {
    let raw: Value = serde_json::from_str(line)
        .map_err(|e| Box::new(RpcResponse::err(None, RpcError::parse_error(e.to_string()))))?;

    let Some(obj) = raw.as_object() else {
        return Err(Box::new(RpcResponse::err(
            None,
            RpcError::invalid_request("request must be a JSON object"),
        )));
    };

    // Extract `id` early if valid so `-32600` errors can echo it back.
    let extracted_id: Option<RequestId> = obj
        .get("id")
        .and_then(|v| serde_json::from_value::<RequestId>(v.clone()).ok());

    if let Some(id_val) = obj.get("id")
        && !(id_val.is_i64() || id_val.is_string())
    {
        return Err(Box::new(RpcResponse::err(
            None,
            RpcError::invalid_request("`id` must be an integer or string"),
        )));
    }

    let req: RpcRequest = serde_json::from_value(raw).map_err(|e| {
        Box::new(RpcResponse::err(
            extracted_id.clone(),
            RpcError::invalid_request(e.to_string()),
        ))
    })?;

    if req.jsonrpc != JSONRPC_VERSION {
        return Err(Box::new(RpcResponse::err(
            req.id,
            RpcError::invalid_request(format!("unsupported jsonrpc version `{}`", req.jsonrpc)),
        )));
    }

    if req.method.is_empty() {
        return Err(Box::new(RpcResponse::err(
            req.id,
            RpcError::invalid_request("`method` must not be empty"),
        )));
    }

    Ok(req)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_valid_request_and_notification() {
        let req = parse_request(r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#).unwrap();
        assert_eq!(req.id, Some(RequestId::Number(1)));
        assert!(!req.is_notification());

        let notif =
            parse_request(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).unwrap();
        assert!(notif.is_notification());
    }

    #[test]
    fn parse_errors_use_standard_jsonrpc_codes() {
        let malformed = parse_request("{not json").unwrap_err();
        assert_eq!(malformed.error.unwrap().code, PARSE_ERROR);
        assert_eq!(malformed.id, None);

        let wrong_ver =
            parse_request(r#"{"jsonrpc":"1.0","id":"req-9","method":"ping"}"#).unwrap_err();
        assert_eq!(wrong_ver.error.unwrap().code, INVALID_REQUEST);
        assert_eq!(wrong_ver.id, Some(RequestId::Text("req-9".to_owned())));
    }
}
