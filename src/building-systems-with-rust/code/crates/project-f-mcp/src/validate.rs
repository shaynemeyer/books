//! Strict MCP tool-input validation for Project F (`mcp`).
//!
//! Added in Chapter 28 (Security Engineering in Rust):
//! - [`ValidationPolicy`] caps tool name characters/length, iterative JSON
//!   nesting depth, total JSON node count, string byte lengths, and forbidden
//!   control characters (including NUL).
//! - [`InputSchema`] defines a strict allowlist of typed fields (`String`,
//!   `Integer`, `Boolean`), generates the MCP JSON Schema advertised in
//!   `tools/list`, and rejects unknown fields (`additionalProperties: false`)
//!   before a tool handler is ever called.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

/// Global resource and hygiene policy applied to every MCP `tools/call` request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValidationPolicy {
    pub max_tool_name_len: usize,
    pub max_depth: usize,
    pub max_nodes: usize,
    pub max_string_bytes: usize,
    pub reject_control_chars: bool,
}

impl Default for ValidationPolicy {
    fn default() -> Self {
        Self {
            max_tool_name_len: 64,
            max_depth: 16,
            max_nodes: 256,
            max_string_bytes: 16 * 1024,
            reject_control_chars: true,
        }
    }
}

/// Typed constraint on a single named argument field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldType {
    String { min_len: usize, max_len: usize },
    Integer { min: i64, max: i64 },
    Boolean,
}

/// Specification for one allowed argument field in an [`InputSchema`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSpec {
    pub name: String,
    pub description: String,
    pub kind: FieldType,
    pub required: bool,
}

/// Strict allowlist schema for an MCP tool's JSON `arguments` object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputSchema {
    pub fields: Vec<FieldSpec>,
    pub reject_unknown_fields: bool,
}

impl InputSchema {
    /// Creates an empty strict schema (rejecting unknown fields by default).
    pub fn strict() -> Self {
        Self {
            fields: Vec::new(),
            reject_unknown_fields: true,
        }
    }

    pub fn string_field(
        mut self,
        name: impl Into<String>,
        description: impl Into<String>,
        min_len: usize,
        max_len: usize,
        required: bool,
    ) -> Self {
        self.fields.push(FieldSpec {
            name: name.into(),
            description: description.into(),
            kind: FieldType::String { min_len, max_len },
            required,
        });
        self
    }

    pub fn integer_field(
        mut self,
        name: impl Into<String>,
        description: impl Into<String>,
        min: i64,
        max: i64,
        required: bool,
    ) -> Self {
        self.fields.push(FieldSpec {
            name: name.into(),
            description: description.into(),
            kind: FieldType::Integer { min, max },
            required,
        });
        self
    }

    pub fn bool_field(
        mut self,
        name: impl Into<String>,
        description: impl Into<String>,
        required: bool,
    ) -> Self {
        self.fields.push(FieldSpec {
            name: name.into(),
            description: description.into(),
            kind: FieldType::Boolean,
            required,
        });
        self
    }

    /// Generates the MCP `inputSchema` JSON object directly from this validator
    /// so advertised schemas and runtime checks stay in lockstep.
    pub fn to_json_schema(&self) -> Value {
        let mut props = Map::new();
        let mut required = Vec::new();
        for f in &self.fields {
            let prop = match f.kind {
                FieldType::String { min_len, max_len } => json!({
                    "type": "string",
                    "description": f.description,
                    "minLength": min_len,
                    "maxLength": max_len,
                }),
                FieldType::Integer { min, max } => json!({
                    "type": "integer",
                    "description": f.description,
                    "minimum": min,
                    "maximum": max,
                }),
                FieldType::Boolean => json!({
                    "type": "boolean",
                    "description": f.description,
                }),
            };
            props.insert(f.name.clone(), prop);
            if f.required {
                required.push(Value::String(f.name.clone()));
            }
        }
        let mut root = Map::new();
        root.insert("type".to_owned(), Value::String("object".to_owned()));
        root.insert("properties".to_owned(), Value::Object(props));
        if !required.is_empty() {
            root.insert("required".to_owned(), Value::Array(required));
        }
        if self.reject_unknown_fields {
            root.insert("additionalProperties".to_owned(), Value::Bool(false));
        }
        Value::Object(root)
    }

