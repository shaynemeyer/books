//! Log and text analysis: the library behind the `textkit` command.

mod cli;
mod command;
mod config;
mod error;
mod format;
mod freq;
mod report;
mod search;
mod source;
mod stats;
mod view;

pub use cli::{USAGE, parse_args, read_input, run, version};
pub use command::Command;
pub use config::Config;
pub use error::Error;
pub use format::{Csv, Format, Json, Text, format_named};
pub use freq::{WordCount, freq};
pub use report::Report;
pub use search::{Match, search};
pub use source::{Source, StandardInput};
pub use stats::{Counts, count};
pub use view::{Key, View};
