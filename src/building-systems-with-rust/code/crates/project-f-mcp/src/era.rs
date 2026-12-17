#![forbid(unsafe_code)]
//! The two eras of MCP, served side by side (Chapter 33).
//!
//! Until revision 2025-11-25, a connection starts with an `initialize` handshake. Since
//! revision 2026-07-28 there is no handshake, and every request names its own version.

use crate::jsonrpc::{RpcError, RpcRequest, UNSUPPORTED_PROTOCOL_VERSION};
use crate::mcp::ServerInfo;
use serde_json::{Value, json};

/// The newest revision with a handshake.
pub const LEGACY_VERSION: &str = "2025-11-25";
/// The revision in which every request stands on its own.
pub const MODERN_VERSION: &str = "2026-07-28";

const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const CAPABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
const SERVER_INFO_KEY: &str = "io.modelcontextprotocol/serverInfo";

/// Our tools can't change while the server runs, so a client may keep the list for an hour.
const LIST_TTL_MS: u64 = 3_600_000;

/// Which set of rules applies to one request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Era {
    Legacy,
    Modern,
}

impl Era {
    /// Decides from the request alone, as the 2026-07-28 revision requires.
    pub fn of(req: &RpcRequest) -> Result<Self, RpcError> {
        let meta = req.params.as_ref().and_then(|params| params.get("_meta"));
        let Some(version) = meta.and_then(|meta| meta.get(VERSION_KEY)) else {
            return match req.method.as_str() {
                "server/discover" => Err(missing(VERSION_KEY)),
                _ => Ok(Self::Legacy),
            };
        };
        if version != MODERN_VERSION {
            return Err(RpcError {
                code: UNSUPPORTED_PROTOCOL_VERSION,
                message: "Unsupported protocol version".to_owned(),
                data: Some(json!({
                    "supported": [MODERN_VERSION, LEGACY_VERSION],
                    "requested": version,
                })),
            });
        }
        if !meta.is_some_and(|meta| meta[CAPABILITIES_KEY].is_object()) {
            return Err(missing(CAPABILITIES_KEY));
        }
        Ok(Self::Modern)
    }

    /// Adds the fields that this era requires in every result.
    pub fn finish_result(self, method: &str, info: &ServerInfo, result: &mut Value) {
        if self == Self::Legacy {
            return;
        }
        result["resultType"] = json!("complete");
        result["_meta"] = json!({ SERVER_INFO_KEY: info });
        if matches!(method, "server/discover" | "tools/list") {
            result["ttlMs"] = json!(LIST_TTL_MS);
            result["cacheScope"] = json!("public");
        }
    }
}

fn missing(key: &str) -> RpcError {
    RpcError::invalid_params(format!("missing `_meta` field `{key}`"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jsonrpc::{INVALID_PARAMS, METHOD_NOT_FOUND, RpcResponse, parse_request};
    use crate::mcp::McpServer;

    fn ask(method: &str, meta: Value) -> RpcResponse {
        let line = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": {"_meta": meta}});
        let server = McpServer::with_starter_tools();
        server
            .handle_request(parse_request(&line.to_string()).unwrap())
            .unwrap()
    }

    fn modern() -> Value {
        json!({ VERSION_KEY: MODERN_VERSION, CAPABILITIES_KEY: {} })
    }

    #[test]
    fn a_modern_client_needs_no_handshake() {
        let found = ask("server/discover", modern()).result.unwrap();
        assert_eq!(found["supportedVersions"][0], MODERN_VERSION);
        assert_eq!(found["cacheScope"], "public");

        let list = ask("tools/list", modern()).result.unwrap();
        assert_eq!(list["resultType"], "complete");
        assert_eq!(list["_meta"][SERVER_INFO_KEY]["name"], "systems-rust-mcp");
    }

    #[test]
    fn each_era_has_its_own_methods() {
        let code = |reply: RpcResponse| reply.error.map(|error| error.code);
        assert_eq!(code(ask("ping", json!({}))), None);
        assert_eq!(code(ask("ping", modern())), Some(METHOD_NOT_FOUND));
        assert_eq!(code(ask("initialize", modern())), Some(METHOD_NOT_FOUND));
        let old_list = ask("tools/list", json!({})).result.unwrap();
        assert_eq!(old_list.get("resultType"), None);
    }

    #[test]
    fn a_bad_version_or_missing_field_is_refused() {
        let error = ask("tools/list", json!({ VERSION_KEY: "1900-01-01" })).error;
        let error = error.unwrap();
        assert_eq!(error.code, UNSUPPORTED_PROTOCOL_VERSION);
        assert_eq!(error.data.unwrap()["requested"], "1900-01-01");

        let no_capabilities = json!({ VERSION_KEY: MODERN_VERSION });
        for reply in [
            ask("tools/list", no_capabilities),
            ask("server/discover", json!({})),
        ] {
            assert_eq!(reply.error.unwrap().code, INVALID_PARAMS);
        }
    }
}
