//! What the interactive screen shows, kept apart from the terminal.

use crate::search::{Match, search};

/// A key that the screen reacts to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Key {
    /// A character to add to the filter.
    Char(char),
    /// Removes the last character of the filter.
    Backspace,
    /// Scrolls up one line.
    Up,
    /// Scrolls down one line.
    Down,
    /// Scrolls up one screen.
    PageUp,
    /// Scrolls down one screen.
    PageDown,
    /// Leaves the screen.
    Quit,
}

/// The lines that contain the filter, and how far they're scrolled.
pub struct View<'a> {
    input: &'a str,
    filter: String,
    matches: Vec<Match<'a>>,
    top: usize,
}

impl<'a> View<'a> {
    /// Shows every line of `input`, from the top.
    ///
    /// ```
    /// let view = textkit::View::new("one\ntwo");
    /// assert_eq!(view.status(), "2 of 2 lines");
    /// ```
    pub fn new(input: &'a str) -> View<'a> {
        View {
            input,
            filter: String::new(),
            matches: search(input, ""),
            top: 0,
        }
    }

    /// Reacts to a key, for a list that has room for `height` lines.
    /// Returns `false` when the user wants to leave.
    pub fn press(&mut self, key: Key, height: usize) -> bool {
        match key {
            Key::Char(c) => {
                self.filter.push(c);
                self.refilter();
            }
            Key::Backspace => {
                self.filter.pop();
                self.refilter();
            }
            Key::Up => self.top = self.top.saturating_sub(1),
            Key::Down => self.top += 1,
            Key::PageUp => self.top = self.top.saturating_sub(height),
            Key::PageDown => self.top += height,
            Key::Quit => return false,
        }
        self.top = self.top.min(self.matches.len().saturating_sub(height));
        true
    }

    /// The text that lines must contain.
    pub fn filter(&self) -> &str {
        &self.filter
    }

    /// The matching lines that fit in `height` lines, from the scroll position.
    pub fn visible(&self, height: usize) -> &[Match<'a>] {
        let end = (self.top + height).min(self.matches.len());
        &self.matches[self.top..end]
    }

    /// How many lines match, out of how many.
    pub fn status(&self) -> String {
        format!(
            "{} of {} lines",
            self.matches.len(),
            self.input.lines().count()
        )
    }

    fn refilter(&mut self) {
        self.matches = search(self.input, &self.filter);
        self.top = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "INFO ready\nERROR disk full\nINFO disk ok\nERROR timeout";

    fn numbers(view: &View, height: usize) -> Vec<usize> {
        view.visible(height).iter().map(|m| m.line_number).collect()
    }

    #[test]
    fn typing_filters_the_lines() {
        let mut view = View::new(LOG);
        assert_eq!(view.status(), "4 of 4 lines");
        for c in "ERROR".chars() {
            assert!(view.press(Key::Char(c), 10));
        }
        assert_eq!(view.filter(), "ERROR");
        assert_eq!(numbers(&view, 10), [2, 4]);
        assert_eq!(view.status(), "2 of 4 lines");
    }

    #[test]
    fn backspace_widens_the_filter_again() {
        let mut view = View::new(LOG);
        view.press(Key::Char('x'), 10);
        assert_eq!(view.status(), "0 of 4 lines");
        assert!(view.visible(10).is_empty());
        view.press(Key::Backspace, 10);
        view.press(Key::Backspace, 10);
        assert_eq!(view.filter(), "");
        assert_eq!(view.status(), "4 of 4 lines");
    }

    #[test]
    fn scrolling_stops_at_both_ends() {
        let mut view = View::new(LOG);
        view.press(Key::Up, 2);
        assert_eq!(numbers(&view, 2), [1, 2]);
        view.press(Key::Down, 2);
        assert_eq!(numbers(&view, 2), [2, 3]);
        view.press(Key::PageDown, 2);
        assert_eq!(numbers(&view, 2), [3, 4]);
        view.press(Key::Down, 2);
        assert_eq!(numbers(&view, 2), [3, 4]);
        view.press(Key::PageUp, 2);
        assert_eq!(numbers(&view, 2), [1, 2]);
    }

    #[test]
    fn a_new_filter_starts_from_the_top() {
        let mut view = View::new(LOG);
        view.press(Key::PageDown, 2);
        view.press(Key::Char('I'), 2);
        assert_eq!(numbers(&view, 2), [1, 3]);
    }

    #[test]
    fn quit_ends_the_screen() {
        assert!(!View::new(LOG).press(Key::Quit, 10));
    }
}
