//! Where the input comes from.

use std::path::PathBuf;
use std::{fs, io};

/// Something that a text can be read from.
pub trait Source {
    /// Reads the whole text.
    fn read(&self) -> String;
}

/// The text that the user types, or that another program passes on.
pub struct StandardInput;

impl Source for StandardInput {
    fn read(&self) -> String {
        io::read_to_string(io::stdin()).expect("could not read standard input")
    }
}

impl Source for PathBuf {
    fn read(&self) -> String {
        fs::read_to_string(self).expect("could not read the file")
    }
}
