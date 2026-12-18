use std::io::{self, Write};
use std::process::ExitCode;

use crate::application::transactions::{self, Build, ProjectTools};

const GUIDE: &str = "Build with Flatcode

Before coding, run flatcode find once per multi-step operation. Name the outcome and constraints such as tie order, revisions or quiet windows. Use ordinary Rust for simple operations.

For a larger system, start with flatcode catalog --modules --architectures. Use --completion async or --completion sync when the boundary is decided.

Example
  flatcode find 'merge overlapping intervals'
  flatcode assemble data.merge_ranges@0.1.0 ../components --with data.page_range@0.1.0

The first result is already the full brief. Check its assumptions and example. To compare alternatives, use flatcode search --modules and copy a result ID into flatcode brief. For example, flatcode brief data.merge_ranges@0.1.0 shows one contract. Inspect source with flatcode preview if needed.

If a module fits, copy its import and call it. Leave ordering, bounds and error handling it already covers to the module. Otherwise identify the gap and use Rust. Assemble missing modules together in a new directory and add app_components as a Cargo path dependency.

Use domain names for caller functions, types and fields. Keep business rules in the caller. Test a business case and a boundary that exposes wrong bindings. Run cargo test and cargo clippy. Fix failures or report them. Local tests cover only the selected contracts.";

pub(super) fn dispatch(action: &str, args: &[String], projects: &impl ProjectTools) -> ExitCode {
    let outcome = match action {
        "guide" if args.is_empty() => Ok(GUIDE.to_owned()),
        "guide" => Err("expected guide without arguments".into()),
        "find" | "search" | "catalog" => super::discovery::search(action, args),
        "fix" => match args {
            [file] => projects
                .suggest_fixes(file, None)
                .map_err(|e| e.to_string()),
            [file, flag, pin, rest @ ..] if flag == "--with" => match Build::select(pin, rest) {
                Ok(Build::Library(modules)) => projects
                    .suggest_fixes(file, Some(&modules))
                    .map_err(|e| e.to_string()),
                Ok(_) => Err("expected standalone modules after --with".into()),
                Err(error) => Err(error.to_string()),
            },
            _ => Err("expected fix SOURCE [--with MODULE]...".into()),
        },
        "prove" => match args {
            [pin] | [pin, _] => match Build::select(pin, &[]) {
                Ok(Build::Library(library)) => projects
                    .prove_component(&library, args.get(1).map(String::as_str))
                    .map_err(|error| error.to_string()),
                Ok(_) => Err("expected a module with a formal specification".into()),
                Err(error) => Err(error.to_string()),
            },
            _ => Err("expected prove MODULE [ASSEMBLED_DIRECTORY]".into()),
        },
        "brief" => match args {
            [pin] => transactions::brief(pin).map_err(|e| e.to_string()),
            _ => Err("expected brief PACKAGE".into()),
        },
        "assemble" => match args {
            [pin, directory, parameters @ ..] => Build::select(pin, parameters)
                .map_err(|e| e.to_string())
                .and_then(|build| {
                    transactions::assemble(projects, &build, directory)
                        .map(|revision| {
                            format!("Created {} in {directory} at {revision}", build.pin())
                        })
                        .map_err(|e| e.to_string())
                }),
            _ => Err("expected assemble PACKAGE NEW_DIRECTORY [OPTIONS]".into()),
        },
        "replay" => match args {
            [directory] => transactions::replay(projects, directory)
                .map(|build| {
                    format!(
                        "Rebuilt and checked {}. All tracked inputs and local results match.",
                        build.pin()
                    )
                })
                .map_err(|e| e.to_string()),
            _ => Err("expected replay DIRECTORY".into()),
        },
        _ => Err("unsupported project command".into()),
    };
    if action == "fix"
        && let Ok(source) = &outcome
    {
        return if io::stdout().lock().write_all(source.as_bytes()).is_ok() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    print_result(outcome)
}

pub(super) fn print_result(outcome: Result<String, String>) -> ExitCode {
    match outcome {
        Ok(message)
            if writeln!(io::stdout().lock(), "{}", message.trim_end_matches('\n')).is_ok() =>
        {
            ExitCode::SUCCESS
        }
        Ok(_) => ExitCode::FAILURE,
        Err(message) => {
            let _ = writeln!(io::stderr().lock(), "flatcode: {message}");
            ExitCode::FAILURE
        }
    }
}
