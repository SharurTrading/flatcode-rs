use std::io::{self, Write};
use std::process::ExitCode;

use crate::application::{
    catalog::{Catalog, SearchRequest},
    transactions::{self, Build, ProjectTools},
};

pub(super) fn dispatch(action: &str, args: &[String], projects: &impl ProjectTools) -> ExitCode {
    let outcome = match action {
        "search" => search(args),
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
        Ok(message) if writeln!(io::stdout().lock(), "{message}").is_ok() => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(message) => {
            let _ = writeln!(io::stderr().lock(), "flatcode: {message}");
            ExitCode::FAILURE
        }
    }
}

fn search(args: &[String]) -> Result<String, String> {
    let (details, args) = match args {
        [flag, rest @ ..] if flag == "--details" => (true, rest),
        _ => (false, args),
    };
    let request = match args {
        [flag, target, rest @ ..] if flag == "--slot" && !rest.is_empty() => {
            SearchRequest::for_slot(&rest.join(" "), target).map_err(|e| e.to_string())?
        }
        [flag, ..] if flag.starts_with("--") => {
            return Err("expected search [--details] [--slot TARGET] QUERY".into());
        }
        [] => return Err("missing search query".into()),
        words => SearchRequest::new(&words.join(" ")),
    };
    let catalog = Catalog::pilot().map_err(|e| e.to_string())?;
    let report = catalog.search(&request);
    if details || request.target().is_some() || report.results.is_empty() {
        return Ok(report.to_string());
    }
    Ok(report
        .results
        .iter()
        .map(|item| {
            format!(
                "{} [{}]  {} · {:?} · {}",
                item.package.pin,
                item.variant.name,
                item.package.name,
                item.compatibility,
                item.variant.availability
            )
        })
        .collect::<Vec<_>>()
        .join("\n"))
}
