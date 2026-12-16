//! Single-threaded nonblocking TCP server (`MioServer`) built on `mio::Poll`,
//! sharing the exact same sans-I/O [`crate::protocol`] codec and [`KvEngine`].

#![forbid(unsafe_code)]

use crate::engine::KvEngine;
use crate::protocol::{
    MAX_COMMAND_BUF, Response, encode_response, execute_command, try_decode_command,
};
use crate::wal::LogError;
use mio::net::{TcpListener, TcpStream};
use mio::{Events, Interest, Poll, Token, Waker};
use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

const LISTENER_TOKEN: Token = Token(0);
const WAKER_TOKEN: Token = Token(1);

struct ConnState {
    stream: TcpStream,
    read_buf: Vec<u8>,
    write_buf: Vec<u8>,
    write_pos: usize,
    closing: bool,
    interest: Interest,
}

impl ConnState {
    fn new(stream: TcpStream) -> Self {
        Self {
            stream,
            read_buf: Vec::new(),
            write_buf: Vec::new(),
            write_pos: 0,
            closing: false,
            interest: Interest::READABLE,
        }
    }

    fn has_pending_writes(&self) -> bool {
        self.write_pos < self.write_buf.len()
    }

    fn queue_response(&mut self, resp: &Response) {
        self.write_buf.extend_from_slice(&encode_response(resp));
    }

    fn desired_interest(&self) -> Interest {
        if self.has_pending_writes() {
            Interest::READABLE | Interest::WRITABLE
        } else {
            Interest::READABLE
        }
    }
}

/// Single-threaded event-driven nonblocking server powered by `mio::Poll`.
///
/// Serves many concurrent, interleaved, or partially trickled TCP clients on a
/// single OS thread without allocating a thread stack per connection.
#[must_use = "call close() to flush and sync the underlying KvEngine"]
pub struct MioServer {
    poll: Poll,
    listener: TcpListener,
    engine: KvEngine,
    conns: HashMap<Token, ConnState>,
    next_token: usize,
}

impl MioServer {
    /// Binds a nonblocking `mio::net::TcpListener` on `addr` and returns both
    /// the server and an `Arc<Waker>` for clean cross-thread shutdown.
    pub fn bind(addr: SocketAddr, engine: KvEngine) -> io::Result<(Self, Arc<Waker>)> {
        let mut listener = TcpListener::bind(addr)?;
        let poll = Poll::new()?;
        poll.registry()
            .register(&mut listener, LISTENER_TOKEN, Interest::READABLE)?;
        let waker = Arc::new(Waker::new(poll.registry(), WAKER_TOKEN)?);
        let server = Self {
            poll,
            listener,
            engine,
            conns: HashMap::new(),
            next_token: 2,
        };
        Ok((server, waker))
    }

