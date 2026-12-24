//! Generate or update an application from an architect's blueprint.

use std::io::{self, Write};
use std::process::ExitCode;

use crate::application::{
    blueprint::{self, BlueprintStore, Delivery},
    navigation::{ProjectEditor, ProjectReader},
    transactions::{ExportKind, ProjectTools},
};

const USAGE: &str = "USAGE:
    flatcode apply BLUEPRINT.toml --out DIRECTORY [--preview | --reuse]
    flatcode apply --capabilities    JSON vocabulary
    flatcode merge BLUEPRINT.toml CHANGE.toml    Print the combined blueprint. remove = ['scenarios.NAME'] drops entries
    flatcode task [NAME] [--plan FILE]    Business files and checks
    flatcode show [NAME] [--plan FILE]    Generated types and calls
    flatcode verify TRUSTED.toml --out DIRECTORY    Run independent checks on trusted code
    Use flatcode apply --help for a complete, editable TOML example.
    flatcode edit NAME              Print version and application function
    flatcode edit NAME --tests FILE  Include referenced constants and test outline
    flatcode edit NAME VERSION      Replace its body from stdin, including braces
    flatcode edit-tests FILE [NAME]   Show version, helpers and test names or one test
    flatcode edit-tests FILE [NAME] --apply VERSION   Append tests or replace NAME's body from stdin
    flatcode get 'FEATURE' --out src/NAME.rs
    Sketch the business rules in pseudocode first. Use a short pattern, type or function name for FEATURE.
    Choose a new file for NAME or omit --out to print Rust. Helpers and tests are included.
    Record indexes default to private use. For record lookup or prefix completion add --full.
    --version";

