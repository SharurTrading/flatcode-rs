use std::fmt::Write as _;
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    ffi::OsStr,
    fmt,
    fs::{self, File, Metadata, Permissions},
    io::{self, Write},
    path::{Component, Path, PathBuf},
};

use super::index::Outline;
use serde::{Deserialize, Deserializer, Serialize, de};
use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;

const STATE: &str = ".flatcode.json";
const VERSION: u32 = 2;

#[derive(Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: u32,
    #[serde(deserialize_with = "unique_hashes")]
    managed: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    console_digest: Option<String>,
    seeds: Vec<String>,
    outline: Outline,
}

fn unique_hashes<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, String>, D::Error> {
    struct Hashes;
    impl<'de> de::Visitor<'de> for Hashes {
        type Value = BTreeMap<String, String>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a map of unique managed file paths and hashes")
        }

        fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut hashes = BTreeMap::new();
            while let Some((path, hash)) = map.next_entry()? {
                if hashes.insert(path, hash).is_some() {
                    return Err(de::Error::custom("duplicate managed path"));
                }
            }
            Ok(hashes)
        }
    }
    deserializer.deserialize_map(Hashes)
}

struct Original {
    bytes: Vec<u8>,
    permissions: Permissions,
}

struct Change<'a> {
    before: Option<Original>,
    after: Option<Cow<'a, [u8]>>,
}

type Changes<'a> = BTreeMap<String, Change<'a>>;

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

pub(super) fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .map(|byte| format!("{byte:02x}"))
        .join("")
}

pub(super) fn validate_name(name: &str) -> io::Result<()> {
    if name.split('/').any(|part| {
        part.is_empty()
            || matches!(part, "." | "..")
            || part.eq_ignore_ascii_case(".git")
            || part.eq_ignore_ascii_case(STATE)
    }) || name.contains(['\\', ':'])
        || name.chars().any(char::is_control)
        || Path::new(name)
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(invalid(format!("invalid blueprint path {name:?}")));
    }
    Ok(())
}

fn validate_paths(paths: BTreeSet<&str>) -> io::Result<()> {
    let mut spellings = BTreeMap::new();
    let folded: BTreeSet<_> = paths.iter().map(|path| path.to_lowercase()).collect();
    for path in paths {
        validate_name(path)?;
        for prefix in path.match_indices('/').map(|(index, _)| &path[..index]) {
            if folded.contains(&prefix.to_lowercase()) {
                return Err(invalid(format!("overlapping blueprint path {path}")));
            }
        }
        for prefix in path
            .match_indices('/')
            .map(|(index, _)| &path[..index])
            .chain([path])
        {
            if spellings
                .insert(prefix.to_lowercase(), prefix)
                .is_some_and(|previous| previous != prefix)
            {
                return Err(invalid(format!("ambiguous blueprint path {path}")));
            }
        }
    }
    Ok(())
}

