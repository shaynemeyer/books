//! Reports as plain text, for people.

use std::fmt::Write;

use super::Format;
use crate::freq::WordCount;
use crate::search::Match;
use crate::stats::Counts;

/// Plain text.
pub struct Text;

impl Format for Text {
    fn stats(&self, counts: &Counts) -> String {
        let Counts {
            lines,
            words,
            characters,
            bytes,
        } = counts;
        format!("{lines} lines, {words} words, {characters} characters, {bytes} bytes\n")
    }

    fn search(&self, matches: &[Match]) -> String {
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

    fn freq(&self, words: &[WordCount]) -> String {
        let mut text = String::new();
        for WordCount { word, count } in words {
            writeln!(text, "{count} {word}").expect("a String accepts any text");
        }
        text
    }

    fn version(&self, version: &str) -> String {
        format!("{version}\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_are_shown_with_their_names() {
        let counts = Counts {
            lines: 1,
            words: 2,
            characters: 11,
            bytes: 12,
        };
        assert_eq!(
            Text.stats(&counts),
            "1 lines, 2 words, 11 characters, 12 bytes\n"
        );
    }

    #[test]
    fn matches_are_shown_with_their_positions() {
        let found = Match {
            line_number: 2,
            column: 7,
            line: "ERROR disk full",
        };
        assert_eq!(Text.search(&[found]), "2:7: ERROR disk full\n");
        assert_eq!(Text.search(&[]), "");
    }

    #[test]
    fn words_are_shown_with_their_counts() {
        let found = WordCount {
            word: "disk",
            count: 3,
        };
        assert_eq!(Text.freq(&[found]), "3 disk\n");
        assert_eq!(Text.freq(&[]), "");
    }
}
