//! Blocking TCP server (`BlockingServer`) and client (`KvClient`) speaking
//! the mini-Redis wire protocol in front of [`KvEngine`].

#![forbid(unsafe_code)]

use crate::engine::KvEngine;
use crate::protocol::{
    Command, MAX_COMMAND_BUF, Response, encode_command, encode_response, execute_command,
    try_decode_command,
};
use crate::shutdown::ShutdownSignal;
use crate::wal::LogError;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::time::Duration;

/// Single-connection-at-a-time blocking TCP server in front of [`KvEngine`].
#[must_use = "call close() to flush and sync the underlying KvEngine"]
pub struct BlockingServer {
    listener: TcpListener,
    engine: KvEngine,
}

impl BlockingServer {
    /// Binds a blocking `TcpListener` on `addr` serving `engine`.
    pub fn bind(addr: SocketAddr, engine: KvEngine) -> io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        Ok(Self { listener, engine })
    }

    /// Returns the actual bound socket address (useful when binding port `0`).
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Accepts and serves one client connection until `QUIT`, EOF, or error.
    pub fn serve_one(&mut self, read_timeout: Option<Duration>) -> io::Result<usize> {
        let (stream, _peer) = self.listener.accept()?;
        handle_blocking_connection(&mut self.engine, stream, read_timeout)
    }

    /// Serves sequential connections until `shutdown.is_requested()` becomes true.
    pub fn serve_until(
        &mut self,
        shutdown: &ShutdownSignal,
        read_timeout: Option<Duration>,
    ) -> io::Result<usize> {
        self.listener.set_nonblocking(true)?;
        let mut total_cmds = 0;
        while !shutdown.is_requested() {
            match self.listener.accept() {
                Ok((stream, _peer)) => {
                    stream.set_nonblocking(false)?;
                    total_cmds +=
                        handle_blocking_connection(&mut self.engine, stream, read_timeout)?;
                }
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(err) => return Err(err),
            }
        }
        Ok(total_cmds)
    }

    /// Consumes the server and closes the underlying [`KvEngine`] cleanly.
    pub fn close(self) -> Result<(), LogError> {
        self.engine.close()
    }
}

fn handle_blocking_connection(
    engine: &mut KvEngine,
    mut stream: TcpStream,
    read_timeout: Option<Duration>,
) -> io::Result<usize> {
    let _ = stream.set_nodelay(true);
    stream.set_read_timeout(read_timeout)?;
    let mut read_buf = Vec::new();
    let mut chunk = [0_u8; 4_096];
    let mut commands = 0;

    loop {
        match stream.read(&mut chunk) {
            Ok(0) => return Ok(commands),
            Ok(n) => {
                if read_buf.len().saturating_add(n) > MAX_COMMAND_BUF {
                    let err_wire =
                        encode_response(&Response::Error("buffer limit exceeded".into()));
                    let _ = stream.write_all(&err_wire);
                    return Ok(commands);
                }
                read_buf.extend_from_slice(&chunk[..n]);
                loop {
                    match try_decode_command(&mut read_buf) {
                        Ok(Some(cmd)) => {
                            commands += 1;
                            let (resp, should_close) = execute_command(engine, cmd);
                            stream.write_all(&encode_response(&resp))?;
                            if should_close {
                                return Ok(commands);
                            }
                        }
                        Ok(None) => break,
                        Err(err) => {
                            let wire = encode_response(&Response::Error(err.to_string()));
                            let _ = stream.write_all(&wire);
                            return Ok(commands);
                        }
                    }
                }
            }
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err)
                if matches!(
                    err.kind(),
                    io::ErrorKind::ConnectionReset
                        | io::ErrorKind::BrokenPipe
                        | io::ErrorKind::TimedOut
                ) =>
            {
                return Ok(commands);
            }
            Err(err) => return Err(err),
        }
    }
}

/// Blocking TCP client for Project B's mini-Redis protocol.
pub struct KvClient {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
}

impl KvClient {
    /// Connects to a running [`BlockingServer`] or [`crate::MioServer`].
    pub fn connect(addr: SocketAddr) -> io::Result<Self> {
        let writer = TcpStream::connect_timeout(&addr, Duration::from_secs(2))?;
        let _ = writer.set_nodelay(true);
        writer.set_read_timeout(Some(Duration::from_secs(2)))?;
        let reader = BufReader::new(writer.try_clone()?);
        Ok(Self { reader, writer })
    }

    pub fn send(&mut self, cmd: &Command) -> io::Result<Response> {
        self.writer.write_all(&encode_command(cmd))?;
        self.writer.flush()?;
        read_response(&mut self.reader)
    }

