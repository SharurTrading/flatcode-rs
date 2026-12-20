use std::io::{self, Write};
use std::process::ExitCode;

use crate::application::transactions::{self, Build, Export, ExportKind, ProjectTools};

pub(super) fn dispatch(action: &str, args: &[String], projects: &impl ProjectTools) -> ExitCode {
    if action == "get" {
        return export(args, projects, ExportKind::Source);
    }
    let outcome = match action {
        "stage" => super::stage::dispatch(args, projects),
        "add" => add(args, projects),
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
        "assemble" => assemble(args, projects),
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

pub(super) fn export(
    args: &[String],
    projects: &impl ProjectTools,
    default: ExportKind,
) -> ExitCode {
    match get(args, projects, default) {
        Ok(export) => {
            let _ = writeln!(io::stderr().lock(), "{}", export.notes);
            if let Some(source) = export.source {
                print_result(Ok(source))
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(error) => print_result(Err(error)),
    }
}

fn get(
    args: &[String],
    projects: &impl ProjectTools,
    default: ExportKind,
) -> Result<Export, String> {
    let mut destination = None;
    let mut kind = None;
    let mut query = Vec::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" if destination.is_none() => {
                let file = args
                    .next()
                    .filter(|file| !file.starts_with('-') && !file.is_empty())
                    .ok_or("expected --out FILE")?;
                destination = Some(file.as_str());
            }
            "--full" if kind.is_none() => kind = Some(ExportKind::Source),
            "--private" if kind.is_none() => kind = Some(ExportKind::PrivateSource),
            "--verus" if kind.is_none() => kind = Some(ExportKind::Specification),
            "--reuse" if kind.is_none() => kind = Some(ExportKind::ReuseSource),
            "--out" => return Err("duplicate option --out".into()),
            "--verus" | "--reuse" | "--private" | "--full" => {
                return Err("choose one export mode once".into());
            }
            _ => query.push(arg.clone()),
        }
    }
    let library = super::discovery::component(&query)?;
    projects
        .export_component(&library, kind.unwrap_or(default), destination)
        .map_err(|error| error.to_string())
}

fn add(args: &[String], projects: &impl ProjectTools) -> Result<String, String> {
    let items = super::discovery::additions(args)?;
    let selected = transactions::add(projects, &items)?;
    let mut lines = vec!["Local checks passed. Use this API directly. Test integration."];
    lines.extend(
        selected
            .into_iter()
            .flat_map(|item| [item.binding, item.interface, item.assumption]),
    );
    Ok(lines.join("\n"))
}

const ASSEMBLE_USAGE: &str = "flatcode-dev assemble MODULE [NEW_DIRECTORY] [--with MODULE]... (default parts/) or flatcode-dev assemble PACKAGE NEW_DIRECTORY [OPTIONS]";

fn assemble(args: &[String], projects: &impl ProjectTools) -> Result<String, String> {
    let [pin, rest @ ..] = args else {
        return Err(ASSEMBLE_USAGE.into());
    };
    if matches!(pin.as_str(), "--help" | "-h") && rest.is_empty() {
        return Ok(ASSEMBLE_USAGE.into());
    }
    let (directory, parameters) = match rest {
        [path, arguments @ ..] if !path.starts_with('-') => (Some(path.as_str()), arguments),
        [] => (None, rest),
        [flag, ..] if flag == "--with" => (None, rest),
        _ => return Err(ASSEMBLE_USAGE.into()),
    };
    let build = Build::select(pin, parameters).map_err(|e| e.to_string())?;
    let directory = match directory {
        Some(path) => path,
        None if matches!(build, Build::Library(_)) => "parts",
        None => return Err(ASSEMBLE_USAGE.into()),
    };
    let revision =
        transactions::assemble(projects, &build, directory).map_err(|e| e.to_string())?;
    let pin = build.pin();
    let Build::Library(library) = &build else {
        return Ok(format!("Created {pin} in {directory} at {revision}"));
    };
    let mut message = if directory == "parts" {
        format!(
            "Checked {pin} in parts/. Keep unchanged for replay.\n{}",
            super::navigation::PARTS_SETUP
        )
    } else {
        format!(
            "Created {pin} in {directory} at {revision}. Cargo path dependency: app_components. If nested, add the directory to the parent [workspace] exclude list."
        )
    };
    for import in library.imports() {
        message.push('\n');
        message.push_str(import);
    }
    Ok(message)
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