fn metadata(path: &Path) -> io::Result<Option<Metadata>> {
    match path.symlink_metadata() {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) fn directory_exists(path: &Path) -> io::Result<bool> {
    match metadata(path)? {
        Some(info) if info.is_dir() => Ok(true),
        Some(_) => Err(invalid(format!(
            "expected a real directory: {}",
            path.display()
        ))),
        None => Ok(false),
    }
}

// On case-insensitive filesystems an alternate spelling may resolve to an unrelated file.
fn exact_entry(parent: &Path, name: &OsStr) -> io::Result<()> {
    for entry in fs::read_dir(parent)? {
        if entry?.file_name() == name {
            return Ok(());
        }
    }
    Err(invalid(format!(
        "ambiguous filesystem path: {}",
        parent.join(name).display()
    )))
}

fn file_metadata(root: &Path, name: &str) -> io::Result<Option<Metadata>> {
    if !directory_exists(root)? {
        return Ok(None);
    }
    let parent = root
        .parent()
        .ok_or_else(|| invalid("missing project parent"))?;
    exact_entry(
        parent,
        root.file_name()
            .ok_or_else(|| invalid("missing project name"))?,
    )?;
    let mut path = root.to_path_buf();
    let mut components = name.split('/').peekable();
    while let Some(part) = components.next() {
        let next = path.join(part);
        let Some(info) = metadata(&next)? else {
            return Ok(None);
        };
        exact_entry(&path, OsStr::new(part))?;
        if components.peek().is_none() && info.is_file() {
            return Ok(Some(info));
        }
        if !info.is_dir() || components.peek().is_none() {
            return Err(invalid(format!(
                "unexpected filesystem entry: {}",
                next.display()
            )));
        }
        path = next;
    }
    Err(invalid("missing blueprint file path"))
}

fn read_file(root: &Path, name: &str) -> io::Result<Option<Original>> {
    let Some(info) = file_metadata(root, name)? else {
        return Ok(None);
    };
    Ok(Some(Original {
        bytes: fs::read(root.join(name))?,
        permissions: info.permissions(),
    }))
}

fn load_manifest(original: Option<&Original>) -> io::Result<Manifest> {
    let old = match original {
        Some(original) => serde_json::from_slice::<Manifest>(&original.bytes).map_err(|error| {
            invalid(format!(
                "invalid {STATE} ({error}). Generate into a new directory."
            ))
        })?,
        None => Manifest {
            version: VERSION,
            managed: BTreeMap::new(),
            console_digest: None,
            seeds: Vec::new(),
            outline: Outline::default(),
        },
    };
    if old.version != VERSION {
        return Err(invalid(format!(
            "unsupported blueprint manifest version {}. Generate into a new directory.",
            old.version
        )));
    }
    if let Some(name) = old.managed.keys().find(|name| !generated_path(name)) {
        return Err(invalid(format!("unexpected managed path: {name}")));
    }
    Ok(old)
}

// A destination manifest cannot grant permission to prune arbitrary project files.
fn generated_path(path: &str) -> bool {
    match path.split('/').collect::<Vec<_>>().as_slice() {
        ["Cargo.toml" | "Cargo.lock" | "rust-toolchain.toml"]
        | ["src", "lib.rs" | "search.rs" | "scheduled_total.rs"]
        | [
            "src",
            "commands",
            "dispatch.rs" | "session.rs" | "tables.rs",
        ]
        | ["src", .., "mod.rs"]
        | ["benches", "workloads.rs"]
        | ["tests", "blueprint.rs" | "flatcode_modules.rs"] => true,
        ["tests", "scenarios", .., name]
        | [
            "src",
            "services" | "domain" | "ports" | "adapters" | "workflows" | "factories" | "patterns",
            name,
        ] => Path::new(name).extension() == Some(OsStr::new("rs")),
        ["proofs", name] => Path::new(name).extension() == Some(OsStr::new("verus")),
        _ => false,
    }
}

pub(super) fn project_bytes(root: &Path, name: &str) -> io::Result<Option<Vec<u8>>> {
    Ok(read_file(root, name)?.map(|f| f.bytes))
}

type Inventory = (BTreeMap<String, String>, Outline);

pub(super) fn inventory(root: &Path) -> io::Result<Option<Inventory>> {
    let Some(original) = read_file(root, STATE)? else {
        return Ok(None);
    };
    let manifest = load_manifest(Some(&original))?;
    validate_paths(manifest.managed.keys().map(String::as_str).collect())?;
    // Index the driver as read-only without granting the manifest permission to prune main.
    let mut hashes = manifest.managed;
    if let Some(hash) = manifest.console_digest {
        hashes.insert("src/main.rs".into(), hash);
    }
    Ok(Some((hashes, manifest.outline)))
}

fn check_application_files(
    root: &Path,
    project: &super::render::Project,
    historical: &BTreeSet<&str>,
    old: &Manifest,
) -> io::Result<()> {
    if project.fixed_console {
        let main = "src/main.rs";
        if let Some(existing) = read_file(root, main)? {
            if existing.bytes != project.seeds[main] {
                return Err(invalid("console entry point differs from architect plan"));
            }
        } else if historical.contains(main) {
            return Err(invalid("restore missing console entry point"));
        }
    }
    for path in &project.exports {
        let stem = path.trim_end_matches(".rs");
        let folder = format!("{stem}/mod.rs");
        let removed = old.managed.contains_key(&folder) && !project.managed.contains_key(&folder);
        if !removed && file_metadata(root, &folder)?.is_some() {
            return Err(invalid(format!("conflicting module {stem}/mod.rs")));
        }
    }
    // A seed remains user-owned even if deleted or no longer present in the blueprint.
    for path in historical
        .iter()
        .filter(|path| project.seeds.contains_key(**path))
    {
        if file_metadata(root, path)?.is_some() {
            continue;
        }
        if project.exports.contains(*path) {
            return Err(invalid(format!(
                "restore missing library export {path} or remove its binding"
            )));
        }
        if path.starts_with("src/policies/") {
            return Err(invalid(format!(
                "restore missing business policy {path} or remove its binding"
            )));
        }
    }
    Ok(())
}

fn placement_changes(root: &Path, placed: super::relocate::Placed) -> io::Result<Changes<'static>> {
    let retired = placed.retired.into_iter().map(|path| (path, None));
    placed
        .files
        .into_iter()
        .map(|(path, bytes)| (path, Some(Cow::Owned(bytes))))
        .chain(retired)
        .map(|(path, after)| {
            let before = read_file(root, &path)?;
            Ok((path, Change { before, after }))
        })
        .collect()
}