    pub fn ping(&mut self) -> io::Result<String> {
        match self.send(&Command::Ping)? {
            Response::Simple(s) => Ok(s),
            other => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("unexpected PING reply: {other:?}"),
            )),
        }
    }

    pub fn set(&mut self, key: &[u8], value: &[u8]) -> io::Result<()> {
        match self.send(&Command::Set {
            key: key.to_vec(),
            value: value.to_vec(),
        })? {
            Response::Simple(s) if s == "OK" => Ok(()),
            Response::Error(e) => Err(io::Error::other(e)),
            other => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("unexpected SET reply: {other:?}"),
            )),
        }
    }

    pub fn get(&mut self, key: &[u8]) -> io::Result<Option<Vec<u8>>> {
        match self.send(&Command::Get { key: key.to_vec() })? {
            Response::Bulk(v) => Ok(v),
            Response::Error(e) => Err(io::Error::other(e)),
            other => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("unexpected GET reply: {other:?}"),
            )),
        }
    }

    pub fn delete(&mut self, key: &[u8]) -> io::Result<bool> {
        match self.send(&Command::Del { key: key.to_vec() })? {
            Response::Integer(n) => Ok(n > 0),
            Response::Error(e) => Err(io::Error::other(e)),
            other => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("unexpected DEL reply: {other:?}"),
            )),
        }
    }

    pub fn compact(&mut self) -> io::Result<String> {
        match self.send(&Command::Compact)? {
            Response::Simple(s) => Ok(s),
            Response::Error(e) => Err(io::Error::other(e)),
            other => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("unexpected COMPACT reply: {other:?}"),
            )),
        }
    }

    pub fn quit(mut self) -> io::Result<()> {
        let _ = self.send(&Command::Quit)?;
        Ok(())
    }
}

fn read_response(reader: &mut BufReader<TcpStream>) -> io::Result<Response> {
    let mut line = String::new();
    let n = reader.read_line(&mut line)?;
    if n == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "server closed connection",
        ));
    }
    let trimmed = line.trim_end_matches(['\r', '\n']);
    let Some(first) = trimmed.as_bytes().first().copied() else {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "empty reply"));
    };
    let rest = &trimmed[1..];
    match first {
        b'+' => Ok(Response::Simple(rest.to_string())),
        b'-' => Ok(Response::Error(
            rest.strip_prefix("ERR ").unwrap_or(rest).to_string(),
        )),
        b':' => {
            let num = rest
                .parse::<u64>()
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "bad integer reply"))?;
            Ok(Response::Integer(num))
        }
        b'$' => {
            if rest == "-1" {
                return Ok(Response::Bulk(None));
            }
            let len: usize = rest
                .parse()
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "bad bulk length"))?;
            let mut body = vec![0_u8; len];
            reader.read_exact(&mut body)?;
            let mut crlf = [0_u8; 2];
            reader.read_exact(&mut crlf)?;
            if &crlf != b"\r\n" {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "missing bulk CRLF",
                ));
            }
            Ok(Response::Bulk(Some(body)))
        }
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("unknown reply prefix: {trimmed}"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::SyncMode;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::thread;

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("kvstore-tcp-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn blocking_server_serves_put_get_delete_compact_over_tcp() {
        let dir = temp_dir("blocking");
        let _ = fs::remove_dir_all(&dir);

        let engine = KvEngine::open(&dir, SyncMode::Full).unwrap();
        let mut server = BlockingServer::bind("127.0.0.1:0".parse().unwrap(), engine).unwrap();
        let addr = server.local_addr().unwrap();

        let handle = thread::spawn(move || {
            let cmds = server.serve_one(Some(Duration::from_secs(2))).unwrap();
            server.close().unwrap();
            cmds
        });

        let mut client = KvClient::connect(addr).unwrap();
        assert_eq!(client.ping().unwrap(), "PONG");
        client.set(b"lang", b"rust").unwrap();
        client.set(b"lang", b"rust-1.100").unwrap();
        assert_eq!(client.get(b"lang").unwrap(), Some(b"rust-1.100".to_vec()));
        assert_eq!(client.get(b"missing").unwrap(), None);
        client.set(b"tmp", b"bye").unwrap();
        assert!(client.delete(b"tmp").unwrap());
        assert!(!client.delete(b"tmp").unwrap());
        let compact_summary = client.compact().unwrap();
        assert!(compact_summary.starts_with("1 "));
        assert_eq!(client.get(b"lang").unwrap(), Some(b"rust-1.100".to_vec()));
        client.quit().unwrap();

        assert_eq!(handle.join().unwrap(), 11);
        fs::remove_dir_all(&dir).unwrap();
    }
}
