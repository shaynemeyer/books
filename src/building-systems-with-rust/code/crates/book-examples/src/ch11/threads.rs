//! Section 11.2: shared ownership across threads with `Arc`.

use std::sync::Arc;
use std::thread;

/// A test that a log line passes or fails, whose parts can be shared between threads.
pub enum Filter {
    Word(String),
    Not(Arc<Filter>),
    And(Arc<Filter>, Arc<Filter>),
}

impl Filter {
    /// Says whether `line` passes the test.
    pub fn matches(&self, line: &str) -> bool {
        match self {
            Filter::Word(word) => line.contains(word.as_str()),
            Filter::Not(inner) => !inner.matches(line),
            Filter::And(left, right) => left.matches(line) && right.matches(line),
        }
    }
}

/// Makes a shared filter for one word.
pub fn word(text: &str) -> Arc<Filter> {
    Arc::new(Filter::Word(String::from(text)))
}

/// Checks one line on this thread and one on another, and returns both answers
/// and the owners of the shared part afterward.
pub fn check_on_two_threads() -> (bool, bool, usize) {
    let no_timeouts = Arc::new(Filter::Not(word("timeout")));
    let errors = Filter::And(word("error"), Arc::clone(&no_timeouts));
    let warnings = Filter::And(word("warning"), Arc::clone(&no_timeouts));

    let worker = thread::spawn(move || warnings.matches("warning: disk full"));
    let here = errors.matches("error: disk full");
    let there = worker.join().unwrap();
    (here, there, Arc::strong_count(&no_timeouts))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_other_thread_drops_its_owner() {
        assert_eq!(check_on_two_threads(), (true, true, 2));
    }
}
