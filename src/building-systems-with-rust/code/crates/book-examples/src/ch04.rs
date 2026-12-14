//! Chapter 4: Types, Expressions and Control Flow.
//!
//! Arithmetic needs both numbers to have the same type:
//!
//! ```compile_fail,E0277
//! let file_size: u64 = 5_000_000_000;
//! let lines: u32 = 40_000_000;
//! file_size / lines;
//! ```
//!
//! `from` exists only where every value fits, whatever the platform:
//!
//! ```compile_fail,E0277
//! let length: usize = 5;
//! u64::from(length);
//! ```
//!
//! A literal must fit its type:
//!
//! ```compile_fail
//! let n: u8 = 256;
//! ```
//!
//! `parse` can return many types, so something has to say which one:
//!
//! ```compile_fail,E0284
//! let limit = "80".parse().unwrap();
//! println!("{limit}");
//! ```
//!
//! A variable has one type, however many places use it:
//!
//! ```compile_fail,E0308
//! let limit = 80;
//! let short: u32 = limit;
//! let long: u64 = limit;
//! ```
//!
//! A function's signature can't leave a type out:
//!
//! ```compile_fail,E0121
//! fn limit() -> _ {
//!     80
//! }
//! ```
//!
//! Neither can a constant:
//!
//! ```compile_fail
//! const LIMIT = 80;
//! ```
//!
//! An array's length is part of its type:
//!
//! ```compile_fail,E0308
//! let header: [u8; 4] = [1, 2, 3];
//! ```
//!
//! Every element of an array has the same type:
//!
//! ```compile_fail,E0308
//! let mixed = [1, "two"];
//! ```
//!
//! An index known during the build is checked then:
//!
//! ```compile_fail
//! let days = ["Mon", "Tue", "Wed"];
//! println!("{}", days[3]);
//! ```
//!
//! A semicolon after the last expression throws its value away:
//!
//! ```compile_fail,E0308
//! fn average(bytes: usize, lines: usize) -> usize {
//!     bytes / lines;
//! }
//! ```
//!
//! A variable made inside a block can't be used outside it:
//!
//! ```compile_fail,E0425
//! let average = {
//!     let lines = 4;
//!     120 / lines
//! };
//! println!("{average} {lines}");
//! ```
//!
//! A parameter can't be changed unless it is marked `mut`:
//!
//! ```compile_fail,E0384
//! fn add_one(count: usize) -> usize {
//!     count += 1;
//!     count
//! }
//! ```
//!
//! A call must give every argument:
//!
//! ```compile_fail,E0061
//! book_examples::ch04::average(120);
//! ```
//!
//! Two functions in a module can't share a name:
//!
//! ```compile_fail,E0428
//! fn average(_total: u32) {}
//! fn average(_total: u64) {}
//! ```
//!
//! A variable can't be changed unless it is marked `mut`:
//!
//! ```compile_fail,E0384
//! let errors = 0;
//! errors += 1;
//! ```
//!
//! A condition must be a `bool`:
//!
//! ```compile_fail,E0308
//! let errors = 2;
//! if errors {}
//! ```
//!
//! An `if` that gives a value needs an `else`:
//!
//! ```compile_fail,E0317
//! let label: &str = if true { "error" };
//! ```
//!
//! A `match` must cover every value:
//!
//! ```compile_fail,E0004
//! let length: usize = 120;
//! match length {
//!     0 => "empty",
//!     1..=80 => "fits",
//! };
//! ```
//!
//! A function can't use the variables around it, as a closure can:
//!
//! ```compile_fail,E0434
//! let word = "INFO";
//! fn matches(line: &str) -> bool {
//!     line.contains(word)
//! }
//! ```
//!
//! A closure's parameter has one type, chosen by the first call:
//!
//! ```compile_fail,E0308
//! let same = |value| value;
//! same(5);
//! same("five");
//! ```

/// Returns the index of the last line, but overflows if the text is empty.
pub fn last_line_index(text: &str) -> usize {
    text.lines().count() - 1
}

/// Returns the index of the last line, or `None` if the text is empty.
pub fn checked_last_line_index(text: &str) -> Option<usize> {
    text.lines().count().checked_sub(1)
}

