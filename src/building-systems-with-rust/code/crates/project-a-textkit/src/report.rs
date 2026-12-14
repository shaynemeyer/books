//! The results of commands, ready to be shown.

use crate::freq::WordCount;
use crate::search::Match;
use crate::stats::Counts;

/// What a command found out.
#[derive(Debug, Clone, PartialEq)]
pub enum Report<'a> {
    /// The result of `Command::Stats`.
    Stats(Counts),
    /// The result of `Command::Search`, with lines borrowed from the input.
    Search(Vec<Match<'a>>),
    /// The result of `Command::Freq`, with words borrowed from the input.
    Freq(Vec<WordCount<'a>>),
    /// The result of `Command::Version`.
    Version(&'static str),
}
