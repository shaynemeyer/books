//! Runs the built `textkit` command the way a user would.

use std::fs::{self, File};
use std::path::PathBuf;
use std::process::Command;

fn textkit() -> Command {
    Command::new(env!("CARGO_BIN_EXE_textkit"))
}

fn sample(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, "one\ntwo\n").unwrap();
    path
}

#[test]
fn prints_its_version() {
    let output = textkit().arg("--version").output().unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.trim_end(), textkit::version());
}

#[test]
fn counts_a_file() {
    let path = sample("counts_a_file.txt");
    let output = textkit().arg("stats").arg(path).output().unwrap();

    assert!(output.status.success());
    assert_eq!(output.stdout, b"2 lines, 2 words, 8 characters, 8 bytes\n");
}

#[test]
fn counts_standard_input_without_a_file() {
    let input = File::open(sample("counts_standard_input.txt")).unwrap();
    let output = textkit().arg("stats").stdin(input).output().unwrap();

    assert!(output.status.success());
    assert_eq!(output.stdout, b"2 lines, 2 words, 8 characters, 8 bytes\n");
}

#[test]
fn finds_matching_lines() {
    let path = sample("finds_matching_lines.txt");
    let output = textkit().args(["search", "w"]).arg(path).output().unwrap();

    assert!(output.status.success());
    assert_eq!(output.stdout, b"2:2: two\n");
}

#[test]
fn prints_nothing_when_no_line_matches() {
    let path = sample("prints_nothing.txt");
    let output = textkit().args(["search", "x"]).arg(path).output().unwrap();

    assert!(output.status.success());
    assert!(output.stdout.is_empty());
}

#[test]
fn writes_json_and_csv() {
    let path = sample("writes_json_and_csv.txt");
    let run = |format| {
        let mut command = textkit();
        command.args(["--format", format, "search", "w"]).arg(&path);
        command.output().unwrap().stdout
    };

    assert_eq!(
        run("json"),
        b"[{\"line_number\":2,\"column\":2,\"line\":\"two\"}]\n"
    );
    assert_eq!(run("csv"), b"line_number,column,line\n2,2,two\n");
}

#[test]
fn ranks_the_most_common_words() {
    let path = sample("ranks_words.txt");
    fs::write(&path, "two one\ntwo three\n").unwrap();
    let mut command = textkit();
    let output = command.arg("freq").arg(path).args(["--top", "2"]).output();

    assert_eq!(output.unwrap().stdout, b"2 two\n1 one\n");
}

#[test]
fn explains_itself_without_arguments() {
    let output = textkit().output().unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr).unwrap().contains("usage:"));
}

#[test]
fn explains_a_missing_file() {
    let output = textkit()
        .args(["stats", "no-such-file.log"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.starts_with("error: can't read no-such-file.log: "));
    assert!(!stderr.contains("usage:"));
}

#[test]
fn explains_a_wrong_number() {
    let output = textkit().args(["freq", "--top", "many"]).output().unwrap();

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.starts_with(
        "error: --top should be followed by a whole number, not \"many\": invalid digit found in string\n"
    ));
    assert!(stderr.contains("usage:"));
}

#[test]
fn tui_needs_a_file() {
    let output = textkit().arg("tui").output().unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("tui FILE")
    );
}

#[test]
fn tui_reads_the_file_before_it_uses_the_terminal() {
    let output = textkit()
        .args(["tui", "no-such-file.log"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.starts_with("error: can't read no-such-file.log: "));
}
