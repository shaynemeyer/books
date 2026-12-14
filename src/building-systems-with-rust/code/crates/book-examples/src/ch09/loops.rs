//! Section 9.7: `IntoIterator`, `iter` and `iter_mut`.
//!
//! A loop over the list itself uses it up:
//!
//! ```compile_fail,E0382
//! let names = vec![String::from("a.log")];
//! for name in names {}
//! println!("{}", names.len());
//! ```
//!
//! While a loop borrows a list, the list can't grow:
//!
//! ```compile_fail,E0502
//! let mut sizes = vec![12, 48];
//! for size in &sizes {
//!     if *size > 20 { sizes.push(1); }
//! }
//! ```
//!
//! The loop variable is a reference, so a number behind it needs a `*`:
//!
//! ```compile_fail,E0368
//! let mut sizes = vec![12, 48];
//! for size in &mut sizes { size += 1; }
//! ```
//!
//! A type of your own can't be looped over without `IntoIterator`:
//!
//! ```compile_fail,E0277
//! struct Batch { uploads: Vec<u32> }
//! let batch = Batch { uploads: vec![1] };
//! for upload in &batch {}
//! ```
//!
//! References can't be collected into a list of values:
//!
//! ```compile_fail,E0277
//! let names = vec![String::from("a.log")];
//! let copy: Vec<String> = names.iter().collect();
//! ```

#[derive(Debug, PartialEq)]
pub struct Upload {
    pub name: String,
    pub tries: u32,
}

impl Upload {
    pub fn new(name: &str) -> Upload {
        Upload {
            name: String::from(name),
            tries: 0,
        }
    }
}

/// A group of uploads that a `for` loop can go through.
pub struct Batch {
    pub uploads: Vec<Upload>,
}

impl<'a> IntoIterator for &'a Batch {
    type Item = &'a Upload;
    type IntoIter = std::slice::Iter<'a, Upload>;

    fn into_iter(self) -> Self::IntoIter {
        self.uploads.iter()
    }
}

/// Adds up sizes from any source.
pub fn total(sizes: impl IntoIterator<Item = u64>) -> u64 {
    let mut total = 0;
    for size in sizes {
        total += size;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn uploads() -> Vec<Upload> {
        vec![Upload::new("a.log"), Upload::new("b.log")]
    }

    #[test]
    fn three_loops_over_one_list() {
        let mut uploads = uploads();
        for upload in &mut uploads {
            upload.tries += 1;
        }
        let mut tries = 0;
        for upload in &uploads {
            tries += upload.tries;
        }
        assert_eq!(tries, 2);
        let mut names: Vec<String> = Vec::new();
        for upload in uploads {
            names.push(upload.name);
        }
        assert_eq!(names, ["a.log", "b.log"]);
    }

    #[test]
    #[expect(clippy::while_let_on_iterator, reason = "shows what `for` does")]
    fn a_for_loop_written_out() {
        let mut names = Vec::new();
        let mut items = uploads().into_iter();
        while let Some(upload) = items.next() {
            names.push(upload.name);
        }
        assert_eq!(names, ["a.log", "b.log"]);
    }

    #[test]
    fn copied_and_cloned_turn_references_into_values() {
        let sizes = [120, 4200, 80];
        let largest: Option<u64> = sizes.iter().copied().max();
        assert_eq!(largest, Some(4200));
        let uploads = uploads();
        let names: Vec<String> = uploads.iter().map(|upload| upload.name.clone()).collect();
        assert_eq!(names, ["a.log", "b.log"]);
        assert_eq!(uploads.len(), 2);
    }

    #[test]
    fn a_map_lets_you_change_values_only() {
        let mut counts = HashMap::from([("INFO", 2), ("ERROR", 1)]);
        for (level, count) in &mut counts {
            if *level == "ERROR" {
                *count = 0;
            }
        }
        for count in counts.values_mut() {
            *count += 1;
        }
        assert_eq!(counts["INFO"], 3);
        assert_eq!(counts["ERROR"], 1);
    }

    #[test]
    fn a_batch_works_in_a_loop() {
        let batch = Batch { uploads: uploads() };
        let mut names = Vec::new();
        for upload in &batch {
            names.push(upload.name.as_str());
        }
        assert_eq!(names, ["a.log", "b.log"]);
    }

    #[test]
    fn total_takes_any_source() {
        let sizes = vec![120, 80];
        assert_eq!(total(sizes.iter().copied()), 200);
        assert_eq!(total(sizes), 200);
        assert_eq!(total([1, 2, 3]), 6);
        assert_eq!(total(1..=4), 10);
    }
}
