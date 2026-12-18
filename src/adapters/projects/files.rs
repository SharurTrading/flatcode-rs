use std::{fs, io, path::Path};

use crate::{
    adapters::LocalPages,
    application::{
        Pages,
        transactions::{Build, JobApp},
    },
};

pub(super) const UI_DEPENDENCY: &str = r#"eframe = { version = "=0.38.0", default-features = false, features = ["default_fonts", "glow", "x11", "wayland"] }"#;
const TOOLCHAIN: &str = include_str!("../../../rust-toolchain.toml");
const DEPENDENCIES: &str = include_str!("../../../Cargo.lock");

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
        r"//! Business rule for automatic dispatch.

const WINDOW_MS: u64 = {digits};

/// Eligible from the scheduled instant through {limit} milliseconds later, inclusive.
pub fn is_due(scheduled_at: u64, now: u64) -> bool {{
    now.checked_sub(scheduled_at)
        .is_some_and(|elapsed| elapsed <= WINDOW_MS)
}}

#[cfg(test)]
mod tests {{
    use super::is_due;

    #[test]
    fn accepts_both_endpoints_and_rejects_outside_the_window() {{
        assert!(!is_due(1, 0));
        assert!(is_due(u64::MAX, u64::MAX));
        assert!(is_due(0, {digits}));
        if let Some(late) = {digits}_u64.checked_add(1) {{
            assert!(!is_due(0, late));
        }}
    }}
}}
"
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

pub(super) fn materialize(root: &Path, build: &Build) -> io::Result<()> {
    fs::write(root.join("rust-toolchain.toml"), TOOLCHAIN)?;
    fs::write(root.join(".gitignore"), "/target\n")?;
    let src = root.join("src");
    fs::create_dir(&src)?;
    let manifest = match build {
        Build::Library(library) => super::library::materialize(&src, library)?,
        Build::Pages(names) => {
            let pages = Pages::inspect(Pages::PIN, &LocalPages).map_err(io::Error::other)?;
            fs::write(
                src.join("lib.rs"),
                pages.preview(names).map_err(io::Error::other)?,
            )?;
            "[package]\nname = \"floor_div_preview\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n".into()
        }
        Build::Jobs {
            app,
            window_ms,
            title,
        } => {
            let backend = src.join("job_runner");
            write_modules(&backend, BACKEND)?;
            if *app == JobApp::Runner {
                fs::write(backend.join("main.rs"), RUNNER_ENTRY)?;
            } else {
                write_modules(&backend, SERVICE)?;
            }
            fs::write(backend.join("eligibility.rs"), eligibility(*window_ms))?;
            if *app == JobApp::Desktop {
                let desktop = src.join("job_desktop");
                write_modules(&desktop, DESKTOP)?;
                let identity = title.as_ref().map_or_else(
                    || include_str!("../../../examples/job_desktop/identity.rs").to_owned(),
                    |name| format!("pub(super) const WORKSPACE: &str = {name:?};\n"),
                );
                fs::write(desktop.join("identity.rs"), identity)?;
            }
            jobs_manifest(*app)
        }
    };
    fs::write(root.join("Cargo.toml"), manifest)?;
    fs::write(root.join("Cargo.lock"), DEPENDENCIES)
}