fn plan<'a>(
    root: &Path,
    project: &'a super::render::Project,
    outline: &Outline,
) -> io::Result<Changes<'a>> {
    let files = &project.managed;
    let seeds = &project.seeds;
    let original = read_file(root, STATE)?;
    let old = load_manifest(original.as_ref())?;
    let mut historical: BTreeSet<&str> = old.seeds.iter().map(String::as_str).collect();
    if historical.len() != old.seeds.len() {
        return Err(invalid("duplicate seed path"));
    }
    validate_paths(
        old.managed
            .keys()
            .chain(files.keys())
            .chain(seeds.keys())
            .chain(&old.seeds)
            .map(String::as_str)
            .collect(),
    )?;
    if old
        .managed
        .keys()
        .chain(files.keys())
        .any(|path| historical.contains(path.as_str()) || seeds.contains_key(path))
    {
        return Err(invalid("a seed path cannot be managed"));
    }

    let placed = super::relocate::place(root, project, &historical)?;
    let mut changes = BTreeMap::new();
    for (path, recorded) in &old.managed {
        let existing = read_file(root, path)?
            .ok_or_else(|| invalid(format!("managed file missing: {path}")))?;
        if digest(&existing.bytes) != *recorded {
            return Err(invalid(format!("managed file changed: {path}")));
        }
        let next = files.get(path).map(Vec::as_slice);
        if next != Some(existing.bytes.as_slice()) {
            changes.insert(
                path.clone(),
                Change {
                    before: Some(existing),
                    after: next.map(Cow::Borrowed),
                },
            );
        }
    }
    for (path, bytes) in files
        .iter()
        .filter(|(path, _)| !old.managed.contains_key(*path))
        .chain(
            seeds
                .iter()
                .filter(|(path, _)| !historical.contains(path.as_str())),
        )
    {
        if file_metadata(root, path)?.is_some() {
            return Err(invalid(format!("untracked file collision: {path}")));
        }
        changes.insert(
            path.clone(),
            Change {
                before: None,
                after: Some(Cow::Borrowed(bytes)),
            },
        );
    }
    historical.retain(|path| !placed.retired.contains(*path));
    changes.extend(placement_changes(root, placed)?);
    check_application_files(root, project, &historical, &old)?;
    let next = Manifest {
        outline: outline.clone(),
        version: VERSION,
        managed: files
            .iter()
            .map(|(path, bytes)| (path.clone(), digest(bytes)))
            .collect(),
        console_digest: project.fixed_console.then(|| digest(&seeds["src/main.rs"])),
        seeds: historical
            .into_iter()
            .chain(seeds.keys().map(String::as_str))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(str::to_owned)
            .collect(),
    };
    if original.is_none() || old != next {
        let mut bytes = serde_json::to_vec_pretty(&next)?;
        bytes.push(b'\n');
        changes.insert(
            STATE.into(),
            Change {
                before: original,
                after: Some(Cow::Owned(bytes)),
            },
        );
    }
    Ok(changes)
}

