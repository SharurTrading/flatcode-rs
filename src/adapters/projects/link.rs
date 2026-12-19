use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
};

use serde::Deserialize;
use tempfile::NamedTempFile;
use toml_edit::{Array, DocumentMut, InlineTable, Item, Table, Value};

use super::snapshot::{LocalProjects, StagedProject, install_new, invalid, run};
use crate::application::transactions::{Build, ProjectStore, ProjectTools};

const MANIFEST: &str = "Cargo.toml";
const PARTS: &str = "flatcode_parts";
const CRATE: &str = "app_components";

struct Manifest {
    path: PathBuf,
    original: String,
    document: DocumentMut,
}

#[derive(Deserialize)]
struct Workspace {
    workspace_root: PathBuf,
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    manifest_path: PathBuf,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct Dependency {
    name: String,
    rename: Option<String>,
    path: Option<PathBuf>,
}

impl Workspace {
    fn discover(current: &Path) -> io::Result<PathBuf> {
        // Ask Cargo to expand inherited dependencies and aliases without resolving
        // or downloading the caller's dependency graph.
        let metadata = run(Command::new("cargo").args([
            "metadata",
            "--offline",
            "--no-deps",
            "--format-version",
            "1",
        ]))?;
        let workspace: Self = serde_json::from_str(&metadata)?;
        let library = workspace.workspace_root.join(PARTS);
        let manifest = current.join(MANIFEST);
        for package in workspace.packages {
            if package.name == CRATE {
                return Err(invalid("app_components is already defined by the caller"));
            }
            for dependency in package.dependencies {
                let binding = dependency.rename.as_deref().unwrap_or(&dependency.name);
                let requesting = package.manifest_path == manifest;
                let same_library = dependency.path.as_ref() == Some(&library);
                let import_conflict = requesting && matches!(binding, CRATE | "app-components");
                // The lockfile cannot distinguish same-version path packages. A member
                // also cannot use the same package with two different import names.
                let path_conflict = dependency.name == CRATE && dependency.path.is_some();
                let reusable = same_library && (!requesting || binding == CRATE);
                if (import_conflict || path_conflict) && !reusable {
                    return Err(invalid("app_components is already defined by the caller"));
                }
            }
        }
        Ok(workspace.workspace_root)
    }
}

impl Manifest {
    fn read(path: PathBuf) -> io::Result<Self> {
        if !path.symlink_metadata()?.is_file() {
            return Err(invalid("expected a regular Cargo.toml"));
        }
        let original = fs::read_to_string(&path)?;
        let document = original.parse().map_err(io::Error::other)?;
        Ok(Self {
            path,
            original,
            document,
        })
    }

    fn dependency(&mut self, path: &str) -> io::Result<bool> {
        let deps = self
            .document
            .entry("dependencies")
            .or_insert(Item::Table(Table::new()))
            .as_table_like_mut()
            .ok_or_else(|| invalid("expected a dependencies table"))?;
        if let Some(dependency) = deps.get(CRATE) {
            if dependency.get("path").and_then(Item::as_str) == Some(path)
                && dependency
                    .as_table_like()
                    .is_some_and(|table| table.len() == 1)
            {
                return Ok(true);
            }
            return Err(invalid("app_components is already defined by the caller"));
        }
        let mut dependency = InlineTable::new();
        dependency.insert("path", Value::from(path));
        deps.insert(CRATE, Item::Value(Value::InlineTable(dependency)));
        Ok(false)
    }

    fn exclude_library(&mut self) -> io::Result<bool> {
        let Some(workspace) = self.document.get_mut("workspace") else {
            return Ok(false);
        };
        let excluded = workspace
            .as_table_mut()
            .ok_or_else(|| invalid("expected a workspace table"))?
            .entry("exclude")
            .or_insert(Item::Value(Value::Array(Array::new())))
            .as_array_mut()
            .ok_or_else(|| invalid("expected a workspace exclude list"))?;
        if excluded.iter().any(|entry| entry.as_str() == Some(PARTS)) {
            return Ok(true);
        }
        excluded.push(PARTS);
        Ok(false)
    }

