//! The `stats` module from sections 3.2 and 3.3, with a child module in its own file.

pub(crate) mod words;

/// Describes a text in a few words.
pub fn summary(text: &str) -> String {
    format!("{} lines, {} words", count_lines(text), words::count(text))
}

fn count_lines(text: &str) -> usize {
    text.lines().count()
}
