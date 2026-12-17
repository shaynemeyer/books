//! Section 32.2: events with typed fields, and what untrusted text does to a log.

use std::fmt;
use tracing::{info, warn};

/// The same facts twice: once as prose, once as fields.
pub fn cache_miss(key: &str, shard: u32, took_us: u64) {
    info!("cache miss for {key} on shard {shard} after {took_us} us");
    info!(key, shard, took_us, "cache miss");
}

/// `name` comes from a client. One of these two lines can be forged.
pub fn failed_login(name: &str) {
    warn!("login failed for {name}");
    warn!(name, "login failed");
}

/// A value that can be passed around but not printed.
///
/// It has no `Display`, so `%` refuses it:
///
/// ```compile_fail,E0277
/// let token = book_examples::ch32::structured::Secret::new("hunter2");
/// tracing::info!(%token, "connected");
/// ```
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ch32::capture::{json_log, text_log};

    #[test]
    fn fields_keep_their_types() {
        let log = json_log("info", || cache_miss("user:42", 3, 180));
        assert_eq!(
            log[0]["fields"]["message"],
            "cache miss for user:42 on shard 3 after 180 us"
        );
        assert_eq!(log[1]["fields"]["message"], "cache miss");
        assert_eq!(log[1]["fields"]["key"], "user:42");
        assert_eq!(log[1]["fields"]["took_us"], 180);
    }

    #[test]
    fn a_newline_in_a_message_forges_a_line_but_not_in_a_field() {
        let log = text_log("info", || failed_login("eve\n INFO login ok for admin"));
        let lines: Vec<_> = log.lines().collect();
        assert_eq!(
            lines,
            [
                " WARN login failed for eve",
                " INFO login ok for admin",
                " WARN login failed name=\"eve\\n INFO login ok for admin\"",
            ]
        );
    }

    /// `%` uses `Display`, so the text formatter writes the newline as it is.
    #[test]
    fn a_display_field_can_be_forged_too() {
        let name = "eve\n INFO login ok for admin";
        let log = text_log("info", || warn!(%name, "login failed"));
        assert_eq!(log.lines().nth(1), Some(" INFO login ok for admin"));
    }

    #[test]
    fn escape_codes_are_made_harmless() {
        let log = text_log("info", || warn!("bad name \x1b[2J"));
        assert_eq!(log, " WARN bad name \\x1b[2J\n");
    }

    #[test]
    fn json_escapes_both() {
        let log = json_log("info", || failed_login("eve\n INFO login ok for admin"));
        assert_eq!(log.len(), 2);
    }

    #[test]
    fn a_secret_prints_as_stars() {
        let token = Secret::new("hunter2");
        let log = text_log("info", || info!(?token, "connected"));
        assert_eq!(log, " INFO connected token=Secret(***)\n");
        assert_eq!(token.expose(), "hunter2");
    }
}
