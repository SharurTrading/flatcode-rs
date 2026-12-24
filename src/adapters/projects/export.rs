//! Render one module and check its relocated imports and tests before delivery.
use std::{
    collections::BTreeSet,
    fmt::Write as _,
    fs,
    io::{self, Write},
    path::Path,
};

use serde::{Deserialize, Serialize};

use super::{
    cache::{Slot, fingerprint},
    examples, files, impact, library, profile, proofs,
    snapshot::{invalid, inventory},
    toolchain::Toolchain,
};
use crate::application::{
    catalog::Item,
    transactions::{Export, ExportKind, Library},
    verification::CheckMode,
};

type Paths = (&'static str, &'static [(usize, bool)]);
const IMPORTS: &[Paths] = include!(concat!(env!("OUT_DIR"), "/catalog_paths.rs"));

struct PrivateIndex {
    pin: &'static str,
    source: &'static str,
    paths: &'static [(usize, bool)],
    api: &'static str,
    caller: Option<&'static str>,
}

fn private_index(pin: &str) -> Option<&'static PrivateIndex> {
    const INDEXES: &[PrivateIndex] = include!(concat!(env!("OUT_DIR"), "/private_indexes.rs"));
    INDEXES.iter().find(|entry| entry.pin == pin)
}

pub(super) fn relocate(pin: &str, helper: bool, private: bool) -> io::Result<String> {
    let (body, paths) = if let Some(index) = private_index(pin).filter(|_| private) {
        (index.source, index.paths)
    } else {
        let paths = IMPORTS
            .binary_search_by_key(&pin, |entry| entry.0)
            .map_or(&[][..], |index| IMPORTS[index].1);
        (library::source(pin)?, paths)
    };
    let mut source = body.to_owned();
    for &(start, test) in paths.iter().rev() {
        let prefix = match (helper, test) {
            (false, false) => "self",
            (true, true) => "super::super",
            _ => "super",
        };
        let end = start.saturating_add("crate".len());
        if source.get(start..end) != Some("crate") {
            return Err(invalid("stale catalog path index"));
        }
        source.replace_range(start..end, prefix);
    }
    Ok(source)
}

fn render(library: &Library, root: &str, private: bool) -> io::Result<(String, BTreeSet<String>)> {
    let mut source = String::new();
    let mut helpers = String::new();
    let mut cases = BTreeSet::new();
    for pin in library.pins() {
        let name = library::module(pin)?;
        let helper = pin != root;
        let (body, example) = examples::portable(&relocate(pin, helper, private)?, name)?;
        let path = if helper {
            writeln!(helpers, "\npub mod {name} {{\n{body}\n}}").map_err(io::Error::other)?;
            format!("submission::{name}")
        } else {
            source = body;
            "submission".to_owned()
        };
        for case in library::contract_cases(&format!("{pin}.contract"))? {
            if let Some((_, suffix)) = case.split_once("::") {
                cases.insert(format!("{path}::{suffix}"));
            } else if !example {
                return Err(invalid(format!("missing caller example for {pin}")));
            }
        }
        if example {
            cases.insert(format!("{path}::tests::caller_example"));
        }
    }
    if !helpers.is_empty() {
        let tests = source
            .find("#[cfg(test)]\nmod tests {")
            .ok_or_else(|| invalid("missing root tests"))?;
        source.insert_str(tests, &helpers);
    }
    Ok((source, cases))
}

