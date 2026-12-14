//! Counts what is in a text.

/// How much text there is.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Counts {
    /// The number of lines.
    pub lines: usize,
    /// The number of bytes.
    pub bytes: usize,
}

/// Counts the lines and bytes in a text.
///
/// ```
/// let counts = textkit::count("one\ntwo\n");
/// assert_eq!((counts.lines, counts.bytes), (2, 8));
/// ```
pub fn count(text: &str) -> Counts {
    Counts {
        lines: text.lines().count(),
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
        assert_eq!(count("é").bytes, 2);
    }
}
