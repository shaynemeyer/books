//! Reports as JSON, for other programs.

use std::fmt::Write;

use super::Format;
use crate::freq::WordCount;
use crate::search::Match;
use crate::stats::Counts;

/// JSON, on a single line.
pub struct Json;

impl Format for Json {
    fn stats(&self, counts: &Counts) -> String {
        let Counts {
            lines,
            words,
            characters,
            bytes,
        } = counts;
        format!(
            "{{\"lines\":{lines},\"words\":{words},\"characters\":{characters},\"bytes\":{bytes}}}\n"
        )
    }

    fn search(&self, matches: &[Match]) -> String {
        let mut items = Vec::new();
        for found in matches {
            let Match {
                line_number,
                column,
                line,
            } = found;
            let line = quoted(line);
            items.push(format!(
                "{{\"line_number\":{line_number},\"column\":{column},\"line\":{line}}}"
            ));
        }
        format!("[{}]\n", items.join(","))
    }

    fn freq(&self, words: &[WordCount]) -> String {
        let items: Vec<String> = words
            .iter()
            .map(|WordCount { word, count }| {
                format!("{{\"word\":{},\"count\":{count}}}", quoted(word))
            })
            .collect();
        format!("[{}]\n", items.join(","))
    }

    fn version(&self, version: &str) -> String {
        format!("{{\"version\":{}}}\n", quoted(version))
    }
}

/// Puts a text in quotes, and escapes what JSON doesn't allow between them.
fn quoted(text: &str) -> String {
    let mut quoted = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\u{0}'..='\u{1f}' => {
                write!(quoted, "\\u{:04x}", u32::from(character))
                    .expect("a String accepts any text");
            }
            _ => quoted.push(character),
        }
    }
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_are_an_object() {
        assert_eq!(
            Json.stats(&Counts::default()),
            "{\"lines\":0,\"words\":0,\"characters\":0,\"bytes\":0}\n"
        );
    }

    #[test]
    fn matches_are_a_list() {
        let found = Match {
            line_number: 2,
            column: 7,
            line: "ERROR disk full",
        };
        let item = "{\"line_number\":2,\"column\":7,\"line\":\"ERROR disk full\"}";
        assert_eq!(Json.search(&[]), "[]\n");
        assert_eq!(
            Json.search(&[found.clone(), found]),
            format!("[{item},{item}]\n")
        );
    }

    #[test]
    fn special_characters_are_escaped() {
        assert_eq!(quoted(r#"C:\logs "new""#), r#""C:\\logs \"new\"""#);
        assert_eq!(quoted("a\tb"), r#""a\u0009b""#);
        assert_eq!(quoted("café"), "\"café\"");
    }

    #[test]
    fn words_are_shown_with_their_counts() {
        let found = WordCount {
            word: "disk",
            count: 3,
        };
        assert_eq!(Json.freq(&[found]), "[{\"word\":\"disk\",\"count\":3}]\n");
        assert_eq!(Json.freq(&[]), "[]\n");
    }
}