fn stage(source: &str, dependencies: &str, caller: Option<&str>) -> io::Result<tempfile::TempDir> {
    let scratch = tempfile::tempdir()?;
    let root = scratch.path();
    fs::write(root.join("rust-toolchain.toml"), files::TOOLCHAIN)?;
    fs::write(root.join("Cargo.lock"), files::DEPENDENCIES)?;
    fs::write(
        root.join("Cargo.toml"),
        format!(
            "[package]\nname = \"candidate\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[workspace]\n[dependencies]\n{dependencies}\n"
        ),
    )?;
    fs::create_dir(root.join("src"))?;
    fs::write(
        root.join("src/lib.rs"),
        caller.unwrap_or("pub mod submission;\n"),
    )?;
    if caller.is_some() {
        // An integration test links the ordinary library, with test-only inspectors absent.
        fs::create_dir(root.join("tests"))?;
        fs::write(
            root.join("tests/private.rs"),
            "#[test]\nfn private_index_returns_matching_ids() { assert_eq!(candidate::selected_ids(), [2]); }\n",
        )?;
    }
    fs::write(root.join("src/submission.rs"), source)?;
    Ok(scratch)
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Execution {
    tests: BTreeSet<String>,
    doctests: BTreeSet<String>,
    doc_suite_passed: bool,
}

impl Execution {
    fn covers(&self, required: &BTreeSet<String>) -> bool {
        self.doc_suite_passed && !required.is_empty() && required.is_subset(&self.tests)
    }
}

pub(super) fn passed(tests: &str) -> io::Result<BTreeSet<String>> {
    if tests.contains(" ... ignored") {
        return Err(invalid("export ignored a test"));
    }
    Ok(tests
        .lines()
        .filter_map(|line| line.strip_prefix("test ")?.strip_suffix(" ... ok"))
        .map(str::to_owned)
        .collect())
}

fn check(tools: &Toolchain<'_>, cases: &BTreeSet<String>) -> io::Result<Execution> {
    let tests = tools.cargo(&[
        "test",
        "--frozen",
        "--all-targets",
        "--jobs",
        "3",
        "--",
        "--format=pretty",
    ])?;
    let tests = passed(&tests)?;
    if cases.is_empty() || !cases.is_subset(&tests) {
        return Err(invalid("export did not run every required test"));
    }
    let doctests = tools.cargo(&[
        "test",
        "--frozen",
        "--doc",
        "--jobs",
        "3",
        "--",
        "--format=pretty",
    ])?;
    Ok(Execution {
        tests,
        doctests: passed(&doctests)?,
        doc_suite_passed: true,
    })
}

fn validate(
    library: &Library,
    pin: &str,
    root: &Path,
    cases: &BTreeSet<String>,
    tools: &Toolchain<'_>,
    slot: Option<&mut Slot>,
) -> io::Result<bool> {
    let Some(slot) = slot else {
        check(tools, cases)?;
        return Ok(false);
    };
    let observe = || {
        fingerprint(&(
            impact::context()?,
            pin,
            library::fingerprints(library.pins())?,
            cases,
            profile::export(root, tools)?,
            inventory(root)?,
        ))
    };
    let inputs = observe()?;
    if let Some(bytes) = slot.load(&inputs)?
        && let Ok(results) = serde_json::from_slice::<Execution>(&bytes)
        && results.covers(cases)
    {
        slot.commit(&inputs, &bytes)?;
        return Ok(true);
    }
    slot.invalidate();
    let results = check(tools, cases)?;
    if observe()? != inputs {
        return Err(invalid("export inputs changed during validation"));
    }
    slot.commit(&inputs, &serde_json::to_vec(&results)?)?;
    Ok(false)
}

// Only conventional source paths tell us where a sibling module can import the item.
fn module_hint(path: &Path, binding: &str, private: bool) -> Option<String> {
    let relative = path.strip_prefix("src").ok()?;
    let parent = relative.parent()?;
    let module = relative.file_stem()?.to_str()?;
    if !library::is_module_name(module)
        || !parent
            .iter()
            .all(|part| part.to_str().is_some_and(library::is_module_name))
    {
        return None;
    }
    let scope = if parent.as_os_str().is_empty() {
        "crate"
    } else {
        "super"
    };
    let (_, item) = binding.rsplit_once("::")?;
    let visibility = if private {
        String::new()
    } else {
        format!(" (pub mod {module}; only for public API)")
    };
    Some(format!(
        "Parent: mod {module};{visibility}\nSibling: use {scope}::{module}::{item}\n"
    ))
}

fn export_slot(library: &Library, pin: &str, kind: ExportKind) -> io::Result<Option<Slot>> {
    let mode = match kind {
        ExportKind::PrivateSource | ExportKind::Specification => return Ok(None),
        ExportKind::Source | ExportKind::AutomaticSource => CheckMode::Fresh,
        ExportKind::ReuseSource => CheckMode::Reuse,
    };
    let pins = library.pins().collect::<BTreeSet<_>>();
    let selection = fingerprint(&(pin, pins))?;
    let slot = Slot::open("export-v1", &selection, mode);
    match mode {
        // Default get also works where the optional development cache is inaccessible.
        CheckMode::Fresh => Ok(slot.ok().flatten()),
        CheckMode::Reuse => slot,
    }
}

fn standalone(
    library: &Library,
    pin: &str,
    kind: ExportKind,
    path: Option<&Path>,
) -> io::Result<(String, String)> {
    let kind = if kind == ExportKind::AutomaticSource
        && private_index(pin).is_some_and(|index| index.caller.is_some())
    {
        ExportKind::PrivateSource
    } else {
        kind
    };
    let (caller, api) = if kind == ExportKind::PrivateSource {
        let Some(PrivateIndex {
            caller: Some(caller),
            api,
            ..
        }) = private_index(pin)
        else {
            return Err(invalid(
                "--private supports record indexes and term scores only",
            ));
        };
        (Some(*caller), (*api).to_owned())
    } else {
        (None, library::caller_api(library, pin)?)
    };
    let private = caller.is_some();
    let mut slot = export_slot(library, pin, kind)?;
    let cache = if kind == ExportKind::ReuseSource {
        profile::execution_path()?;
        Some(
            slot.as_mut()
                .ok_or_else(|| invalid("missing export evidence slot"))?,
        )
    } else {
        None
    };
    let (source, mut cases) = render(library, pin, private)?;
    let bundled = cases.len();
    if private {
        cases.insert("private_index_returns_matching_ids".into());
    }
    let deps = library::dependencies(library.pins())
        .into_iter()
        .collect::<Vec<_>>()
        .join("\n");
    let stage = stage(&source, &deps, caller)?;
    let root = stage.path();
    let tools = Toolchain::open(root)?;
    tools.cargo(&["tree", "--offline", "--depth", "0"])?;
    tools.cargo(&["fmt", "--all"])?;
    let formatted = fs::read_to_string(root.join("src/submission.rs"))?;
    if private {
        tools.cargo(&[
            "clippy",
            "--frozen",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ])?;
    }
    let reused = validate(library, pin, root, &cases, &tools, cache)?;
    let item = Item::lookup(pin).ok_or_else(|| invalid("missing component contract"))?;
    let assumption = item
        .assumption
        .replace(&format!("app_components::{}::", library::module(pin)?), "")
        .replace("app_components::", "");
    let status = if private {
        "private module, caller test and Clippy passed. Use --full for the complete API"
    } else if reused {
        "reused local evidence"
    } else {
        "checked"
    };
    let hint = path
        .and_then(|path| {
            module_hint(
                path,
                item.binding,
                private || kind == ExportKind::AutomaticSource,
            )
        })
        .unwrap_or_default();
    let mut notes = format!(
        "{pin} · {status} · {bundled} tests passed. Keep this file unchanged. Keep inherited checks intact. Preserve lints. Recheck after integration or edits.\n{hint}{api}\n{assumption}",
    );
    write!(notes, "\n{}", item.evidence()).map_err(io::Error::other)?;
    if !deps.is_empty() {
        write!(notes, "\nCargo [dependencies]\n{deps}").map_err(io::Error::other)?;
    }
    if library.pins().any(|id| id.starts_with("ui.egui.")) {
        notes.push_str("\nReview appearance in the application.");
    }
    if library::specification(pin)?.is_some() {
        notes.push_str("\nFormal specification available. Proof not run.");
    }
    Ok((formatted, notes))
}

fn write_new(path: &Path, text: &str) -> io::Result<()> {
    let directory = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(directory)?;
    let mut staged = tempfile::NamedTempFile::new_in(directory)?;
    staged.write_all(text.as_bytes())?;
    staged.as_file().sync_all()?;
    staged
        .persist_noclobber(path)
        .map_err(|error| error.error)?;
    Ok(())
}

pub(super) fn extract(
    library: &Library,
    kind: ExportKind,
    path: Option<&Path>,
) -> io::Result<Export> {
    let pin = library
        .preview_pin()
        .ok_or_else(|| invalid("get requires one component"))?;
    if let Some(path) = path {
        let extension = match kind {
            ExportKind::AutomaticSource
            | ExportKind::Source
            | ExportKind::PrivateSource
            | ExportKind::ReuseSource => "rs",
            ExportKind::Specification => "verus",
        };
        if path.extension().is_none_or(|ext| ext != extension) {
            return Err(invalid(format!("expected a new .{extension} file")));
        }
        match path.symlink_metadata() {
            Ok(_) => {
                return Err(invalid(
                    "destination already exists. Choose a new file for --out",
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    let (contents, notes) = match kind {
        ExportKind::AutomaticSource
        | ExportKind::Source
        | ExportKind::PrivateSource
        | ExportKind::ReuseSource => standalone(library, pin, kind, path)?,
        ExportKind::Specification => {
            let spec = library::specification(pin)?
                .ok_or_else(|| invalid(format!("no formal specification for {pin}")))?;
            (
                proofs::unit(library::source(pin)?, spec)?,
                format!("{pin} · Verus source only. Proof not run."),
            )
        }
    };
    let source = if let Some(path) = path {
        write_new(path, &contents)?;
        None
    } else {
        Some(contents)
    };
    Ok(Export { source, notes })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ambiguous_destinations_get_no_import_suggestion() {
        for path in [
            "queue.rs",
            "src/bin/orders.rs",
            "src/lib.rs",
            "src/main.rs",
            "src/async/tasks.rs",
            "src/sales/mod.rs",
            "src/../orders.rs",
            "src/order-items.rs",
            "src/orders.extra.rs",
        ] {
            assert!(
                module_hint(Path::new(path), "use app_components::queue::Queue;", false).is_none(),
                "{path}"
            );
        }
    }
}
