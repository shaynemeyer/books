//! Section 9.4: `BinaryHeap` and `BTreeMap`.
//!
//! Only a map that keeps its keys in order has ranges:
//!
//! ```compile_fail,E0599
//! use std::collections::HashMap;
//! let errors = HashMap::from([("2026-12-02", 4)]);
//! errors.range("2026-12-01"..);
//! ```
//!
//! With `String` keys, the ends of the range have to be `String`s too:
//!
//! ```compile_fail,E0277
//! use std::collections::BTreeMap;
//! let errors = BTreeMap::from([(String::from("2026-12-02"), 4)]);
//! errors.range("2026-12-01"..);
//! ```
//!
//! The items of a heap need an order:
//!
//! ```compile_fail,E0277
//! use std::collections::BinaryHeap;
//! struct Job { priority: u8 }
//! let mut jobs = BinaryHeap::new();
//! jobs.push(Job { priority: 9 });
//! ```
//!
//! A heap has no positions:
//!
//! ```compile_fail,E0608
//! use std::collections::BinaryHeap;
//! let jobs = BinaryHeap::from([2, 9, 5]);
//! println!("{}", jobs[0]);
//! ```

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Returns the largest sizes, with the largest first.
pub fn largest(sizes: &[u64], count: usize) -> Vec<Reverse<u64>> {
    let mut heap = BinaryHeap::new();
    for size in sizes {
        heap.push(Reverse(*size));
        if heap.len() > count {
            heap.pop();
        }
    }
    heap.into_sorted_vec()
}

/// A job that can be more or less urgent. The priority comes first, so it's compared first.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Job {
    pub priority: u8,
    pub name: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    fn errors() -> BTreeMap<&'static str, u64> {
        BTreeMap::from([
            ("2026-12-14", 7),
            ("2026-11-30", 2),
            ("2026-12-09", 1),
            ("2026-12-02", 4),
        ])
    }

    #[test]
    fn the_keys_come_out_in_order() {
        let errors = errors();
        let days: Vec<&str> = errors.keys().copied().collect();
        assert_eq!(
            days,
            ["2026-11-30", "2026-12-02", "2026-12-09", "2026-12-14"]
        );
        assert_eq!(errors.first_key_value(), Some((&"2026-11-30", &2)));
        assert_eq!(errors.last_key_value(), Some((&"2026-12-14", &7)));
    }

    #[test]
    fn a_range_finds_keys_that_are_not_there() {
        let errors = errors();
        let found: Vec<_> = errors.range("2026-12-01".."2026-12-10").collect();
        assert_eq!(found, [(&"2026-12-02", &4), (&"2026-12-09", &1)]);
    }

    #[test]
    #[should_panic(expected = "range start is greater than range end in BTreeMap")]
    fn a_range_must_not_run_backward() {
        let _ = errors().range("2026-12-10".."2026-12-01");
    }

    #[test]
    fn numbers_written_as_text_are_out_of_order() {
        let numbers: Vec<&str> = BTreeSet::from(["9", "10", "2"]).into_iter().collect();
        assert_eq!(numbers, ["10", "2", "9"]);
    }

    #[test]
    fn the_largest_job_comes_first() {
        let mut jobs = BinaryHeap::from([(2, "rotate logs"), (5, "check disk")]);
        jobs.push((9, "restart web"));
        jobs.push((7, "send alert"));
        assert_eq!(jobs.peek(), Some(&(9, "restart web")));
        let mut order = Vec::new();
        while let Some((priority, _)) = jobs.pop() {
            order.push(priority);
        }
        assert_eq!(order, [9, 7, 5, 2]);
    }

    /// The places may differ in other versions of Rust.
    #[test]
    fn a_heap_is_stored_as_a_list() {
        let mut jobs = BinaryHeap::from([2, 5, 9]);
        jobs.push(7);
        assert_eq!(jobs.as_slice(), [9, 7, 2, 5]);
    }

    #[test]
    fn equal_priorities_are_settled_by_the_name() {
        let job = |name| Job {
            priority: 5,
            name: String::from(name),
        };
        let mut jobs = BinaryHeap::from([job("check disk"), job("send alert")]);
        assert_eq!(jobs.pop(), Some(job("send alert")));
    }

    #[test]
    fn a_small_heap_finds_the_largest() {
        let sizes = [120, 80, 4200, 96, 310];
        assert_eq!(largest(&sizes, 2), [Reverse(4200), Reverse(310)]);
        assert!(largest(&sizes, 0).is_empty());
    }
}
