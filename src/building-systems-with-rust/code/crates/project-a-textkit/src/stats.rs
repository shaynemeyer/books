//! Counts what is in a text.

/// How much text there is.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Counts {
    /// The number of lines.
    pub lines: usize,
    /// The number of bytes.
    pub bytes: usize,
}
