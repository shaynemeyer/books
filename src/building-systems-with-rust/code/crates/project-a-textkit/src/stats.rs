//! Counts what is in a text.

/// How much text there is.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Counts {
    /// The number of lines.
    pub lines: usize,
    /// The number of words, separated by whitespace.
    pub words: usize,
    /// The number of characters.
    pub characters: usize,
    /// The number of bytes.
    pub bytes: usize,
}

/// Counts the lines, words, characters and bytes in a text.
///
/// ```
/// let counts = textkit::count("one\ntwo\n");
/// assert_eq!((counts.lines, counts.words), (2, 2));
/// assert_eq!((counts.characters, counts.bytes), (8, 8));
/// ```
pub fn count(text: &str) -> Counts {
    Counts {
        lines: text.lines().count(),
        words: text.split_whitespace().count(),
        characters: text.chars().count(),
        bytes: text.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_text_has_no_lines() {
        assert_eq!(count(""), Counts::default());
    }

    #[test]
    fn last_line_counts_without_a_line_ending() {
        assert_eq!(count("one\ntwo").lines, 2);
    }

    #[test]
    fn bytes_are_not_characters() {
        let counts = count("café");
        assert_eq!((counts.characters, counts.bytes), (4, 5));
    }

    #[test]
    fn extra_spaces_do_not_make_words() {
        assert_eq!(count("  disk \t full\n\n").words, 2);
    }
}
