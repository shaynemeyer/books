//! Section 15.1: The `Drop` trait and destruction order.
//!
//! Calling `Drop::drop` explicitly as a method is rejected (E0040):
//!
//! ```compile_fail,E0040
//! struct Tag;
//! impl Drop for Tag {
//!     fn drop(&mut self) {}
//! }
//! let t = Tag;
//! t.drop();
//! ```
//!
//! `Copy` and `Drop` are mutually exclusive (E0184):
//!
//! ```compile_fail,E0184
//! #[derive(Copy, Clone)]
//! struct BadHandle(u32);
//!
//! impl Drop for BadHandle {
//!     fn drop(&mut self) {}
//! }
//! ```

use std::cell::RefCell;
use std::thread;

/// A small probe that appends its label to `log` when dropped.
pub struct LogDrop<'a> {
    label: &'static str,
    log: &'a RefCell<Vec<String>>,
}

impl<'a> LogDrop<'a> {
    pub fn new(label: &'static str, log: &'a RefCell<Vec<String>>) -> Self {
        Self { label, log }
    }
}

impl Drop for LogDrop<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.label.to_owned());
    }
}

/// Struct with both its own `Drop` impl and two droppable fields.
/// `Container::drop` runs first, then `first`, then `second` (declaration order).
pub struct Container<'a> {
    pub first: LogDrop<'a>,
    pub second: LogDrop<'a>,
    log: &'a RefCell<Vec<String>>,
}

impl<'a> Container<'a> {
    pub fn new(log: &'a RefCell<Vec<String>>) -> Self {
        Self {
            first: LogDrop::new("field:first", log),
            second: LogDrop::new("field:second", log),
            log,
        }
    }
}

impl Drop for Container<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push("container".to_owned());
    }
}

/// Rust 2024 shortened tail-expression temporary scope: the temporary `Ref`
/// returned by `c.borrow()` drops before local variable `c`.
pub fn tail_expr_len() -> usize {
    let c = RefCell::new("kvstore");
    c.borrow().len()
}

/// Rust 2024 shortened `if let` temporary scope: the temporary `Ref` from
/// `cell.borrow()` drops before entering the `else` branch, allowing
/// `cell.borrow_mut()` without panicking.
pub fn if_let_insert_if_empty(cell: &RefCell<Option<u32>>, default: u32) -> u32 {
    if let Some(value) = *cell.borrow() {
        value
    } else {
        *cell.borrow_mut() = Some(default);
        default
    }
}

/// Records whether `std::thread::panicking()` was true when dropped.
pub struct PanicObserver<'a> {
    saw_panic: &'a RefCell<Option<bool>>,
}

impl<'a> PanicObserver<'a> {
    pub fn new(saw_panic: &'a RefCell<Option<bool>>) -> Self {
        Self { saw_panic }
    }
}

impl Drop for PanicObserver<'_> {
    fn drop(&mut self) {
        *self.saw_panic.borrow_mut() = Some(thread::panicking());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{self, AssertUnwindSafe};

    #[test]
    fn locals_drop_lifo_and_struct_fields_drop_in_declaration_order() {
        let log = RefCell::new(Vec::new());
        {
            let _a = LogDrop::new("local:a", &log);
            let _b = LogDrop::new("local:b", &log);
            let _c = Container::new(&log);
        }
        assert_eq!(
            *log.borrow(),
            vec![
                "container",
                "field:first",
                "field:second",
                "local:b",
                "local:a",
            ]
        );
    }

    #[test]
    fn arrays_drop_front_to_back_and_mem_drop_runs_early() {
        let log = RefCell::new(Vec::new());
        {
            let early = LogDrop::new("early", &log);
            let _arr = [
                LogDrop::new("arr[0]", &log),
                LogDrop::new("arr[1]", &log),
                LogDrop::new("arr[2]", &log),
            ];
            drop(early);
            log.borrow_mut().push("after-early-drop".to_owned());
        }
        assert_eq!(
            *log.borrow(),
            vec!["early", "after-early-drop", "arr[0]", "arr[1]", "arr[2]",]
        );
    }

    #[test]
    fn rust_2024_temporary_scopes_work_without_extra_blocks() {
        assert_eq!(tail_expr_len(), 7);
        let cell = RefCell::new(None);
        assert_eq!(if_let_insert_if_empty(&cell, 42), 42);
        assert_eq!(if_let_insert_if_empty(&cell, 99), 42);
    }

    #[test]
    fn drop_observes_thread_panicking_during_unwind() {
        let normal = RefCell::new(None);
        {
            let _obs = PanicObserver::new(&normal);
        }
        assert_eq!(*normal.borrow(), Some(false));

        let unwound = RefCell::new(None);
        let res = panic::catch_unwind(AssertUnwindSafe(|| {
            let _obs = PanicObserver::new(&unwound);
            panic!("simulated failure");
        }));
        assert!(res.is_err());
        assert_eq!(*unwound.borrow(), Some(true));
    }
}
