//! Section 5.2: the rules from 5.1, with methods.
//!
//! A method that takes `self` by value uses the value up:
//!
//! ```compile_fail,E0382
//! use book_examples::ch05::methods::Rules;
//! let rules = Rules::up_to(80);
//! rules.without_comments();
//! rules.keeps("INFO ready");
//! ```
//!
//! A method that takes `&mut self` needs a variable marked `mut`:
//!
//! ```compile_fail,E0596
//! use book_examples::ch05::methods::Rules;
//! let rules = Rules::up_to(80);
//! rules.make_room_for("INFO ready");
//! ```
//!
//! An associated function without `self` can't be called with a dot:
//!
//! ```compile_fail,E0599
//! use book_examples::ch05::methods::Rules;
//! let rules = Rules::up_to(80);
//! rules.up_to(90);
//! ```
//!
//! `self` exists only if it is a parameter:
//!
//! ```compile_fail,E0424
//! struct Rules {
//!     max_length: usize,
//! }
//! impl Rules {
//!     fn longest() -> usize {
//!         self.max_length
//!     }
//! }
//! ```
//!
//! A trait can be implemented only once, whether by hand or with a derive:
//!
//! ```compile_fail,E0119
//! #[derive(Default)]
//! struct Rules {
//!     max_length: usize,
//! }
//! impl Default for Rules {
//!     fn default() -> Self {
//!         Self { max_length: 80 }
//!     }
//! }
//! ```
//!
//! You can't add methods of your own directly to a built-in type:
//!
//! ```compile_fail,E0390
//! impl str {
//!     fn shout(&self) {}
//! }
//! ```

/// Which lines of a log to keep.
pub struct Rules {
    pub min_length: usize,
    pub max_length: usize,
    pub skip_comments: bool,
}

impl Rules {
    /// Makes rules that limit only the longest line.
    pub fn up_to(max_length: usize) -> Self {
        Self {
            min_length: 0,
            max_length,
            skip_comments: false,
        }
    }

    /// Says whether a line passes the rules.
    pub fn keeps(&self, line: &str) -> bool {
        if self.skip_comments && line.starts_with('#') {
            return false;
        }
        line.len() >= self.min_length && line.len() <= self.max_length
    }

    /// Raises the limit, if needed, so that a line of this length fits.
    pub fn make_room_for(&mut self, line: &str) {
        self.max_length = self.max_length.max(line.len());
    }

    /// Turns these rules into ones that also skip comments.
    pub fn without_comments(self) -> Self {
        Self {
            skip_comments: true,
            ..self
        }
    }
}

impl Default for Rules {
    fn default() -> Self {
        Self::up_to(80)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "# started by cron\nINFO ready\nERROR disk full";

    fn count(rules: &Rules) -> usize {
        LOG.lines().filter(|line| rules.keeps(line)).count()
    }

    #[test]
    fn a_method_can_be_called_either_way() {
        let rules = Rules::up_to(80);
        assert!(rules.keeps("INFO ready"));
        assert!(Rules::keeps(&rules, "INFO ready"));
    }

    #[test]
    fn make_room_for_changes_the_rules_in_place() {
        let mut rules = Rules::up_to(10);
        assert_eq!(count(&rules), 1);
        rules.make_room_for("ERROR disk full");
        assert_eq!(rules.max_length, 15);
        assert_eq!(count(&rules), 2);
    }

    #[test]
    fn without_comments_returns_new_rules() {
        let rules = Rules::up_to(80).without_comments();
        assert_eq!(count(&rules), 2);
    }

    #[test]
    fn handwritten_default_has_a_useful_limit() {
        let rules = Rules {
            skip_comments: true,
            ..Rules::default()
        };
        assert_eq!(rules.max_length, 80);
        assert!(rules.keeps("INFO ready"));
    }
}
