use std::process::ExitCode;

fn main() -> ExitCode {
    flatcode::interfaces::cli::run(std::env::args().skip(1))
}
