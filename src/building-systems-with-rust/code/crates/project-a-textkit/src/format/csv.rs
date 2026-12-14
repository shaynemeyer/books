//! Reports as CSV, for spreadsheets.

use std::fmt::Write;

use super::Format;
use crate::freq::WordCount;
use crate::search::Match;
use crate::stats::Counts;

/// Comma-separated values, with the names in the first line.
pub struct Csv;

impl Format for Csv {
    fn stats(&self, counts: &Counts) -> String {
        let Counts {
            lines,
            words,
            characters,
            bytes,
        } = counts;
        format!("lines,words,characters,bytes\n{lines},{words},{characters},{bytes}\n")
    }

    fn search(&self, matches: &[Match]) -> String {
        let mut text = String::from("line_number,column,line\n");
        for found in matches {
            let Match {
                line_number,
                column,
                line,
            } = found;
            let line = field(line);
            writeln!(text, "{line_number},{column},{line}").expect("a String accepts any text");
        }
        text
    }

    fn freq(&self, words: &[WordCount]) -> String {
        let mut text = String::from("word,count\n");
        for WordCount { word, count } in words {
            let word = field(word);
            writeln!(text, "{word},{count}").expect("a String accepts any text");
        }
        text
    }

    fn version(&self, version: &str) -> String {
        format!("version\n{}\n", field(version))
    }
}

/// Puts a text in quotes if it contains something that CSV gives a meaning to.
fn field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        String::from(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_have_a_line_of_names() {
        assert_eq!(
            Csv.stats(&Counts::default()),
            "lines,words,characters,bytes\n0,0,0,0\n"
        );
    }

    #[test]
    fn matches_have_one_line_each() {
        let found = Match {
            line_number: 2,
            column: 1,
            line: "disk, full",
        };
        assert_eq!(Csv.search(&[]), "line_number,column,line\n");
        assert_eq!(
            Csv.search(&[found]),
            "line_number,column,line\n2,1,\"disk, full\"\n"
        );
    }

    #[test]
    fn only_special_fields_are_quoted() {
        assert_eq!(field("disk full"), "disk full");
        assert_eq!(field(r#"disk "a""#), r#""disk ""a""""#);
    }

    #[test]
    fn words_are_shown_with_their_counts() {
        let found = WordCount {
            word: "disk",
            count: 3,
        };
        assert_eq!(Csv.freq(&[found]), "word,count\ndisk,3\n");
        assert_eq!(Csv.freq(&[]), "word,count\n");
    }
}
