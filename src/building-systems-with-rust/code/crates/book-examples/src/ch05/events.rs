//! Section 5.3: enums for log levels and events.
//!
//! Only the variants you listed exist:
//!
//! ```compile_fail,E0599
//! use book_examples::ch05::events::Level;
//! let level = Level::Eror;
//! ```
//!
//! Text isn't a `Level`, even if it has the right letters in it:
//!
//! ```compile_fail,E0308
//! book_examples::ch05::events::needs_attention(&"Error");
//! ```
//!
//! A new enum can't be compared until it implements `PartialEq`:
//!
//! ```compile_fail,E0369
//! enum Level {
//!     Error,
//!     Info,
//! }
//! let same = Level::Error == Level::Info;
//! ```
//!
//! A variant's fields can't be read with a dot:
//!
//! ```compile_fail,E0609
//! use book_examples::ch05::events::Event;
//! let event = Event::Request { path: String::from("/health"), status: 200 };
//! println!("{}", event.status);
//! ```
//!
//! A variant isn't a type of its own:
//!
//! ```compile_fail,E0573
//! use book_examples::ch05::events::Event;
//! fn log_request(request: Event::Request) {}
//! ```
//!
//! A new variant has to be handled in every `match` that lists them:
//!
//! ```compile_fail,E0004
//! enum Level {
//!     Error,
//!     Warning,
//!     Info,
//!     Debug,
//! }
//! fn needs_attention(level: &Level) -> bool {
//!     match level {
//!         Level::Error | Level::Warning => true,
//!         Level::Info => false,
//!     }
//! }
//! ```
//!
//! A number can't be turned into an enum with `as`:
//!
//! ```compile_fail,E0605
//! use book_examples::ch05::events::Level;
//! let level = 2_u8 as Level;
//! ```

/// How serious a log line is.
#[derive(Debug)]
pub enum Level {
    Error,
    Warning,
    Info,
}

/// Says whether someone should look at lines of this level.
pub fn needs_attention(level: &Level) -> bool {
    match level {
        Level::Error | Level::Warning => true,
        Level::Info => false,
    }
}

/// Something that happened in a server.
pub enum Event {
    Started,
    Message(String),
    Request { path: String, status: u16 },
}

impl Event {
    /// Describes the event in a few words.
    pub fn describe(&self) -> String {
        match self {
            Self::Started => String::from("started"),
            Self::Message(text) => format!("message: {text}"),
            Self::Request { path, status } => format!("{path} returned {status}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_and_warnings_need_attention() {
        let levels = [Level::Error, Level::Warning, Level::Info];
        let answers = levels.map(|level| needs_attention(&level));
        assert_eq!(answers, [true, true, false]);
    }

    #[test]
    fn each_variant_describes_itself() {
        let events = [
            Event::Started,
            Event::Message(String::from("disk full")),
            Event::Request {
                path: String::from("/health"),
                status: 200,
            },
        ];
        let descriptions = events.map(|event| event.describe());
        assert_eq!(
            descriptions,
            ["started", "message: disk full", "/health returned 200"]
        );
    }

    #[test]
    fn every_event_has_room_for_the_largest_variant() {
        assert!(size_of::<Event>() >= size_of::<String>() + size_of::<u16>());
    }

    #[test]
    fn one_large_variant_makes_every_value_large() {
        #[expect(dead_code, clippy::large_enum_variant)]
        enum Packet {
            Empty,
            Full([u8; 1000]),
        }
        assert!(size_of_val(&Packet::Empty) >= 1000);
    }

    #[test]
    fn variants_are_numbered_from_zero() {
        assert_eq!(Level::Error as u8, 0);
        assert_eq!(Level::Info as u8, 2);
    }
}