/// Generate a complete project or export a single feature.
pub fn run(
    args: impl IntoIterator<Item = String>,
    projects: &(impl ProjectTools + BlueprintStore + ProjectReader + ProjectEditor),
) -> ExitCode {
    let args: Vec<_> = args.into_iter().collect();
    let Some((action, rest)) = args.split_first() else {
        return usage_error("no command given");
    };
    match (action.as_str(), rest) {
        ("--version" | "-V", []) => {
            super::projects::print_result(Ok(format!("flatcode {}", crate::version())))
        }
        ("-h" | "--help", []) => help(),
        (_, [flag]) if matches!(flag.as_str(), "-h" | "--help") => command_help(action),
        ("map" | "issues" | "changes" | "show" | "task", []) => inspect(projects, action, rest),
        ("edit-tests", [file]) => {
            super::projects::print_result(projects.edit_tests(file, None, None))
        }
        ("edit-tests", [file, name]) => {
            super::projects::print_result(projects.edit_tests(file, Some(name), None))
        }
        ("edit-tests", [file, names @ .., flag, version])
            if flag == "--apply" && names.len() <= 1 =>
        {
            let result = io::read_to_string(io::stdin())
                .map_err(|e| e.to_string())
                .and_then(|input| {
                    let name = names.first().map(String::as_str);
                    projects.edit_tests(file, name, Some((version, &input)))
                });
            super::projects::print_result(result)
        }
        ("edit", [name, flag, tests]) if flag == "--tests" => {
            super::projects::print_result(projects.inspect_change(name, tests))
        }
        ("edit", [name]) => super::projects::print_result(projects.edit_function(name, None)),
        ("edit", [name, version]) => {
            let result = io::read_to_string(io::stdin())
                .map_err(|e| e.to_string())
                .and_then(|body| projects.edit_function(name, Some((version, &body))));
            super::projects::print_result(result)
        }
        ("read", [_, ..])
            if rest
                .iter()
                .all(|name| !name.starts_with('-') && !name.trim().is_empty()) =>
        {
            inspect(projects, action, rest)
        }
        (
            "find" | "impact" | "show" | "task" | "trace" | "context" | "tests" | "evidence"
            | "diagnose",
            [name],
        ) if !name.starts_with('-') && !name.trim().is_empty() => inspect(projects, action, rest),
        ("apply", [flag]) if flag == "--capabilities" => {
            super::projects::print_result(Ok(include_str!("blueprint.json").to_owned()))
        }
        ("merge", [plan, change]) => super::merge::run(plan, change),
        ("task" | "show", [names @ .., flag, file]) if flag == "--plan" && !file.is_empty() => {
            let name = match names {
                [] => None,
                [name] if !name.starts_with('-') && !name.trim().is_empty() => Some(name.as_str()),
                _ => return usage_error("expected [NAME] [--plan FILE]"),
            };
            read_design(projects, action, name, file)
        }
        ("apply" | "verify", [file, flag, directory, options @ ..])
            if flag == "--out" && !file.is_empty() && !directory.is_empty() =>
        {
            let delivery = match options {
                [] if action == "verify" => Delivery::Verify(file),
                _ if action == "verify" => {
                    return usage_error("verification always runs every check");
                }
                [] => Delivery::Fresh,
                [flag] if flag == "--preview" => Delivery::Preview,
                [flag] if flag == "--reuse" => Delivery::Reuse,
                _ => return usage_error("choose --preview or --reuse, or omit both"),
            };
            run_plan(file, directory, delivery, projects)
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

fn apply_help() -> ExitCode {
    super::projects::print_result(Ok(concat!(
        "# flatcode apply blueprint.toml --out . [--preview | --reuse]\n",
        "# flatcode apply --capabilities prints the JSON map. --reuse allows exact local scaffold evidence.\n",
        "# For in-memory calls use [services.current] with pattern = \"latest\" and record = \"Order\". No workflow required.\n",
        "# For a whole feature use [features.orders] with architecture = \"versioned_repository\" and record = \"Order\".\n",
        "# The default key is id. Revision-based steps default to revision.\n",
        "# Use business names. Fields are text, u64, bool or ids (a list of u64).\n",
        "# Name each step once per project. Steps share the workflow record and key.\n",
        "# Use outputs for ordered result fields. Omit it to return all steps by name.\n",
        "# Optional components = [\"full pin\"] goes before tables. Call helpers directly from exported modules.\n",
        "# Use schedule only when the input already lists prerequisite IDs in an ids field.\n",
        "# For resource assignment use a business module. Do not invent dependency fields.\n",
        "# Search and schedule can use from = a latest or lookup step. Latest keeps the first tie.\n",
        "# For disputed IDs use consensus with revision and agree = [\"title\", \"crew\"].\n",
        "# Search and schedule can share policy = \"ready_for_dispatch\" on the same record.\n",
        "# --preview shows changed files and exact bindings. Apply saves the guide in src/lib.rs.\n",
        "# For public business modules set exports = [\"credits\"] above all tables. Implement src/credits.rs. Keep src/lib.rs generated.\n",
        "# Optional [contracts.costing] assigns src/costing.rs a responsibility and named checks. See --capabilities.\n",
        "# Omit unused features. Add a bounded_queue factory only for explicit backpressure.\n",
        include_str!("../../examples/blueprints/dispatch.toml")
    ).to_owned()))
}

fn read_design(
    projects: &impl BlueprintStore,
    action: &str,
    name: Option<&str>,
    file: &str,
) -> ExitCode {
    let delivery = if action == "task" {
        Delivery::Task(name)
    } else {
        Delivery::Show(name)
    };
    run_plan(file, ".", delivery, projects)
}

fn inspect(
    projects: &(impl ProjectReader + BlueprintStore),
    action: &str,
    args: &[String],
) -> ExitCode {
    let name = args.first().map_or("", String::as_str);
    let result = match projects.read_project() {
        Ok(Some(index)) if action == "read" => super::project_context::read(&index, args),
        Ok(Some(index)) => super::project_map::query(&index, action, name),
        Ok(None) if matches!(action, "task" | "show") => {
            return read_design(
                projects,
                action,
                (!name.is_empty()).then_some(name),
                "blueprint.toml",
            );
        }
        Ok(None) => Err("run in a generated project containing .flatcode.json".into()),
        Err(error) => Err(error),
    };
    match result {
        Ok(source) if action == "read" => match io::stdout().lock().write_all(source.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        },
        other => super::projects::print_result(other),
    }
}

fn run_plan(
    file: &str,
    directory: &str,
    delivery: Delivery<'_>,
    projects: &impl BlueprintStore,
) -> ExitCode {
    let result = std::fs::read_to_string(file)
        .map_err(|e| format!("{file}: {e}"))
        .and_then(|text| toml_edit::de::from_str(&text).map_err(|e| format!("{file}: {e}")))
        .and_then(|plan| blueprint::generate(plan, directory, delivery, projects));
    super::projects::print_result(result)
}

fn help() -> ExitCode {
    super::projects::print_result(Ok(format!("{USAGE}\n\n{}", super::project_map::HELP)))
}

fn command_help(action: &str) -> ExitCode {
    match action {
        "apply" => return apply_help(),
        "get" => return help(),
        _ => {}
    }
    let lines: Vec<_> = USAGE
        .lines()
        .chain(super::project_map::HELP.lines())
        .map(str::trim)
        .filter(|line| line.split_whitespace().take(2).eq(["flatcode", action]))
        .collect();
    if lines.is_empty() {
        return usage_error("unrecognised argument");
    }
    super::projects::print_result(Ok(lines.join("\n")))
}

fn usage_error(reason: &str) -> ExitCode {
    let _ = writeln!(io::stderr().lock(), "flatcode: {reason}\n\n{USAGE}");
    ExitCode::from(2)
}
