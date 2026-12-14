//! Section 6.6: a borrow ends at the last use of the reference.
//!
//! In a loop, a use on an earlier line can come later:
//!
//! ```compile_fail,E0502
//! let mut names = vec![String::from("app.log"), String::from("db.log")];
//! let first = &names[0];
//! for _ in 0..2 {
//!     println!("{first}");
//!     names.push(String::from("web.log"));
//! }
//! ```
//!
//! A value that implements `Drop` uses its references at the end of its scope:
//!
//! ```compile_fail,E0502
//! struct Note<'a> {
//!     text: &'a str,
//! }
//!
//! impl Drop for Note<'_> {
//!     fn drop(&mut self) {
//!         println!("dropping {}", self.text);
//!     }
//! }
//!
//! let mut name = String::from("app.log");
//! let note = Note { text: &name };
//! println!("{}", note.text);
//! name.push_str(".old");
//! ```
//!
//! Returning a reference from one branch keeps the borrow going in the other:
//!
//! ```compile_fail,E0502
//! fn first_or_add(names: &mut Vec<String>) -> &String {
//!     match names.first() {
//!         Some(name) => name,
//!         None => {
//!             names.push(String::from("app.log"));
//!             &names[0]
//!         }
//!     }
//! }
//! ```

/// Returns the first name, adding one if the list is empty.
pub fn first_or_add(names: &mut Vec<String>) -> &String {
    if names.is_empty() {
        names.push(String::from("app.log"));
    }
    &names[0]
}

/// Describes the first name, or adds one if the list is empty.
pub fn show_or_add(names: &mut Vec<String>) -> String {
    match names.first() {
        Some(name) => format!("first: {name}"),
        None => {
            names.push(String::from("app.log"));
            String::from("added a name")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_can_grow_after_the_last_use() {
        let mut names = vec![String::from("app.log"), String::from("db.log")];
        let first = &names[0];
        assert_eq!(first, "app.log");
        names.push(String::from("web.log"));
        assert_eq!(names.len(), 3);
    }

    #[test]
    fn a_branch_without_the_reference_can_change_the_list() {
        let mut names = Vec::new();
        assert_eq!(show_or_add(&mut names), "added a name");
        assert_eq!(show_or_add(&mut names), "first: app.log");
    }

    #[test]
    fn checking_first_avoids_the_long_borrow() {
        let mut names = Vec::new();
        assert_eq!(first_or_add(&mut names), "app.log");
        assert_eq!(first_or_add(&mut names), "app.log");
        assert_eq!(names.len(), 1);
    }

    #[test]
    fn a_struct_without_drop_stops_borrowing_at_its_last_use() {
        struct Note<'a> {
            text: &'a str,
        }
        let mut name = String::from("app.log");
        let note = Note { text: &name };
        assert_eq!(note.text, "app.log");
        name.push_str(".old");
        assert_eq!(name, "app.log.old");
    }

    #[test]
    fn dropping_a_value_ends_its_borrow() {
        struct Note<'a> {
            text: &'a str,
        }
        impl Drop for Note<'_> {
            fn drop(&mut self) {
                assert_eq!(self.text, "app.log");
            }
        }
        let mut name = String::from("app.log");
        let note = Note { text: &name };
        drop(note);
        name.push_str(".old");
        assert_eq!(name, "app.log.old");
    }
}
