//! Rules that stop a generated app from panicking, wrapping a number or never finishing.
use std::{fmt::Write as _, fs, io, path::Path};

use super::super::snapshot::invalid;
use super::render::Project;

/// Banned everywhere except in tests.
const ENDINGS: &[&str] = &[
    "disallowed_methods",
    "empty_loop",
    "exit",
    "expect_used",
    "infinite_loop",
    "panic",
    "unimplemented",
    "unreachable",
    "unwrap_used",
];

/// Banned in application code. Catalog components justify each use beside it.
const CALCULATIONS: &[&str] = &[
    "arithmetic_side_effects",
    "indexing_slicing",
    "string_slice",
];

/// Banned once the code should be finished. Starters use it.
pub(super) const UNFINISHED: &[&str] = &["-D", "clippy::todo"];

/// Lint groups that would switch off a rule above.
const GROUPS: &[&str] = &["all", "restriction", "style", "suspicious"];

const SETTINGS: &str = r#"allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
disallowed-methods = [
    { path = "std::process::abort", reason = "Return an error" },
    { path = "std::panic::catch_unwind", reason = "Return an error" },
]
"#;

pub(super) fn settings(project: &mut Project, manifest: &mut String) {
    manifest.push_str("\n[lints.clippy]\n");
    for name in ENDINGS {
        let _ = writeln!(manifest, "{name} = \"deny\"");
    }
    project.add("clippy.toml", SETTINGS);
}

/// Attributes for a crate root that holds application code.
pub(super) fn crate_rule() -> String {
    let mut rules = String::new();
    for rule in CALCULATIONS {
        let _ = writeln!(rules, "#![cfg_attr(not(test), deny(clippy::{rule}))]");
    }
    rules
}

/// Attribute for generated components, which check their own indexes.
pub(super) fn component_exception() -> String {
    String::from("#[allow(clippy::indexing_slicing, clippy::string_slice)]\n")
}

/// Refuse application code that names a rule, since only switching it off needs the name.
pub(super) fn unchanged(project: &Project, root: &Path) -> io::Result<()> {
    let mut folders = vec![root.join("src")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let name = path
                .strip_prefix(root)
                .map_err(io::Error::other)?
                .to_string_lossy()
                .replace('\\', "/");
            if project.managed.contains_key(&name) {
                continue;
            }
            let source = fs::read_to_string(&path)?;
            for rule in ENDINGS.iter().chain(CALCULATIONS).chain(GROUPS) {
                if source.contains(&format!("clippy::{rule}")) {
                    return Err(invalid(format!(
                        "{name} switches off clippy::{rule}. Remove it and return an error or a refusal instead."
                    )));
                }
            }
        }
    }
    Ok(())
}
