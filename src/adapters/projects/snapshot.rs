use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::Path,
    process::Command,
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tempfile::TempDir;

use super::{checks, files::materialize, toolchain::Toolchain};
use crate::{
    adapters::LocalPages,
    application::{
        Pages,
        transactions::{Build, Library, ProjectStore, ProjectTools, Resolution},
    },
};

const MAX_LOCK_BYTES: u64 = 65_536;
const LOCK: &str = ".flatcode/snippets.lock";
const REPORT: &str = ".flatcode/evidence/local.txt";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    package: String,
    parameters: Vec<String>,
    composition: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    modules: BTreeMap<String, String>,
    checks: BTreeSet<String>,
    pending_review: BTreeSet<String>,
    files: BTreeMap<String, String>,
}

/// Project storage for the embedded Rust catalog.
pub struct LocalProjects;

/// An isolated workspace. Unaccepted files disappear when dropped.
pub struct StagedProject {
    source: TempDir,
    build: Build,
    resolution: Resolution,
    validated: Option<BTreeMap<String, String>>,
}

pub(super) fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

pub(super) fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .map(|byte| format!("{byte:02x}"))
        .join("")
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
            files.insert(name, digest(&fs::read(location)?));
        } else {
            return Err(invalid(format!("unexpected link or special file: {name}")));
        }
    }
    Ok(())
}

fn module_inputs(build: &Build) -> io::Result<BTreeMap<String, String>> {
    match build {
        Build::Library(library) => super::library::fingerprints(library),
        Build::Pages(_) | Build::Application(_) => Ok(BTreeMap::new()),
    }
}

fn inventory(root: &Path) -> io::Result<BTreeMap<String, String>> {
    let mut files = BTreeMap::new();
    collect(root, root, &mut files)?;
    Ok(files)
}

pub(super) fn run(command: &mut Command) -> io::Result<String> {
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

    fn suggest_fixes(&self, path: &str, modules: Option<&Library>) -> io::Result<String> {
        super::fixes::suggest(path, modules)
    }

    fn prove_component(&self, library: &Library, directory: Option<&str>) -> io::Result<String> {
        let pin = library
            .preview_pin()
            .ok_or_else(|| invalid("prove one module at a time"))?;
        if let Some(path) = directory {
            let Build::Library(selected) = self.load(path)? else {
                return Err(invalid("expected an assembled module library"));
            };
            if !selected.pins().any(|selected| selected == pin) {
                return Err(invalid("module is absent from the assembled project"));
            }
        }
        super::proofs::prove(pin, directory.map(Path::new))
    }

    fn preview_component(&self, library: &Library) -> io::Result<String> {
        let pin = library
            .preview_pin()
            .ok_or_else(|| invalid("preview one component at a time"))?;
        super::library::source(pin).map(str::to_owned)
    }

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
        if !meta.is_file() || meta.len() > MAX_LOCK_BYTES {
            return Err(invalid("invalid project lock"));
        }
        let snapshot: Snapshot = serde_json::from_slice(&fs::read(lock)?)?;
        let build =
            Build::restore(&snapshot.package, &snapshot.parameters).map_err(io::Error::other)?;
        let resolved = build.composition().map_err(io::Error::other)?;
        if module_inputs(&build)? != snapshot.modules {
            return Err(invalid(
                "missing or stale module inputs, assemble again in a new directory",
            ));
        }
        if resolved.components != snapshot.composition
            || resolved.checks != snapshot.checks
            || resolved.pending_review != snapshot.pending_review
        {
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
        let build = Build::restore(build.pin(), &build.parameters()).map_err(io::Error::other)?;
        let resolution = build.composition().map_err(io::Error::other)?;
        let source = tempfile::tempdir()?;
        materialize(source.path(), &build)?;
        Ok(StagedProject {
            source,
            build,
            resolution,
            validated: None,
        })
    }
}

impl ProjectStore for StagedProject {
    type Failure = io::Error;

    fn validate(&mut self) -> io::Result<()> {
        let root = self.source.path();
        let tools = Toolchain::open(root)?;
        // Prune unrelated packages from the embedded workspace lock before freezing it.
        tools.cargo(&["tree", "--offline", "--depth", "0"])?;
        let profile = tools.profile()?;
        let report = match &self.build {
            Build::Pages(bindings) => {
                let pages = Pages::inspect(Pages::PIN, &LocalPages).map_err(io::Error::other)?;
                let checks: BTreeSet<_> = pages
                    .contract()
                    .checks()
                    .iter()
                    .map(|check| check.id().to_owned())
                    .collect();
                if checks != self.resolution.checks {
                    return Err(invalid("catalog checks do not match the protected package"));
                }
                pages.verify(bindings).map_err(io::Error::other)?
            }
            Build::Application(_) | Build::Library(_) => {
                tools.cargo(&["fmt", "--all", "--check"])?;
                let mut tests = tools.cargo(&[
                    "test",
                    "--frozen",
                    "--all-targets",
                    "--jobs",
                    "3",
                    "--",
                    "--format=pretty",
                ])?;
                if matches!(self.build, Build::Library(_)) {
                    tests.push_str(&tools.cargo(&[
                        "test",
                        "--frozen",
                        "--doc",
                        "--jobs",
                        "3",
                        "--",
                        "--format=pretty",
                    ])?);
                }
                let evidence = checks::evidence(&self.resolution.checks, &tests)?;
                format!(
                    "cargo fmt --all --check passed. Frozen test profile, warnings denied, unsafe code forbidden, overflow checks enabled, all targets, three build jobs.\n{evidence}"
                )
            }
        };
        let mut pending = String::new();
        for review in &self.resolution.pending_review {
            pending.push_str("Pending visual review: ");
            pending.push_str(review);
            pending.push('\n');
        }
        let report = format!(
            "Local execution only. No registry certification.\n{}\n{pending}{profile}\n{report}\n",
            self.build.pin()
        );
        fs::create_dir_all(root.join(".flatcode/evidence"))?;
        fs::write(root.join(REPORT), report)?;
        let snapshot = Snapshot {
            package: self.build.pin().into(),
            parameters: self.build.parameters(),
            composition: self.resolution.components.clone(),
            modules: module_inputs(&self.build)?,
            checks: self.resolution.checks.clone(),
            pending_review: self.resolution.pending_review.clone(),
            files: inventory(root)?,
        };
        let lock = serde_json::to_vec_pretty(&snapshot)?;
        if u64::try_from(lock.len()).map_err(io::Error::other)? > MAX_LOCK_BYTES {
            return Err(invalid(
                "selection exceeds replay lock capacity, select fewer roots",
            ));
        }
        fs::write(root.join(LOCK), lock)?;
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
