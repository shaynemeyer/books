//! 19.1 Socket types and address families (`SocketAddr`, IPv4, IPv6, Unix sockets).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

/// Classifies whether an address binds only to the local loopback interface
/// (safe default for local services and tests) or exposes all network interfaces.
pub const fn is_loopback_addr(addr: SocketAddr) -> bool {
    addr.ip().is_loopback()
}

/// Builds an ephemeral IPv4 loopback address (`127.0.0.1:0`) so the kernel
/// picks an unused port automatically.
pub const fn ephemeral_loopback_v4() -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0)
}

/// Builds an ephemeral IPv6 loopback address (`[::1]:0`).
pub const fn ephemeral_loopback_v6() -> SocketAddr {
    SocketAddr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_addr_distinguishes_loopback_from_wildcard_interfaces() {
        let lo4 = ephemeral_loopback_v4();
        let lo6 = ephemeral_loopback_v6();
        let any4: SocketAddr = "0.0.0.0:6379".parse().unwrap();
        let any6: SocketAddr = "[::]:6379".parse().unwrap();

        assert!(is_loopback_addr(lo4));
        assert!(is_loopback_addr(lo6));
        assert!(!is_loopback_addr(any4));
        assert!(!is_loopback_addr(any6));
        assert_eq!(lo4.port(), 0);
        assert_eq!(any4.port(), 6379);
    }

    #[cfg(unix)]
    #[test]
    fn unix_domain_socket_round_trips_bytes_without_tcp_stack() {
        use std::io::{Read, Write};
        use std::os::unix::net::{UnixListener, UnixStream};
        use std::thread;

        let path = std::env::temp_dir().join(format!("bswr-ch19-uds-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);

        let listener = UnixListener::bind(&path).unwrap();
        let mut client = UnixStream::connect(&path).unwrap();
        let (mut server_conn, _) = listener.accept().unwrap();

        let handle = thread::spawn(move || {
            let mut req = [0_u8; 4];
            server_conn.read_exact(&mut req).unwrap();
            assert_eq!(&req, b"ping");
            server_conn.write_all(b"pong").unwrap();
        });

        client.write_all(b"ping").unwrap();
        let mut reply = [0_u8; 4];
        client.read_exact(&mut reply).unwrap();
        assert_eq!(&reply, b"pong");
        handle.join().unwrap();
        let _ = std::fs::remove_file(&path);
    }
}
