//! Section 9.3: `HashMap` and `HashSet`.
//!
//! A value can't be changed through the square brackets:
//!
//! ```compile_fail,E0594
//! use std::collections::HashMap;
//! let mut sizes = HashMap::from([("app.log", 4200)]);
//! sizes["app.log"] += 1;
//! ```
//!
//! `or_insert` returns a reference, which has to be followed:
//!
//! ```compile_fail,E0368
//! use std::collections::HashMap;
//! let mut counts: HashMap<&str, u64> = HashMap::new();
//! counts.entry("INFO").or_insert(0) += 1;
//! ```
//!
//! `get` takes a reference to the key:
//!
//! ```compile_fail,E0308
//! use std::collections::HashMap;
//! let names = HashMap::from([(404, "not found")]);
//! names.get(404);
//! ```
//!
//! The map takes over a key that isn't a reference:
//!
//! ```compile_fail,E0382
//! use std::collections::HashMap;
//! let name = String::from("app.log");
//! let mut sizes = HashMap::new();
//! sizes.insert(name, 4200);
//! println!("{name}");
//! ```
//!
//! Floating-point numbers can't be keys:
//!
//! ```compile_fail,E0277
//! use std::collections::HashMap;
//! let mut names = HashMap::new();
//! names.insert(0.5, "half");
//! ```
//!
//! A struct can't be a key until it has the traits for it:
//!
//! ```compile_fail,E0277
//! use std::collections::HashMap;
//! struct Address { host: String, port: u16 }
//! let mut names = HashMap::new();
//! names.insert(Address { host: String::from("db-1"), port: 5432 }, "main");
//! ```

use std::collections::{HashMap, HashSet};

/// Returns the first word of a line, or an empty text if there is none.
pub fn level(line: &str) -> &str {
    line.split_whitespace().next().unwrap_or("")
}

/// Counts how often each level occurs.
pub fn count_levels(log: &str) -> HashMap<&str, u64> {
    let mut counts = HashMap::new();
    for line in log.lines() {
        *counts.entry(level(line)).or_insert(0) += 1;
    }
    counts
}

/// Sorts the lines into lists, one for each level.
pub fn group_by_level(log: &str) -> HashMap<&str, Vec<&str>> {
    let mut groups: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in log.lines() {
        groups.entry(level(line)).or_default().push(line);
    }
    groups
}

/// Removes all duplicates, and keeps the first of each.
pub fn remove_duplicates(names: &mut Vec<&str>) {
    let mut seen = HashSet::new();
    names.retain(|name| seen.insert(*name));
}

/// Where a service can be reached.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Address {
    pub host: String,
    pub port: u16,
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "INFO start\nWARN disk almost full\nINFO ready\nERROR disk full";

    #[test]
    fn a_missing_key_gives_none() {
        let mut sizes = HashMap::from([("app.log", 4200), ("db.log", 80)]);
        assert_eq!(sizes.insert("web.log", 310), None);
        assert_eq!(sizes.insert("db.log", 96), Some(80));
        assert_eq!(sizes.get("db.log"), Some(&96));
        assert_eq!(sizes.get("old.log"), None);
        assert_eq!(sizes.remove("app.log"), Some(4200));
        assert_eq!(sizes.len(), 2);
    }

    #[test]
    #[should_panic(expected = "no entry found for key")]
    fn square_brackets_panic_for_a_missing_key() {
        let sizes = HashMap::from([("app.log", 4200)]);
        let _ = sizes["old.log"];
    }

    #[test]
    fn levels_are_counted_and_grouped() {
        let counts = count_levels(LOG);
        assert_eq!(
            counts,
            HashMap::from([("INFO", 2), ("WARN", 1), ("ERROR", 1)])
        );
        assert_eq!(group_by_level(LOG)["INFO"], ["INFO start", "INFO ready"]);
    }

    #[test]
    fn a_vec_gives_the_counts_an_order() {
        let counts = count_levels(LOG);
        let mut ranked: Vec<(&str, u64)> = counts.into_iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        assert_eq!(ranked, [("INFO", 2), ("ERROR", 1), ("WARN", 1)]);
    }

    #[test]
    fn duplicates_go_and_the_order_stays() {
        let mut levels = vec!["WARN", "INFO", "INFO", "WARN", "ERROR"];
        remove_duplicates(&mut levels);
        assert_eq!(levels, ["WARN", "INFO", "ERROR"]);
    }

    #[test]
    fn sets_can_be_compared() {
        let expected = HashSet::from(["app.log", "db.log", "web.log"]);
        let found = HashSet::from(["app.log", "web.log", "old.log"]);
        let missing: Vec<&&str> = expected.difference(&found).collect();
        assert_eq!(missing, [&"db.log"]);
        assert_eq!(expected.intersection(&found).count(), 2);
    }

    #[test]
    fn a_struct_can_be_a_key() {
        let address = |port| Address {
            host: String::from("db-1"),
            port,
        };
        let names = HashMap::from([(address(5432), "main")]);
        assert_eq!(names.get(&address(5432)), Some(&"main"));
        assert_eq!(names.get(&address(5433)), None);
    }

    #[test]
    fn a_map_of_strings_can_be_searched_with_a_slice() {
        let sizes = HashMap::from([(String::from("app.log"), 4200)]);
        assert_eq!(sizes.get("app.log"), Some(&4200));
    }
}
