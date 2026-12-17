//! Section 23.5: Async I/O and Epoll/Kqueue/IOCP.

use std::io;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};

/// Generic line-oriented async echo handler that works identically over
/// `tokio::net::TcpStream` (backed by epoll/kqueue/IOCP) and in-memory
/// `tokio::io::DuplexStream` in unit tests.
pub async fn serve_line_echo<S>(stream: S) -> io::Result<usize>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let (read_half, mut write_half) = tokio::io::split(stream);
    let mut lines = BufReader::new(read_half).lines();
    let mut count = 0_usize;

    while let Some(line) = lines.next_line().await? {
        if line == "QUIT" {
            write_half.write_all(b"BYE\n").await?;
            write_half.flush().await?;
            break;
        }
        write_half.write_all(b"ECHO ").await?;
        write_half.write_all(line.as_bytes()).await?;
        write_half.write_all(b"\n").await?;
        write_half.flush().await?;
        count += 1;
    }

    Ok(count)
}

/// Shows the exact `tokio::net::TcpListener` accept loop over the same
/// `serve_line_echo` handler (each connection runs as a lightweight task on the
/// runtime's epoll/kqueue/IOCP I/O driver).
pub async fn accept_tcp_echo(addr: &str) -> io::Result<()> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    loop {
        let (stream, _peer) = listener.accept().await?;
        tokio::spawn(async move {
            let _ = serve_line_echo(stream).await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn async_line_echo_round_trip_over_duplex() {
        let (client, server) = tokio::io::duplex(1024);

        let server_task = tokio::spawn(serve_line_echo(server));

        let (client_read, mut client_write) = tokio::io::split(client);
        let mut reader = BufReader::new(client_read).lines();

        client_write
            .write_all(b"ping\nhello async\nQUIT\n")
            .await
            .unwrap();
        client_write.flush().await.unwrap();

        assert_eq!(
            reader.next_line().await.unwrap().as_deref(),
            Some("ECHO ping")
        );
        assert_eq!(
            reader.next_line().await.unwrap().as_deref(),
            Some("ECHO hello async")
        );
        assert_eq!(reader.next_line().await.unwrap().as_deref(), Some("BYE"));

        let echoed = server_task.await.unwrap().unwrap();
        assert_eq!(echoed, 2);
    }
}
