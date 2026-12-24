use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, BufRead, BufReader, BufWriter, Read, Write},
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
        transactions::{
            Build, Export, ExportKind, Library, ProjectStore, ProjectTools, Resolution, StageFile,
            StageReceipt,
        },
    },
};

// Allow a million typical module records, including their fingerprints and review obligations.
const MAX_LOCK_MIB: u64 = 512;
const MAX_LOCK_BYTES: u64 = MAX_LOCK_MIB * 1024 * 1024;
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

fn check_lock_size(bytes: u64) -> io::Result<()> {
    if bytes > MAX_LOCK_BYTES {
        return Err(invalid(format!("project lock exceeds {MAX_LOCK_MIB} MiB")));
    }
    Ok(())
}

impl Snapshot {
    fn read(path: &Path) -> io::Result<Self> {
        let metadata = path.symlink_metadata()?;
        if !metadata.is_file() {
            return Err(invalid("invalid project lock"));
        }
        check_lock_size(metadata.len())?;
        // Read one extra byte so growth cannot turn a valid prefix into an accepted lock.
        let mut input = fs::File::open(path)?.take(metadata.len().saturating_add(1));
        let snapshot = serde_json::from_reader(BufReader::new(&mut input))?;
        if input.limit() != 1 {
            return Err(invalid("project lock changed size while reading"));
        }
        Ok(snapshot)
    }

    fn write(&self, path: &Path) -> io::Result<()> {
        let mut output = BufWriter::new(fs::File::create(path)?);
        serde_json::to_writer_pretty(&mut output, self)?;
        output.flush()?;
        check_lock_size(output.get_ref().metadata()?.len())
    }
}

/// Project storage for the embedded Rust catalog.
pub struct LocalProjects;

/// An isolated workspace. Unaccepted files disappear when dropped.
pub struct StagedProject {
    source: TempDir,
    build: Build,
    resolution: Resolution,
    validated: Option<Validated>,
}

struct Validated {
    files: BTreeMap<String, String>,
    executed_tests: Vec<String>,
}

pub(super) fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

pub(super) fn digest(mut input: impl BufRead) -> io::Result<String> {
    let mut hash = Sha256::new();
    loop {
        let bytes = input.fill_buf()?;
        let count = bytes.len();
        if count == 0 {
            break;
        }
        hash.update(bytes);
        input.consume(count);
    }
    Ok(hash.finalize().map(|byte| format!("{byte:02x}")).join(""))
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
            files.insert(name, digest(BufReader::new(fs::File::open(location)?))?);
        } else {
            return Err(invalid(format!("unexpected link or special file: {name}")));
        }
    }
    Ok(())
}

fn module_inputs(build: &Build) -> io::Result<BTreeMap<String, String>> {
    match build {
        Build::Library(library) => super::library::fingerprints(library.pins()),
        Build::Pages(_) | Build::Application(_) => Ok(BTreeMap::new()),
    }
}

