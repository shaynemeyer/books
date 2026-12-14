//! Section 8.2: defining traits and implementing them.
//!
//! A trait's methods can only be called where the trait is in scope:
//!
//! ```compile_fail,E0599
//! use book_examples::ch08::checks::Disk;
//! let logs = Disk { name: String::from("logs"), percent_full: 93 };
//! logs.report();
//! ```
//!
//! Every method without a body has to be written:
//!
//! ```compile_fail,E0046
//! use book_examples::ch08::checks::Check;
//! struct Port(u16);
//! impl Check for Port {
//!     fn name(&self) -> &str { "port" }
//! }
//! ```
//!
//! The block can't hold anything that isn't in the trait:
//!
//! ```compile_fail,E0407
//! use book_examples::ch08::checks::Check;
//! struct Port(u16);
//! impl Check for Port {
//!     fn name(&self) -> &str { "port" }
//!     fn is_ok(&self) -> bool { true }
//!     fn number(&self) -> u16 { self.0 }
//! }
//! ```
//!
//! The signatures have to match:
//!
//! ```compile_fail,E0053
//! use book_examples::ch08::checks::Check;
//! struct Port(u16);
//! impl Check for Port {
//!     fn name(&self) -> String { String::from("port") }
//!     fn is_ok(&self) -> bool { true }
//! }
//! ```
//!
//! The methods can't be marked `pub`:
//!
//! ```compile_fail,E0449
//! use book_examples::ch08::checks::Check;
//! struct Port(u16);
//! impl Check for Port {
//!     pub fn name(&self) -> &str { "port" }
//!     fn is_ok(&self) -> bool { true }
//! }
//! ```
//!
//! Somebody else's trait can't be implemented for somebody else's type:
//!
//! ```compile_fail,E0117
//! use std::fmt;
//! impl fmt::Display for Vec<String> {
//!     fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
//!         f.write_str(&self.join(", "))
//!     }
//! }
//! ```
//!
//! Two traits with the same method name make a call ambiguous:
//!
//! ```compile_fail,E0034
//! use book_examples::ch08::checks::{Check, Disk};
//! trait Label {
//!     fn name(&self) -> &str { "label" }
//! }
//! impl Label for Disk {}
//! let logs = Disk { name: String::from("logs"), percent_full: 93 };
//! logs.name();
//! ```

use std::ops::Add;

/// Something whose condition can be checked.
pub trait Check {
    /// Returns a short name to show to people.
    fn name(&self) -> &str;

    /// Checks whether everything is all right.
    fn is_ok(&self) -> bool;

    /// Describes the result in one line.
    fn report(&self) -> String {
        let status = if self.is_ok() { "ok" } else { "PROBLEM" };
        format!("{}: {status}", self.name())
    }
}

/// A program that should be running.
pub struct Service {
    pub name: String,
    pub running: bool,
}

impl Check for Service {
    fn name(&self) -> &str {
        &self.name
    }

    fn is_ok(&self) -> bool {
        self.running
    }
}

/// A disk that shouldn't fill up.
pub struct Disk {
    pub name: String,
    pub percent_full: u8,
}

impl Check for Disk {
    fn name(&self) -> &str {
        &self.name
    }

    fn is_ok(&self) -> bool {
        self.percent_full < 90
    }

    fn report(&self) -> String {
        format!("{}: {}% full", self.name, self.percent_full)
    }
}

/// Questions to ask about a line from a log.
pub trait LogText {
    /// Checks whether the line reports an error.
    fn is_error(&self) -> bool;
}

impl LogText for str {
    fn is_error(&self) -> bool {
        self.starts_with("ERROR")
    }
}

/// The position of a line, counting from 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineIndex(pub usize);

impl Add<usize> for LineIndex {
    type Output = LineIndex;

    fn add(self, lines: usize) -> LineIndex {
        LineIndex(self.0 + lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disk() -> Disk {
        Disk {
            name: String::from("logs"),
            percent_full: 93,
        }
    }

    #[test]
    fn a_default_method_uses_the_required_ones() {
        let web = Service {
            name: String::from("web-1"),
            running: false,
        };
        assert_eq!(web.report(), "web-1: PROBLEM");
    }

    #[test]
    fn a_type_can_replace_a_default_method() {
        assert_eq!(disk().report(), "logs: 93% full");
        assert!(!disk().is_ok());
    }

    #[test]
    fn a_method_can_be_called_through_its_trait() {
        assert_eq!(Check::name(&disk()), disk().name());
        assert_eq!(<Disk as Check>::name(&disk()), "logs");
    }

    #[test]
    fn a_method_of_the_type_itself_comes_first() {
        struct Port;
        impl Port {
            fn name(&self) -> &str {
                "its own"
            }
        }
        impl Check for Port {
            fn name(&self) -> &str {
                "from the trait"
            }
            fn is_ok(&self) -> bool {
                true
            }
        }
        assert_eq!(Port.name(), "its own");
        assert_eq!(Check::name(&Port), "from the trait");
        assert!(Port.is_ok());
    }

    #[test]
    fn a_trait_can_add_a_method_to_text() {
        assert!("ERROR disk full".is_error());
        assert!(!String::from("INFO ready").is_error());
    }

    #[test]
    fn an_operator_is_a_trait() {
        assert_eq!(LineIndex(1) + 1, LineIndex(2));
    }
}