#[derive(Default)]
pub(super) struct Report {
    pub paths: String,
    pub changed: BTreeSet<String>,
    pub initial: bool,
    pub added_policy: bool,
    pub removed_pattern: bool,
}

fn display(changes: &Changes<'_>) -> Report {
    let mut report = Report::default();
    if changes.is_empty() {
        report.paths.push_str("no changes\n");
    }
    for (path, change) in changes {
        report.changed.insert(path.clone());
        let kind = match (&change.before, &change.after) {
            (None, _) => {
                report.initial |= path == STATE;
                report.added_policy |= path.starts_with("src/policies/");
                "add"
            }
            (Some(_), None) => {
                report.removed_pattern |= path.starts_with("src/patterns/");
                "remove"
            }
            (Some(_), Some(_)) => "update",
        };
        let _ = writeln!(report.paths, "{kind} {path}");
    }
    report
}

fn require_match(root: &Path, name: &str, expected: Option<&[u8]>) -> io::Result<()> {
    let actual = read_file(root, name)?;
    if actual.as_ref().map(|file| file.bytes.as_slice()) != expected {
        return Err(invalid(format!(
            "file changed during blueprint application: {name}"
        )));
    }
    Ok(())
}

pub(super) fn replace_source(
    root: &Path,
    name: &str,
    expected: &str,
    updated: &str,
) -> io::Result<()> {
    let permissions = file_metadata(root, name)?
        .ok_or_else(|| invalid("missing source"))?
        .permissions();
    if permissions.readonly() {
        return Err(invalid("read-only source"));
    }
    write_file(
        root,
        name,
        Some(expected.as_bytes()),
        Some(updated.as_bytes()),
        Some(&permissions),
    )
}

fn write_file(
    root: &Path,
    name: &str,
    expected: Option<&[u8]>,
    bytes: Option<&[u8]>,
    permissions: Option<&Permissions>,
) -> io::Result<()> {
    require_match(root, name, expected)?;
    let path = root.join(name);
    let Some(bytes) = bytes else {
        return fs::remove_file(path);
    };
    let parent = path
        .parent()
        .ok_or_else(|| invalid("missing file directory"))?;
    let mut staged = NamedTempFile::new_in(parent)?;
    staged.write_all(bytes)?;
    if let Some(permissions) = permissions {
        staged.as_file().set_permissions(permissions.clone())?;
    }
    staged.as_file().sync_all()?;
    require_match(root, name, expected)?;
    if expected.is_some() {
        staged.persist(path).map_err(|error| error.error)?;
    } else {
        staged
            .persist_noclobber(path)
            .map_err(|error| error.error)?;
    }
    Ok(())
}

fn ensure_directory(anchor: &Path, path: &Path, created: &mut Vec<PathBuf>) -> io::Result<()> {
    if !directory_exists(anchor)? {
        return Err(invalid("missing locked project ancestor"));
    }
    let mut current = anchor.to_path_buf();
    for component in path
        .strip_prefix(anchor)
        .map_err(io::Error::other)?
        .components()
    {
        let Component::Normal(name) = component else {
            return Err(invalid("invalid directory path"));
        };
        let next = current.join(name);
        if !directory_exists(&next)? {
            match fs::create_dir(&next) {
                Ok(()) => created.push(next.clone()),
                Err(error)
                    if error.kind() == io::ErrorKind::AlreadyExists && directory_exists(&next)? => {
                }
                Err(error) => return Err(error),
            }
        }
        exact_entry(&current, name)?;
        current = next;
    }
    Ok(())
}

