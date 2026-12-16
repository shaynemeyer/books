//! Section 15.5: Leak and forget semantics.

use std::cell::RefCell;
use std::mem::{self, ManuallyDrop};
use std::thread;

use crate::ch15::drop_order::LogDrop;

/// Demonstrates that `std::mem::forget` skips `Drop` completely.
pub fn skip_drop_with_forget(log: &RefCell<Vec<String>>) {
    let probe = LogDrop::new("forgotten", log);
    mem::forget(probe);
}

/// Demonstrates `ManuallyDrop::new` and reclaiming ownership with `into_inner`.
pub fn reclaim_from_manually_drop(log: &RefCell<Vec<String>>) {
    let wrapped = ManuallyDrop::new(LogDrop::new("reclaimed", log));
    let owned = ManuallyDrop::into_inner(wrapped);
    log.borrow_mut().push("before-drop".to_owned());
    drop(owned);
}

/// Demonstrates why `std::thread::scope` uses a closure scope rather than a
/// droppable `JoinGuard`: no caller can `mem::forget` the join barrier.
pub fn scoped_sum(values: &[u32]) -> u32 {
    let (left, right) = values.split_at(values.len() / 2);
    thread::scope(|s| {
        let a = s.spawn(|| left.iter().sum::<u32>());
        let b = s.spawn(|| right.iter().sum::<u32>());
        a.join().unwrap() + b.join().unwrap()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mem_forget_skips_drop_while_manually_drop_into_inner_restores_it() {
        let log = RefCell::new(Vec::new());
        skip_drop_with_forget(&log);
        assert!(log.borrow().is_empty());

        reclaim_from_manually_drop(&log);
        assert_eq!(*log.borrow(), vec!["before-drop", "reclaimed"]);
    }

    #[test]
    fn box_leak_creates_static_reference_and_thread_scope_borrows_stack() {
        let leaked: &'static str = Box::leak(String::from("startup-config").into_boxed_str());
        assert_eq!(leaked, "startup-config");

        let nums = [1_u32, 2, 3, 4, 5, 6];
        assert_eq!(scoped_sum(&nums), 21);
    }
}
