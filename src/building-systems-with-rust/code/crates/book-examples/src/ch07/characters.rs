//! Section 7.2: characters, bytes and the boundaries between them.
//!
//! A text can't be indexed with a number:
//!
//! ```compile_fail,E0277
//! let word = "naïve";
//! let third = word[2];
//! ```

/// Returns the start of `text`, at most `max` bytes long.
///
/// Panics if the cut falls inside a character.
pub fn shorten_carelessly(text: &str, max: usize) -> &str {
    if text.len() <= max {
        text
    } else {
        &text[..max]
    }
}

/// Returns the start of `text`, at most `max` bytes long.
pub fn shorten(text: &str, max: usize) -> &str {
    &text[..text.floor_char_boundary(max)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_and_characters_are_counted_separately() {
        let word = "naïve";
        assert_eq!((word.len(), word.chars().count()), (6, 5));
        assert_eq!(word.as_bytes(), [110, 97, 195, 175, 118, 101]);
    }

    #[test]
    fn positions_count_bytes() {
        let found: Vec<(usize, char)> = "naïve".char_indices().collect();
        assert_eq!(found, [(0, 'n'), (1, 'a'), (2, 'ï'), (4, 'v'), (5, 'e')]);
        assert_eq!("naïve".chars().nth(2), Some('ï'));
        assert_eq!("naïve".find('v'), Some(4));
    }

    #[test]
    fn characters_take_one_to_four_bytes() {
        let sizes = ['a', 'é', '€', '\u{1F600}'].map(char::len_utf8);
        assert_eq!(sizes, [1, 2, 3, 4]);
    }

    #[test]
    fn ranges_need_character_boundaries() {
        let word = "naïve";
        assert_eq!((&word[0..2], &word[4..]), ("na", "ve"));
        assert_eq!(word.get(0..4), Some("naï"));
        assert_eq!(word.get(0..3), None);
        assert!(!word.is_char_boundary(3));
    }

    #[test]
    fn careless_shortening_works_for_plain_english() {
        assert_eq!(shorten_carelessly("native", 3), "nat");
    }

    #[test]
    #[should_panic(expected = "not a char boundary")]
    fn careless_shortening_can_panic() {
        shorten_carelessly("naïve", 3);
    }

    #[test]
    fn shortening_stops_before_a_split_character() {
        assert_eq!(shorten("native", 3), "nat");
        assert_eq!(shorten("naïve", 3), "na");
        assert_eq!(shorten("naïve", 4), "naï");
        assert_eq!(shorten("naïve", 100), "naïve");
    }

    #[test]
    fn splitting_on_text_is_safe() {
        assert_eq!("café: closed".split_once(": "), Some(("café", "closed")));
    }

    #[test]
    fn one_visible_character_can_be_several_chars() {
        let (one, two) = ("\u{E9}", "e\u{301}");
        assert_eq!((one.len(), one.chars().count()), (2, 1));
        assert_eq!((two.len(), two.chars().count()), (3, 2));
        assert_ne!(one, two);
        let technologist = "\u{1F469}\u{200D}\u{1F4BB}";
        assert_eq!(technologist.len(), 11);
        assert_eq!(technologist.chars().count(), 3);
    }

    #[test]
    fn changing_case_can_change_the_length() {
        assert_eq!("straße".to_uppercase(), "STRASSE");
        let (small, large) = ("ŉ", "ŉ".to_uppercase());
        assert_eq!((small.len(), large.len()), (2, 3));
    }
}
