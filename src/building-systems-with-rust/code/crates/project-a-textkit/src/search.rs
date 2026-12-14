//! Finds the lines that contain a text.

/// A line that contains the text, and where it was found.
#[derive(Debug, Clone, PartialEq)]
pub struct Match<'a> {
    /// The number of the line, counting from 1.
    pub line_number: usize,
    /// The character where the text starts, counting from 1.
    pub column: usize,
    /// The whole line, borrowed from the input.
    pub line: &'a str,
}

/// Finds every line of `input` that contains `text`.
///
/// ```
/// let matches = textkit::search("INFO ready\nERROR disk full", "disk");
/// assert_eq!((matches[0].line_number, matches[0].column), (2, 7));
/// ```
pub fn search<'a>(input: &'a str, text: &str) -> Vec<Match<'a>> {
    let mut matches = Vec::new();
    for (index, line) in input.lines().enumerate() {
        if let Some(position) = line.find(text) {
            matches.push(Match {
                line_number: index + 1,
                column: line[..position].chars().count() + 1,
                line,
            });
        }
    }
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_matching_line_is_found_once() {
        let matches = search("disk full\nready\nno disk, no disk", "disk");
        let found: Vec<(usize, usize)> = matches
            .iter()
            .map(|found| (found.line_number, found.column))
            .collect();
        assert_eq!(found, [(1, 1), (3, 4)]);
    }

    #[test]
    fn columns_count_characters() {
        assert_eq!(search("café: closed", "closed")[0].column, 7);
    }

    #[test]
    fn lines_are_borrowed_from_the_input() {
        let input = String::from("INFO ready\nERROR disk full");
        let matches;
        {
            let text = String::from("ERROR");
            matches = search(&input, &text);
        }
        let range = input.substr_range(matches[0].line).unwrap();
        assert_eq!(range.start, 11);
    }

    #[test]
    fn no_match_gives_an_empty_list() {
        assert!(search("INFO ready", "ERROR").is_empty());
    }
}
