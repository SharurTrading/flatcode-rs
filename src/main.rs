//! Compile an architecture blueprint or export a standalone component.

use std::process::ExitCode;

fn main() -> ExitCode {
    flatcode::interfaces::cli::run(
        std::env::args().skip(1),
        &flatcode::adapters::projects::LocalProjects,
    )
}
