use std::{collections::BTreeMap, fs, io, path::Path, process::Command};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tempfile::TempDir;

use super::files::materialize;
use crate::{
    adapters::LocalPages,
    application::{
        Pages,
        transactions::{Build, JobApp, ProjectStore, ProjectTools},
    },
};

const LOCK: &str = ".flatcode/snippets.lock";
const REPORT: &str = ".flatcode/evidence/local.txt";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    package: String,
    parameters: Vec<String>,
    composition: Vec<String>,
    files: BTreeMap<String, String>,
}

/// Project storage for the embedded Rust catalog.
pub struct LocalProjects;

/// An isolated workspace. Unaccepted files disappear when dropped.
pub struct StagedProject {
    source: TempDir,
    build: Build,
    validated: Option<BTreeMap<String, String>>,
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn collect(root: &Path, path: &Path, files: &mut BTreeMap<String, String>) -> io::Result<()> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let location = entry.path();
        let relative = location.strip_prefix(root).map_err(io::Error::other)?;
        let name = relative
            .to_str()
            .ok_or_else(|| invalid("non-UTF-8 path"))?
            .replace(std::path::MAIN_SEPARATOR, "/");
        if matches!(name.as_str(), ".git" | "target") {
            continue;
        }
        let kind = entry.file_type()?;
        if kind.is_dir() {
            collect(root, &location, files)?;
        } else if kind.is_file() {
            let digest = Sha256::digest(fs::read(location)?);
            files.insert(name, digest.map(|byte| format!("{byte:02x}")).join(""));
        } else {
            return Err(invalid(format!("unexpected link or special file: {name}")));
        }
    }
    Ok(())
}

fn inventory(root: &Path) -> io::Result<BTreeMap<String, String>> {
    let mut files = BTreeMap::new();
    collect(root, root, &mut files)?;
    Ok(files)
}

fn run(command: &mut Command) -> io::Result<String> {
    let output = command.output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "{} failed ({})\n{}\n{}",
            command.get_program().to_string_lossy(),
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        )));
    }
    String::from_utf8(output.stdout).map_err(io::Error::other)
}

impl ProjectTools for LocalProjects {
    type Stage = StagedProject;

    fn check_destination(&self, directory: &str) -> io::Result<()> {
        match Path::new(directory).symlink_metadata() {
            Ok(_) => Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "destination already exists",
            )),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    fn load(&self, directory: &str) -> io::Result<Build> {
        let root = Path::new(directory);
        for file in [root.to_path_buf(), root.join(".flatcode"), root.join(LOCK)] {
            if file.symlink_metadata()?.is_symlink() {
                return Err(invalid("linked project inputs are unsupported"));
            }
        }
        let lock = root.join(LOCK);
        let meta = lock.metadata()?;
        if !meta.is_file() || meta.len() > 65_536 {
            return Err(invalid("invalid project lock"));
        }
        let snapshot: Snapshot = serde_json::from_slice(&fs::read(lock)?)?;
        let build =
            Build::select(&snapshot.package, &snapshot.parameters).map_err(io::Error::other)?;
        if build.composition().map_err(io::Error::other)? != snapshot.composition {
            return Err(invalid("stale catalog selection or rule"));
        }
        let mut actual = inventory(root)?;
        actual.remove(LOCK);
        if actual != snapshot.files {
            return Err(invalid(
                "stale project: source, bindings or evidence changed",
            ));
        }
        Ok(build)
    }

    fn stage(&self, build: &Build) -> io::Result<StagedProject> {
        let build = Build::select(build.pin(), &build.parameters()).map_err(io::Error::other)?;
        build.composition().map_err(io::Error::other)?;
        let source = tempfile::tempdir()?;
        materialize(source.path(), &build)?;
        Ok(StagedProject {
            source,
            build,
            validated: None,
        })
    }
}

impl ProjectStore for StagedProject {
    type Failure = io::Error;

