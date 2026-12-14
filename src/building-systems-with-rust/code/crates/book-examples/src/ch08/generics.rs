//! Section 8.1: generic functions and types.
//!
//! The body has to work for every type, so it can't compare two values:
//!
//! ```compile_fail,E0369
//! fn larger<T>(first: T, second: T) -> T {
//!     if first > second { first } else { second }
//! }
//! ```
//!
//! It can't print one either:
//!
//! ```compile_fail,E0277
//! fn show<T>(item: T) {
//!     println!("{item}");
//! }
//! ```
//!
//! Sometimes nothing says which type is meant:
//!
//! ```compile_fail,E0282
//! let found = Vec::new();
//! println!("{}", found.len());
//! ```
//!
//! `Numbered<&str>` and `Numbered<i32>` are different types:
//!
//! ```compile_fail,E0308
//! use book_examples::ch08::generics::Numbered;
//! let found = vec![
//!     Numbered { line: 2, item: "door" },
//!     Numbered { line: 3, item: 404 },
//! ];
//! ```
//!
//! A method for `Numbered<&str>` doesn't exist for other types:
//!
//! ```compile_fail,E0599
//! use book_examples::ch08::generics::Numbered;
//! let code = Numbered { line: 3, item: 404 };
//! code.is_blank();
//! ```
//!
//! The type parameter has to be declared after `impl`:
//!
//! ```compile_fail,E0425
//! struct Numbered<T> { line: usize, item: T }
//! impl Numbered<T> {}
//! ```
//!
//! It can't be left out of a signature:
//!
//! ```compile_fail,E0107
//! struct Numbered<T> { line: usize, item: T }
//! fn line_of(found: &Numbered) -> usize {
//!     found.line
//! }
//! ```
//!
//! It has to be used in the type:
//!
//! ```compile_fail,E0392
//! struct Id<T> { number: u64 }
//! ```

/// Returns the first and last items, or `None` if there are none.
pub fn first_and_last<T>(items: &[T]) -> Option<(&T, &T)> {
    match items {
        [] => None,
        [only] => Some((only, only)),
        [first, .., last] => Some((first, last)),
    }
}

/// Something found in a file, with its line number.
#[derive(Debug, Clone, PartialEq)]
pub struct Numbered<T> {
    pub line: usize,
    pub item: T,
}

impl<T> Numbered<T> {
    /// Keeps the line number, and puts `item` in place of the old one.
    pub fn with_item<U>(self, item: U) -> Numbered<U> {
        Numbered {
            line: self.line,
            item,
        }
    }
}

impl Numbered<&str> {
    /// Checks whether the text is empty or only spaces.
    pub fn is_blank(&self) -> bool {
        self.item.trim().is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_function_handles_several_types() {
        let sizes = [120, 48, 305];
        let names = [String::from("app.log"), String::from("db.log")];
        assert_eq!(first_and_last(&sizes), Some((&120, &305)));
        assert_eq!(first_and_last(&names), Some((&names[0], &names[1])));
    }

    #[test]
    fn short_lists_are_handled() {
        assert_eq!(first_and_last(&[7]), Some((&7, &7)));
        assert_eq!(first_and_last::<u64>(&[]), None);
    }

    #[test]
    fn a_method_can_change_the_type() {
        let text = Numbered {
            line: 3,
            item: "404",
        };
        assert!(!text.is_blank());
        assert_eq!(text.with_item(404), Numbered { line: 3, item: 404 });
    }

    #[test]
    fn the_size_depends_on_the_type() {
        let word = size_of::<usize>();
        assert_eq!(size_of::<Numbered<u8>>(), 2 * word);
        assert_eq!(size_of::<Numbered<&str>>(), 3 * word);
        assert_eq!(size_of::<Numbered<String>>(), 4 * word);
    }
}
