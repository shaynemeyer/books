//! Section 7.6: types that hold text with a rule of its own.
//!
//! Code outside this module can't go around `new`:
//!
//! ```compile_fail,E0423
//! use book_examples::ch07::service::ServiceName;
//! let name = ServiceName(String::new());
//! ```
//!
//! It can't reach the text inside to change it either:
//!
//! ```compile_fail,E0616
//! use book_examples::ch07::service::ServiceName;
//! let mut name = ServiceName::new("web-1").unwrap();
//! name.0.clear();
//! ```
//!
//! A `ServiceName` isn't accepted as a `&str`:
//!
//! ```compile_fail,E0308
//! use book_examples::ch07::service::ServiceName;
//! fn restart(name: &str) {}
//! let name = ServiceName::new("web-1").unwrap();
//! restart(&name);
//! ```
//!
//! It doesn't have the methods of `str`:
//!
//! ```compile_fail,E0599
//! use book_examples::ch07::service::ServiceName;
//! let name = ServiceName::new("web-1").unwrap();
//! name.starts_with("web");
//! ```

use std::fmt;

/// The name of a service, in lowercase and never empty.
#[derive(Debug, Clone, PartialEq)]
pub struct ServiceName(String);

impl ServiceName {
    /// Cleans up a name, or returns `None` if nothing is left.
    pub fn new(name: &str) -> Option<Self> {
        let name = name.trim();
        if name.is_empty() {
            None
        } else {
            Some(Self(name.to_lowercase()))
        }
    }

    /// Returns the name as plain text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ServiceName {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.pad(&self.0)
    }
}

/// A view of one line of a log.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogLine<'a>(pub &'a str);

impl<'a> LogLine<'a> {
    /// Returns the first word of the line.
    pub fn level(self) -> &'a str {
        self.0.split(' ').next().unwrap_or("")
    }

    /// Tells whether the line reports an error.
    pub fn is_error(self) -> bool {
        self.level() == "ERROR"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_cleaned_up_on_the_way_in() {
        let name = ServiceName::new(" Web-1 ").unwrap();
        assert_eq!(name.as_str(), "web-1");
        assert_eq!(ServiceName::new("web-1"), Some(name));
    }

    #[test]
    fn an_empty_name_is_refused() {
        assert_eq!(ServiceName::new(""), None);
        assert_eq!(ServiceName::new("   "), None);
    }

    #[test]
    fn names_can_be_shown_and_lined_up() {
        let name = ServiceName::new("web-1").unwrap();
        assert_eq!(name.to_string(), "web-1");
        assert_eq!(format!("[{name:>8}]"), "[   web-1]");
    }

    #[test]
    fn the_wrapper_takes_no_extra_memory() {
        assert_eq!(size_of::<ServiceName>(), size_of::<String>());
        assert_eq!(size_of::<LogLine>(), size_of::<&str>());
    }

    #[test]
    fn a_view_adds_methods_without_copying() {
        let text = String::from("INFO ready\nERROR disk full");
        let mut errors = text.lines().map(LogLine).filter(|line| line.is_error());
        let line = errors.next().unwrap();
        assert_eq!(line, LogLine("ERROR disk full"));
        assert_eq!(text.substr_range(line.level()).unwrap().start, 11);
        assert_eq!(errors.next(), None);
    }
}
