//! The coding agent requests one feature and receives checked source.

use std::io::{self, Write};
use std::process::ExitCode;

use crate::application::transactions::{ExportKind, ProjectTools};

const USAGE: &str = "USAGE:
    flatcode get 'FEATURE' --out src/NAME.rs
    Sketch the business rules in pseudocode first. Use a short pattern, type or function name for FEATURE.
    Choose a new file for NAME or omit --out to print Rust. Helpers and tests are included.
    Record indexes default to private use. For record lookup or prefix completion add --full.
    --version";

/// Export one feature. Only the maintainer interface can select other operations.
pub fn run(args: impl IntoIterator<Item = String>, projects: &impl ProjectTools) -> ExitCode {
    let args: Vec<_> = args.into_iter().collect();
    let Some((action, rest)) = args.split_first() else {
        return usage_error("no command given");
    };
    match (action.as_str(), rest) {
        ("--version" | "-V", []) => {
            super::projects::print_result(Ok(format!("flatcode {}", crate::version())))
        }
        ("-h" | "--help", []) => super::projects::print_result(Ok(USAGE.into())),
        ("get", [flag]) if matches!(flag.as_str(), "-h" | "--help") => {
            super::projects::print_result(Ok(USAGE.into()))
        }
        ("get", args)
            if args.iter().all(|arg| {
                !arg.starts_with('-')
                    || matches!(arg.as_str(), "-" | "--out" | "--private" | "--full")
            }) =>
        {
            super::projects::export(args, projects, ExportKind::AutomaticSource)
        }
        _ => usage_error("unrecognised argument"),
    }
}

fn usage_error(reason: &str) -> ExitCode {
    let _ = writeln!(io::stderr().lock(), "flatcode: {reason}\n\n{USAGE}");
    ExitCode::from(2)
}
