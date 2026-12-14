//! Counts how often each word appears.

use std::collections::HashMap;

/// A word, and how often it appears.
#[derive(Debug, Clone, PartialEq)]
pub struct WordCount<'a> {
    /// The word, borrowed from the input.
    pub word: &'a str,
    /// How often it appears.
    pub count: usize,
}

/// Finds the `top` most common words of `input`, with the most common first.
/// Words with the same count are in alphabetical order.
///
/// ```
/// let words = textkit::freq("disk full\ndisk ready", 1);
/// assert_eq!((words[0].word, words[0].count), ("disk", 2));
/// ```
pub fn freq(input: &str, top: usize) -> Vec<WordCount<'_>> {
    let mut counts = HashMap::new();
    for word in input.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    let mut ranked: Vec<WordCount> = counts
        .into_iter()
        .map(|(word, count)| WordCount { word, count })
        .collect();
    ranked.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.word.cmp(b.word)));
    ranked.truncate(top);
    ranked
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(input: &str, top: usize) -> Vec<(&str, usize)> {
        freq(input, top)
            .into_iter()
            .map(|found| (found.word, found.count))
            .collect()
    }

    #[test]
    fn common_words_come_first() {
        assert_eq!(pairs("b a b\nc b a", 2), [("b", 3), ("a", 2)]);
    }

    #[test]
    fn equal_counts_are_in_alphabetical_order() {
        assert_eq!(pairs("d b a c", 3), [("a", 1), ("b", 1), ("c", 1)]);
    }

    #[test]
    fn there_may_be_fewer_words_than_asked_for() {
        assert_eq!(pairs("one", 10), [("one", 1)]);
        assert!(pairs("", 10).is_empty());
        assert!(pairs("one", 0).is_empty());
    }

    #[test]
    fn words_are_the_same_as_in_stats() {
        let input = "Disk full, disk full\n\tdisk";
        let total: usize = freq(input, usize::MAX)
            .iter()
            .map(|found| found.count)
            .sum();
        assert_eq!(total, crate::count(input).words);
    }
}
