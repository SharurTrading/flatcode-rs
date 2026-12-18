//! Rust sources for the local job examples.

use std::{fs, io, path::Path};

use super::{files::UI_DEPENDENCY, snapshot::invalid};
use crate::application::transactions::{Application, Value};

#[derive(Clone, Copy, PartialEq, Eq)]
enum JobApp {
    Runner,
    Service,
    Desktop,
}

const RUNNER_ENTRY: &str = "//! Run the headless job queue example.

mod demo;
mod eligibility;
pub mod runner;
mod store;

#[cfg(test)]
mod acceptance;

fn main() -> std::process::ExitCode {
    demo::demo()
}
";

const SERVICE: &[(&str, &str)] = &[
    (
        "service_checks.rs",
        include_str!("../../../examples/job_runner/service_checks.rs"),
    ),
    (
        "main.rs",
        include_str!("../../../examples/job_runner/main.rs"),
    ),
    (
        "service.rs",
        include_str!("../../../examples/job_runner/service.rs"),
    ),
];

const BACKEND: &[(&str, &str)] = &[
    (
        "demo.rs",
        include_str!("../../../examples/job_runner/demo.rs"),
    ),
    (
        "runner.rs",
        include_str!("../../../examples/job_runner/runner.rs"),
    ),
    (
        "store.rs",
        include_str!("../../../examples/job_runner/store.rs"),
    ),
    (
        "acceptance.rs",
        include_str!("../../../examples/job_runner/acceptance.rs"),
    ),
];

const DESKTOP: &[(&str, &str)] = &[
    (
        "actions.rs",
        include_str!("../../../examples/job_desktop/actions.rs"),
    ),
    (
        "chrome.rs",
        include_str!("../../../examples/job_desktop/chrome.rs"),
    ),
    (
        "main.rs",
        include_str!("../../../examples/job_desktop/main.rs"),
    ),
    (
        "app.rs",
        include_str!("../../../examples/job_desktop/app.rs"),
    ),
    (
        "view.rs",
        include_str!("../../../examples/job_desktop/view.rs"),
    ),
    (
        "tests.rs",
        include_str!("../../../examples/job_desktop/tests.rs"),
    ),
    (
        "acceptance.rs",
        include_str!("../../../examples/job_desktop/acceptance.rs"),
    ),
];

fn write_modules(path: &Path, files: &[(&str, &str)]) -> io::Result<()> {
    fs::create_dir_all(path)?;
    for (name, source) in files {
        fs::write(path.join(name), source)?;
    }
    Ok(())
}

fn eligibility(window_ms: Option<u64>) -> String {
    let Some(limit) = window_ms else {
        return include_str!("../../../examples/job_runner/eligibility.rs").to_owned();
    };
    let mut digits = limit.to_string();
    for index in (1..digits.len()).rev().skip(2).step_by(3) {
        digits.insert(index, '_');
    }
    format!(
        include_str!("../../../examples/job_runner/windowed_eligibility.rs.in"),
        digits = digits,
        limit = limit
    )
}

fn jobs_manifest(app: JobApp) -> String {
    let backend = if app == JobApp::Service {
        "job_service"
    } else {
        "job_runner"
    };
    let (default, desktop, ui) = if app == JobApp::Desktop {
        (
            "job_desktop",
            r#"
[[bin]]
name = "job_desktop"
path = "src/job_desktop/main.rs"
"#,
            UI_DEPENDENCY,
        )
    } else {
        (backend, "", "")
    };
    format!(
        r#"[package]
name = "job_board"
version = "0.1.0"
edition = "2024"
default-run = "{default}"

[workspace]

[[bin]]
name = "{backend}"
path = "src/job_runner/main.rs"
{desktop}
[dependencies]
tokio = {{ version = "=1.54.2", features = ["macros", "rt", "sync", "time"] }}
{ui}
"#
    )
}

pub(super) fn materialize(src: &Path, application: &Application) -> io::Result<String> {
    let app = match application.recipe.pin {
        "job.runner@0.1.0" => JobApp::Runner,
        "job.service@0.1.0" => JobApp::Service,
        "job.egui@0.1.0" => JobApp::Desktop,
        _ => return Err(invalid("missing Rust application sources")),
    };
    let mut window_ms = None;
    let mut title = None;
    for spec in application.recipe.parameters {
        match (spec.key, application.value(spec.key)) {
            (_, None) => {}
            ("eligibility.window", Some(Value::Milliseconds(ms))) => window_ms = Some(*ms),
            ("workspace.title", Some(Value::Text(value))) if app == JobApp::Desktop => {
                title = Some(value);
            }
            _ => return Err(invalid("unsupported Rust recipe binding")),
        }
    }
    let backend = src.join("job_runner");
    write_modules(&backend, BACKEND)?;
    if app == JobApp::Runner {
        fs::write(backend.join("main.rs"), RUNNER_ENTRY)?;
    } else {
        write_modules(&backend, SERVICE)?;
    }
    fs::write(backend.join("eligibility.rs"), eligibility(window_ms))?;
    if app == JobApp::Desktop {
        let desktop = src.join("job_desktop");
        write_modules(&desktop, DESKTOP)?;
        let identity = title.map_or_else(
            || include_str!("../../../examples/job_desktop/identity.rs").to_owned(),
            |name| format!("pub(super) const WORKSPACE: &str = {name:?};\n"),
        );
        fs::write(desktop.join("identity.rs"), identity)?;
    }
    Ok(jobs_manifest(app))
}
