//! The `report` module from sections 3.3 and 3.4, which uses a module that other crates can't reach.

use crate::ch03::stats_in_files::words;

/// Makes a title for a report about a text.
pub fn title(text: &str) -> String {
    format!("Report on {} words", words::count(text))
}
