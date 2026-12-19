//! Deliver checked portable modules into a new caller-owned directory.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, BufReader, Write},
    path::Path,
};

use super::{
    export,
    snapshot::{digest, install_new, invalid, inventory},
};
use crate::application::transactions::{ExportKind, StageFile, StageReceipt};

// Rust's strict and reserved keywords, plus Cargo's special module paths.
const RESERVED_NAMES: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "gen", "macro",
    "override", "priv", "try", "typeof", "unsized", "virtual", "yield", "lib", "main", "bin",
];

fn is_module_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        && !RESERVED_NAMES.contains(&name)
}

type ModuleTree<'a> = BTreeMap<&'a str, BTreeSet<&'a str>>;

fn module_tree<'a>(paths: impl IntoIterator<Item = &'a str>) -> io::Result<ModuleTree<'a>> {
    let mut tree = ModuleTree::new();
    let mut leaves = BTreeSet::new();
    for path in paths {
        let stem = path
            .strip_suffix(".rs")
            .filter(|stem| {
                stem.strip_prefix("src/")
                    .is_some_and(|modules| modules.split('/').all(is_module_name))
            })
            .ok_or_else(|| invalid(format!("unsupported stage module path {path:?}")))?;
        if !leaves.insert(stem) {
            return Err(invalid(format!("duplicate stage module path {path:?}")));
        }
        let mut module = stem;
        while let Some((parent, name)) = module.rsplit_once('/') {
            tree.entry(parent).or_default().insert(name);
            module = parent;
        }
    }
    if let Some(stem) = leaves.into_iter().find(|stem| tree.contains_key(stem)) {
        return Err(invalid(format!(
            "stage module file conflicts with directory {stem:?}"
        )));
    }
    if tree.is_empty() {
        return Err(invalid("stage requires at least one module"));
    }
    Ok(tree)
}

pub(super) fn deliver(destination: &Path, files: &[StageFile]) -> io::Result<StageReceipt> {
    let mut tree = module_tree(files.iter().map(|file| file.path.as_str()))?;
    let roots = tree
        .remove("src")
        .ok_or_else(|| invalid("missing stage root modules"))?
        .into_iter()
        .map(str::to_owned)
        .collect();
    let name = destination
        .file_name()
        .ok_or_else(|| invalid("expected a new stage directory"))?;
    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = fs::canonicalize(parent)?;
    let destination = parent.join(name);
    let scratch = tempfile::tempdir_in(parent)?;
    let root = scratch.path().join("stage");
    fs::create_dir(&root)?;
    fs::create_dir(root.join("src"))?;
    for (directory, children) in tree {
        let directory = root.join(directory);
        fs::create_dir_all(&directory)?;
        let mut declarations = fs::File::create(directory.join("mod.rs"))?;
        for child in children {
            writeln!(declarations, "pub mod {child};")?;
        }
        declarations.sync_all()?;
    }
    let mut notes = Vec::with_capacity(files.len());
    for file in files {
        let path = root.join(&file.path);
        let exported = export::extract(&file.library, ExportKind::Source, Some(&path))?;
        notes.push(exported.notes);
    }
    let receipt = StageReceipt {
        roots,
        notes,
        inventory: inventory(&root)?,
    };
    install_new(&root, &destination)?;
    Ok(receipt)
}

pub(super) fn check(
    root: &Path,
    paths: &[&str],
    expected: &BTreeMap<String, String>,
) -> io::Result<()> {
    if !root.symlink_metadata()?.is_dir() {
        return Err(invalid("expected a project directory"));
    }
    let tree = module_tree(paths.iter().copied())?;
    let mut protected = paths
        .iter()
        .map(|p| (*p).to_owned())
        .collect::<BTreeSet<_>>();
    // Check parents first. A matching file reached through a replaced directory
    // is not the supplied layout.
    for directory in tree.keys() {
        if !root.join(directory).symlink_metadata()?.is_dir() {
            return Err(invalid(format!("expected stage directory {directory}")));
        }
        if *directory != "src" {
            protected.insert(format!("{directory}/mod.rs"));
        }
    }
    if !protected.iter().eq(expected.keys()) {
        return Err(invalid("inventory differs from stage layout"));
    }
    for (name, fingerprint) in expected {
        let path = root.join(name);
        if !path.symlink_metadata()?.is_file()
            || digest(BufReader::new(fs::File::open(path)?))? != *fingerprint
        {
            return Err(invalid(format!("staged file changed: {name}")));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_tree_contains_sorted_unique_children_for_each_parent() -> io::Result<()> {
        let tree = module_tree([
            "src/storage/cache.rs",
            "src/graph/paths/shortest.rs",
            "src/graph/components.rs",
            "src/graph/paths/all.rs",
            "src/work.rs",
        ])?;
        assert_eq!(
            tree,
            BTreeMap::from([
                ("src", BTreeSet::from(["graph", "storage", "work"])),
                ("src/graph", BTreeSet::from(["components", "paths"])),
                ("src/graph/paths", BTreeSet::from(["all", "shortest"])),
                ("src/storage", BTreeSet::from(["cache"])),
            ])
        );
        Ok(())
    }

    #[test]
    fn rejects_unsupported_paths_before_creating_a_stage() {
        for path in [
            "",
            "/src/graph.rs",
            "graph.rs",
            "./src/graph.rs",
            "src/../graph.rs",
            "src/./graph.rs",
            "src//graph.rs",
            "src/graph.rs/",
            "src/graph\\paths.rs",
            "src/graph.txt",
            "src/graph.rs/paths.rs",
            "src/.rs",
            "src/_graph.rs",
            "src/Graph.rs",
            "src/3graph.rs",
            "src/non-ascii.rs",
            "src/über.rs",
            "src/graph;extra.rs",
            "src/mod.rs",
            "src/graph/mod.rs",
            "src/lib.rs",
            "src/main.rs",
            "src/bin/graph.rs",
            "src/type/graph.rs",
            "src/async.rs",
            "src/gen.rs",
        ] {
            assert!(module_tree([path]).is_err(), "accepted {path:?}");
        }
        assert!(module_tree([]).is_err());
    }

    #[test]
    fn rejects_duplicate_and_colliding_modules_in_either_order() {
        for paths in [
            ["src/graph.rs", "src/graph.rs"],
            ["src/graph.rs", "src/graph/paths.rs"],
            ["src/graph/paths.rs", "src/graph.rs"],
            ["src/graph/paths.rs", "src/graph/paths/shortest.rs"],
            ["src/graph/paths/shortest.rs", "src/graph/paths.rs"],
        ] {
            assert!(module_tree(paths).is_err(), "accepted {paths:?}");
        }
    }
}
