//! Sans-I/O "mini-Redis" wire protocol shared by both [`crate::BlockingServer`]
//! and [`crate::MioServer`].
//!
//! Commands (request line terminated by `\r\n`):
//! - `PING\r\n` -> `+PONG\r\n`
//! - `GET <key>\r\n` -> `$<len>\r\n<bytes>\r\n` or `$-1\r\n`
//! - `SET <key> <len>\r\n<len bytes>\r\n` -> `+OK\r\n`
//! - `DEL <key>\r\n` -> `:1\r\n` or `:0\r\n`
//! - `COMPACT\r\n` -> `+<live> <before> <after>\r\n`
//! - `QUIT\r\n` -> `+BYE\r\n` (closes connection)

#![forbid(unsafe_code)]

use crate::engine::KvEngine;
use std::fmt;

/// Hard per-connection read-buffer cap (64 KiB) to stop slowloris and
/// length-field OOM bombs.
pub const MAX_COMMAND_BUF: usize = 64 * 1024;

/// A decoded mini-Redis client command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Ping,
    Get { key: Vec<u8> },
    Set { key: Vec<u8>, value: Vec<u8> },
    Del { key: Vec<u8> },
    Compact,
    Quit,
}

/// A mini-Redis server response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Response {
    Simple(String),
    Integer(u64),
    Bulk(Option<Vec<u8>>),
    Error(String),
}

/// Errors produced while incrementally decoding a client command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProtocolError {
    BufferTooLarge { len: usize, max: usize },
    InvalidUtf8,
    InvalidCommand(String),
    InvalidLength,
    MissingCrlf,
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BufferTooLarge { len, max } => {
                write!(f, "command buffer {len} bytes exceeds limit {max}")
            }
            Self::InvalidUtf8 => write!(f, "command header is not valid UTF-8"),
            Self::InvalidCommand(msg) => write!(f, "invalid command: {msg}"),
            Self::InvalidLength => write!(f, "invalid SET value length"),
            Self::MissingCrlf => write!(f, "SET payload must end with CRLF"),
        }
    }
}

impl std::error::Error for ProtocolError {}

/// Attempts to decode one complete [`Command`] from the front of `buf`.
///
/// Returns `Ok(None)` when more bytes are needed from the socket, leaving `buf`
/// intact. Returns `Ok(Some(cmd))` and drains the consumed bytes when a full
/// command is available.
pub fn try_decode_command(buf: &mut Vec<u8>) -> Result<Option<Command>, ProtocolError> {
    if buf.len() > MAX_COMMAND_BUF {
        return Err(ProtocolError::BufferTooLarge {
            len: buf.len(),
            max: MAX_COMMAND_BUF,
        });
    }

    let Some(nl_pos) = buf.iter().position(|&b| b == b'\n') else {
        return Ok(None);
    };

    let line_end = if nl_pos > 0 && buf[nl_pos - 1] == b'\r' {
        nl_pos - 1
    } else {
        nl_pos
    };
    let header_consumed = nl_pos + 1;
    let line = std::str::from_utf8(&buf[..line_end]).map_err(|_| ProtocolError::InvalidUtf8)?;
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.is_empty() {
        buf.drain(..header_consumed);
        return Err(ProtocolError::InvalidCommand("empty line".into()));
    }

    match parts[0].to_ascii_uppercase().as_str() {
        "PING" if parts.len() == 1 => {
            buf.drain(..header_consumed);
            Ok(Some(Command::Ping))
        }
        "COMPACT" if parts.len() == 1 => {
            buf.drain(..header_consumed);
            Ok(Some(Command::Compact))
        }
        "QUIT" if parts.len() == 1 => {
            buf.drain(..header_consumed);
            Ok(Some(Command::Quit))
        }
        "GET" if parts.len() == 2 => {
            let key = parts[1].as_bytes().to_vec();
            buf.drain(..header_consumed);
            Ok(Some(Command::Get { key }))
        }
        "DEL" if parts.len() == 2 => {
            let key = parts[1].as_bytes().to_vec();
            buf.drain(..header_consumed);
            Ok(Some(Command::Del { key }))
        }
        "SET" if parts.len() == 3 => {
            let key = parts[1].as_bytes().to_vec();
            let val_len: usize = parts[2].parse().map_err(|_| ProtocolError::InvalidLength)?;
            let total = header_consumed
                .checked_add(val_len)
                .and_then(|n| n.checked_add(2))
                .ok_or(ProtocolError::InvalidLength)?;
            if total > MAX_COMMAND_BUF {
                return Err(ProtocolError::BufferTooLarge {
                    len: total,
                    max: MAX_COMMAND_BUF,
                });
            }
            if buf.len() < total {
                return Ok(None);
            }
            let payload_end = header_consumed + val_len;
            if &buf[payload_end..total] != b"\r\n" {
                return Err(ProtocolError::MissingCrlf);
            }
            let value = buf[header_consumed..payload_end].to_vec();
            buf.drain(..total);
            Ok(Some(Command::Set { key, value }))
        }
        other => Err(ProtocolError::InvalidCommand(other.to_string())),
    }
}

