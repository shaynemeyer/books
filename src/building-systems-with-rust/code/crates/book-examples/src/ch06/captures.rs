//! Section 6.7: how closures capture the variables around them.
//!
//! A variable can't be read while a closure still needs to change it:
//!
//! ```compile_fail,E0502
//! let mut errors = 0;
//! let mut count = |line: &str| {
//!     if line.starts_with("ERROR") {
//!         errors += 1;
//!     }
//! };
//! count("ERROR disk full");
//! println!("{errors} errors");
//! count("ERROR timeout");
//! ```
//!
//! A closure that changes something has to be `mut` itself:
//!
//! ```compile_fail,E0596
//! let mut errors = 0;
//! let count = || errors += 1;
//! count();
//! ```
//!
//! A closure that gives away what it captured can be called only once:
//!
//! ```compile_fail,E0382
//! let word = String::from("ERROR");
//! let finish = || word;
//! println!("{}", finish());
//! println!("{}", finish());
//! ```
//!
//! A returned closure can't borrow from the function that made it:
//!
//! ```compile_fail,E0373
//! fn matcher(word: String) -> impl Fn(&str) -> bool {
//!     |line| line.contains(&word)
//! }
//! ```
//!
//! After `move`, the closure owns the variable:
//!
//! ```compile_fail,E0382
//! let word = String::from("ERROR");
//! let matches = move |line: &str| line.contains(&word);
//! println!("{}", matches("ERROR disk full"));
//! println!("looking for {word}");
//! ```
//!
//! A function that asks for `Fn` doesn't accept a closure that changes something:
//!
//! ```compile_fail,E0594
//! fn each_line(log: &str, action: impl Fn(&str)) {
//!     for line in log.lines() {
//!         action(line);
//!     }
//! }
//! let mut bytes = 0;
//! each_line("INFO ready", |line| bytes += line.len());
//! ```

/// Makes a closure that looks for `word` in a line.
pub fn matcher(word: String) -> impl Fn(&str) -> bool {
    move |line| line.contains(&word)
}

/// Runs `action` on each line of `log`.
pub fn each_line(log: &str, mut action: impl FnMut(&str)) {
    for line in log.lines() {
        action(line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_borrows_the_variable() {
        let word = String::from("ERROR");
        let matches = |line: &str| line.contains(&word);
        assert!(matches("ERROR disk full"));
        assert_eq!(word, "ERROR");
        assert!(!matches("INFO ready"));
    }

    #[test]
    fn changing_borrows_the_variable_until_the_last_call() {
        let mut errors = 0;
        let mut count = |line: &str| {
            if line.starts_with("ERROR") {
                errors += 1;
            }
        };
        count("ERROR disk full");
        count("ERROR timeout");
        assert_eq!(errors, 2);
    }

    #[test]
    fn giving_away_takes_the_variable() {
        let word = String::from("ERROR");
        let address = word.as_ptr();
        let finish = || word;
        let returned = finish();
        assert_eq!(returned.as_ptr(), address);
    }

    #[test]
    fn a_returned_closure_owns_its_word() {
        let is_error = matcher(String::from("ERROR"));
        assert!(is_error("ERROR disk full"));
        assert!(!is_error("INFO ready"));
    }

    #[test]
    fn a_closure_can_add_up_the_lines() {
        let mut bytes = 0;
        each_line("INFO ready\nERROR timeout", |line| bytes += line.len());
        assert_eq!(bytes, 23);
    }

    #[test]
    fn a_moved_number_is_a_copy() {
        let mut errors = 0;
        let mut count = move || {
            errors += 1;
            errors
        };
        count();
        assert_eq!(count(), 2);
        assert_eq!(errors, 0);
    }

    #[test]
    fn a_closure_captures_only_the_field_it_uses() {
        struct Report {
            title: String,
            lines: Vec<String>,
        }
        let mut report = Report {
            title: String::from("Errors"),
            lines: Vec::new(),
        };
        let mut add = |line: &str| report.lines.push(String::from(line));
        assert_eq!(report.title, "Errors");
        add("disk full");
        assert_eq!(report.lines, ["disk full"]);
    }
}
