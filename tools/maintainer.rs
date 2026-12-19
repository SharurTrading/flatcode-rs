//! Entry point for the Flatcode maintainer tools.

use std::process::ExitCode;

fn main() -> ExitCode {
    flatcode::interfaces::maintainer::run(
        std::env::args().skip(1),
        &flatcode::adapters::LocalPages,
        &flatcode::adapters::projects::LocalProjects,
        &flatcode::adapters::receipts::LocalReceipts,
        &flatcode::adapters::receipts::ReleaseTrust,
    )
}
