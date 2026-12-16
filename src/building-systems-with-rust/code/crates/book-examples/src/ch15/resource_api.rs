//! Section 15.6: Designing resource-safe APIs.
//!
//! Marking a guard `#[must_use]` warns (or errors under `#[deny(unused_must_use)]`)
//! if a caller drops it immediately on creation:
//!
//! ```compile_fail
//! #![deny(unused_must_use)]
//! use book_examples::ch15::resource_api::CriticalGuard;
//!
//! fn enter() -> CriticalGuard {
//!     CriticalGuard::acquire()
//! }
//!
//! enter();
//! ```

use std::cell::RefCell;

use crate::ch15::drop_order::LogDrop;

/// A guard marked `#[must_use]` so callers do not accidentally drop it on the
/// line where it is acquired.
#[must_use = "dropping CriticalGuard immediately releases the guard"]
pub struct CriticalGuard {
    active: bool,
}

impl CriticalGuard {
    pub fn acquire() -> Self {
        Self { active: true }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }
}

impl Drop for CriticalGuard {
    fn drop(&mut self) {
        self.active = false;
    }
}

/// Demonstrates the critical difference between `let _ = ...` (drops
/// immediately at the semicolon!) and `let _guard = ...` (lives until the end
/// of the block).
pub fn underscore_vs_named_binding(log: &RefCell<Vec<String>>) {
    let _ = LogDrop::new("underscore-dropped-immediately", log);
    log.borrow_mut().push("between-statements".to_owned());
    let _guard = LogDrop::new("named-held-until-scope-end", log);
    log.borrow_mut().push("end-of-scope".to_owned());
}

/// Two-phase teardown model: explicit `close(self) -> Result<_, _>` reports
/// errors, while `Drop` performs best-effort cleanup without panicking.
#[must_use = "call close() to flush buffered data and inspect errors"]
pub struct BufferedSink {
    buffered: Vec<u8>,
    fail_on_flush: bool,
    closed: bool,
}

impl BufferedSink {
    pub fn new(fail_on_flush: bool) -> Self {
        Self {
            buffered: Vec::new(),
            fail_on_flush,
            closed: false,
        }
    }

    pub fn write(&mut self, bytes: &[u8]) {
        self.buffered.extend_from_slice(bytes);
    }

    /// Consumes `self`, flushes pending bytes, and reports any I/O error.
    pub fn close(mut self) -> Result<usize, &'static str> {
        self.closed = true;
        if self.fail_on_flush {
            return Err("disk full during flush");
        }
        let written = self.buffered.len();
        self.buffered.clear();
        Ok(written)
    }
}

impl Drop for BufferedSink {
    fn drop(&mut self) {
        if !self.closed {
            // Best-effort fallback: never panic inside Drop.
            self.buffered.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn underscore_drops_immediately_while_named_binding_holds_to_end() {
        let log = RefCell::new(Vec::new());
        underscore_vs_named_binding(&log);
        assert_eq!(
            *log.borrow(),
            vec![
                "underscore-dropped-immediately",
                "between-statements",
                "end-of-scope",
                "named-held-until-scope-end",
            ]
        );
    }

    #[test]
    fn explicit_close_reports_error_while_drop_fallback_does_not_panic() {
        let mut ok_sink = BufferedSink::new(false);
        ok_sink.write(b"abc");
        assert_eq!(ok_sink.close(), Ok(3));

        let mut err_sink = BufferedSink::new(true);
        err_sink.write(b"abc");
        assert_eq!(err_sink.close(), Err("disk full during flush"));

        // Dropping an unclosed failing sink does not panic.
        let mut dropped_sink = BufferedSink::new(true);
        dropped_sink.write(b"abc");
        drop(dropped_sink);
    }

    #[test]
    fn critical_guard_is_active_while_bound() {
        let guard = CriticalGuard::acquire();
        assert!(guard.is_active());
    }
}
