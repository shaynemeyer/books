//! The results of commands, ready to be shown.

use std::fmt::Write;

use crate::search::Match;
use crate::stats::Counts;

/// What a command found out.
#[derive(Debug, Clone, PartialEq)]
pub enum Report<'a> {
    /// The result of `Command::Stats`.
    Stats(Counts),
    /// The result of `Command::Search`, with lines borrowed from the input.
    Search(Vec<Match<'a>>),
    /// The result of `Command::Version`.
    Version(&'static str),
}

impl Report<'_> {
    /// Writes the report as lines of text, each with a line ending.
    pub fn to_text(&self) -> String {
        match self {
            Self::Stats(counts) => stats_text(counts),
            Self::Search(matches) => search_text(matches),
            Self::Version(version) => format!("{version}\n"),
        }
    }
}

fn stats_text(counts: &Counts) -> String {
    let Counts {
        lines,
        words,
        characters,
        bytes,
    } = counts;
    format!("{lines} lines, {words} words, {characters} characters, {bytes} bytes\n")
}

fn search_text(matches: &[Match]) -> String {
    let mut text = String::new();
    for found in matches {
        let Match {
            line_number,
            column,
            line,
        } = found;
        writeln!(text, "{line_number}:{column}: {line}").expect("a String accepts any text");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_are_shown_with_their_names() {
        let report = Report::Stats(Counts {
            lines: 1,
            words: 2,
            characters: 11,
            bytes: 12,
        });
        assert_eq!(
            report.to_text(),
            "1 lines, 2 words, 11 characters, 12 bytes\n"
        );
    }

    #[test]
    fn matches_are_shown_with_their_positions() {
        let report = Report::Search(vec![Match {
            line_number: 2,
            column: 7,
            line: "ERROR disk full",
        }]);
        assert_eq!(report.to_text(), "2:7: ERROR disk full\n");
        assert_eq!(Report::Search(Vec::new()).to_text(), "");
    }
}
