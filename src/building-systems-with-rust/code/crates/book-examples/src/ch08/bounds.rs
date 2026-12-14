//! Section 8.3: trait bounds and where clauses.
//!
//! The caller's type has to meet the bound:
//!
//! ```compile_fail,E0277
//! use book_examples::ch08::{bounds::larger, checks::Service};
//! let web = Service { name: String::from("web-1"), running: true };
//! let db = Service { name: String::from("db-1"), running: true };
//! larger(web, db);
//! ```
//!
//! A generic function has to ask for what it passes on:
//!
//! ```compile_fail,E0277
//! use book_examples::ch08::bounds::larger;
//! use std::fmt::Display;
//! fn announce<T: Display>(first: T, second: T) -> String {
//!     format!("{} is the larger one", larger(first, second))
//! }
//! ```
//!
//! Floating-point numbers have no full order, so they aren't `Ord`:
//!
//! ```compile_fail,E0277
//! fn smaller<T: Ord>(first: T, second: T) -> T {
//!     if first < second { first } else { second }
//! }
//! smaller(1.0, 2.0);
//! ```
//!
//! A slice of `T` can't mix two types:
//!
//! ```compile_fail,E0308
//! use book_examples::ch08::{bounds::count_problems, checks::{Disk, Service}};
//! let web = Service { name: String::from("web-1"), running: true };
//! let logs = Disk { name: String::from("logs"), percent_full: 93 };
//! count_problems(&[logs, web]);
//! ```
//!
//! `impl Check` as a result is still one type:
//!
//! ```compile_fail,E0308
//! use book_examples::ch08::checks::{Check, Disk, Service};
//! fn pick(disk: bool) -> impl Check {
//!     if disk {
//!         Disk { name: String::from("logs"), percent_full: 93 }
//!     } else {
//!         Service { name: String::from("web-1"), running: true }
//!     }
//! }
//! ```
//!
//! A type can't be chosen for `impl Check`:
//!
//! ```compile_fail,E0107
//! use book_examples::ch08::{bounds::print_report, checks::Disk};
//! let logs = Disk { name: String::from("logs"), percent_full: 93 };
//! print_report::<Disk>(&logs);
//! ```
//!
//! A derived `Clone` needs a `T` that can be cloned:
//!
//! ```compile_fail,E0599
//! use book_examples::ch08::{checks::Service, generics::Numbered};
//! let web = Service { name: String::from("web-1"), running: true };
//! Numbered { line: 1, item: web }.clone();
//! ```

use super::checks::Check;
use super::generics::Numbered;
use std::fmt::{self, Display};

/// Returns the larger of two values.
pub fn larger<T: PartialOrd>(first: T, second: T) -> T {
    if first > second { first } else { second }
}

/// Says which of two values is the larger.
pub fn announce<T: PartialOrd + Display>(first: T, second: T) -> String {
    format!("{} is the larger one", larger(first, second))
}

/// Counts the items that aren't all right.
pub fn count_problems<T: Check>(items: &[T]) -> usize {
    let mut problems = 0;
    for item in items {
        if !item.is_ok() {
            problems += 1;
        }
    }
    problems
}

/// Prints the report of one item.
pub fn print_report(item: &impl Check) {
    println!("{}", item.report());
}

/// Puts the reports of the items that `keep` accepts on one line each.
pub fn summary<T, F>(items: &[T], keep: F) -> String
where
    T: Check,
    F: Fn(&T) -> bool,
{
    let mut lines = String::new();
    for item in items {
        if keep(item) {
            lines.push_str(&item.report());
            lines.push('\n');
        }
    }
    lines
}

impl<T: Display> Display for Numbered<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.item)
    }
}

/// A check that can raise an alarm.
pub trait Alarm: Check {
    /// Returns the text of the alarm.
    fn alarm(&self) -> String {
        format!("ALARM {}", self.report())
    }
}

#[cfg(test)]
mod tests {
    use super::super::checks::Disk;
    use super::*;

    impl Alarm for Disk {}

    fn disks() -> [Disk; 2] {
        [
            Disk {
                name: String::from("logs"),
                percent_full: 93,
            },
            Disk {
                name: String::from("home"),
                percent_full: 40,
            },
        ]
    }

    #[test]
    fn larger_works_for_any_type_that_can_be_compared() {
        assert_eq!(larger(120, 48), 120);
        assert_eq!(larger("app.log", "db.log"), "db.log");
        assert_eq!(announce(120, 48), "120 is the larger one");
    }

    #[test]
    fn not_a_number_is_neither_larger_nor_smaller() {
        assert_eq!(larger(f64::NAN, 1.0), 1.0);
        assert!(larger(1.0, f64::NAN).is_nan());
    }

    #[test]
    fn a_bound_gives_access_to_the_methods_of_the_trait() {
        assert_eq!(count_problems(&disks()), 1);
        assert_eq!(
            summary(&disks(), |disk| disk.percent_full < 50),
            "home: 40% full\n"
        );
    }

    #[test]
    fn numbered_can_be_shown_if_its_item_can() {
        let found = Numbered {
            line: 3,
            item: "disk full",
        };
        assert_eq!(format!("{found}"), "line 3: disk full");
        assert_eq!(found.with_item(404).to_string(), "line 3: 404");
    }

    #[test]
    fn a_trait_can_build_on_another() {
        assert_eq!(disks()[0].alarm(), "ALARM logs: 93% full");
    }
}
