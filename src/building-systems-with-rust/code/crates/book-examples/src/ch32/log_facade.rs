//! Section 32.1: a library logs through the `log` facade, and a logger decides what happens.

use log::{Level, Log, Metadata, Record, debug, warn};
use std::sync::Mutex;

/// Library code: it names no logger and doesn't know where the text goes.
pub fn parse_port(text: &str) -> u16 {
    debug!("parsing port from {text:?}");
    text.parse().unwrap_or_else(|error| {
        warn!("bad port {text:?}: {error}, so using 8080");
        8080
    })
}

/// A logger in its smallest useful form: keep every line at `level` or above.
pub struct MemoryLogger {
    pub level: Level,
    pub lines: Mutex<Vec<String>>,
}

impl Log for MemoryLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.level
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            let line = format!("{} {}: {}", record.level(), record.target(), record.args());
            self.lines.lock().unwrap().push(line);
        }
    }

    fn flush(&self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use log::LevelFilter;
    use std::sync::atomic::{AtomicU32, Ordering};

    static LOGGER: MemoryLogger = MemoryLogger {
        level: Level::Info,
        lines: Mutex::new(Vec::new()),
    };

    /// One test, because a process can install only one logger.
    #[test]
    fn nothing_is_logged_until_a_logger_and_a_level_are_set() {
        parse_port("before");
        log::set_logger(&LOGGER).unwrap();
        parse_port("level still off");
        assert!(LOGGER.lines.lock().unwrap().is_empty());

        log::set_max_level(LevelFilter::Info);
        assert_eq!(parse_port("80a"), 8080);
        assert_eq!(
            *LOGGER.lines.lock().unwrap(),
            ["WARN book_examples::ch32::log_facade: bad port \"80a\": \
              invalid digit found in string, so using 8080"]
        );
        assert!(log::set_logger(&LOGGER).is_err());

        // The arguments of a disabled message are never evaluated.
        static CALLS: AtomicU32 = AtomicU32::new(0);
        debug!("{}", CALLS.fetch_add(1, Ordering::Relaxed));
        assert_eq!(CALLS.load(Ordering::Relaxed), 0);
    }
}
