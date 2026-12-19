use std::io::{self, Write};
use std::process::ExitCode;

use crate::application::transactions::{self, Build, ProjectTools};

pub(super) fn dispatch(action: &str, args: &[String], projects: &impl ProjectTools) -> ExitCode {
    let outcome = match action {
        "guide" => super::discovery::guide(args),
        "explore" | "select" | "find" | "search" | "catalog" => {
            super::discovery::search(action, args)
        }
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
            [pin] => match crate::application::catalog::Item::select(pin) {
                Some(module) => super::discovery::search("find", &[module.pin.into()]),
                None => transactions::brief(pin).map_err(|e| e.to_string()),
            },
            _ => Err("expected brief PACKAGE".into()),
        },
        "handoff" => match args {
            [directory, modules @ ..] if !modules.is_empty() => projects
                .load(directory)
                .map_err(|error| error.to_string())
                .and_then(|build| super::navigation::handoff(&build, modules)),
            _ => Err("expected handoff DIRECTORY MODULE [MODULE...]".into()),
        },
        "assemble" => match args {
            [pin, directory, parameters @ ..] => Build::select(pin, parameters)
                .map_err(|e| e.to_string())
                .and_then(|build| {
                    transactions::assemble(projects, &build, directory)
                        .map(|revision| {
                            let mut message =
                                format!("Created {} in {directory} at {revision}", build.pin());
                            if let Build::Library(library) = &build {
                                message.push_str(
                                    ". Cargo path dependency: app_components. If nested, add the directory to the parent [workspace] exclude list.",
                                );
                                for import in library.imports() {
                                    message.push('\n');
                                    message.push_str(import);
                                }
                            }
                            message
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
