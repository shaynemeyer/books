//! Section 6.3: lending a value with a reference.
//!
//! A value can't be changed through a shared reference:
//!
//! ```compile_fail,E0596
//! fn add_old(name: &String) {
//!     name.push_str(".old");
//! }
//! ```
//!
//! A variable has to be `mut` before it can be lent for changing:
//!
//! ```compile_fail,E0596
//! let name = String::from("app.log");
//! book_examples::ch06::references::add_old(&mut name);
//! ```
//!
//! A `Vec` can't change while one of its elements is borrowed:
//!
//! ```compile_fail,E0502
//! let mut names = vec![String::from("app.log"), String::from("db.log")];
//! let first = &names[0];
//! names.push(String::from("web.log"));
//! println!("{first}");
//! ```
//!
//! There can't be two mutable references at once:
//!
//! ```compile_fail,E0499
//! let mut name = String::from("app.log");
//! let one = &mut name;
//! let two = &mut name;
//! one.push_str(".old");
//! two.push_str(".gz");
//! ```
//!
//! A value can't be moved while it is borrowed:
//!
//! ```compile_fail,E0505
//! let name = String::from("app.log");
//! let reader = &name;
//! drop(name);
//! println!("{reader}");
//! ```
//!
//! A value can't be moved out through a reference:
//!
//! ```compile_fail,E0507
//! let name = String::from("app.log");
//! let reader = &name;
//! let saved = *reader;
//! ```
//!
//! A reference can't outlive the value:
//!
//! ```compile_fail,E0597
//! let saved;
//! {
//!     let name = String::from("app.log");
//!     saved = &name;
//! }
//! println!("{saved}");
//! ```
//!
//! A function can't return a reference to its own variable:
//!
//! ```compile_fail,E0515
//! fn log_path(folder: &str) -> &str {
//!     let path = format!("{folder}/app.log");
//!     &path
//! }
//! ```
//!
//! A number has to be reached through its reference with `*`:
//!
//! ```compile_fail,E0368
//! fn add_one(count: &mut u64) {
//!     count += 1;
//! }
//! ```

/// Adds `.old` to a file name that belongs to the caller.
pub fn add_old(name: &mut String) {
    name.push_str(".old");
}

/// Adds one to a number that belongs to the caller.
pub fn add_one(count: &mut u64) {
    *count += 1;
}

/// Makes the path of the log file in `folder`.
pub fn log_path(folder: &str) -> String {
    format!("{folder}/app.log")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_points_at_the_owner() {
        let name = String::from("app.log");
        let reader = &name;
        let other = reader;
        assert!(std::ptr::eq(reader, &name));
        assert!(std::ptr::eq(other, reader));
        assert_eq!(size_of::<&String>(), size_of::<usize>());
    }

    #[test]
    fn the_owner_sees_the_change() {
        let mut name = String::from("app.log");
        add_old(&mut name);
        assert_eq!(name, "app.log.old");
        let mut lines = 4;
        add_one(&mut lines);
        assert_eq!(lines, 5);
    }

    #[test]
    fn a_list_can_change_after_the_last_use_of_a_borrow() {
        let mut names = vec![String::from("app.log"), String::from("db.log")];
        let first = &names[0];
        assert_eq!(first, "app.log");
        names.push(String::from("web.log"));
        assert_eq!(names.len(), 3);
    }

    #[test]
    fn a_loop_can_borrow_a_list() {
        let mut names = vec![String::from("app.log"), String::from("db.log")];
        for name in &mut names {
            add_old(name);
        }
        let mut length = 0;
        for name in &names {
            length += name.len();
        }
        assert_eq!(length, "app.log.old".len() + "db.log.old".len());
        assert_eq!(names, ["app.log.old", "db.log.old"]);
    }

    #[test]
    fn a_function_returns_the_value_it_made() {
        assert_eq!(log_path("logs"), "logs/app.log");
    }
}