pub(super) fn inventory(root: &Path) -> io::Result<BTreeMap<String, String>> {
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

    fn validation_inputs(
        &self,
        prior: Option<&str>,
    ) -> io::Result<crate::application::verification::Snapshot> {
        match prior {
            None => super::impact::snapshot(),
            Some(path) => super::impact::read(path),
        }
    }

    type Checks = super::cache::LocalChecks;

    fn begin_checks(
        &self,
        library: Library,
        mode: crate::application::verification::CheckMode,
    ) -> io::Result<Self::Checks> {
        Self::Checks::open(library, mode)
    }

    fn attached(&self) -> io::Result<Option<Build>> {
        super::link::Link::open()?.attached()
    }

    fn reuse_attached(&self, stage: &StagedProject) -> io::Result<()> {
        super::link::Link::open()?.connect(Some(stage), None)
    }

    fn attach(&self, stage: StagedProject, previous: Option<&StagedProject>) -> io::Result<()> {
        super::link::Link::open()?.connect(previous, Some(stage))
    }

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

    fn export_component(
        &self,
        library: &Library,
        kind: ExportKind,
        path: Option<&str>,
    ) -> io::Result<Export> {
        super::export::extract(library, kind, path.map(Path::new))
    }

    fn deliver_stage(&self, directory: &str, files: &[StageFile]) -> io::Result<StageReceipt> {
        self.check_destination(directory)?;
        super::stage::deliver(Path::new(directory), files)
    }

    fn check_stage(
        &self,
        directory: &str,
        paths: &[&str],
        inventory: &BTreeMap<String, String>,
    ) -> io::Result<()> {
        super::stage::check(Path::new(directory), paths, inventory)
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
        let snapshot = Snapshot::read(&root.join(LOCK))?;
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

impl StagedProject {
    pub(super) fn checked_root(&self) -> io::Result<&Path> {
        let root = self.source.path();
        let expected = self
            .validated
            .as_ref()
            .ok_or_else(|| invalid("project has not been checked"))?;
        if expected.files != inventory(root)? {
            return Err(invalid("staged inputs changed during validation"));
        }
        Ok(root)
    }

    pub(super) fn executed_tests(&self) -> io::Result<&[String]> {
        self.validated
            .as_ref()
            .map(|validated| validated.executed_tests.as_slice())
            .ok_or_else(|| invalid("project has not been checked"))
    }

    pub(super) fn pending_review(&self) -> &BTreeSet<String> {
        &self.resolution.pending_review
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(super) fn check_displaced(&self, root: &Path) -> io::Result<()> {
        if !root.symlink_metadata()?.is_dir() {
            return Err(invalid("managed library was replaced"));
        }
        for ignored in [".git", "target"] {
            if !matches!(root.join(ignored).symlink_metadata(), Err(e) if e.kind() == io::ErrorKind::NotFound)
            {
                return Err(invalid("extra files in managed library"));
            }
        }
        self.compare(
            root.to_str()
                .ok_or_else(|| invalid("invalid temporary path"))?,
        )
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(super) fn preserve(self) -> std::path::PathBuf {
        self.source.keep()
    }
}

impl ProjectStore for StagedProject {
    type Failure = io::Error;

    fn validate(&mut self) -> io::Result<()> {
        self.validated = None;
        let root = self.source.path();
        let tools = Toolchain::open(root)?;
        // Prune unrelated packages from the embedded workspace lock before freezing it.
        tools.cargo(&["tree", "--offline", "--depth", "0"])?;
        let profile = tools.profile()?;
        let (report, executed_tests) = match &self.build {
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
                (
                    pages.verify(bindings).map_err(io::Error::other)?,
                    Vec::new(),
                )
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
                (
                    format!(
                        "cargo fmt --all --check passed. Frozen test profile, warnings denied, unsafe code forbidden, overflow checks enabled, all targets, three build jobs.\n{}",
                        evidence.report
                    ),
                    evidence.executed_tests,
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
        Snapshot {
            package: self.build.pin().into(),
            parameters: self.build.parameters(),
            composition: self.resolution.components.clone(),
            modules: module_inputs(&self.build)?,
            checks: self.resolution.checks.clone(),
            pending_review: self.resolution.pending_review.clone(),
            files: inventory(root)?,
        }
        .write(&root.join(LOCK))?;
        self.validated = Some(Validated {
            files: inventory(root)?,
            executed_tests,
        });
        Ok(())
    }

    fn compare(&self, directory: &str) -> io::Result<()> {
        let expected = &self
            .validated
            .as_ref()
            .ok_or_else(|| invalid("project has not been checked"))?
            .files;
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
        let root = self.checked_root()?;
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
pub(super) fn install_new(root: &Path, destination: &Path) -> io::Result<()> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    renameat_with(CWD, root, CWD, destination, RenameFlags::NOREPLACE)?;
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(super) fn install_new(_root: &Path, _destination: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "atomic project creation requires macOS or Linux",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ui_library(module_count: usize) -> Snapshot {
        let mut snapshot = Snapshot {
            package: "ui.egui.document_tabs_000000@0.1.0".into(),
            parameters: Vec::new(),
            composition: Vec::new(),
            modules: BTreeMap::new(),
            checks: BTreeSet::new(),
            pending_review: BTreeSet::new(),
            files: BTreeMap::new(),
        };
        for index in 0..module_count {
            let name = format!("document_tabs_{index:06}");
            let pin = format!("ui.egui.{name}@0.1.0");
            if index > 0 {
                snapshot.parameters.extend(["--with".into(), pin.clone()]);
            }
            snapshot.composition.push(format!("{pin}#default"));
            snapshot.checks.insert(format!("{pin}.contract"));
            snapshot
                .pending_review
                .insert(format!("{pin} appearance in the consuming app"));
            snapshot.modules.insert(pin, "a".repeat(64));
            snapshot
                .files
                .insert(format!("src/{name}.rs"), "b".repeat(64));
        }
        snapshot
    }

    #[test]
    fn a_large_lock_round_trips_without_changing_its_bytes() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("snippets.lock");
        let snapshot = ui_library(1_000);
        let expected = serde_json::to_vec_pretty(&snapshot)?;
        assert!(expected.len() > 64 * 1024);

        snapshot.write(&path)?;
        assert_eq!(fs::read(&path)?, expected);
        let restored = Snapshot::read(&path)?;
        assert_eq!(serde_json::to_vec_pretty(&restored)?, expected);
        Ok(())
    }

    #[test]
    fn the_sampled_ui_record_size_leaves_room_for_a_million_modules() -> io::Result<()> {
        let batch = serde_json::to_vec_pretty(&ui_library(1_000))?;
        let batch_bytes = u64::try_from(batch.len()).expect("sample fits a file length");
        assert!(batch_bytes <= MAX_LOCK_BYTES / 1_000);
        Ok(())
    }

    #[test]
    fn the_lock_limit_is_inclusive() {
        assert!(check_lock_size(512 * 1024 * 1024).is_ok());
        assert!(check_lock_size(512 * 1024 * 1024 + 1).is_err());
    }

    #[test]
    fn file_fingerprints_cover_every_buffer_and_the_final_partial_chunk() -> io::Result<()> {
        let bytes = b"catalog";
        let chunks = BufReader::with_capacity(3, bytes.as_slice());
        assert_eq!(digest(chunks)?, digest(bytes.as_slice())?);
        Ok(())
    }
}
