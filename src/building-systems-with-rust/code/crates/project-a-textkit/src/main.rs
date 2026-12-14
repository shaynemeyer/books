use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let Some((format, command)) = textkit::parse_args(&args) else {
        eprintln!("{}", textkit::USAGE);
        return ExitCode::from(2);
    };
    let input = textkit::read_input(&command);
    let report = textkit::run(&command, &input);
    print!("{}", format.report(&report));
    ExitCode::SUCCESS
}
