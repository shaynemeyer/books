//! Log and text analysis: the library behind the `textkit` command.

/// Returns the program's name and version.
///
/// ```
/// assert!(textkit::version().starts_with("textkit "));
/// ```
pub fn version() -> String {
    format!("textkit {}", env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_comes_from_cargo_toml() {
        assert!(version().ends_with(env!("CARGO_PKG_VERSION")));
    }
}
