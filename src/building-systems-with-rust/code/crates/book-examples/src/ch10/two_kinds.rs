//! Section 10.1: recoverable and unrecoverable errors.

use std::fs;
use std::io::{self, ErrorKind};

/// Reads the setting, which is 3 if there's no file.
pub fn retries(path: &str) -> io::Result<String> {
    match fs::read_to_string(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::from("3")),
        other => other,
    }
}

/// Returns the seconds to wait before an attempt, counted from 0.
pub fn wait_before(attempt: usize) -> u32 {
    let waits = [1, 5, 30];
    waits[attempt]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    #[test]
    fn a_missing_file_means_the_default() {
        assert_eq!(retries("no such folder/retries.txt").unwrap(), "3");
    }

    #[test]
    fn a_file_is_read() {
        let path = std::env::temp_dir().join("book-examples-retries.txt");
        fs::write(&path, "5\n").unwrap();
        assert_eq!(retries(path.to_str().unwrap()).unwrap(), "5\n");
    }

    #[test]
    fn a_folder_is_an_error() {
        assert!(retries(env!("CARGO_MANIFEST_DIR")).is_err());
    }

    #[test]
    fn counting_from_zero_gives_every_wait() {
        assert!((0..3).map(wait_before).eq([1, 5, 30]));
    }

    #[test]
    #[should_panic(expected = "the len is 3 but the index is 3")]
    fn counting_from_one_panics() {
        for attempt in 1..=3 {
            wait_before(attempt);
        }
    }

    #[test]
    fn each_operation_has_a_version_that_does_not_panic() {
        assert_eq!([1, 5, 30].get(3), None);
        assert_eq!(10_u32.checked_div(0), None);
        assert_eq!(u32::MAX.checked_add(1), None);
        assert_eq!("café".get(0..4), None);
        assert!("5 times".parse::<u32>().is_err());
    }

    /// Adds one to a counter when it's dropped.
    struct CountsDrops<'a>(&'a Cell<u32>);

    impl Drop for CountsDrops<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    #[test]
    fn a_panic_drops_the_values_on_its_way() {
        let drops = Cell::new(0);
        let result = catch_unwind(AssertUnwindSafe(|| {
            let _value = CountsDrops(&drops);
            wait_before(3)
        }));
        assert!(result.is_err());
        assert_eq!(drops.get(), 1);
    }
}