fn commit(root: &Path, changes: &Changes<'_>) -> io::Result<()> {
    let anchor = root
        .parent()
        .ok_or_else(|| invalid("missing project parent"))?;
    let mut completed = Vec::new();
    let mut created = Vec::new();
    let result = (|| {
        // Publishing the manifest last leaves old ownership evidence on earlier failures.
        let ordered = changes
            .iter()
            .filter(|(name, _)| name.as_str() != STATE)
            .chain(changes.get_key_value(STATE));
        for (name, change) in ordered {
            let path = root.join(name);
            ensure_directory(
                anchor,
                path.parent()
                    .ok_or_else(|| invalid("missing file directory"))?,
                &mut created,
            )?;
            write_file(
                root,
                name,
                change.before.as_ref().map(|file| file.bytes.as_slice()),
                change.after.as_deref(),
                change.before.as_ref().map(|file| &file.permissions),
            )?;
            completed.push((name, change));
        }
        Ok(())
    })();
    if let Err(error) = result {
        let mut failures = Vec::new();
        for (name, change) in completed.into_iter().rev() {
            if let Err(error) = write_file(
                root,
                name,
                change.after.as_deref(),
                change.before.as_ref().map(|file| file.bytes.as_slice()),
                change.before.as_ref().map(|file| &file.permissions),
            ) {
                failures.push(format!("{name}: {error}"));
            }
        }
        for directory in created.into_iter().rev() {
            if let Err(error) = fs::remove_dir(&directory) {
                failures.push(format!("{}: {error}", directory.display()));
            }
        }
        if !failures.is_empty() {
            return Err(io::Error::other(format!(
                "{error}; rollback incomplete: {}",
                failures.join("; ")
            )));
        }
        return Err(error);
    }
    Ok(())
}

fn location(root: &Path) -> io::Result<(PathBuf, PathBuf)> {
    let root = std::path::absolute(root)?;
    let parent = root
        .parent()
        .ok_or_else(|| invalid("missing project parent"))?;
    let name = root
        .file_name()
        .ok_or_else(|| invalid("missing project directory name"))?;
    for ancestor in parent.ancestors() {
        if metadata(ancestor)?.is_some() {
            let existing = ancestor.canonicalize()?;
            let remaining = parent.strip_prefix(ancestor).map_err(io::Error::other)?;
            if remaining
                .components()
                .any(|part| !matches!(part, Component::Normal(_)))
            {
                return Err(invalid("invalid project parent directory"));
            }
            return Ok((existing.join(remaining).join(name), existing));
        }
    }
    Err(invalid("missing existing project ancestor"))
}

pub(super) fn lock(directory: &Path) -> io::Result<File> {
    if !directory_exists(directory)? {
        return Err(invalid("missing blueprint lock directory"));
    }
    let lock = File::open(directory)?;
    lock.lock()?;
    Ok(lock)
}

