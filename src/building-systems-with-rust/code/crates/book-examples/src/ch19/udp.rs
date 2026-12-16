//! 19.3 UDP and connectionless communication: datagram boundaries and
//! `UdpSocket::connect` peer filtering.

use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

/// Practical conservative payload ceiling to stay below the 1,500-byte Ethernet
/// MTU (minus IPv6/UDP headers) and avoid IP fragmentation.
pub const SAFE_UDP_PAYLOAD: usize = 1_200;

/// Sends a single datagram to `target` and waits for one reply datagram.
pub fn udp_round_trip(
    target: SocketAddr,
    payload: &[u8],
    timeout: Duration,
) -> io::Result<Vec<u8>> {
    let sock = UdpSocket::bind("127.0.0.1:0")?;
    sock.set_read_timeout(Some(timeout))?;
    // `connect` does not perform a handshake; it sets a default peer and
    // filters out datagrams from any other address.
    sock.connect(target)?;
    sock.send(payload)?;
    let mut buf = [0_u8; SAFE_UDP_PAYLOAD];
    let n = sock.recv(&mut buf)?;
    Ok(buf[..n].to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn udp_preserves_distinct_datagram_boundaries() {
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        let addr = server.local_addr().unwrap();
        server
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();

        let handle = thread::spawn(move || {
            let mut buf = [0_u8; 64];
            for _ in 0..2 {
                let (n, peer) = server.recv_from(&mut buf).unwrap();
                let mut reply = b"ack:".to_vec();
                reply.extend_from_slice(&buf[..n]);
                server.send_to(&reply, peer).unwrap();
            }
        });

        let r1 = udp_round_trip(addr, b"first", Duration::from_secs(2)).unwrap();
        let r2 = udp_round_trip(addr, b"second", Duration::from_secs(2)).unwrap();
        assert_eq!(r1, b"ack:first");
        assert_eq!(r2, b"ack:second");
        handle.join().unwrap();
    }
}
