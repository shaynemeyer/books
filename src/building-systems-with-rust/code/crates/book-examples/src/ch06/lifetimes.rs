//! Section 6.5: saying which input a returned reference comes from.
//!
//! With two possible sources, the signature has to say which one it is:
//!
//! ```compile_fail,E0106
//! fn longer(a: &str, b: &str) -> &str {
//!     if a.len() >= b.len() { a } else { b }
//! }
//! ```
//!
//! The result can't outlive either of the inputs it may come from:
//!
//! ```compile_fail,E0597
//! use book_examples::ch06::lifetimes::longer;
//! let first = String::from("app.log");
//! let winner;
//! {
//!     let second = String::from("db.log");
//!     winner = longer(&first, &second);
//! }
//! println!("{winner}");
//! ```
//!
//! A function can't return an input that its signature doesn't mention:
//!
//! ```compile_fail,E0621
//! fn message<'a>(line: &'a str, prefix: &str) -> &'a str {
//!     if line.is_empty() { prefix } else { line }
//! }
//! ```
//!
//! With no input to borrow from, the result needs a lifetime of its own:
//!
//! ```compile_fail,E0106
//! fn default_name() -> &str {
//!     "app.log"
//! }
//! ```
//!
//! A lifetime can't make a local variable last longer:
//!
//! ```compile_fail,E0515
//! fn log_path<'a>(folder: &'a str) -> &'a str {
//!     let path = format!("{folder}/app.log");
//!     &path
//! }
//! ```
//!
//! A struct that holds a reference needs a lifetime:
//!
//! ```compile_fail,E0106
//! struct Match {
//!     number: usize,
//!     line: &str,
//! }
//! ```
//!
//! That struct can't outlive the text it refers to:
//!
//! ```compile_fail,E0597
//! use book_examples::ch06::lifetimes::find;
//! let found;
//! {
//!     let text = String::from("ERROR disk full");
//!     found = find(&text, "ERROR");
//! }
//! println!("{}", found.is_some());
//! ```
//!
//! In a method, a result with no lifetime is taken to come from `self`:
//!
//! ```compile_fail
//! struct Searcher {
//!     word: String,
//! }
//!
//! impl Searcher {
//!     fn find(&self, text: &str) -> &str {
//!         text.lines().find(|line| line.contains(&self.word)).unwrap_or("")
//!     }
//! }
//! ```

/// Returns the longer of two texts, or the first if they are equally long.
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

/// Returns the line without `prefix` at the start.
pub fn message<'a>(line: &'a str, prefix: &str) -> &'a str {
    line.strip_prefix(prefix).unwrap_or(line)
}

/// A file name to use when there is no other.
pub fn default_name() -> &'static str {
    "app.log"
}

/// A line that contains a word, and its number in the text.
pub struct Match<'a> {
    pub number: usize,
    pub line: &'a str,
}

/// Finds the first line of `text` that contains `word`.
pub fn find<'a>(text: &'a str, word: &str) -> Option<Match<'a>> {
    for (index, line) in text.lines().enumerate() {
        if line.contains(word) {
            let number = index + 1;
            return Some(Match { number, line });
        }
    }
    None
}

/// Looks for one word in any number of texts.
pub struct Searcher {
    pub word: String,
}

impl Searcher {
    /// Finds the first line of `text` that contains the word, or an empty text.
    pub fn find<'a>(&self, text: &'a str) -> &'a str {
        text.lines()
            .find(|line| line.contains(&self.word))
            .unwrap_or("")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_longer_text_is_returned() {
        assert_eq!(longer("app.log", "db.log"), "app.log");
        assert_eq!(longer("db.log", "web.log"), "web.log");
    }

    #[test]
    fn the_message_outlives_the_prefix() {
        let line = String::from("ERROR disk full");
        let rest;
        {
            let prefix = String::from("ERROR ");
            rest = message(&line, &prefix);
        }
        assert_eq!(rest, "disk full");
    }

    #[test]
    fn a_match_borrows_its_line() {
        let text = String::from("INFO ready\nERROR disk full");
        let found = find(&text, "ERROR").unwrap();
        assert_eq!((found.number, found.line), (2, "ERROR disk full"));
        assert!(std::ptr::eq(found.line, &text[11..]));
        assert!(find(&text, "WARN").is_none());
    }

    #[test]
    fn the_line_outlives_the_searcher() {
        let text = String::from("INFO ready\nERROR disk full");
        let line;
        {
            let searcher = Searcher {
                word: String::from("ERROR"),
            };
            line = searcher.find(&text);
        }
        assert_eq!(line, "ERROR disk full");
    }

    #[test]
    fn text_in_the_program_is_static() {
        assert_eq!(default_name(), "app.log");
    }
}
