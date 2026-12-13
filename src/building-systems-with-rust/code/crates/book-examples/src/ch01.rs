//! Chapter 1: Why Rust for Systems Programming.
//!
//! A value can't be freed while a reference to it is still in use:
//!
//! ```compile_fail,E0505
//! let report = String::from("disk ok");
//! let view = &report;
//! drop(report);
//! println!("{view}");
//! ```
//!
//! Two threads can't change the same variable without synchronization:
//!
//! ```compile_fail,E0499
//! use std::thread;
//!
//! let mut hits = 0;
//! thread::scope(|s| {
//!     s.spawn(|| hits += 1);
//!     s.spawn(|| hits += 1);
//! });
//! println!("{hits}");
//! ```

/// Adds the values with an indexed loop.
#[inline(never)]
pub fn sum_loop(values: &[u64]) -> u64 {
    let mut total = 0;
    #[allow(clippy::needless_range_loop)]
    for i in 0..values.len() {
        total += values[i];
    }
    total
}

/// Adds the values with an iterator.
#[inline(never)]
pub fn sum_iter(values: &[u64]) -> u64 {
    values.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hint::black_box;

    #[test]
    fn both_sums_agree() {
        let values: Vec<u64> = (1..=100).collect();
        assert_eq!(sum_loop(&values), 5050);
        assert_eq!(sum_iter(&values), 5050);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn out_of_bounds_index_panics() {
        let values = [1, 2, 3];
        let _ = values[black_box(3)];
    }

    #[test]
    fn leaking_memory_is_safe() {
        let leaked: &'static mut String = Box::leak(Box::new(String::from("never freed")));
        assert_eq!(leaked, "never freed");
    }
}
