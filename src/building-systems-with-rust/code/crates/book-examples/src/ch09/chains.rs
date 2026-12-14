//! Section 9.6: iterator adapters and consumers.
//!
//! `collect` can make many types, so it has to be told which one:
//!
//! ```compile_fail,E0283
//! let lines = "/home 12\n/search 48".lines().collect();
//! ```
//!
//! So does `sum`:
//!
//! ```compile_fail,E0283
//! let total = "/home 12\n/search 48".lines().map(|line| line.len()).sum();
//! println!("{total}");
//! ```
//!
//! The items have to fit the collection:
//!
//! ```compile_fail,E0277
//! let times: Vec<u32> = "12 48".split(' ').collect();
//! ```
//!
//! A `Vec` isn't an iterator itself:
//!
//! ```compile_fail,E0599
//! let times = vec![12, 48];
//! let doubled: Vec<u32> = times.map(|ms| ms * 2).collect();
//! ```
//!
//! `filter` passes a reference to its closure:
//!
//! ```compile_fail,E0308
//! let slow: Vec<u32> = vec![12, 48].into_iter().filter(|ms| ms > 20).collect();
//! ```

use std::num::ParseIntError;

/// Splits a line such as `/home 12` into the path and the time in milliseconds.
pub fn parse(line: &str) -> Option<(&str, u32)> {
    let (path, ms) = line.split_once(' ')?;
    Some((path, ms.parse().ok()?))
}

/// Adds up the time spent on one path.
pub fn time_for(log: &str, wanted: &str) -> u32 {
    log.lines()
        .filter_map(parse)
        .filter(|(path, _)| *path == wanted)
        .map(|(_, ms)| ms)
        .sum()
}

/// Returns the slowest request.
pub fn slowest(log: &str) -> Option<(&str, u32)> {
    log.lines().filter_map(parse).max_by_key(|(_, ms)| *ms)
}

/// Counts the requests and adds up their times, in one pass.
pub fn count_and_total(log: &str) -> (u32, u32) {
    log.lines()
        .filter_map(parse)
        .fold((0, 0), |(count, total), (_, ms)| (count + 1, total + ms))
}

/// Reads all the numbers, or returns the first error.
pub fn numbers(text: &str) -> Result<Vec<u32>, ParseIntError> {
    text.split(' ').map(|part| part.parse::<u32>()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    const LOG: &str = "/home 12\n/search 48\nbad line\n/home 30";

    #[test]
    fn a_chain_picks_changes_and_adds() {
        assert_eq!(time_for(LOG, "/home"), 42);
        assert_eq!(time_for(LOG, "/about"), 0);
    }

    #[test]
    fn consumers_give_one_answer() {
        assert_eq!(slowest(LOG), Some(("/search", 48)));
        assert_eq!(slowest(""), None);
        assert_eq!(count_and_total(LOG), (3, 90));
    }

    #[test]
    fn flat_map_gives_many_items_for_one() {
        let log = "disk full\ndisk almost full";
        let words: Vec<&str> = log
            .lines()
            .flat_map(|line| line.split_whitespace())
            .collect();
        assert_eq!(words, ["disk", "full", "disk", "almost", "full"]);
    }

    #[test]
    fn adapters_do_what_the_table_says() {
        let letters = || "abc".chars();
        assert!(letters().zip(1..).eq([('a', 1), ('b', 2), ('c', 3)]));
        assert!(letters().enumerate().eq([(0, 'a'), (1, 'b'), (2, 'c')]));
        assert!(letters().chain("de".chars()).eq("abcde".chars()));
        assert!(letters().skip(1).eq("bc".chars()));
        assert!(letters().skip_while(|c| *c != 'b').eq("bc".chars()));
        assert!(letters().rev().eq("cba".chars()));
    }

    #[test]
    fn collect_makes_what_you_ask_for() {
        let pairs: Vec<(&str, u32)> = LOG.lines().filter_map(parse).collect();
        assert_eq!(pairs, [("/home", 12), ("/search", 48), ("/home", 30)]);
        let by_path: BTreeMap<&str, u32> = LOG.lines().filter_map(parse).collect();
        assert_eq!(by_path.len(), 2);
        let text: String = "a b c".split(' ').collect();
        assert_eq!(text, "abc");
    }

    #[test]
    fn one_error_is_the_result_for_all() {
        assert_eq!(numbers("12 48 30"), Ok(vec![12, 48, 30]));
        assert!(numbers("12 48 oops 30").is_err());
    }

    #[test]
    fn collecting_into_a_result_stops_at_the_first_error() {
        let mut parts = "12 48 oops 30".split(' ');
        let times: Result<Vec<u32>, _> = parts.by_ref().map(|part| part.parse::<u32>()).collect();
        assert!(times.is_err());
        assert_eq!(parts.next(), Some("30"));
    }

    #[test]
    fn the_order_of_the_steps_matters() {
        let log = "INFO start\nERROR disk full";
        let is_error = |line: &str| line.starts_with("ERROR");
        let before = log.lines().enumerate().find(|(_, line)| is_error(line));
        let after = log.lines().filter(|line| is_error(line)).enumerate().next();
        assert_eq!(before, Some((1, "ERROR disk full")));
        assert_eq!(after, Some((0, "ERROR disk full")));
    }

    #[test]
    fn an_empty_iterator_still_has_answers() {
        let none = || "".lines();
        assert_eq!(none().count(), 0);
        assert_eq!(none().max(), None);
        assert!(!none().any(|line| line.is_empty()));
        assert!(none().all(|line| line.is_empty()));
    }
}