/// Serializes a [`Command`] into wire bytes.
pub fn encode_command(cmd: &Command) -> Vec<u8> {
    match cmd {
        Command::Ping => b"PING\r\n".to_vec(),
        Command::Compact => b"COMPACT\r\n".to_vec(),
        Command::Quit => b"QUIT\r\n".to_vec(),
        Command::Get { key } => {
            let mut out = Vec::with_capacity(6 + key.len());
            out.extend_from_slice(b"GET ");
            out.extend_from_slice(key);
            out.extend_from_slice(b"\r\n");
            out
        }
        Command::Del { key } => {
            let mut out = Vec::with_capacity(6 + key.len());
            out.extend_from_slice(b"DEL ");
            out.extend_from_slice(key);
            out.extend_from_slice(b"\r\n");
            out
        }
        Command::Set { key, value } => {
            let len_str = value.len().to_string();
            let mut out = Vec::with_capacity(9 + key.len() + len_str.len() + value.len());
            out.extend_from_slice(b"SET ");
            out.extend_from_slice(key);
            out.push(b' ');
            out.extend_from_slice(len_str.as_bytes());
            out.extend_from_slice(b"\r\n");
            out.extend_from_slice(value);
            out.extend_from_slice(b"\r\n");
            out
        }
    }
}

/// Serializes a [`Response`] into mini-Redis wire bytes.
pub fn encode_response(resp: &Response) -> Vec<u8> {
    match resp {
        Response::Simple(msg) => format!("+{msg}\r\n").into_bytes(),
        Response::Integer(n) => format!(":{n}\r\n").into_bytes(),
        Response::Bulk(None) => b"$-1\r\n".to_vec(),
        Response::Bulk(Some(bytes)) => {
            let header = format!("${}\r\n", bytes.len());
            let mut out = Vec::with_capacity(header.len() + bytes.len() + 2);
            out.extend_from_slice(header.as_bytes());
            out.extend_from_slice(bytes);
            out.extend_from_slice(b"\r\n");
            out
        }
        Response::Error(msg) => format!("-ERR {msg}\r\n").into_bytes(),
    }
}

/// Executes one decoded [`Command`] against [`KvEngine`], returning the
/// response and whether the server should close the connection after sending it.
pub fn execute_command(engine: &mut KvEngine, cmd: Command) -> (Response, bool) {
    match cmd {
        Command::Ping => (Response::Simple("PONG".into()), false),
        Command::Quit => (Response::Simple("BYE".into()), true),
        Command::Get { key } => match engine.get(&key) {
            Ok(val) => (Response::Bulk(val), false),
            Err(err) => (Response::Error(err.to_string()), false),
        },
        Command::Set { key, value } => match engine.put(&key, &value) {
            Ok(_) => (Response::Simple("OK".into()), false),
            Err(err) => (Response::Error(err.to_string()), false),
        },
        Command::Del { key } => match engine.delete(&key) {
            Ok(existed) => (Response::Integer(u64::from(existed)), false),
            Err(err) => (Response::Error(err.to_string()), false),
        },
        Command::Compact => match engine.compact() {
            Ok(rep) => (
                Response::Simple(format!(
                    "{} {} {}",
                    rep.live_records, rep.bytes_before, rep.bytes_after
                )),
                false,
            ),
            Err(err) => (Response::Error(err.to_string()), false),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sans_io_decoder_handles_one_byte_trickle_and_binary_values() {
        let bin_val = b"line1\r\n\0line2".to_vec();
        let mut wire = encode_command(&Command::Set {
            key: b"blob".to_vec(),
            value: bin_val.clone(),
        });
        wire.extend_from_slice(&encode_command(&Command::Get {
            key: b"blob".to_vec(),
        }));
        wire.extend_from_slice(&encode_command(&Command::Quit));

        let mut buf = Vec::new();
        let mut decoded = Vec::new();
        for &byte in &wire {
            buf.push(byte);
            while let Some(cmd) = try_decode_command(&mut buf).unwrap() {
                decoded.push(cmd);
            }
        }
        assert!(buf.is_empty());
        assert_eq!(
            decoded,
            vec![
                Command::Set {
                    key: b"blob".to_vec(),
                    value: bin_val,
                },
                Command::Get {
                    key: b"blob".to_vec(),
                },
                Command::Quit,
            ]
        );
    }

    #[test]
    fn decoder_rejects_oversized_set_length_before_buffering_body() {
        let mut buf = b"SET bomb 99999999\r\n".to_vec();
        assert!(matches!(
            try_decode_command(&mut buf),
            Err(ProtocolError::BufferTooLarge { .. })
        ));
    }
}
