use std::io::{self, Write};
use std::process::ExitCode;

use crate::application::transactions::{self, Build, ProjectTools};

pub(super) fn dispatch(action: &str, args: &[String], projects: &impl ProjectTools) -> ExitCode {
    let outcome = match action {
        "search" | "catalog" => super::discovery::search(action == "catalog", args),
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
