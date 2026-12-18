//! Entry point for the Flatcode command line.

use std::process::ExitCode;

fn main() -> ExitCode {
    flatcode::interfaces::cli::run(std::env::args().skip(1), &flatcode::adapters::LocalPages)
}
