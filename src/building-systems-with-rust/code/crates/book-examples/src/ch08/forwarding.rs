//! Section 8.6: a trait implemented for every box that holds one.
//!
//! This has its own copy of `Check`. The one in `checks` must not have this
//! implementation, because section 8.5 shows what happens without it.
//!
//! Two implementations for every type with a bound may overlap:
//!
//! ```compile_fail,E0119
//! use std::fmt::{Debug, Display};
//! trait Check {}
//! impl<T: Display> Check for T {}
//! impl<T: Debug> Check for T {}
//! ```
//!
//! Without `?Sized`, a `Box<dyn Check>` is left out:
//!
//! ```compile_fail,E0277
//! trait Check {}
//! impl<T: Check> Check for Box<T> {}
//! fn start(item: &impl Check) {}
//! fn run(check: Box<dyn Check>) { start(&check); }
//! ```
//!
//! ```
//! trait Check {}
//! impl<T: Check + ?Sized> Check for Box<T> {}
//! fn start(item: &impl Check) {}
//! fn run(check: Box<dyn Check>) { start(&check); }
//! ```
//!
//! A sealed trait can't be implemented outside its own crate:
//!
//! ```compile_fail,E0277
//! use book_examples::ch08::forwarding::Unit;
//! struct Furlongs;
//! impl Unit for Furlongs {}
//! ```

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

impl<T: Check + ?Sized> Check for Box<T> {
    fn name(&self) -> &str {
        (**self).name()
    }

    fn is_ok(&self) -> bool {
        (**self).is_ok()
    }

    fn report(&self) -> String {
        (**self).report()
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

/// Returns the report of any item that can be checked.
pub fn report_of(item: &impl Check) -> String {
    item.report()
}

mod private {
    pub trait Sealed {}
}

/// A unit of size. Only this crate can implement it.
pub trait Unit: private::Sealed {}

/// A thousand bytes.
pub struct Kilobytes;

impl private::Sealed for Kilobytes {}
impl Unit for Kilobytes {}

#[cfg(test)]
mod tests {
    use super::*;

    fn logs() -> Disk {
        Disk {
            name: String::from("logs"),
            percent_full: 93,
        }
    }

    #[test]
    fn a_box_passes_every_call_on() {
        let boxed: Box<dyn Check> = Box::new(logs());
        assert_eq!(report_of(&boxed), "logs: 93% full");
        assert_eq!(boxed.name(), "logs");
        assert!(!boxed.is_ok());
        assert_eq!(report_of(&Box::new(logs())), "logs: 93% full");
    }

    /// A box that forgets to pass `report` on.
    struct Forgetful(Box<dyn Check>);

    impl Check for Forgetful {
        fn name(&self) -> &str {
            self.0.name()
        }

        fn is_ok(&self) -> bool {
            self.0.is_ok()
        }
    }

    #[test]
    fn a_forgotten_method_gets_the_default() {
        let item = Forgetful(Box::new(logs()));
        assert_eq!(report_of(&item), "logs: PROBLEM");
    }
}
