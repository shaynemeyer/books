//! Section 15.4: Interaction with move, drop flags, and `Clone`.

use std::cell::RefCell;
use std::mem;

use crate::ch15::drop_order::LogDrop;

/// A struct with `Drop` that lets callers extract its `String` field safely
/// using `std::mem::take` or `std::mem::replace`.
pub struct AuditBuffer {
    pending: String,
    flushed: bool,
}

impl AuditBuffer {
    pub fn new(initial: impl Into<String>) -> Self {
        Self {
            pending: initial.into(),
            flushed: false,
        }
    }

    /// Takes ownership of the pending text by swapping in an empty `String`.
    pub fn take_pending(&mut self) -> String {
        self.flushed = true;
        mem::take(&mut self.pending)
    }

    /// Replaces the pending text and returns the previous buffer.
    pub fn replace_pending(&mut self, next: String) -> String {
        mem::replace(&mut self.pending, next)
    }
}

impl Drop for AuditBuffer {
    fn drop(&mut self) {
        if !self.flushed && !self.pending.is_empty() {
            self.pending.clear();
        }
    }
}

/// Demonstrates runtime drop flags: `item` is conditionally moved inside the
/// `if` branch, so Rust tracks whether to drop it at the end of the function.
pub fn conditional_move(move_early: bool, log: &RefCell<Vec<String>>) {
    let item = LogDrop::new("conditional", log);
    if move_early {
        drop(item);
        log.borrow_mut().push("inside-if".to_owned());
    }
    log.borrow_mut().push("end-of-fn".to_owned());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditional_move_drops_exactly_once_on_both_branches() {
        let log_true = RefCell::new(Vec::new());
        conditional_move(true, &log_true);
        assert_eq!(
            *log_true.borrow(),
            vec!["conditional", "inside-if", "end-of-fn"]
        );

        let log_false = RefCell::new(Vec::new());
        conditional_move(false, &log_false);
        assert_eq!(*log_false.borrow(), vec!["end-of-fn", "conditional"]);
    }

    #[test]
    fn overwriting_drops_old_value_after_evaluating_new_value() {
        let log = RefCell::new(Vec::new());
        {
            let mut slot = LogDrop::new("first", &log);
            let _before = &slot;
            let next = LogDrop::new("second", &log);
            log.borrow_mut().push("before-assign".to_owned());
            slot = next;
            log.borrow_mut().push("after-assign".to_owned());
            let _keep = &slot;
        }
        assert_eq!(
            *log.borrow(),
            vec!["before-assign", "first", "after-assign", "second"]
        );
    }

    #[test]
    fn mem_take_and_replace_extract_fields_from_drop_struct() {
        let mut buf = AuditBuffer::new("entry-1");
        let old = buf.replace_pending("entry-2".to_owned());
        assert_eq!(old, "entry-1");
        assert_eq!(buf.take_pending(), "entry-2");
        assert_eq!(buf.take_pending(), "");
    }
}
