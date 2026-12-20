//! Generate or update an application from an architect's blueprint.

use std::io::{self, Write};
use std::process::ExitCode;

use crate::application::{
    blueprint::{self, BlueprintStore},
    transactions::{ExportKind, ProjectTools},
};

const USAGE: &str = "USAGE:
    flatcode apply BLUEPRINT.toml --out DIRECTORY [--preview]
    Use flatcode apply --help for a complete, editable TOML example.
    flatcode get 'FEATURE' --out src/NAME.rs
    Sketch the business rules in pseudocode first. Use a short pattern, type or function name for FEATURE.
    Choose a new file for NAME or omit --out to print Rust. Helpers and tests are included.
    Record indexes default to private use. For record lookup or prefix completion add --full.
    --version";

/// Generate a complete project or export a single feature.
pub fn run(
    args: impl IntoIterator<Item = String>,
    projects: &(impl ProjectTools + BlueprintStore),
) -> ExitCode {
    let args: Vec<_> = args.into_iter().collect();
    let Some((action, rest)) = args.split_first() else {
        return usage_error("no command given");
    };
    match (action.as_str(), rest) {
        ("--version" | "-V", []) => {
            super::projects::print_result(Ok(format!("flatcode {}", crate::version())))
        }
        ("-h" | "--help", []) => super::projects::print_result(Ok(USAGE.into())),
        ("apply", [file, flag, directory, options @ ..])
            if flag == "--out"
                && !file.is_empty()
                && !directory.is_empty()
                && (options.is_empty() || options == ["--preview"]) =>
        {
            let result = std::fs::read_to_string(file)
                .map_err(|e| format!("{file}: {e}"))
                .and_then(|text| toml_edit::de::from_str(&text).map_err(|e| format!("{file}: {e}")))
                .and_then(|plan| {
                    blueprint::generate(plan, directory, !options.is_empty(), projects)
                });
            super::projects::print_result(result)
        }
        ("apply", [flag]) if matches!(flag.as_str(), "-h" | "--help") => {
            super::projects::print_result(Ok(concat!(
                "# flatcode apply blueprint.toml --out . [--preview]\n",
                "# Use business names. Fields are text, u64, bool or ids (a list of u64).\n",
                "# Name each step once per project. Steps share the workflow record and key.\n",
                "# Use outputs for ordered result fields. Omit it to return all steps by name.\n",
                "# Set from to the name of a latest step. Highest revision wins, first row breaks ties.\n",
                "# For disputed IDs use consensus with revision and agree = [\"title\", \"crew\"].\n",
                "# Search and schedule can share policy = \"ready_for_dispatch\" on the same record.\n",
                "# --preview shows changed files and exact bindings. Apply saves the guide in src/lib.rs.\n",
                "# Omit unused features. Add a bounded_queue factory only for explicit backpressure.\n",
                include_str!("../../examples/blueprints/dispatch.toml")
            ).to_owned()))
        }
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
