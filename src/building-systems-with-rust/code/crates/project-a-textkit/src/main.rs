use std::process::ExitCode;

fn main() -> ExitCode {
    match textkit::run(std::env::args_os().skip(1).collect()) {
        Some(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        None => {
            eprintln!("{}", textkit::USAGE);
            ExitCode::from(2)
        }
    }
}
