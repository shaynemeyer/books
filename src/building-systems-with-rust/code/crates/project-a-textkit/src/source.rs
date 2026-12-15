//! Where the input comes from.

use std::path::PathBuf;
use std::{fs, io};

/// Something that a text can be read from.
pub trait Source {
    /// Reads the whole text.
    fn read(&self) -> io::Result<String>;
}

/// The text that the user types, or that another program passes on.
pub struct StandardInput;

impl Source for StandardInput {
    fn read(&self) -> io::Result<String> {
        io::read_to_string(io::stdin())
    }
}

impl Source for PathBuf {
    fn read(&self) -> io::Result<String> {
        fs::read_to_string(self)
    }
}