/// Says whether a line is longer than a limit, in bytes.
pub fn is_too_long(line: &str, limit: usize) -> bool {
    line.len() > limit
}

/// Adds up three file sizes, but overflows because `total` is an `i32`.
pub fn total_size() -> String {
    let mut total = 0;
    for _ in 0..3 {
        total += 1_000_000_000;
    }
    total.to_string()
}

/// Counts the lines and bytes in a text, in that order.
pub fn count(text: &str) -> (usize, usize) {
    (text.lines().count(), text.len())
}

/// Counts how often each of the 256 possible bytes appears in a text.
pub fn byte_counts(text: &str) -> [usize; 256] {
    let mut counts = [0; 256];
    for byte in text.bytes() {
        counts[usize::from(byte)] += 1;
    }
    counts
}

/// Returns the average number of bytes in a line, or 0 if there are no lines.
pub fn average(bytes: usize, lines: usize) -> usize {
    if lines == 0 {
        return 0;
    }
    bytes / lines
}

/// Adds one to its own copy of a number.
pub fn add_one(mut count: usize) -> usize {
    count += 1;
    count
}

/// Prints a message and ends the program.
pub fn fail(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(2)
}

/// Returns the number of lines, or ends the program if there are none.
pub fn require_lines(lines: usize) -> usize {
    if lines == 0 {
        fail("the file is empty")
    } else {
        lines
    }
}

/// Counts the lines that start with `ERROR`, up to a line that marks the end.
pub fn count_errors(log: &str) -> usize {
    let mut errors = 0;
    for line in log.lines() {
        if line.is_empty() {
            continue;
        }
        if line == "--- end ---" {
            break;
        }
        if line.starts_with("ERROR") {
            errors += 1;
        }
    }
    errors
}

/// Says how a line's length compares with a limit of 80 bytes.
pub fn describe(length: usize) -> &'static str {
    match length {
        0 => "empty",
        1..=80 => "fits",
        _ => "too long",
    }
}

/// Returns the number of digits in a number.
pub fn digits(mut number: u64) -> u32 {
    let mut count = 1;
    while number >= 10 {
        number /= 10;
        count += 1;
    }
    count
}

/// Counts the lines for which `matches` returns true.
pub fn count_matching(log: &str, matches: impl Fn(&str) -> bool) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if matches(line) {
            count += 1;
        }
    }
    count
}

