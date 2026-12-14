//! The ways to write a report.

mod csv;
mod json;
mod text;

pub use csv::Csv;
pub use json::Json;
pub use text::Text;

use crate::freq::WordCount;
use crate::report::Report;
use crate::search::Match;
use crate::stats::Counts;

/// A way to write reports. Each result ends with a line ending, unless it's empty.
pub trait Format {
    /// Writes the result of `Command::Stats`.
    fn stats(&self, counts: &Counts) -> String;

    /// Writes the result of `Command::Search`.
    fn search(&self, matches: &[Match]) -> String;

    /// Writes the result of `Command::Freq`.
    fn freq(&self, words: &[WordCount]) -> String;

    /// Writes the result of `Command::Version`.
    fn version(&self, version: &str) -> String;

    /// Writes any report.
    fn report(&self, report: &Report) -> String {
        match report {
            Report::Stats(counts) => self.stats(counts),
            Report::Search(matches) => self.search(matches),
            Report::Freq(words) => self.freq(words),
            Report::Version(version) => self.version(version),
        }
    }
}

/// Finds the format that a user asked for by name.
pub fn format_named(name: &str) -> Option<&'static dyn Format> {
    match name {
        "text" => Some(&Text),
        "json" => Some(&Json),
        "csv" => Some(&Csv),
        _ => None,
    }
}
