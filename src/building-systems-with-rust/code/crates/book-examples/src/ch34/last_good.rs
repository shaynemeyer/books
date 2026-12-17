//! Section 34.3: a bad configuration file should not stop the service.

use thiserror::Error;

/// Memory for the features is reserved up front, so there has to be a limit.
pub const MAX_FEATURES: usize = 200;

#[derive(Debug, Error, PartialEq)]
pub enum ConfigError {
    #[error("{found} features, but the limit is {MAX_FEATURES}")]
    TooMany { found: usize },
    #[error("the file has no features")]
    Empty,
}

#[derive(Debug, PartialEq)]
pub struct Features(Vec<String>);

impl Features {
    /// Reads one feature name per line.
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        let names: Vec<String> = text.lines().map(str::to_owned).collect();
        match names.len() {
            0 => Err(ConfigError::Empty),
            found if found > MAX_FEATURES => Err(ConfigError::TooMany { found }),
            _ => Ok(Self(names)),
        }
    }

    pub fn count(&self) -> usize {
        self.0.len()
    }
}

/// The features in use, which are always valid.
pub struct Active(Features);

impl Active {
    pub fn new(features: Features) -> Self {
        Self(features)
    }

    pub fn features(&self) -> &Features {
        &self.0
    }

    /// Takes the new file or panics.
    pub fn reload_or_panic(&mut self, text: &str) {
        self.0 = Features::parse(text).unwrap();
    }

    /// Takes the new file only if it's valid. On an error, the old one stays.
    pub fn reload(&mut self, text: &str) -> Result<(), ConfigError> {
        self.0 = Features::parse(text)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(features: usize) -> String {
        (0..features).map(|n| format!("feature_{n}\n")).collect()
    }

    fn active() -> Active {
        Active::new(Features::parse(&file(60)).unwrap())
    }

    #[test]
    fn a_good_file_replaces_the_old_one() {
        let mut active = active();
        active.reload(&file(61)).unwrap();
        assert_eq!(active.features().count(), 61);
    }

    #[test]
    fn a_bad_file_leaves_the_old_one_in_place() {
        let mut active = active();
        let error = active.reload(&file(201)).unwrap_err();
        assert_eq!(error.to_string(), "201 features, but the limit is 200");
        assert_eq!(active.reload(""), Err(ConfigError::Empty));
        assert_eq!(active.features().count(), 60);
    }

    #[test]
    #[should_panic(expected = "called `Result::unwrap()` on an `Err` value")]
    fn unwrap_turns_the_same_file_into_a_crash() {
        active().reload_or_panic(&file(201));
    }
}