    /// Validates `arguments` against both `policy` and every field rule in `self`.
    pub fn validate(
        &self,
        arguments: &Value,
        policy: &ValidationPolicy,
    ) -> Result<(), ValidationError> {
        validate_json_value(arguments, policy)?;
        let Some(obj) = arguments.as_object() else {
            return Err(ValidationError::NotAnObject);
        };

        if self.reject_unknown_fields {
            for key in obj.keys() {
                if !self.fields.iter().any(|f| f.name == *key) {
                    return Err(ValidationError::UnknownField(key.clone()));
                }
            }
        }

        for spec in &self.fields {
            let Some(val) = obj.get(&spec.name) else {
                if spec.required {
                    return Err(ValidationError::MissingRequiredField(spec.name.clone()));
                }
                continue;
            };
            match spec.kind {
                FieldType::String { min_len, max_len } => {
                    let Some(s) = val.as_str() else {
                        return Err(ValidationError::TypeMismatch {
                            field: spec.name.clone(),
                            expected: "string",
                        });
                    };
                    if s.len() < min_len || s.len() > max_len {
                        return Err(ValidationError::OutOfRange {
                            field: spec.name.clone(),
                            detail: format!(
                                "string length {} outside allowed range {min_len}..={max_len}",
                                s.len()
                            ),
                        });
                    }
                }
                FieldType::Integer { min, max } => {
                    let Some(n) = val.as_i64() else {
                        return Err(ValidationError::TypeMismatch {
                            field: spec.name.clone(),
                            expected: "integer",
                        });
                    };
                    if n < min || n > max {
                        return Err(ValidationError::OutOfRange {
                            field: spec.name.clone(),
                            detail: format!("integer {n} outside allowed range {min}..={max}"),
                        });
                    }
                }
                FieldType::Boolean => {
                    if !val.is_boolean() {
                        return Err(ValidationError::TypeMismatch {
                            field: spec.name.clone(),
                            expected: "boolean",
                        });
                    }
                }
            }
        }

        Ok(())
    }
}

/// Structured validation failure mapped to JSON-RPC `INVALID_PARAMS` (`-32602`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    InvalidToolName(String),
    NotAnObject,
    NestingTooDeep {
        max_depth: usize,
    },
    TooManyNodes {
        max_nodes: usize,
    },
    StringTooLong {
        len: usize,
        max: usize,
    },
    ControlCharForbidden,
    UnknownField(String),
    MissingRequiredField(String),
    TypeMismatch {
        field: String,
        expected: &'static str,
    },
    OutOfRange {
        field: String,
        detail: String,
    },
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidToolName(name) => write!(f, "invalid tool name `{name}`"),
            Self::NotAnObject => write!(f, "`arguments` must be a JSON object"),
            Self::NestingTooDeep { max_depth } => {
                write!(f, "arguments exceed maximum JSON nesting depth {max_depth}")
            }
            Self::TooManyNodes { max_nodes } => {
                write!(f, "arguments exceed maximum JSON node count {max_nodes}")
            }
            Self::StringTooLong { len, max } => {
                write!(f, "string length {len} exceeds policy limit {max} bytes")
            }
            Self::ControlCharForbidden => {
                write!(f, "string contains forbidden NUL or control character")
            }
            Self::UnknownField(name) => write!(f, "unknown argument field `{name}`"),
            Self::MissingRequiredField(name) => write!(f, "missing required field `{name}`"),
            Self::TypeMismatch { field, expected } => {
                write!(f, "field `{field}` must have type {expected}")
            }
            Self::OutOfRange { field, detail } => write!(f, "field `{field}` invalid: {detail}"),
        }
    }
}

impl std::error::Error for ValidationError {}

/// Validates that a tool name is non-empty, bounded in length, and contains
/// only ASCII identifier characters (`A-Z`, `a-z`, `0-9`, `_`, `-`, `.`).
pub fn validate_tool_name(name: &str, policy: &ValidationPolicy) -> Result<(), ValidationError> {
    let valid = !name.is_empty()
        && name.len() <= policy.max_tool_name_len
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'));
    if !valid {
        return Err(ValidationError::InvalidToolName(name.to_owned()));
    }
    Ok(())
}

