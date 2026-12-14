//! Section 9.2: `VecDeque` and `LinkedList`.
//!
//! The items of a `VecDeque` may be in two parts, so it can't be sorted directly:
//!
//! ```compile_fail,E0599
//! use std::collections::VecDeque;
//! let mut jobs = VecDeque::from(["web.log", "app.log"]);
//! jobs.sort();
//! ```
//!
//! It can't be sliced either:
//!
//! ```compile_fail,E0308
//! use std::collections::VecDeque;
//! let jobs = VecDeque::from(["web.log", "app.log"]);
//! let rest = &jobs[1..];
//! ```
//!
//! With two ends, `push` would be unclear:
//!
//! ```compile_fail,E0599
//! use std::collections::VecDeque;
//! let mut jobs = VecDeque::from(["web.log", "app.log"]);
//! jobs.push("db.log");
//! ```
//!
//! A `LinkedList` has no positions:
//!
//! ```compile_fail,E0608
//! use std::collections::LinkedList;
//! let jobs = LinkedList::from(["web.log", "app.log"]);
//! println!("{}", jobs[1]);
//! ```

use std::collections::VecDeque;

/// Handles the jobs in order, and returns the order. A folder adds its files as new jobs.
pub fn run_jobs(mut jobs: VecDeque<&str>) -> Vec<&str> {
    let mut done = Vec::new();
    while let Some(job) = jobs.pop_front() {
        done.push(job);
        if job == "logs/" {
            jobs.push_back("logs/app.log");
            jobs.push_back("logs/db.log");
        }
    }
    done
}

/// Returns the last `count` lines, or all of them if there are fewer.
pub fn last_lines(text: &str, count: usize) -> VecDeque<&str> {
    let mut recent = VecDeque::new();
    for line in text.lines() {
        recent.push_back(line);
        if recent.len() > count {
            recent.pop_front();
        }
    }
    recent
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::LinkedList;

    #[test]
    fn jobs_can_add_jobs() {
        let done = run_jobs(VecDeque::from(["logs/", "web.log"]));
        assert_eq!(done, ["logs/", "web.log", "logs/app.log", "logs/db.log"]);
    }

    #[test]
    fn only_the_last_lines_are_kept() {
        let text = "one\ntwo\nthree\nfour";
        assert_eq!(last_lines(text, 2), ["three", "four"]);
        assert_eq!(last_lines(text, 9).len(), 4);
        assert!(last_lines(text, 0).is_empty());
    }

    /// Where the items wrap around may differ in other versions of Rust.
    #[test]
    fn the_ring_uses_free_room_at_the_start() {
        let mut jobs = VecDeque::from(["app.log", "db.log", "web.log", "old.log"]);
        assert_eq!(jobs.pop_front(), Some("app.log"));
        assert_eq!(jobs.pop_front(), Some("db.log"));
        jobs.push_back("new.log");
        assert_eq!(jobs.capacity(), 4);
        assert_eq!(jobs[2], "new.log");
        let two_parts: (&[&str], &[&str]) = (&["web.log", "old.log"], &["new.log"]);
        assert_eq!(jobs.as_slices(), two_parts);

        jobs.make_contiguous().sort();
        assert_eq!(jobs, ["new.log", "old.log", "web.log"]);
        assert!(jobs.as_slices().1.is_empty());
    }

    #[test]
    fn a_missing_position_gives_none() {
        let mut jobs = VecDeque::from(["app.log"]);
        assert_eq!(jobs.remove(3), None);
    }

    #[test]
    fn linked_lists_can_be_joined_and_filtered() {
        let mut first = LinkedList::from(["app.log", "web.log"]);
        let mut second = LinkedList::from(["old.log"]);
        first.append(&mut second);
        assert!(second.is_empty());
        let removed: Vec<&str> = first.extract_if(|name| *name == "web.log").collect();
        assert_eq!(removed, ["web.log"]);
        assert_eq!(first, LinkedList::from(["app.log", "old.log"]));
    }
}
