//! Export a requested feature into the caller's project.

use std::process::ExitCode;

fn main() -> ExitCode {
    flatcode::interfaces::cli::run(
        std::env::args().skip(1),
        &flatcode::adapters::projects::LocalProjects,
    )
}
