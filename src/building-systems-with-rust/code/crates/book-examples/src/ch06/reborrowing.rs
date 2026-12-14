//! Section 6.4: passing on a mutable reference, and splitting one value's borrows.
//!
//! A plain `let` moves a mutable reference:
//!
//! ```compile_fail,E0382
//! let mut name = String::from("app.log");
//! let editor = &mut name;
//! let other = editor;
//! other.push_str(".old");
//! editor.push_str(".gz");
//! ```
//!
//! The original can't be used while a reborrow is still in use:
//!
//! ```compile_fail,E0499
//! let mut name = String::from("app.log");
//! let editor = &mut name;
//! let other = &mut *editor;
//! editor.push_str(".gz");
//! other.push_str(".old");
//! ```
//!
//! A shared reference can't be reborrowed as a mutable one:
//!
//! ```compile_fail,E0596
//! let mut name = String::from("app.log");
//! let reader = &name;
//! let editor = &mut *reader;
//! ```
//!
//! A `for` loop moves the mutable reference it is given:
//!
//! ```compile_fail,E0382
//! fn add_old_to_all(names: &mut Vec<String>) {
//!     for name in names {
//!         name.push_str(".old");
//!     }
//!     println!("{} files", names.len());
//! }
//! ```
//!
//! So does a function that accepts any type:
//!
//! ```compile_fail,E0382
//! let mut name = String::from("app.log");
//! let editor = &mut name;
//! drop(editor);
//! editor.push_str(".gz");
//! ```
//!
//! A method borrows the whole struct, not only the field it returns:
//!
//! ```compile_fail,E0499
//! use book_examples::ch06::reborrowing::Report;
//! let mut report = Report { title: String::from("Errors"), lines: Vec::new() };
//! let title = report.title_mut();
//! report.lines.push(String::from("disk full"));
//! title.push_str(" today");
//! ```
//!
//! Two elements of an array can't be borrowed for changing by index:
//!
//! ```compile_fail,E0499
//! let mut sizes = [10, 20, 30];
//! let first = &mut sizes[0];
//! let last = &mut sizes[2];
//! *first += 1;
//! *last += 1;
//! ```

/// A title and the lines under it.
pub struct Report {
    pub title: String,
    pub lines: Vec<String>,
}

impl Report {
    /// Lends the title, so that it can be changed.
    pub fn title_mut(&mut self) -> &mut String {
        &mut self.title
    }
}

/// Adds one to `errors` if the line reports an error.
pub fn count_line(line: &str, errors: &mut u64) {
    if line.starts_with("ERROR") {
        *errors += 1;
    }
}

/// Adds the number of error lines in `text` to `errors`.
pub fn count_lines(text: &str, errors: &mut u64) {
    for line in text.lines() {
        count_line(line, errors);
    }
}

/// Adds `.old` to every name, and returns how many there are.
pub fn add_old_to_all(names: &mut Vec<String>) -> usize {
    for name in &mut *names {
        name.push_str(".old");
    }
    names.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_can_be_passed_on_many_times() {
        let mut errors = 0;
        count_lines("ERROR disk full\nINFO ready\nERROR timeout", &mut errors);
        assert_eq!(errors, 2);
    }

    #[test]
    fn the_original_works_again_after_a_reborrow() {
        let mut name = String::from("app.log");
        let editor = &mut name;
        let other = &mut *editor;
        other.push_str(".old");
        editor.push_str(".gz");
        assert_eq!(name, "app.log.old.gz");
    }

    #[test]
    fn a_type_annotation_also_reborrows() {
        let mut name = String::from("app.log");
        let editor = &mut name;
        let other: &mut String = editor;
        other.push_str(".old");
        editor.push_str(".gz");
        assert_eq!(name, "app.log.old.gz");
    }

    #[test]
    fn a_mutable_reference_can_be_lent_for_reading() {
        let mut name = String::from("app.log");
        let editor = &mut name;
        let reader: &str = editor;
        assert_eq!(reader.len(), 7);
        editor.push_str(".old");
        assert_eq!(name, "app.log.old");
    }

    #[test]
    fn a_loop_can_reborrow_a_list() {
        let mut names = vec![String::from("app.log"), String::from("db.log")];
        assert_eq!(add_old_to_all(&mut names), 2);
        assert_eq!(names, ["app.log.old", "db.log.old"]);
    }

    #[test]
    fn two_fields_can_be_changed_together() {
        let mut report = Report {
            title: String::from("Errors"),
            lines: Vec::new(),
        };
        let title = &mut report.title;
        let lines = &mut report.lines;
        lines.push(String::from("disk full"));
        title.push_str(" today");
        assert_eq!(report.title, "Errors today");
        assert_eq!(report.lines, ["disk full"]);
        report.title_mut().push('!');
        assert_eq!(report.title, "Errors today!");
    }

    #[test]
    fn a_split_gives_two_parts_to_change() {
        let mut sizes = [10, 20, 30];
        let (left, right) = sizes.split_at_mut(1);
        left[0] += right[1];
        right[1] = 0;
        assert_eq!(sizes, [40, 20, 0]);
    }

    #[test]
    fn disjoint_elements_are_checked_when_the_program_runs() {
        let mut sizes = [10, 20, 30];
        if let Ok([first, last]) = sizes.get_disjoint_mut([0, 2]) {
            *first += *last;
        }
        assert_eq!(sizes, [40, 20, 30]);
        assert!(sizes.get_disjoint_mut([0, 0]).is_err());
    }

    #[test]
    fn an_argument_can_read_the_list_it_is_added_to() {
        let mut sizes = vec![5];
        sizes.push(sizes.len());
        assert_eq!(sizes, [5, 1]);
    }
}
