//! Section 8.5: trait objects and dynamic dispatch.
//!
//! The size of a `dyn Check` isn't known, so it needs a pointer:
//!
//! ```compile_fail,E0277
//! use book_examples::ch08::checks::Check;
//! fn print_report(item: dyn Check) {}
//! ```
//!
//! A trait isn't a type without `dyn`:
//!
//! ```compile_fail,E0782
//! use book_examples::ch08::checks::Check;
//! fn print_report(item: &Check) {}
//! ```
//!
//! The fields of the type behind it can't be reached:
//!
//! ```compile_fail,E0609
//! use book_examples::ch08::{checks::Check, objects::new_check};
//! if let Some(check) = new_check("disk", "logs") {
//!     println!("{}", check.percent_full);
//! }
//! ```
//!
//! A `Box<dyn Check>` doesn't implement `Check` itself:
//!
//! ```compile_fail,E0277
//! use book_examples::ch08::{checks::Check, objects::new_check};
//! if let Some(check) = new_check("disk", "logs") {
//!     let item: &dyn Check = &check;
//! }
//! ```
//!
//! Some traits can't be used as trait objects. A method has a type parameter:
//!
//! ```compile_fail,E0038
//! trait Visit { fn visit<T>(&self, item: T); }
//! fn start(item: &dyn Visit) {}
//! ```
//!
//! A method takes another value of the same type:
//!
//! ```compile_fail,E0038
//! trait Same { fn same(&self, other: &Self) -> bool; }
//! fn start(item: &dyn Same) {}
//! ```
//!
//! The trait requires `Clone`:
//!
//! ```compile_fail,E0038
//! trait Copyable: Clone { fn name(&self) -> &str; }
//! fn start(item: &dyn Copyable) {}
//! ```
//!
//! An associated type has to be named:
//!
//! ```compile_fail,E0191
//! use book_examples::ch08::associated::LineFormat;
//! fn start(format: &dyn LineFormat) {}
//! ```
//!
//! ```
//! use book_examples::ch08::associated::LineFormat;
//! fn start(format: &dyn LineFormat<Record = u64>) {}
//! ```

use super::checks::{Check, Disk, Service};

/// Prints the report of every item.
pub fn print_all(items: &[&dyn Check]) {
    for item in items {
        println!("{}", item.report());
    }
}

/// Makes a check from words that a user typed.
pub fn new_check(kind: &str, name: &str) -> Option<Box<dyn Check>> {
    let name = String::from(name);
    match kind {
        "service" => Some(Box::new(Service {
            name,
            running: false,
        })),
        "disk" => Some(Box::new(Disk {
            name,
            percent_full: 0,
        })),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_type_is_chosen_while_the_program_runs() {
        let mut reports = Vec::new();
        for (kind, name) in [("service", "web-1"), ("disk", "home"), ("printer", "p1")] {
            if let Some(check) = new_check(kind, name) {
                reports.push(check.report());
            }
        }
        assert_eq!(reports, ["web-1: PROBLEM", "home: 0% full"]);
    }

    #[test]
    fn a_box_can_lend_what_is_inside() {
        let checks: Vec<Box<dyn Check>> = vec![Box::new(Disk {
            name: String::from("logs"),
            percent_full: 93,
        })];
        let item: &dyn Check = checks[0].as_ref();
        assert_eq!(item.report(), "logs: 93% full");
    }

    #[test]
    fn a_pointer_to_a_trait_object_is_twice_as_large() {
        let word = size_of::<usize>();
        assert_eq!(size_of::<&Disk>(), word);
        assert_eq!(size_of::<&dyn Check>(), 2 * word);
        assert_eq!(size_of::<Box<Disk>>(), word);
        assert_eq!(size_of::<Box<dyn Check>>(), 2 * word);
    }
}
