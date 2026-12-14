//! Section 9.1: `Vec`, the dynamic array.
//!
//! A list can't change while a loop goes through it:
//!
//! ```compile_fail,E0502
//! let mut names = vec!["app.log", "old.tmp", "new.tmp", "db.log"];
//! for name in &names {
//!     if name.ends_with(".tmp") {
//!         names.remove(0);
//!     }
//! }
//! ```
//!
//! A struct can only be sorted if it has an order:
//!
//! ```compile_fail,E0277
//! use book_examples::ch09::lists::LogFile;
//! let mut files: Vec<LogFile> = Vec::new();
//! files.sort();
//! ```
//!
//! Floating-point numbers don't have one either:
//!
//! ```compile_fail,E0277
//! let mut times = vec![2.5, 0.4, 1.8];
//! times.sort();
//! ```
//!
//! The key for `sort_by_key` can't be borrowed from the item:
//!
//! ```compile_fail
//! use book_examples::ch09::lists::LogFile;
//! let mut files: Vec<LogFile> = Vec::new();
//! files.sort_by_key(|file| &file.name);
//! ```

use std::cmp::Reverse;

/// A log file, with its size in bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct LogFile {
    pub name: String,
    pub size: u64,
}

/// Removes the temporary files with an index, which goes wrong.
pub fn remove_temporary(names: &mut Vec<&str>) {
    for index in 0..names.len() {
        if names[index].ends_with(".tmp") {
            names.remove(index);
        }
    }
}

/// Keeps everything except the temporary files.
pub fn keep_permanent(names: &mut Vec<&str>) {
    names.retain(|name| !name.ends_with(".tmp"));
}

/// Puts the largest files first.
pub fn largest_first(files: &mut [LogFile]) {
    files.sort_by_key(|file| Reverse(file.size));
}

/// Puts the largest files first, and files of the same size in order of name.
pub fn largest_first_then_name(files: &mut [LogFile]) {
    files.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files() -> Vec<LogFile> {
        [("web.log", 80), ("app.log", 4200), ("db.log", 80)]
            .map(|(name, size)| LogFile {
                name: String::from(name),
                size,
            })
            .to_vec()
    }

    fn names(files: &[LogFile]) -> Vec<&str> {
        files.iter().map(|file| file.name.as_str()).collect()
    }

    /// The exact capacities may differ in other versions of Rust.
    #[test]
    fn the_capacity_grows_in_steps() {
        let mut sizes = Vec::new();
        assert_eq!(sizes.capacity(), 0);
        let mut seen = Vec::new();
        for size in [120, 80, 4200, 96, 310] {
            sizes.push(size);
            seen.push((sizes.len(), sizes.capacity()));
        }
        assert_eq!(seen, [(1, 4), (2, 4), (3, 4), (4, 4), (5, 8)]);
        sizes.clear();
        assert_eq!((sizes.len(), sizes.capacity()), (0, 8));
        sizes.shrink_to_fit();
        assert_eq!(sizes.capacity(), 0);
    }

    #[test]
    fn remove_keeps_the_order_and_swap_remove_does_not() {
        let mut names = vec!["app.log", "db.log", "web.log", "old.log", "new.log"];
        let mut swapped = names.clone();
        assert_eq!(names.remove(1), "db.log");
        assert_eq!(names, ["app.log", "web.log", "old.log", "new.log"]);
        assert_eq!(swapped.swap_remove(1), "db.log");
        assert_eq!(swapped, ["app.log", "new.log", "web.log", "old.log"]);
    }

    #[test]
    fn drain_hands_over_a_range() {
        let mut names = vec!["app.log", "db.log", "web.log"];
        let first: Vec<&str> = names.drain(..2).collect();
        assert_eq!(first, ["app.log", "db.log"]);
        assert_eq!(names, ["web.log"]);
    }

    #[test]
    #[should_panic(expected = "the len is 2 but the index is 2")]
    fn removing_by_index_runs_past_the_end() {
        remove_temporary(&mut vec!["app.log", "old.tmp", "db.log"]);
    }

    #[test]
    fn retain_removes_neighbors_too() {
        let mut names = vec!["app.log", "old.tmp", "new.tmp", "db.log"];
        keep_permanent(&mut names);
        assert_eq!(names, ["app.log", "db.log"]);
    }

    #[test]
    fn files_of_the_same_size_keep_their_order() {
        let mut files = files();
        largest_first(&mut files);
        assert_eq!(names(&files), ["app.log", "web.log", "db.log"]);
        largest_first_then_name(&mut files);
        assert_eq!(names(&files), ["app.log", "db.log", "web.log"]);
    }

    #[test]
    fn floats_need_total_cmp() {
        let mut times = vec![2.5, 0.4, 1.8];
        times.sort_by(f64::total_cmp);
        assert_eq!(times, [0.4, 1.8, 2.5]);
    }

    #[test]
    fn dedup_only_compares_neighbors() {
        let mut levels = vec!["WARN", "INFO", "INFO", "WARN"];
        levels.dedup();
        assert_eq!(levels, ["WARN", "INFO", "WARN"]);
        levels.sort();
        levels.dedup();
        assert_eq!(levels, ["INFO", "WARN"]);
    }

    #[test]
    fn binary_search_finds_a_position_either_way() {
        let sizes = [80, 96, 120, 4200];
        assert_eq!(sizes.binary_search(&120), Ok(2));
        assert_eq!(sizes.binary_search(&100), Err(2));
    }
}
