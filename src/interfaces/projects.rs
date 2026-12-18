use std::io::{self, Write};
use std::process::ExitCode;

use crate::application::transactions::{self, Build, ProjectTools};

const GUIDE: &str = "Build with Flatcode

Before coding a multi-step operation, search for it and read the best matching brief. Use ordinary Rust for simple operations.

Example for merging intervals
  flatcode search --modules --limit 3 'merge overlapping intervals'
  flatcode brief data.merge_ranges@0.1.0

Search separately for each operation. Copy the exact ID and version from your results into the brief command. Check assumptions, ordering and failure behavior. Run flatcode preview with that same ID for source if needed.

Use a matching component for the steps it covers. Copy its import from the brief. If nothing fits, identify the missing behavior and use Rust directly.

If you need to install modules, assemble them together into a new directory and add the generated app_components library as a Cargo path dependency. For example
  flatcode assemble data.merge_ranges@0.1.0 ../components --with data.page_range@0.1.0

Keep business decisions and names in the caller. Test a business case and a boundary that could expose incorrect bindings. Run cargo test and cargo clippy. Fix failures or report them. Local module tests cover only their own contracts.";

pub(super) fn dispatch(action: &str, args: &[String], projects: &impl ProjectTools) -> ExitCode {
    let outcome = match action {
        "guide" if args.is_empty() => Ok(GUIDE.to_owned()),
        "guide" => Err("expected guide without arguments".into()),
        "search" | "catalog" => super::discovery::search(action == "catalog", args),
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
