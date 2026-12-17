//! Chapter 31: Testing, Debugging, and Reliability.
//!
//! Covers advanced unit/integration/doc test architecture, property-based
//! testing with `proptest`, coverage-guided fuzzing patterns, Miri UB
//! detection (Stacked Borrows and Tree Borrows), LLVM sanitizers (ASan, TSan,
//! MSan), and debugger / core-dump diagnostics.

pub mod debugging;
pub mod fuzzing;
pub mod miri_lab;
pub mod properties;
pub mod sanitizers;
pub mod test_patterns;
