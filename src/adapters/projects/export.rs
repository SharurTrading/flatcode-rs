//! Render one module and check its relocated imports and tests before delivery.
use std::{
    collections::BTreeSet,
    fmt::Write as _,
    fs,
    io::{self, Write},
    path::Path,
};

use super::{examples, files, library, proofs, snapshot::invalid, toolchain::Toolchain};
use crate::application::{
    catalog::Item,
    transactions::{Export, ExportKind, Library},
};

type Paths = (&'static str, &'static [(usize, bool)]);
const IMPORTS: &[Paths] = include!(concat!(env!("OUT_DIR"), "/catalog_paths.rs"));

fn relocate(pin: &str, helper: bool) -> io::Result<String> {
    let mut source = library::source(pin)?.to_owned();
    if let Ok(index) = IMPORTS.binary_search_by_key(&pin, |entry| entry.0) {
        for &(start, test) in IMPORTS[index].1.iter().rev() {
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
    }
    Ok(source)
}

fn render(library: &Library, root: &str) -> io::Result<(String, BTreeSet<String>)> {
    let mut source = String::new();
    let mut helpers = String::new();
    let mut cases = BTreeSet::new();
    for pin in library.pins() {
        let name = library::module(pin)?;
        let helper = pin != root;
        let (body, example) = examples::portable(&relocate(pin, helper)?, name)?;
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

fn check(source: &str, dependencies: &str, cases: &BTreeSet<String>) -> io::Result<String> {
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
    fs::write(root.join("src/lib.rs"), "pub mod submission;\n")?;
    let path = root.join("src/submission.rs");
    fs::write(&path, source)?;
    let tools = Toolchain::open(root)?;
    tools.cargo(&["tree", "--offline", "--depth", "0"])?;
    tools.cargo(&["fmt", "--all"])?;
    let formatted = fs::read_to_string(&path)?;
    let tests = tools.cargo(&[
        "test",
        "--frozen",
        "--all-targets",
        "--jobs",
        "3",
        "--",
        "--format=pretty",
    ])?;
    let passed = tests
        .lines()
        .filter_map(|line| line.strip_prefix("test ")?.strip_suffix(" ... ok"))
        .collect::<BTreeSet<_>>();
    if cases.is_empty()
        || tests.contains(" ... ignored")
        || !cases.iter().all(|case| passed.contains(case.as_str()))
    {
        return Err(invalid("export did not run every required test"));
    }
    tools.cargo(&["test", "--frozen", "--doc", "--jobs", "3"])?;
    Ok(formatted)
}

fn standalone(library: &Library, pin: &str) -> io::Result<(String, String)> {
    let (source, cases) = render(library, pin)?;
    let deps = library::dependencies(library)
        .into_iter()
        .collect::<Vec<_>>()
        .join("\n");
    let formatted = check(&source, &deps, &cases)?;
    let item = Item::lookup(pin).ok_or_else(|| invalid("missing component contract"))?;
    let assumption = item
        .assumption
        .replace(&format!("app_components::{}::", library::module(pin)?), "")
        .replace("app_components::", "");
    let mut notes = format!(
        "{pin} · {} tests passed locally. Recheck after integration or edits.\n{}\n{assumption}",
        cases.len(),
        item.interface
    );
    if !deps.is_empty() {
        write!(notes, "\nCargo [dependencies]\n{deps}").map_err(io::Error::other)?;
    }
    if library.pins().any(|id| id.starts_with("ui.egui.")) {
        notes.push_str("\nReview appearance in the application.");
    }
    for id in library.pins() {
        if library::specification(id)?.is_some() {
            write!(
                notes,
                "\nVerification source available with flatcode get --verus {id}"
            )
            .map_err(io::Error::other)?;
        }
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
            ExportKind::Source => "rs",
            ExportKind::Specification => "verus",
        };
        if path.extension().is_none_or(|ext| ext != extension) {
            return Err(invalid(format!("expected a new .{extension} file")));
        }
        if path.try_exists()? {
            return Err(invalid("destination already exists"));
        }
    }
    let (contents, notes) = match kind {
        ExportKind::Source => standalone(library, pin)?,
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
