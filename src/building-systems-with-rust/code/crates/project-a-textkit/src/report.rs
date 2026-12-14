//! The results of commands, ready to be shown.

use crate::stats::Counts;

/// What a command found out.
#[derive(Debug, Clone, PartialEq)]
pub enum Report {
    /// The result of `Command::Stats`.
    Stats(Counts),
    /// The result of `Command::Version`.
    Version(&'static str),
}

impl Report {
    /// Writes the report as a line of text.
    pub fn to_text(&self) -> String {
        match self {
            Self::Stats(Counts { lines, bytes }) => format!("{lines} lines, {bytes} bytes"),
            Self::Version(version) => String::from(*version),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_are_shown_with_their_names() {
        let report = Report::Stats(Counts { lines: 2, bytes: 8 });
        assert_eq!(report.to_text(), "2 lines, 8 bytes");
    }
}
