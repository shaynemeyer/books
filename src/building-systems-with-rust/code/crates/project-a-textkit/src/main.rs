mod tui;

use std::error::Error;
use std::ffi::OsString;
use std::io::{self, ErrorKind, Write};
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {}", report(&error));
            if error.exit_code() == 2 {
                eprintln!("{}", textkit::USAGE);
            }
            ExitCode::from(error.exit_code())
        }
    }
}

/// Reads the arguments and the input, and prints the result.
fn run(args: &[OsString]) -> Result<(), textkit::Error> {
    if let [name, file] = args
        && name == "tui"
    {
        let config = textkit::Config {
            file: Some(PathBuf::from(file)),
        };
        let input = config.read()?;
        return tui::show(&input).map_err(textkit::Error::Terminal);
    }
    let (format, command) = textkit::parse_args(args)?;
    let input = textkit::read_input(&command)?;
    let report = textkit::run(&command, &input);
    let text = format.report(&report);
    match io::stdout().write_all(text.as_bytes()) {
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        other => other.map_err(textkit::Error::Write),
    }
}

/// Returns the error's message, followed by the messages of its causes.
fn report(error: &textkit::Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(error) = cause {
        text += &format!(": {error}");
        cause = error.source();
    }
    text
}
