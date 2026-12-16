//! 19.2 TCP client and server programming: handshake, byte stream, half-close,
//! `TCP_NODELAY` and timeouts.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::time::Duration;

/// Echoes one newline-delimited line on a single accepted TCP connection,
/// disabling Nagle's algorithm (`TCP_NODELAY`) and applying a read timeout.
pub fn handle_echo_line(mut stream: TcpStream, timeout: Duration) -> io::Result<String> {
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(timeout))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    let n = reader.read_line(&mut line)?;
    if n == 0 {
        return Ok(String::new());
    }
    stream.write_all(line.as_bytes())?;
    stream.flush()?;
    Ok(line)
}

/// Sends `payload` over TCP, performs a graceful write half-close
/// (`Shutdown::Write`) so the server sees EOF, and reads the complete reply.
pub fn request_with_half_close(addr: SocketAddr, payload: &[u8]) -> io::Result<Vec<u8>> {
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(2))?;
    stream.set_nodelay(true)?;
    stream.write_all(payload)?;
    stream.shutdown(Shutdown::Write)?;
    let mut reply = Vec::new();
    stream.read_to_end(&mut reply)?;
    Ok(reply)
}

/// Binds an ephemeral localhost `TcpListener` on port `0` and returns both the
/// listener and the OS-assigned address.
pub fn bind_ephemeral_tcp() -> io::Result<(TcpListener, SocketAddr)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let addr = listener.local_addr()?;
    Ok((listener, addr))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn tcp_echo_and_half_close_complete_cleanly() {
        let (listener, addr) = bind_ephemeral_tcp().unwrap();
        let server = thread::spawn(move || {
            let (mut conn, _peer) = listener.accept().unwrap();
            let mut body = Vec::new();
            conn.read_to_end(&mut body).unwrap();
            body.reverse();
            conn.write_all(&body).unwrap();
        });

        let reply = request_with_half_close(addr, b"rust-tcp").unwrap();
        assert_eq!(reply, b"pct-tsur");
        server.join().unwrap();
    }

    #[test]
    fn tcp_line_echo_sets_nodelay_and_handles_chunked_writes() {
        let (listener, addr) = bind_ephemeral_tcp().unwrap();
        let server = thread::spawn(move || {
            let (conn, _) = listener.accept().unwrap();
            handle_echo_line(conn, Duration::from_secs(2)).unwrap()
        });

        let mut client = TcpStream::connect(addr).unwrap();
        // Write one logical line in two separate chunks — TCP is a byte stream!
        client.write_all(b"hel").unwrap();
        client.write_all(b"lo\n").unwrap();
        let mut buf = [0_u8; 6];
        client.read_exact(&mut buf).unwrap();
        assert_eq!(&buf, b"hello\n");
        assert_eq!(server.join().unwrap(), "hello\n");
    }
}
