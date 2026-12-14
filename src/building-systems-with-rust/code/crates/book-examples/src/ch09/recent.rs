//! Section 9.8: a collection of your own.
//!
//! The limit has to come from somewhere:
//!
//! ```compile_fail,E0284
//! use book_examples::ch09::recent::Recent;
//! let mut last = Recent::new();
//! last.push("one");
//! ```
//!
//! Nobody can go around `push`:
//!
//! ```compile_fail,E0616
//! use book_examples::ch09::recent::Recent;
//! let mut last: Recent<&str, 2> = Recent::new();
//! last.items.push_back("one");
//! ```
//!
//! Without the traits, there's no `collect`, no `extend` and no `[0]`:
//!
//! ```compile_fail,E0277
//! struct Plain { items: Vec<u32> }
//! let plain: Plain = [1, 2].into_iter().collect();
//! ```
//!
//! ```compile_fail,E0599
//! struct Plain { items: Vec<u32> }
//! let mut plain = Plain { items: vec![1] };
//! plain.extend([2]);
//! ```
//!
//! ```compile_fail,E0608
//! struct Plain { items: Vec<u32> }
//! let plain = Plain { items: vec![1] };
//! println!("{}", plain[0]);
//! ```
//!
//! The type of the iterator has to be named:
//!
//! ```compile_fail,E0658
//! struct Plain { items: Vec<u32> }
//! impl<'a> IntoIterator for &'a Plain {
//!     type Item = &'a u32;
//!     type IntoIter = impl Iterator<Item = &'a u32>;
//!     fn into_iter(self) -> Self::IntoIter { self.items.iter() }
//! }
//! ```

use std::collections::{VecDeque, vec_deque};
use std::ops::Index;

/// Keeps the last `N` items, with the oldest first.
#[derive(Debug, Clone, PartialEq)]
pub struct Recent<T, const N: usize> {
    items: VecDeque<T>,
}

impl<T, const N: usize> Recent<T, N> {
    pub fn new() -> Self {
        Recent {
            items: VecDeque::new(),
        }
    }

    /// Adds an item, and drops the oldest if there are more than `N`.
    pub fn push(&mut self, item: T) {
        self.items.push_back(item);
        if self.items.len() > N {
            self.items.pop_front();
        }
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn iter(&self) -> vec_deque::Iter<'_, T> {
        self.items.iter()
    }

    pub fn iter_mut(&mut self) -> vec_deque::IterMut<'_, T> {
        self.items.iter_mut()
    }
}

impl<T, const N: usize> Default for Recent<T, N> {
    fn default() -> Self {
        Recent::new()
    }
}

impl<'a, T, const N: usize> IntoIterator for &'a Recent<T, N> {
    type Item = &'a T;
    type IntoIter = vec_deque::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, T, const N: usize> IntoIterator for &'a mut Recent<T, N> {
    type Item = &'a mut T;
    type IntoIter = vec_deque::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<T, const N: usize> IntoIterator for Recent<T, N> {
    type Item = T;
    type IntoIter = vec_deque::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

impl<T, const N: usize> Extend<T> for Recent<T, N> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, items: I) {
        for item in items {
            self.push(item);
        }
    }
}

impl<T, const N: usize> FromIterator<T> for Recent<T, N> {
    fn from_iter<I: IntoIterator<Item = T>>(items: I) -> Self {
        let mut recent = Recent::new();
        recent.extend(items);
        recent
    }
}

impl<T, const N: usize> Index<usize> for Recent<T, N> {
    type Output = T;

    fn index(&self, index: usize) -> &T {
        &self.items[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn last_two() -> Recent<u32, 2> {
        [120, 85, 430].into_iter().collect()
    }

    #[test]
    fn push_keeps_the_limit() {
        let mut last: Recent<u32, 2> = Recent::new();
        assert!(last.is_empty());
        for time in [120, 85, 430] {
            last.push(time);
            assert!(last.len() <= 2);
        }
        assert!(last.iter().eq(&[85, 430]));
    }

    #[test]
    fn collect_and_extend_keep_it_too() {
        let mut last = last_two();
        assert!(last.iter().eq(&[85, 430]));
        last.extend([97, 101]);
        assert!(last.iter().eq(&[97, 101]));
    }

    #[test]
    fn a_limit_of_zero_keeps_nothing() {
        let none: Recent<u32, 0> = (1..4).collect();
        assert!(none.is_empty());
    }

    #[test]
    fn all_three_loops_work() {
        let mut last = last_two();
        for time in &mut last {
            *time += 1;
        }
        let mut total = 0;
        for time in &last {
            total += time;
        }
        assert_eq!(total, 517);
        let mut times = Vec::new();
        for time in last {
            times.push(time);
        }
        assert_eq!(times, [86, 431]);
    }

    #[test]
    fn the_iterator_can_go_backward() {
        assert!(last_two().iter().rev().eq(&[430, 85]));
    }

    #[test]
    fn index_counts_from_the_oldest() {
        assert_eq!(last_two()[0], 85);
    }

    #[test]
    #[should_panic(expected = "out of bounds access")]
    fn index_panics_past_the_end() {
        let _ = last_two()[2];
    }

    #[test]
    fn default_works_without_a_default_for_the_items() {
        struct NoDefault;
        let last: Recent<NoDefault, 2> = Recent::default();
        assert_eq!(last.len(), 0);
    }
}