    /// Returns the actual bound socket address.
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Runs the `mio` readiness event loop until the returned [`Waker`] is
    /// signaled, returning the total number of commands processed.
    pub fn run(&mut self) -> io::Result<usize> {
        let mut events = Events::with_capacity(128);
        let mut commands_handled = 0;

        'event_loop: loop {
            match self
                .poll
                .poll(&mut events, Some(Duration::from_millis(250)))
            {
                Ok(()) => {}
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(err) => return Err(err),
            }

            for event in events.iter() {
                match event.token() {
                    WAKER_TOKEN => break 'event_loop,
                    LISTENER_TOKEN => self.accept_all()?,
                    token => {
                        commands_handled +=
                            self.handle_client(token, event.is_readable(), event.is_writable())?;
                    }
                }
            }
        }
        Ok(commands_handled)
    }

    fn accept_all(&mut self) -> io::Result<()> {
        // Edge-triggered rule: drain `accept()` until `WouldBlock`.
        loop {
            match self.listener.accept() {
                Ok((mut stream, _peer)) => {
                    let _ = stream.set_nodelay(true);
                    let token = Token(self.next_token);
                    self.next_token += 1;
                    self.poll
                        .registry()
                        .register(&mut stream, token, Interest::READABLE)?;
                    self.conns.insert(token, ConnState::new(stream));
                }
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(err) => return Err(err),
            }
        }
        Ok(())
    }

    fn handle_client(&mut self, token: Token, readable: bool, writable: bool) -> io::Result<usize> {
        let mut cmds = 0;
        let mut drop_conn = false;

        if let Some(conn) = self.conns.get_mut(&token) {
            if readable && !conn.closing {
                let mut chunk = [0_u8; 4_096];
                // Drain `read()` until `WouldBlock`.
                loop {
                    match conn.stream.read(&mut chunk) {
                        Ok(0) => {
                            conn.closing = true;
                            break;
                        }
                        Ok(n) => {
                            if conn.read_buf.len().saturating_add(n) > MAX_COMMAND_BUF {
                                conn.queue_response(&Response::Error(
                                    "buffer limit exceeded".into(),
                                ));
                                conn.closing = true;
                                break;
                            }
                            conn.read_buf.extend_from_slice(&chunk[..n]);
                            loop {
                                match try_decode_command(&mut conn.read_buf) {
                                    Ok(Some(cmd)) => {
                                        cmds += 1;
                                        let (resp, should_close) =
                                            execute_command(&mut self.engine, cmd);
                                        conn.queue_response(&resp);
                                        if should_close {
                                            conn.closing = true;
                                            break;
                                        }
                                    }
                                    Ok(None) => break,
                                    Err(err) => {
                                        conn.queue_response(&Response::Error(err.to_string()));
                                        conn.closing = true;
                                        break;
                                    }
                                }
                            }
                            if conn.closing {
                                break;
                            }
                        }
                        Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                        Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                        Err(_) => {
                            drop_conn = true;
                            break;
                        }
                    }
                }
            }

            if !drop_conn && (writable || conn.has_pending_writes()) {
                // Drain `write()` until empty or `WouldBlock`.
                while conn.has_pending_writes() {
                    match conn.stream.write(&conn.write_buf[conn.write_pos..]) {
                        Ok(0) => {
                            drop_conn = true;
                            break;
                        }
                        Ok(n) => {
                            conn.write_pos += n;
                        }
                        Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                        Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                        Err(_) => {
                            drop_conn = true;
                            break;
                        }
                    }
                }
                if !conn.has_pending_writes() {
                    conn.write_buf.clear();
                    conn.write_pos = 0;
                }
            }

            if conn.closing && !conn.has_pending_writes() {
                drop_conn = true;
            }

            if !drop_conn {
                let desired = conn.desired_interest();
                if desired != conn.interest {
                    conn.interest = desired;
                    self.poll
                        .registry()
                        .reregister(&mut conn.stream, token, desired)?;
                }
            }
        }

        if drop_conn && let Some(mut conn) = self.conns.remove(&token) {
            let _ = self.poll.registry().deregister(&mut conn.stream);
        }

        Ok(cmds)
    }

    /// Consumes the server and flushes/syncs the underlying [`KvEngine`].
    pub fn close(self) -> Result<(), LogError> {
        self.engine.close()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::KvClient;
    use crate::sync::SyncMode;
    use std::fs;
    use std::net::TcpStream as StdTcpStream;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::thread;

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("kvstore-mio-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn mio_server_serves_interleaved_clients_and_trickled_writes_on_one_thread() {
        let dir = temp_dir("interleaved");
        let _ = fs::remove_dir_all(&dir);

        let engine = KvEngine::open(&dir, SyncMode::Full).unwrap();
        let (mut server, waker) = MioServer::bind("127.0.0.1:0".parse().unwrap(), engine).unwrap();
        let addr = server.local_addr().unwrap();

        let handle = thread::spawn(move || {
            let cmds = server.run().unwrap();
            server.close().unwrap();
            cmds
        });

        // Client 1 trickles a partial SET command and pauses mid-frame.
        let mut raw_c1 = StdTcpStream::connect(addr).unwrap();
        raw_c1.set_nodelay(true).unwrap();
        raw_c1.write_all(b"SET slow ").unwrap();

        // While Client 1 is stalled mid-command, Client 2 runs full commands
        // cleanly on the exact same single server thread!
        let mut c2 = KvClient::connect(addr).unwrap();
        assert_eq!(c2.ping().unwrap(), "PONG");
        c2.set(b"fast", b"instant").unwrap();
        assert_eq!(c2.get(b"fast").unwrap(), Some(b"instant".to_vec()));

        // Now Client 1 finishes its trickled SET; Client 2 immediately sees it.
        raw_c1.write_all(b"5\r\nhe").unwrap();
        raw_c1.write_all(b"llo\r\n").unwrap();
        let mut ok_reply = [0_u8; 5];
        raw_c1.read_exact(&mut ok_reply).unwrap();
        assert_eq!(&ok_reply, b"+OK\r\n");

        assert_eq!(c2.get(b"slow").unwrap(), Some(b"hello".to_vec()));
        c2.quit().unwrap();
        drop(raw_c1);

        waker.wake().unwrap();
        assert_eq!(handle.join().unwrap(), 6);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn mio_server_disconnects_oversized_client_without_affecting_healthy_peer() {
        let dir = temp_dir("oom-isolation");
        let _ = fs::remove_dir_all(&dir);

        let engine = KvEngine::open(&dir, SyncMode::Full).unwrap();
        let (mut server, waker) = MioServer::bind("127.0.0.1:0".parse().unwrap(), engine).unwrap();
        let addr = server.local_addr().unwrap();

        let handle = thread::spawn(move || {
            let cmds = server.run().unwrap();
            server.close().unwrap();
            cmds
        });

        // Hostile client sends a 99 MiB SET length bomb.
        let mut hostile = StdTcpStream::connect(addr).unwrap();
        hostile.write_all(b"SET bomb 99999999\r\n").unwrap();
        let mut err_reply = Vec::new();
        hostile.read_to_end(&mut err_reply).unwrap();
        assert!(err_reply.starts_with(b"-ERR "));

        // Healthy client is completely unaffected.
        let mut healthy = KvClient::connect(addr).unwrap();
        assert_eq!(healthy.ping().unwrap(), "PONG");
        healthy.quit().unwrap();

        waker.wake().unwrap();
        assert_eq!(handle.join().unwrap(), 2);
        fs::remove_dir_all(&dir).unwrap();
    }
}