    fn validate(&mut self) -> io::Result<()> {
        let root = self.source.path();
        let report = match &self.build {
            Build::Pages(bindings) => Pages::inspect(Pages::PIN, &LocalPages)
                .and_then(|pages| pages.verify(bindings))
                .map_err(io::Error::other)?,
            Build::Jobs { app, window_ms, .. } => {
                let target = tempfile::tempdir()?;
                // Cargo prunes unrelated packages from the embedded workspace lock.
                let mut cargo = Command::new("cargo");
                cargo
                    .current_dir(root)
                    .env("CARGO_TARGET_DIR", target.path());
                run(cargo.args(["tree", "--offline", "--depth", "0"]))?;
                run(Command::new("cargo")
                    .current_dir(root)
                    .args(["fmt", "--all", "--check"]))?;
                let tests = run(Command::new("cargo")
                    .current_dir(root)
                    .env("CARGO_TARGET_DIR", target.path())
                    .args([
                        "test",
                        "--frozen",
                        "--all-targets",
                        "--jobs",
                        "3",
                        "--",
                        "--format=pretty",
                    ]))?;
                let cases: Vec<_> = tests
                    .lines()
                    .filter(|line| line.starts_with("test ") && line.ends_with(" ... ok"))
                    .collect();
                let required = [
                    "acceptance::worker_starts_only_eligible_jobs_at_and_after_the_due_boundary",
                    "acceptance::full_queue_preserves_pending_jobs_and_shutdown_drains_accepted_jobs_in_order",
                    "acceptance::cancelled_queued_job_never_starts_and_duplicate_dispatch_cannot_start_twice",
                    "acceptance::failed_worker_closes_dispatch_and_shutdown_accounts_for_all_outstanding_jobs",
                    "store::tests::start_and_result_require_the_current_dispatch",
                ];
                let desktop = [
                    "actions::tests::disabled_action_cannot_activate_with_enter",
                    "actions::tests::focused_action_activates_with_enter",
                    "tests::headless_form_accepts_keyboard_input",
                    "acceptance::demo_uses_the_live_queue_and_resumes_only_accepted_work",
                    "acceptance::completion_and_progress_are_correlated_and_late_reports_are_rejected",
                    "acceptance::a_full_queue_keeps_controls_live_and_cancellation_survives_a_stale_snapshot",
                ];
                let missing = |name: &str| !cases.contains(&format!("test {name} ... ok").as_str());
                if tests.contains(" ... ignored")
                    || required.into_iter().any(missing)
                    || (*app != JobApp::Runner
                        && missing(
                            "service_checks::commands_publish_before_reply_and_shutdown_closes_intake",
                        ))
                    || (*app == JobApp::Desktop && desktop.into_iter().any(missing))
                    || (window_ms.is_some()
                        && missing(
                            "eligibility::tests::accepts_both_endpoints_and_rejects_outside_the_window",
                        ))
                {
                    return Err(invalid("missing required application tests"));
                }
                let mut cases = cases;
                cases.sort_unstable();
                let version = run(Command::new("rustc").current_dir(root).arg("-Vv"))?;
                format!(
                    "Local execution only. No registry certification.\n{}\n{}\n{}\n",
                    self.build.pin(),
                    version,
                    cases.join("\n")
                )
            }
        };
        if matches!(self.build, Build::Pages(_)) {
            run(Command::new("cargo").current_dir(root).args([
                "tree",
                "--offline",
                "--depth",
                "0",
            ]))?;
        }
        fs::create_dir_all(root.join(".flatcode/evidence"))?;
        fs::write(root.join(REPORT), report)?;
        let snapshot = Snapshot {
            package: self.build.pin().into(),
            parameters: self.build.parameters(),
            composition: self.build.composition().map_err(io::Error::other)?,
            files: inventory(root)?,
        };
        fs::write(root.join(LOCK), serde_json::to_vec_pretty(&snapshot)?)?;
        self.validated = Some(inventory(root)?);
        Ok(())
    }

    fn compare(&self, directory: &str) -> io::Result<()> {
        let expected = self
            .validated
            .as_ref()
            .ok_or_else(|| invalid("project has not been checked"))?;
        let actual = inventory(Path::new(directory))?;
        if expected != &actual {
            let changed = expected
                .keys()
                .chain(actual.keys())
                .find(|k| expected.get(*k) != actual.get(*k))
                .map_or("unknown file", String::as_str);
            return Err(invalid(format!(
                "stale project: regenerated input or result differs at {changed}"
            )));
        }
        Ok(())
    }

    fn install(self, directory: &str) -> io::Result<String> {
        let destination = Path::new(directory);
        let root = self.source.path();
        let expected = self
            .validated
            .as_ref()
            .ok_or_else(|| invalid("project has not been checked"))?;
        if expected != &inventory(root)? {
            return Err(invalid("staged inputs changed during validation"));
        }
        let git = |args: &[&str]| {
            let mut cmd = Command::new("git");
            cmd.current_dir(root)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .env_remove("GIT_INDEX_FILE")
                .args([
                    "-c",
                    "user.name=Flatcode",
                    "-c",
                    "user.email=flatcode@localhost",
                    "-c",
                    "core.hooksPath=/dev/null",
                ]);
            run(cmd.args(args))
        };
        git(&["init", "--quiet", "--initial-branch=main", "--template="])?;
        git(&["add", "--force", "."])?;
        git(&["commit", "--quiet", "-m", "Assemble verified local project"])?;
        let head = git(&["rev-parse", "HEAD"])?;
        install_new(root, destination)?;
        Ok(head.trim().to_owned())
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn install_new(root: &Path, destination: &Path) -> io::Result<()> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    renameat_with(CWD, root, CWD, destination, RenameFlags::NOREPLACE)?;
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn install_new(_root: &Path, _destination: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "atomic project creation requires macOS or Linux",
    ))
}
