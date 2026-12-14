//! Section 5.5: patterns that take structs and enums apart.
//!
//! A `match` must cover every combination, including nested ones:
//!
//! ```compile_fail,E0004
//! use book_examples::ch05::patterns::{Event, Level};
//! fn summary(event: &Event) -> &str {
//!     match event {
//!         Event::Started => "started",
//!         Event::Message(Level::Error, _) => "error",
//!         Event::Request { .. } => "request",
//!     }
//! }
//! ```
//!
//! A struct pattern must name every field, or end with `..`:
//!
//! ```compile_fail,E0027
//! use book_examples::ch05::Rules;
//! let rules = Rules::default();
//! let Rules { min_length, max_length } = rules;
//! ```
//!
//! A plain `let` needs a pattern that always fits:
//!
//! ```compile_fail,E0005
//! let found: Option<u8> = None;
//! let Some(number) = found;
//! ```
//!
//! The `else` of a `let else` has to leave:
//!
//! ```compile_fail,E0308
//! let found: Option<u8> = None;
//! let Some(number) = found else {
//!     println!("nothing found");
//! };
//! ```
//!
//! Matching on a value, not a reference, can move its data out:
//!
//! ```compile_fail,E0382
//! let name = Some(String::from("app.log"));
//! match name {
//!     Some(text) => println!("{text}"),
//!     None => println!("no name"),
//! }
//! println!("{name:?}");
//! ```

/// How serious a message is.
pub enum Level {
    Error,
    Info,
}

/// Something that happened in a server.
pub enum Event {
    Started,
    Message(Level, String),
    Request { path: String, status: u16 },
}

/// Describes an event in a few words.
pub fn summary(event: &Event) -> String {
    match event {
        Event::Started => String::from("started"),
        Event::Message(Level::Error, text) => format!("ERROR: {text}"),
        Event::Message(_, text) => String::from(text),
        Event::Request {
            status: 200..=299, ..
        } => String::from("ok"),
        Event::Request { path, status: 404 } => format!("{path} not found"),
        Event::Request { path, status } => format!("{path} returned {status}"),
    }
}

/// Returns the path of a request that failed.
pub fn failed_path(event: &Event) -> Option<&str> {
    let Event::Request {
        path,
        status: 400..,
    } = event
    else {
        return None;
    };
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ch05::Rules;

    fn request(path: &str, status: u16) -> Event {
        Event::Request {
            path: String::from(path),
            status,
        }
    }

    #[test]
    fn the_first_pattern_that_fits_decides() {
        let disk_full = Event::Message(Level::Error, String::from("disk full"));
        let ready = Event::Message(Level::Info, String::from("ready"));
        assert_eq!(summary(&Event::Started), "started");
        assert_eq!(summary(&disk_full), "ERROR: disk full");
        assert_eq!(summary(&ready), "ready");
        assert_eq!(summary(&request("/health", 200)), "ok");
        assert_eq!(summary(&request("/old", 404)), "/old not found");
        assert_eq!(summary(&request("/pay", 503)), "/pay returned 503");
    }

    #[test]
    fn let_takes_a_struct_apart() {
        let rules = Rules {
            min_length: 1,
            max_length: 80,
            skip_comments: true,
        };
        let Rules {
            min_length: shortest,
            max_length,
            ..
        } = rules;
        assert_eq!((shortest, max_length), (1, 80));
    }

    #[test]
    fn let_else_leaves_early() {
        assert_eq!(failed_path(&request("/pay", 503)), Some("/pay"));
        assert_eq!(failed_path(&request("/health", 200)), None);
        assert_eq!(failed_path(&Event::Started), None);
    }

    #[test]
    fn if_let_can_add_a_condition() {
        let found = Some("ERROR disk full");
        let mut long = false;
        if let Some(line) = found
            && line.len() > 10
        {
            long = true;
        }
        assert!(long);
    }

    #[test]
    fn at_keeps_the_value_that_was_tested() {
        let describe = |status| match status {
            code @ 500..=599 => format!("server error {code}"),
            _ => String::from("something else"),
        };
        assert_eq!(describe(503), "server error 503");
        assert_eq!(describe(200), "something else");
    }

    #[test]
    fn matches_answers_yes_or_no() {
        let events = [Event::Started, request("/pay", 503), request("/", 200)];
        let failed = events
            .iter()
            .filter(|event| matches!(event, Event::Request { status: 400.., .. }))
            .count();
        assert_eq!(failed, 1);
    }
}
