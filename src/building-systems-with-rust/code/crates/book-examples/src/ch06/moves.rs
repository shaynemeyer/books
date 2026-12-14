//! Section 6.2: moves, copies and clones.
//!
//! After a move, the old variable can't be used:
//!
//! ```compile_fail,E0382
//! let name = String::from("app.log");
//! let saved = name;
//! println!("{name}");
//! ```
//!
//! Passing a value to a function moves it too:
//!
//! ```compile_fail,E0382
//! fn print_name(name: String) {
//!     println!("reading {name}");
//! }
//! let name = String::from("app.log");
//! print_name(name);
//! print_name(name);
//! ```
//!
//! A struct of numbers moves unless it is `Copy`:
//!
//! ```compile_fail,E0382
//! struct Position { line: u64, column: u64 }
//! let start = Position { line: 12, column: 5 };
//! let mut end = start;
//! end.column = 20;
//! println!("line {}, columns {} to {}", start.line, start.column, end.column);
//! ```
//!
//! A type with a `String` inside can't be `Copy`:
//!
//! ```compile_fail,E0204
//! #[derive(Clone, Copy)]
//! struct Source { path: String, line: u64 }
//! ```
//!
//! A type that implements `Drop` can't be `Copy`:
//!
//! ```compile_fail,E0184
//! #[derive(Clone, Copy)]
//! struct Id(u64);
//! impl Drop for Id {
//!     fn drop(&mut self) {}
//! }
//! ```
//!
//! A struct can't be used as a whole after a field has moved out:
//!
//! ```compile_fail,E0382
//! struct Source { path: String, line: u64 }
//! let source = Source { path: String::from("app.log"), line: 12 };
//! let path = source.path;
//! println!("{path}, line {}", source.line);
//! let again = source;
//! ```
//!
//! An element can't be moved out of a `Vec` by its index:
//!
//! ```compile_fail,E0507
//! let names = vec![String::from("app.log"), String::from("db.log")];
//! let first = names[0];
//! ```
//!
//! A `for` loop takes over the `Vec` it is given:
//!
//! ```compile_fail,E0382
//! let names = vec![String::from("app.log"), String::from("db.log")];
//! for name in names {
//!     println!("{name}");
//! }
//! println!("{} files", names.len());
//! ```

/// A place in a text file, small enough to copy freely.
#[derive(Clone, Copy)]
pub struct Position {
    pub line: u64,
    pub column: u64,
}

/// Takes over a file name, and hands it back with `.old` on the end.
pub fn add_old(mut name: String) -> String {
    name.push_str(".old");
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_move_leaves_the_text_where_it_is() {
        let name = String::from("app.log");
        let address = name.as_ptr();
        let saved = name;
        assert_eq!(saved.as_ptr(), address);
    }

    #[test]
    fn a_clone_has_its_own_text() {
        let name = String::from("app.log");
        let mut saved = name.clone();
        assert_ne!(saved.as_ptr(), name.as_ptr());
        saved.push_str(".old");
        assert_eq!((name.as_str(), saved.as_str()), ("app.log", "app.log.old"));
    }

    #[test]
    fn a_function_can_hand_a_value_back() {
        let name = String::from("app.log");
        let name = add_old(name);
        assert_eq!(name, "app.log.old");
    }

    #[test]
    fn a_copy_type_leaves_the_original_usable() {
        let start = Position {
            line: 12,
            column: 5,
        };
        let mut end = start;
        end.column = 20;
        assert_eq!((start.line, start.column, end.column), (12, 5, 20));
    }

    #[test]
    fn a_moved_variable_can_be_given_a_new_value() {
        let mut name = String::from("app.log");
        let saved = name;
        name = String::from("db.log");
        assert_eq!((saved.as_str(), name.as_str()), ("app.log", "db.log"));
    }

    #[test]
    fn take_leaves_an_empty_string_behind() {
        let mut names = vec![String::from("app.log"), String::from("db.log")];
        let first = std::mem::take(&mut names[0]);
        assert_eq!(first, "app.log");
        assert_eq!(names, ["", "db.log"]);
    }
}
