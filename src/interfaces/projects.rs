use std::io::{self, Write};
use std::process::ExitCode;

use crate::application::transactions::{self, Build, ProjectTools};

const GUIDE: &str = "Build with Flatcode

Name functions, types and fields in the language of the business. Keep business decisions and acceptance tests in the caller.

1. Use ordinary Rust for simple operations. For each larger operation run flatcode search --modules --limit 3 'inputs, behavior, constraints'. Search for one operation at a time.
2. Run flatcode brief PIN on a returned pin. Check assumptions, ordering and failure behavior. Use flatcode preview PIN for exact source if needed. Reuse the parts that fit. If none fit, identify the missing behavior and use Rust directly.
3. If the module is missing, run flatcode assemble PIN NEW_DIR and add the generated app_components library as a Cargo path dependency. Select additional modules in the same command with --with OTHER_PIN.
4. Copy the import from the brief. Supply the missing rules and conversions. Avoid repeating work the component already handles.
5. Test a business case and a boundary that would expose incorrect bindings. Run cargo test and cargo clippy in the caller. Fix failures or report them. Local module tests cover only their own contracts.";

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