/// Plan or apply changes while preserving unowned user files.
pub(super) fn apply(
    root: &Path,
    project: &super::render::Project,
    outline: &Outline,
    preview: bool,
) -> io::Result<Report> {
    let (root, existing) = location(root)?;
    let _lock = lock(&existing)?;
    let parent = root
        .parent()
        .ok_or_else(|| invalid("missing project parent"))?;
    if parent == existing || (preview && !directory_exists(parent)?) {
        let changes = plan(&root, project, outline)?;
        if !preview {
            commit(&root, &changes)?;
        }
        return Ok(display(&changes));
    }
    // A nested destination may lack its parent. Replan once its stable lock exists.
    if !preview {
        plan(&root, project, outline)?;
        ensure_directory(&existing, parent, &mut Vec::new())?;
    }
    let _parent_lock = lock(parent)?;
    let changes = plan(&root, project, outline)?;
    if !preview {
        commit(&root, &changes)?;
    }
    Ok(display(&changes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(
        root: &Path,
        files: &super::super::render::Files,
        seeds: &super::super::render::Files,
        preview: bool,
    ) -> io::Result<Report> {
        let project = super::super::render::Project {
            managed: files.clone(),
            seeds: seeds.clone(),
            ..Default::default()
        };
        super::apply(root, &project, &Outline::default(), preview)
    }

    fn files(values: &[(&str, &str)]) -> BTreeMap<String, Vec<u8>> {
        values
            .iter()
            .map(|(path, bytes)| ((*path).into(), bytes.as_bytes().to_vec()))
            .collect()
    }

    #[test]
    fn preview_increment_and_seed_history() -> io::Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().join("project");
        let initial = files(&[
            ("src/services/old.rs", "old"),
            ("src/services/keep.rs", "same"),
        ]);
        let seeds = files(&[("src/business.rs", "first")]);
        assert!(
            apply(&root, &initial, &seeds, true)?
                .paths
                .contains("add src/services/old.rs")
        );
        assert!(!root.exists());
        apply(&root, &initial, &seeds, false)?;
        fs::write(root.join("notes"), "unowned")?;
        fs::write(root.join("src/business.rs"), "custom")?;
        let next = files(&[
            ("src/services/new.rs", "new"),
            ("src/services/keep.rs", "same"),
        ]);
        assert!(
            apply(&root, &next, &files(&[]), false)?
                .paths
                .contains("remove src/services/old.rs")
        );
        assert_eq!(fs::read_to_string(root.join("notes"))?, "unowned");
        assert_eq!(fs::read_to_string(root.join("src/business.rs"))?, "custom");
        assert_eq!(apply(&root, &next, &seeds, false)?.paths, "no changes\n");
        fs::remove_file(root.join("src/business.rs"))?;
        apply(&root, &next, &seeds, false)?;
        assert!(!root.join("src/business.rs").exists());
        assert!(apply(&root, &seeds, &files(&[]), false).is_err());
        Ok(())
    }

    #[test]
    fn conflicts_leave_previous_files_and_manifest() -> io::Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().join("project");
        let initial = files(&[
            ("src/services/a.rs", "old"),
            ("src/services/stale.rs", "old"),
        ]);
        let next = files(&[
            ("src/services/a.rs", "updated"),
            ("src/services/new.rs", "new"),
        ]);
        let empty = files(&[]);
        apply(&root, &initial, &empty, false)?;
        let manifest = fs::read(root.join(STATE))?;
        fs::write(root.join("src/services/stale.rs"), "user edit")?;
        assert!(apply(&root, &next, &empty, false).is_err());
        fs::write(root.join("src/services/stale.rs"), "old")?;
        fs::write(root.join("src/services/new.rs"), "untracked")?;
        assert!(apply(&root, &next, &empty, false).is_err());
        assert_eq!(fs::read(root.join(STATE))?, manifest);
        assert_eq!(fs::read_to_string(root.join("src/services/a.rs"))?, "old");
        assert_eq!(
            fs::read_to_string(root.join("src/services/new.rs"))?,
            "untracked"
        );
        assert!(root.join("src/services/stale.rs").exists());
        Ok(())
    }

    #[test]
    fn invalid_paths_and_manifests_fail_preflight() -> io::Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().join("project");
        let empty = files(&[]);
        assert!(apply(&root, &files(&[("../outside", "bad")]), &empty, false).is_err());
        assert!(
            apply(
                &root,
                &files(&[("dir/a", "one"), ("Dir/b", "two")]),
                &empty,
                true
            )
            .is_err()
        );
        assert!(!root.exists());
        fs::create_dir(&root)?;
        fs::write(
            root.join(STATE),
            br#"{"version":2,"managed":{"src/lib.rs":"one","src/lib.rs":"two"},"seeds":[],"outline":{"project":"sample","files":{}}}"#,
        )?;
        assert!(
            apply(&root, &empty, &empty, false)
                .err()
                .is_some_and(|error| error.to_string().contains("duplicate managed path"))
        );
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_module_directories_cannot_redirect_a_write() -> io::Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().join("project");
        let outside = tmp.path().join("external");
        fs::create_dir(&root)?;
        fs::create_dir(&outside)?;
        std::os::unix::fs::symlink(&outside, root.join("src"))?;
        let modules = files(&[("src/lib.rs", "new source")]);
        assert!(apply(&root, &modules, &files(&[]), false).is_err());
        assert!(!outside.join("lib.rs").exists());
        assert!(!root.join(STATE).exists());
        Ok(())
    }

    #[test]
    fn the_manifest_cannot_claim_business_files() -> io::Result<()> {
        let root = tempfile::tempdir()?;
        let name = "src/main.rs";
        fs::create_dir(root.path().join("src"))?;
        fs::write(root.path().join(name), "business")?;
        let state = Manifest {
            version: VERSION,
            managed: BTreeMap::from([(name.into(), digest(b"business"))]),
            console_digest: None,
            seeds: vec![],
            outline: Outline::default(),
        };
        fs::write(root.path().join(STATE), serde_json::to_vec(&state)?)?;
        let empty = files(&[]);
        assert!(apply(root.path(), &empty, &empty, false).is_err());
        assert_eq!(fs::read_to_string(root.path().join(name))?, "business");
        Ok(())
    }
}
