//! 19.6 Network error handling: classifying `io::ErrorKind` and bounded
//! exponential backoff.

use std::io;
use std::time::Duration;

/// Operational classification of a socket `io::Error`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketAction {
    /// Retry immediately (e.g., `EINTR`).
    RetryNow,
    /// Wait for the OS poller (`Poll::poll`) to signal readiness again.
    WaitForReadiness,
    /// Transient failure: retry with bounded backoff if the operation is idempotent.
    RetryWithBackoff,
    /// Terminal for this connection: close the socket cleanly and move on.
    CloseConnection,
}

pub fn classify_socket_error(err: &io::Error) -> SocketAction {
    match err.kind() {
        io::ErrorKind::Interrupted => SocketAction::RetryNow,
        io::ErrorKind::WouldBlock => SocketAction::WaitForReadiness,
        io::ErrorKind::TimedOut
        | io::ErrorKind::ConnectionRefused
        | io::ErrorKind::ConnectionAborted => SocketAction::RetryWithBackoff,
        io::ErrorKind::ConnectionReset
        | io::ErrorKind::BrokenPipe
        | io::ErrorKind::UnexpectedEof
        | io::ErrorKind::InvalidData => SocketAction::CloseConnection,
        _ => SocketAction::CloseConnection,
    }
}

/// Computes bounded exponential backoff (`base * 2^attempt`, capped at `max`)
/// using saturating integer arithmetic so large attempt counts never overflow.
pub fn bounded_backoff(base: Duration, max: Duration, attempt: u32) -> Duration {
    let shift = attempt.min(30);
    let factor = 1_u32 << shift;
    base.saturating_mul(factor).min(max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_error_kinds_map_to_expected_actions() {
        assert_eq!(
            classify_socket_error(&io::Error::from(io::ErrorKind::Interrupted)),
            SocketAction::RetryNow
        );
        assert_eq!(
            classify_socket_error(&io::Error::from(io::ErrorKind::WouldBlock)),
            SocketAction::WaitForReadiness
        );
        assert_eq!(
            classify_socket_error(&io::Error::from(io::ErrorKind::TimedOut)),
            SocketAction::RetryWithBackoff
        );
        assert_eq!(
            classify_socket_error(&io::Error::from(io::ErrorKind::BrokenPipe)),
            SocketAction::CloseConnection
        );
    }

    #[test]
    fn bounded_backoff_grows_exponentially_and_caps_without_overflow() {
        let base = Duration::from_millis(50);
        let max = Duration::from_secs(1);
        assert_eq!(bounded_backoff(base, max, 0), Duration::from_millis(50));
        assert_eq!(bounded_backoff(base, max, 1), Duration::from_millis(100));
        assert_eq!(bounded_backoff(base, max, 4), Duration::from_millis(800));
        assert_eq!(bounded_backoff(base, max, 5), Duration::from_secs(1));
        assert_eq!(bounded_backoff(base, max, 100), Duration::from_secs(1));
    }
}
