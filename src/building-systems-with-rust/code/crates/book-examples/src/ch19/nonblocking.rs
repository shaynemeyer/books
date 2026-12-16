//! 19.4 Nonblocking I/O and readiness polling with `mio`.

use mio::net::TcpListener;
use mio::{Events, Interest, Poll, Token, Waker};
use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

const SERVER_TOKEN: Token = Token(0);
const WAKER_TOKEN: Token = Token(1);

/// Runs a minimal single-threaded `mio` echo server until `waker.wake()` is
/// triggered, draining `accept` and `read` loops until `ErrorKind::WouldBlock`.
pub fn run_mio_echo_until_woken(mut listener: TcpListener, mut poll: Poll) -> io::Result<usize> {
    poll.registry()
        .register(&mut listener, SERVER_TOKEN, Interest::READABLE)?;

    let mut events = Events::with_capacity(64);
    let mut conns: HashMap<Token, mio::net::TcpStream> = HashMap::new();
    let mut next_token: usize = 2;
    let mut echoed_bytes: usize = 0;

    'event_loop: loop {
        poll.poll(&mut events, Some(Duration::from_millis(500)))?;
        for event in events.iter() {
            match event.token() {
                WAKER_TOKEN => break 'event_loop,
                SERVER_TOKEN => loop {
                    match listener.accept() {
                        Ok((mut stream, _addr)) => {
                            let token = Token(next_token);
                            next_token += 1;
                            poll.registry()
                                .register(&mut stream, token, Interest::READABLE)?;
                            conns.insert(token, stream);
                        }
                        Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                        Err(err) => return Err(err),
                    }
                },
                token => {
                    let mut closed = false;
                    if let Some(stream) = conns.get_mut(&token) {
                        let mut buf = [0_u8; 1024];
                        loop {
                            match stream.read(&mut buf) {
                                Ok(0) => {
                                    closed = true;
                                    break;
                                }
                                Ok(n) => {
                                    echoed_bytes += n;
                                    stream.write_all(&buf[..n])?;
                                }
                                Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                                Err(_) => {
                                    closed = true;
                                    break;
                                }
                            }
                        }
                    }
                    if closed && let Some(mut stream) = conns.remove(&token) {
                        let _ = poll.registry().deregister(&mut stream);
                    }
                }
            }
        }
    }
    Ok(echoed_bytes)
}

/// Creates a bound `mio::net::TcpListener`, `Poll`, and cross-thread `Waker`.
pub fn setup_mio_echo() -> io::Result<(TcpListener, SocketAddr, Poll, Arc<Waker>)> {
    let listener = TcpListener::bind("127.0.0.1:0".parse().unwrap())?;
    let addr = listener.local_addr()?;
    let poll = Poll::new()?;
    let waker = Arc::new(Waker::new(poll.registry(), WAKER_TOKEN)?);
    Ok((listener, addr, poll, waker))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpStream;
    use std::thread;

    #[test]
    fn nonblocking_std_listener_returns_would_block_immediately() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let err = listener.accept().unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::WouldBlock);
    }

    #[test]
    fn mio_echo_server_handles_concurrent_clients_and_waker_shutdown() {
        let (listener, addr, poll, waker) = setup_mio_echo().unwrap();
        let server = thread::spawn(move || run_mio_echo_until_woken(listener, poll).unwrap());

        let mut c1 = TcpStream::connect(addr).unwrap();
        let mut c2 = TcpStream::connect(addr).unwrap();
        c1.write_all(b"alpha").unwrap();
        c2.write_all(b"bravo!").unwrap();

        let mut r1 = [0_u8; 5];
        let mut r2 = [0_u8; 6];
        c1.read_exact(&mut r1).unwrap();
        c2.read_exact(&mut r2).unwrap();
        assert_eq!(&r1, b"alpha");
        assert_eq!(&r2, b"bravo!");

        drop(c1);
        drop(c2);
        waker.wake().unwrap();
        assert_eq!(server.join().unwrap(), 11);
    }
}
