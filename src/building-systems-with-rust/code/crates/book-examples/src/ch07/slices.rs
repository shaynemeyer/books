//! Section 7.3: views of part of a list or a text.
//!
//! A slice has no fixed size, so it needs a reference:
//!
//! ```compile_fail,E0277
//! let sizes = vec![120, 80, 4200, 96];
//! let middle = sizes[1..3];
//! ```
//!
//! A `&Vec` parameter doesn't accept an array:
//!
//! ```compile_fail,E0308
//! fn total(sizes: &Vec<u64>) -> u64 {
//!     sizes.len() as u64
//! }
//! let sizes: [u64; 2] = [120, 80];
//! total(&sizes);
//! ```
//!
//! A text can't change while part of it is borrowed:
//!
//! ```compile_fail,E0502
//! use book_examples::ch07::slices::level;
//! let mut line = String::from("ERROR disk full");
//! let found = level(&line);
//! line.clear();
//! println!("{found}");
//! ```
//!
//! Two ranges can't be borrowed for changing at once:
//!
//! ```compile_fail,E0499
//! let mut sizes = [120, 80, 4200, 96];
//! let left = &mut sizes[..2];
//! let right = &mut sizes[2..];
//! left[0] = right[0];
//! ```

/// Adds up a list of sizes.
pub fn total(sizes: &[u64]) -> u64 {
    let mut total = 0;
    for size in sizes {
        total += size;
    }
    total
}

/// Returns the first word of a line.
pub fn level(line: &str) -> &str {
    line.split(' ').next().unwrap_or("")
}

/// Describes how a list of sizes changes from start to end.
pub fn trend(sizes: &[u64]) -> &'static str {
    match sizes {
        [] => "no sizes",
        [_] => "only one size",
        [first, .., last] if last > first => "growing",
        _ => "not growing",
    }
}

/// Returns the biggest difference between two sizes in a row.
pub fn biggest_step(sizes: &[u64]) -> u64 {
    let mut biggest = 0;
    for pair in sizes.windows(2) {
        biggest = biggest.max(pair[0].abs_diff(pair[1]));
    }
    biggest
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: [u64; 4] = [120, 80, 4200, 96];

    #[test]
    fn a_slice_parameter_accepts_any_list() {
        let list = SIZES.to_vec();
        assert_eq!(total(&SIZES), 4496);
        assert_eq!(total(&list), 4496);
        assert_eq!(total(&list[1..3]), 4280);
        assert_eq!(total(&[]), 0);
    }

    #[test]
    fn a_slice_is_an_address_and_a_length() {
        let list = SIZES.to_vec();
        let middle = &list[1..3];
        assert_eq!(size_of::<&[u64]>(), 2 * size_of::<usize>());
        assert!(std::ptr::eq(&middle[0], &list[1]));
        assert_eq!(middle.len(), 2);
    }

    #[test]
    fn ranges_choose_the_part() {
        assert_eq!(SIZES[1..3], [80, 4200]);
        assert_eq!(SIZES[1..=2], [80, 4200]);
        assert_eq!(SIZES[..2], [120, 80]);
        assert_eq!(SIZES[2..], [4200, 96]);
        assert_eq!(SIZES[..], SIZES);
        assert!(SIZES[4..].is_empty());
    }

    #[test]
    fn get_returns_none_for_a_range_that_does_not_fit() {
        let list = SIZES.to_vec();
        assert_eq!(list.get(1..3), Some(&SIZES[1..3]));
        assert_eq!(list.get(3..9), None);
    }

    #[test]
    #[should_panic(expected = "range end index 9 out of range for slice of length 4")]
    fn a_range_that_does_not_fit_panics() {
        let list = SIZES.to_vec();
        total(&list[3..9]);
    }

    #[test]
    fn a_text_knows_where_its_parts_are() {
        let line = "ERROR disk full";
        assert_eq!(level(line), "ERROR");
        let (_, message) = line.split_once(' ').unwrap();
        let range = line.substr_range(message).unwrap();
        assert_eq!((range.start, range.end), (6, 15));
        assert!(line.substr_range("disk").is_none());
    }

    #[test]
    fn changes_through_a_slice_reach_the_owner() {
        let mut list = SIZES.to_vec();
        list[1..].sort();
        assert_eq!(list, [120, 80, 96, 4200]);
        let (left, right) = list.split_at_mut(2);
        left[0] = right[0];
        assert_eq!(list, [96, 80, 96, 4200]);
    }

    #[test]
    fn patterns_fit_the_shape_of_a_list() {
        assert_eq!(trend(&[]), "no sizes");
        assert_eq!(trend(&[120]), "only one size");
        assert_eq!(trend(&SIZES[..3]), "growing");
        assert_eq!(trend(&SIZES), "not growing");
    }

    #[test]
    fn windows_overlap_and_chunks_do_not() {
        assert_eq!(biggest_step(&SIZES), 4120);
        let windows: Vec<&[u64]> = SIZES.windows(2).collect();
        assert_eq!(windows, [&SIZES[0..2], &SIZES[1..3], &SIZES[2..4]]);
        let chunks: Vec<&[u64]> = SIZES.chunks(3).collect();
        assert_eq!(chunks, [&SIZES[0..3], &SIZES[3..4]]);
    }
}
