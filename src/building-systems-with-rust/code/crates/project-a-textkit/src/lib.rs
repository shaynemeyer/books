//! Log and text analysis: the library behind the `textkit` command.

mod cli;
mod command;
mod config;
mod report;
mod stats;

pub use cli::{USAGE, run, version};
pub use command::Command;
pub use config::Config;
pub use report::Report;
pub use stats::{Counts, count};
