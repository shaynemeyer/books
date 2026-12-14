//! Section 7.4: what it costs to build a text.
//!
//! The timings in the text come from `cargo run --release --example joining`.

use std::fmt::Write;

/// Builds the text again for every line, copying all that came before.
pub fn rebuild(lines: &[&str]) -> String {
    let mut text = String::new();
    for line in lines {
        text = format!("{text}{line}\n");
    }
    text
}

/// Adds each line to the end of the same text.
pub fn append(lines: &[&str]) -> String {
    let mut text = String::new();
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    text
}

/// Adds each line with `+`, which takes over the text and hands it back.
pub fn append_with_plus(lines: &[&str]) -> String {
    let mut text = String::new();
    for line in lines {
        text = text + line + "\n";
    }
    text
}

/// Makes room for the whole text before adding the lines.
pub fn append_with_capacity(lines: &[&str]) -> String {
    let size = lines.iter().map(|line| line.len() + 1).sum();
    let mut text = String::with_capacity(size);
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    text
}

/// Numbers the lines, with a new `String` for each one.
pub fn number_with_format(lines: &[&str]) -> String {
    let mut text = String::new();
    for (index, line) in lines.iter().enumerate() {
        text.push_str(&format!("{index}: {line}\n"));
    }
    text
}

/// Numbers the lines, writing straight into the text.
pub fn number_with_write(lines: &[&str]) -> String {
    let mut text = String::new();
    for (index, line) in lines.iter().enumerate() {
        writeln!(text, "{index}: {line}").expect("a String accepts any text");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINES: [&str; 3] = ["INFO ready", "", "ERROR café closed"];

    #[test]
    fn every_way_of_joining_gives_the_same_text() {
        let expected = "INFO ready\n\nERROR café closed\n";
        for join in [rebuild, append, append_with_plus, append_with_capacity] {
            assert_eq!(join(&LINES), expected);
        }
    }

    #[test]
    fn both_ways_of_numbering_give_the_same_text() {
        assert_eq!(number_with_format(&LINES), number_with_write(&LINES));
        assert!(number_with_write(&LINES).starts_with("0: INFO ready\n1: \n"));
    }

    #[test]
    fn a_growing_text_moves_only_a_few_times() {
        let mut text = String::new();
        let mut moves = 0;
        for _ in 0..1000 {
            let before = text.capacity();
            text.push('x');
            if text.capacity() != before {
                moves += 1;
            }
        }
        assert!(moves <= 10, "{moves}");
    }

    #[test]
    fn enough_capacity_means_no_moves() {
        let mut text = String::with_capacity(1000);
        let before = text.as_ptr();
        for _ in 0..1000 {
            text.push('x');
        }
        assert_eq!(text.as_ptr(), before);
    }

    #[test]
    fn clearing_keeps_the_capacity() {
        let mut text = String::from("ERROR disk full");
        let before = text.capacity();
        text.clear();
        assert_eq!((text.len(), text.capacity()), (0, before));
    }

    #[test]
    fn trimming_does_not_copy() {
        let line = "  ERROR disk full  ";
        assert_eq!(line.substr_range(line.trim()).unwrap().start, 2);
    }
}