/// Says whether a line reports an error.
pub fn is_error(line: &str) -> bool {
    line.starts_with("ERROR")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::any::type_name_of_val;

    #[test]
    fn primitive_types_have_fixed_sizes() {
        assert_eq!(size_of::<u8>(), 1);
        assert_eq!(size_of::<u32>(), 4);
        assert_eq!(size_of::<u128>(), 16);
        assert_eq!(size_of::<f64>(), 8);
        assert_eq!(size_of::<bool>(), 1);
        assert_eq!(size_of::<char>(), 4);
        assert_eq!(size_of::<usize>(), size_of::<&u8>());
    }

    #[test]
    fn from_never_loses_anything() {
        assert_eq!(5_000_000_000 / u64::from(40_000_000_u32), 125);
    }

    #[test]
    fn try_from_reports_a_value_that_does_not_fit() {
        assert_eq!(u8::try_from(200), Ok(200));
        assert!(u8::try_from(300).is_err());
    }

    #[test]
    fn as_changes_a_value_that_does_not_fit() {
        assert_eq!(5_000_000_000_u64 as u32, 705_032_704);
        assert_eq!(300_i32 as u8, 44);
        assert_eq!(-1_i32 as u8, 255);
        assert_eq!(3.9_f64 as u8, 3);
        assert_eq!(1000.0_f64 as u8, 255);
    }

    #[test]
    fn last_line_index_works_if_there_is_a_line() {
        assert_eq!(last_line_index("one\ntwo"), 1);
        assert_eq!(checked_last_line_index("one\ntwo"), Some(1));
        assert_eq!(checked_last_line_index(""), None);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "attempt to subtract with overflow")]
    fn empty_text_panics_in_a_dev_build() {
        last_line_index("");
    }

    #[test]
    #[cfg(not(debug_assertions))]
    fn empty_text_wraps_in_a_release_build() {
        assert_eq!(last_line_index(""), usize::MAX);
    }

    #[test]
    fn each_method_handles_overflow_its_own_way() {
        assert_eq!(250_u8.checked_add(10), None);
        assert_eq!(250_u8.saturating_add(10), 255);
        assert_eq!(250_u8.wrapping_add(10), 4);
    }

    #[test]
    #[should_panic(expected = "attempt to add with overflow")]
    fn strict_add_panics_in_every_build() {
        let _ = 250_u8.strict_add(10);
    }

    #[test]
    fn a_later_use_decides_the_type() {
        let limit = "80".parse().unwrap();
        assert!(!is_too_long("a short line", limit));
        assert_eq!(type_name_of_val(&limit), "usize");
    }

    #[test]
    fn literals_have_default_types() {
        assert_eq!(type_name_of_val(&80), "i32");
        assert_eq!(type_name_of_val(&0.5), "f64");
    }

    #[test]
    fn there_are_several_ways_to_give_a_type() {
        let annotated: u64 = 80;
        let lines: Vec<_> = "one\ntwo".lines().collect();
        assert_eq!(annotated, 80_u64);
        assert_eq!("80".parse::<u64>().unwrap(), annotated);
        assert_eq!(lines, ["one", "two"]);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "attempt to add with overflow")]
    fn i32_total_panics_in_a_dev_build() {
        total_size();
    }

    #[test]
    #[cfg(not(debug_assertions))]
    fn i32_total_wraps_in_a_release_build() {
        assert_eq!(total_size(), "-1294967296");
    }

    #[test]
    fn a_tuple_can_be_read_by_position_or_taken_apart() {
        let counts = count("one\ntwo");
        let (lines, bytes) = counts;
        assert_eq!((counts.0, counts.1), (lines, bytes));
        assert_eq!((lines, bytes), (2, 7));
    }

    #[test]
    fn every_byte_is_a_valid_index_into_256_counts() {
        let counts = byte_counts("hello, world");
        assert_eq!(counts[usize::from(b'l')], 3);
        assert_eq!(counts[usize::from(u8::MAX)], 0);
    }

    #[test]
    fn get_returns_none_outside_the_array() {
        let days = ["Mon", "Tue", "Wed"];
        assert_eq!(days.get(2), Some(&"Wed"));
        assert_eq!(days.get(3), None);
    }

    #[test]
    #[should_panic(expected = "index out of bounds: the len is 3 but the index is 3")]
    fn indexing_outside_the_array_panics_in_every_build() {
        let days = ["Mon", "Tue", "Wed"];
        let day: usize = "3".parse().unwrap();
        let _ = days[day];
    }

    #[test]
    fn array_elements_are_side_by_side() {
        assert_eq!(size_of::<[u32; 4]>(), 16);
        assert_eq!(size_of::<()>(), 0);
    }

    #[test]
    fn average_returns_early_if_there_are_no_lines() {
        assert_eq!(average(120, 4), 30);
        assert_eq!(average(0, 0), 0);
    }

    #[test]
    fn a_function_that_never_returns_fits_any_return_type() {
        assert_eq!(require_lines(4), 4);
        assert_eq!(120_usize.checked_div(0), None);
    }

    #[test]
    fn swapped_arguments_still_compile() {
        assert_eq!(average(4, 120), 0);
    }

    #[test]
    fn a_block_has_the_value_of_its_last_expression() {
        let text = "one\nthree";
        let average = {
            let lines = text.lines().count();
            text.len() / lines
        };
        assert_eq!(average, 4);
    }

    #[test]
    fn a_function_changes_its_own_copy() {
        let lines = 4;
        assert_eq!(add_one(lines), 5);
        assert_eq!(lines, 4);
    }

    #[test]
    fn continue_skips_a_line_and_break_stops() {
        let log = "ERROR disk full\n\nINFO started\n--- end ---\nERROR timeout";
        assert_eq!(count_errors(log), 1);
    }

    #[test]
    fn match_takes_the_first_arm_that_fits() {
        assert_eq!(describe(0), "empty");
        assert_eq!(describe(80), "fits");
        assert_eq!(describe(120), "too long");
    }

    #[test]
    fn patterns_can_be_combined() {
        let status = 404_u16;
        let meaning = match status {
            200..=299 => "ok",
            404 | 410 => "missing",
            400.. => "failed",
            _ => "other",
        };
        assert_eq!(meaning, "missing");
    }

    #[test]
    #[allow(unreachable_patterns, unused_variables, clippy::match_single_binding)]
    fn a_variable_name_in_a_pattern_matches_anything() {
        let limit = 80;
        let result = match 12 {
            limit => "at the limit",
            _ => "some other length",
        };
        assert_eq!(result, "at the limit");
    }

    #[test]
    fn a_constant_in_a_pattern_is_compared() {
        const LIMIT: usize = 80;
        let result = match 12 {
            LIMIT => "at the limit",
            _ => "some other length",
        };
        assert_eq!(result, "some other length");
    }

    #[test]
    fn while_runs_as_long_as_its_condition_is_true() {
        assert_eq!(digits(0), 1);
        assert_eq!(digits(1234), 4);
    }

    #[test]
    fn loop_can_give_a_value() {
        let mut size = 1;
        let capacity = loop {
            if size >= 1000 {
                break size;
            }
            size *= 2;
        };
        assert_eq!(capacity, 1024);
    }

    #[test]
    fn a_range_leaves_out_its_end_unless_told_otherwise() {
        assert_eq!((0..3).collect::<Vec<_>>(), [0, 1, 2]);
        assert_eq!((0..=3).collect::<Vec<_>>(), [0, 1, 2, 3]);
    }

    #[test]
    fn a_label_chooses_which_loop_to_leave() {
        let mut seen = 0;
        'files: for file in ["a\nstop\nb", "c"] {
            for line in file.lines() {
                if line == "stop" {
                    break 'files;
                }
                seen += 1;
            }
        }
        assert_eq!(seen, 1);
    }

    const LOG: &str = "ERROR disk full\nINFO started\nERROR timeout";

    #[test]
    fn filter_keeps_items_the_closure_accepts() {
        let errors = LOG.lines().filter(|line| line.starts_with("ERROR"));
        assert_eq!(errors.count(), 2);
    }

    #[test]
    fn a_closure_can_use_variables_around_it() {
        let word = "INFO";
        let found = LOG.lines().filter(|line| line.contains(word)).count();
        assert_eq!(found, 1);
    }

    #[test]
    fn closures_can_be_written_at_several_lengths() {
        let full = |n: u32| -> u32 { n * 2 };
        let short = |n| n * 2;
        assert_eq!(full(4), 8);
        assert_eq!(short(4), 8);
    }

    #[test]
    fn map_changes_each_item() {
        let longest = LOG.lines().map(|line| line.len()).max();
        assert_eq!(longest, Some(15));
        assert_eq!(LOG.lines().map(str::len).max(), longest);
    }

    #[test]
    fn a_function_can_take_a_closure_or_a_function() {
        let limit = 13;
        assert_eq!(count_matching(LOG, |line| line.len() > limit), 1);
        assert_eq!(count_matching(LOG, is_error), 2);
    }

    #[test]
    fn map_does_nothing_until_its_results_are_used() {
        let mut calls = 0;
        let mut lines = LOG.lines().map(|_| calls += 1);
        lines.next();
        drop(lines);
        assert_eq!(calls, 1);
    }

    #[test]
    fn integer_division_drops_the_fraction() {
        assert_eq!(7 / 2, 3);
        assert_eq!(7.0 / 2.0, 3.5);
    }

    #[test]
    fn floats_are_approximate() {
        assert_eq!((0.1_f64 + 0.2).to_string(), "0.30000000000000004");
    }

    #[test]
    fn a_char_is_not_a_byte() {
        assert_eq!("é".len(), 2);
        assert_eq!("é".chars().count(), 1);
        assert_eq!(b'A', 65);
    }
}
