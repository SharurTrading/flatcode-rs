//! The coding agent requests one feature and receives checked source.

use std::io::{self, Write};
use std::process::ExitCode;

use crate::application::transactions::ProjectTools;

const USAGE: &str = "USAGE:
    flatcode get 'operation and required results' --out src/new_module.rs
    Name the data structure and outputs together, or request a pattern, type or function.
    Choose a new file or omit --out to print Rust. Helpers and tests are included.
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
            if args
                .iter()
                .all(|arg| !arg.starts_with('-') || matches!(arg.as_str(), "-" | "--out")) =>
        {
            super::projects::export(args, projects)
        }
        _ => usage_error("unrecognised argument"),
    }
}

fn usage_error(reason: &str) -> ExitCode {
    let _ = writeln!(io::stderr().lock(), "flatcode: {reason}\n\n{USAGE}");
    ExitCode::from(2)
}
