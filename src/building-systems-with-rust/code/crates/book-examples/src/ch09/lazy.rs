//! Section 9.5: the `Iterator` trait and lazy evaluation.
//!
//! `next` changes the iterator, so the variable has to be mutable:
//!
//! ```compile_fail,E0596
//! let lines = "INFO start\nERROR disk full".lines();
//! println!("{:?}", lines.next());
//! ```
//!
//! `count` uses the iterator up:
//!
//! ```compile_fail,E0382
//! let lines = "INFO start\nERROR disk full".lines();
//! println!("{}", lines.count());
//! println!("{:?}", lines.max());
//! ```
//!
//! A loop needs something that can be iterated over:
//!
//! ```compile_fail,E0277
//! struct Delays { seconds: u64, limit: u64 }
//! for seconds in (Delays { seconds: 1, limit: 10 }) {}
//! ```
//!
//! An iterator has to say what its items are:
//!
//! ```compile_fail,E0046
//! struct Delays { seconds: u64, limit: u64 }
//! impl Iterator for Delays {
//!     fn next(&mut self) -> Option<u64> { None }
//! }
//! ```

use std::iter::successors;

/// How long to wait before each new try, in seconds. The wait doubles every time.
pub struct Delays {
    pub seconds: u64,
    pub limit: u64,
}

impl Iterator for Delays {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        if self.seconds > self.limit {
            return None;
        }
        let current = self.seconds;
        self.seconds *= 2;
        Some(current)
    }
}

/// The same delays, without a type of their own.
pub fn delays(limit: u64) -> impl Iterator<Item = u64> {
    successors(Some(1), |seconds| Some(seconds * 2)).take_while(move |seconds| *seconds <= limit)
}

/// Returns the first numbered name that isn't taken.
pub fn free_name(taken: &[&str]) -> Option<String> {
    (1..)
        .map(|number| format!("app.{number}.log"))
        .find(|name| !taken.contains(&name.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "INFO start\nERROR disk full\nINFO done";

    #[test]
    fn next_hands_out_one_item_at_a_time() {
        let mut lines = LOG.lines();
        assert_eq!(lines.next(), Some("INFO start"));
        assert_eq!(lines.next(), Some("ERROR disk full"));
        assert_eq!(lines.next(), Some("INFO done"));
        assert_eq!(lines.next(), None);
    }

    #[test]
    fn delays_double_up_to_the_limit() {
        let new = || Delays {
            seconds: 1,
            limit: 10,
        };
        assert_eq!(new().collect::<Vec<u64>>(), [1, 2, 4, 8]);
        assert_eq!(new().sum::<u64>(), 15);
        assert!(new().eq(delays(10)));
    }

    #[test]
    fn items_go_through_the_whole_chain_one_by_one() {
        let mut steps = Vec::new();
        let mut errors = LOG
            .lines()
            .inspect(|line| steps.push(*line))
            .filter(|line| line.starts_with("ERROR"))
            .map(|line| line.len());
        assert_eq!(errors.next(), Some(15));
        drop(errors);
        assert_eq!(steps, ["INFO start", "ERROR disk full"]);
    }

    #[test]
    fn an_endless_range_is_fine_if_something_stops_it() {
        let taken = ["app.1.log", "app.2.log"];
        assert_eq!(free_name(&taken), Some(String::from("app.3.log")));
    }

    #[test]
    fn by_ref_leaves_the_rest() {
        let mut lines = LOG.lines();
        let first: Vec<&str> = lines.by_ref().take(1).collect();
        assert_eq!(first, ["INFO start"]);
        assert_eq!(lines.count(), 2);
    }
}
