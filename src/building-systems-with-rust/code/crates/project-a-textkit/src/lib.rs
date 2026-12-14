//! Log and text analysis: the library behind the `textkit` command.

mod cli;
mod config;
mod stats;

pub use cli::{USAGE, run, version};
pub use config::Config;
pub use stats::{Counts, count};
