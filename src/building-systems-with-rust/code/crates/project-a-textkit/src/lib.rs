//! Log and text analysis: the library behind the `textkit` command.

mod cli;
mod command;
mod config;
mod report;
mod search;
mod stats;

pub use cli::{USAGE, read_input, run, version};
pub use command::Command;
pub use config::Config;
pub use report::Report;
pub use search::{Match, search};
pub use stats::{Counts, count};