    fn replace(&self, expected: &str, text: &str) -> io::Result<()> {
        if expected == text {
            return Ok(());
        }
        let mut updated = NamedTempFile::new_in(
            self.path
                .parent()
                .ok_or_else(|| invalid("missing package directory"))?,
        )?;
        updated
            .as_file()
            .set_permissions(self.path.metadata()?.permissions())?;
        updated.write_all(text.as_bytes())?;
        updated.as_file().sync_all()?;
        if !self.path.symlink_metadata()?.is_file() || fs::read_to_string(&self.path)? != expected {
            return Err(invalid("Cargo.toml changed during validation"));
        }
        updated.persist(&self.path).map_err(|error| error.error)?;
        Ok(())
    }
}

/// One checked library per workspace, even when different members request it.
pub(super) struct Link {
    directory: String,
    existing: bool,
    manifests: Vec<Manifest>,
    _lock: fs::File,
}

impl Link {
    pub(super) fn open() -> io::Result<Self> {
        let current = env::current_dir()?;
        let mut package = Manifest::read(current.join(MANIFEST))?;
        if package
            .document
            .get("package")
            .and_then(Item::as_table)
            .is_none()
        {
            return Err(invalid("run flatcode-dev add from a Rust package"));
        }
        let root = Workspace::discover(&current)?;
        let path = root.join(MANIFEST);
        let depth = current
            .strip_prefix(&root)
            .map_err(|_| invalid("package outside workspace"))?
            .components()
            .count();
        let lock = fs::File::open(&path)?;
        lock.try_lock().map_err(io::Error::other)?;
        let directory = format!("{}{PARTS}", "../".repeat(depth));
        let linked = package.dependency(&directory)?;
        let mut manifests = Vec::new();
        let shared = if depth == 0 {
            package.exclude_library()?
        } else {
            let mut workspace = Manifest::read(path)?;
            let excluded = workspace.exclude_library()?;
            if !excluded {
                manifests.push(workspace);
            }
            excluded
        };
        if !linked || (depth == 0 && !shared && package.document.contains_key("workspace")) {
            manifests.push(package);
        }
        let existing = linked || (shared && Path::new(&directory).try_exists()?);
        Ok(Self {
            directory,
            existing,
            manifests,
            _lock: lock,
        })
    }

    pub(super) fn attached(&self) -> io::Result<Option<Build>> {
        if self.existing {
            return LocalProjects.load(&self.directory).map(Some);
        }
        LocalProjects.check_destination(&self.directory)?;
        Ok(None)
    }

    pub(super) fn connect(
        &self,
        previous: Option<&StagedProject>,
        stage: Option<StagedProject>,
    ) -> io::Result<()> {
        if previous.is_some() != self.existing {
            return Err(invalid("dependency changed during validation"));
        }
        if let Some(old) = previous {
            old.compare(&self.directory)?;
        }
        let mut written: Vec<&Manifest> = Vec::new();
        let result = (|| {
            for manifest in &self.manifests {
                manifest.replace(&manifest.original, &manifest.document.to_string())?;
                written.push(manifest);
            }
            match (stage, previous) {
                (None, Some(_)) => Ok(()),
                (Some(next), Some(old)) => replace_checked(next, old, &self.directory),
                (Some(next), None) => install_new(next.checked_root()?, Path::new(&self.directory)),
                (None, None) => Err(invalid("missing validated library")),
            }
        })();
        if result.is_err() {
            for manifest in written.into_iter().rev() {
                manifest.replace(&manifest.document.to_string(), &manifest.original)?;
            }
        }
        result
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn replace_checked(stage: StagedProject, previous: &StagedProject, path: &str) -> io::Result<()> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};

    let root = stage.checked_root()?;
    let exchange = || renameat_with(CWD, root, CWD, path, RenameFlags::EXCHANGE);
    exchange()?;
    // Inspect the displaced tree before its temporary directory can be dropped.
    if let Err(error) = previous.check_displaced(root) {
        if exchange().is_err() {
            let saved = stage.preserve();
            return Err(invalid(format!(
                "restore failed, original retained at {}",
                saved.display()
            )));
        }
        return Err(error);
    }
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn replace_checked(
    _stage: StagedProject,
    _previous: &StagedProject,
    _path: &str,
) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "atomic project updates require macOS or Linux",
    ))
}
