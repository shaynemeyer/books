use std::ffi::OsString;
use std::process::ExitCode;

use textkit::Command;

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let Some(command) = Command::from_args(&args) else {
        eprintln!("{}", textkit::USAGE);
        return ExitCode::from(2);
    };
    println!("{}", textkit::run(&command).to_text());
    ExitCode::SUCCESS
}
