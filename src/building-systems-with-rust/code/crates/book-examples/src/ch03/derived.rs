//! Types from section 3.5, with code written by derive macros.

/// Gets four abilities from one line.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Counts {
    /// The number of lines.
    pub lines: usize,
    /// The number of words.
    pub words: usize,
}

/// Has its comparison written out, as `#[derive(PartialEq)]` would do it.
pub struct ByHand {
    /// The number of lines.
    pub lines: usize,
    /// The number of words.
    pub words: usize,
}

impl PartialEq for ByHand {
    fn eq(&self, other: &Self) -> bool {
        self.lines == other.lines && self.words == other.words
    }
}

/// Sorts incorrectly, because its fields are in the wrong order.
#[derive(Debug, PartialEq, PartialOrd)]
pub struct Version {
    /// The less important number, compared first.
    pub minor: u32,
    /// The more important number, compared second.
    pub major: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    const COUNTS: Counts = Counts { lines: 2, words: 5 };

    #[test]
    fn derived_code_does_the_routine_work() {
        assert_eq!(format!("{COUNTS:?}"), "Counts { lines: 2, words: 5 }");
        assert_eq!(COUNTS.clone(), COUNTS);
        assert_eq!(Counts::default(), Counts { lines: 0, words: 0 });
    }

    #[test]
    fn handwritten_comparison_works_the_same_way() {
        let a = ByHand { lines: 2, words: 5 };
        assert!(a == ByHand { lines: 2, words: 5 });
        assert!(a != ByHand { lines: 2, words: 6 });
    }

    #[test]
    fn derived_order_follows_the_order_of_the_fields() {
        let old = Version { major: 1, minor: 9 };
        let new = Version { major: 2, minor: 0 };
        assert!(old > new);
    }
}
