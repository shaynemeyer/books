//! Section 10.6: when to panic.
//!
//! A `const` block turns an empty array into a compile error:
//!
//! ```compile_fail,E0080
//! use book_examples::ch10::panics::Backoff;
//! let backoff = Backoff::from_array([]);
//! ```

/// The seconds to wait before each attempt to download something.
#[derive(Debug)]
pub struct Backoff {
    waits: Vec<u32>,
}

impl Backoff {
    /// Makes a schedule from waits that never get shorter.
    ///
    /// # Panics
    ///
    /// Panics if `waits` is empty.
    pub fn new(waits: Vec<u32>) -> Self {
        assert!(!waits.is_empty(), "a backoff needs at least one wait");
        debug_assert!(
            waits.is_sorted(),
            "waits should never get shorter: {waits:?}"
        );
        Backoff { waits }
    }

    /// Makes a schedule from an array, which can't be empty.
    pub fn from_array<const N: usize>(waits: [u32; N]) -> Self {
        const { assert!(N > 0, "a backoff needs at least one wait") };
        Backoff::new(waits.to_vec())
    }

    /// Makes a schedule from a setting such as `"1 5 30"`.
    pub fn parse(text: &str) -> Result<Self, String> {
        let waits = text
            .split_whitespace()
            .map(|word| word.parse().map_err(|_| format!("{word:?} isn't a number")))
            .collect::<Result<Vec<u32>, String>>()?;
        if waits.is_empty() {
            return Err(String::from("the setting has no waits"));
        }
        if !waits.is_sorted() {
            return Err(format!("the waits should never get shorter: {text}"));
        }
        Ok(Backoff::new(waits))
    }

    /// Returns the wait before an attempt, counted from 0. After the last
    /// wait in the list, the last one is used again.
    pub fn wait_before(&self, attempt: usize) -> u32 {
        match self.waits.get(attempt) {
            Some(&wait) => wait,
            None => *self
                .waits
                .last()
                .expect("new should have refused an empty list"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_wait_repeats() {
        let backoff = Backoff::from_array([1, 5, 30]);
        let waits: Vec<u32> = (0..5).map(|n| backoff.wait_before(n)).collect();
        assert_eq!(waits, [1, 5, 30, 30, 30]);
    }

    #[test]
    #[should_panic(expected = "a backoff needs at least one wait")]
    fn an_empty_list_is_a_bug() {
        Backoff::new(vec![]);
    }

    #[test]
    #[cfg_attr(debug_assertions, should_panic(expected = "never get shorter"))]
    fn a_shrinking_list_is_caught_in_development_builds() {
        let backoff = Backoff::new(vec![30, 5, 1]);
        assert_eq!(backoff.wait_before(9), 1);
    }

    #[test]
    fn settings_are_checked_with_a_result() {
        assert_eq!(Backoff::parse("1 5 30").unwrap().wait_before(7), 30);
        assert_eq!(Backoff::parse("").unwrap_err(), "the setting has no waits");
        assert_eq!(
            Backoff::parse("30 5").unwrap_err(),
            "the waits should never get shorter: 30 5"
        );
        assert_eq!(
            Backoff::parse("1 five").unwrap_err(),
            "\"five\" isn't a number"
        );
    }

    #[test]
    fn debug_assert_skips_its_expression_in_release_builds() {
        let mut waits = vec![1, 5];
        let checked = cfg!(debug_assertions);
        debug_assert!(waits.pop().is_some());
        assert_eq!(waits.len(), if checked { 1 } else { 2 });
    }
}