/// Iteratively validates a JSON value tree (zero recursion) against `policy`.
pub fn validate_json_value(
    value: &Value,
    policy: &ValidationPolicy,
) -> Result<(), ValidationError> {
    let mut stack: Vec<(&Value, usize)> = vec![(value, 0)];
    let mut nodes: usize = 0;

    while let Some((cur, depth)) = stack.pop() {
        nodes += 1;
        if nodes > policy.max_nodes {
            return Err(ValidationError::TooManyNodes {
                max_nodes: policy.max_nodes,
            });
        }
        if depth > policy.max_depth {
            return Err(ValidationError::NestingTooDeep {
                max_depth: policy.max_depth,
            });
        }

        match cur {
            Value::String(s) => check_string(s, policy)?,
            Value::Array(items) => {
                for item in items {
                    stack.push((item, depth + 1));
                }
            }
            Value::Object(map) => {
                for (k, v) in map {
                    check_string(k, policy)?;
                    stack.push((v, depth + 1));
                }
            }
            Value::Null | Value::Bool(_) | Value::Number(_) => {}
        }
    }

    Ok(())
}

fn check_string(s: &str, policy: &ValidationPolicy) -> Result<(), ValidationError> {
    if s.len() > policy.max_string_bytes {
        return Err(ValidationError::StringTooLong {
            len: s.len(),
            max: policy.max_string_bytes,
        });
    }
    if policy.reject_control_chars
        && s.chars()
            .any(|c| c.is_control() && !matches!(c, '\t' | '\n' | '\r'))
    {
        return Err(ValidationError::ControlCharForbidden);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jsonrpc::{INVALID_PARAMS, parse_request};
    use crate::mcp::McpServer;

    #[test]
    fn schema_enforces_types_ranges_unknown_fields_and_control_chars() {
        let policy = ValidationPolicy::default();
        let schema = InputSchema::strict()
            .string_field("path", "Relative path", 1, 128, true)
            .integer_field("limit", "Max results", 1, 500, false)
            .bool_field("dry_run", "Preview only", false);

        assert!(
            schema
                .validate(
                    &json!({"path": "logs/app.log", "limit": 10, "dry_run": true}),
                    &policy
                )
                .is_ok()
        );
        assert_eq!(
            schema.validate(&json!({"path": "ok", "extra": 1}), &policy),
            Err(ValidationError::UnknownField("extra".into()))
        );
        assert_eq!(
            schema.validate(&json!({"limit": 10}), &policy),
            Err(ValidationError::MissingRequiredField("path".into()))
        );
        assert!(matches!(
            schema.validate(&json!({"path": "ok", "limit": 9_999}), &policy),
            Err(ValidationError::OutOfRange { .. })
        ));
        assert_eq!(
            schema.validate(&json!({"path": "ok\0evil"}), &policy),
            Err(ValidationError::ControlCharForbidden)
        );
    }

    #[test]
    fn iterative_policy_rejects_deep_nesting_and_bad_tool_names() {
        let policy = ValidationPolicy {
            max_depth: 4,
            ..ValidationPolicy::default()
        };

        assert!(validate_tool_name("diskmap.scan_v1", &policy).is_ok());
        assert!(validate_tool_name("../etc/passwd", &policy).is_err());
        assert!(validate_tool_name("bad name\n", &policy).is_err());

        let deep = json!([[[[[1]]]]]);
        assert_eq!(
            validate_json_value(&deep, &policy),
            Err(ValidationError::NestingTooDeep { max_depth: 4 })
        );
    }

    #[test]
    fn mcp_server_rejects_malformed_tool_inputs_with_invalid_params() {
        let server = McpServer::with_starter_tools();

        // Unknown extra field on `echo` is rejected with JSON-RPC INVALID_PARAMS (-32602).
        let req = parse_request(
            r#"{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"echo","arguments":{"message":"hi","injected":true}}}"#,
        )
        .unwrap();
        let err = server.handle_request(req).unwrap().error.unwrap();
        assert_eq!(err.code, INVALID_PARAMS);
        assert!(err.message.contains("unknown argument field"));

        // Control character / NUL byte in `message` is rejected before handler runs.
        let req_nul = parse_request(
            r#"{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"echo","arguments":{"message":"hi\u0000there"}}}"#,
        )
        .unwrap();
        let err_nul = server.handle_request(req_nul).unwrap().error.unwrap();
        assert_eq!(err_nul.code, INVALID_PARAMS);

        // Invalid tool name rejected cleanly.
        let req_name = parse_request(
            r#"{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"../bad","arguments":{}}}"#,
        )
        .unwrap();
        let err_name = server.handle_request(req_name).unwrap().error.unwrap();
        assert_eq!(err_name.code, INVALID_PARAMS);
    }
}
