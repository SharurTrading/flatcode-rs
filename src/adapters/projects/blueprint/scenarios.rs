//! Generate console scenarios as test files that mirror the application's modules.
use super::{
    placement::{handler, module, rust_path},
    render::Project,
};
use crate::{
    adapters::projects::{snapshot::run, toolchain::Toolchain},
    domain::blueprint::Blueprint,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs, io,
    path::Path,
};

/// The module a scenario exercises, which holds the last command it runs.
fn home(plan: &Blueprint, steps: &[[String; 2]]) -> Option<String> {
    steps.iter().rev().find_map(|[line, _]| {
        let command = line.split_ascii_whitespace().next()?.to_ascii_lowercase();
        plan.commands
            .contains_key(&command)
            .then(|| module(plan, &command))
    })
}

/// The name Cargo reports for a scenario.
pub(super) fn test_name(plan: &Blueprint, name: &str, steps: &[[String; 2]]) -> String {
    let test = handler(name);
    home(plan, steps).map_or_else(
        || test.clone(),
        |module| format!("{}::{test}", rust_path(&module)),
    )
}

fn test(name: &str, steps: &[[String; 2]]) -> String {
    let mut source = format!(
        "\n#[test]\nfn {}() {{\n    crate::replay(&[\n",
        handler(name)
    );
    for [line, reply] in steps {
        let _ = writeln!(source, "        ({line:?}, {reply:?}),");
    }
    source.push_str("    ]);\n}\n");
    source
}

/// Paths below `tests/scenarios` with their source.
fn files(plan: &Blueprint, console: &str) -> BTreeMap<String, String> {
    let mut modules: BTreeMap<String, String> = BTreeMap::new();
    let mut unplaced = String::new();
    for (name, steps) in &plan.scenarios {
        match home(plan, steps) {
            Some(module) => modules.entry(module).or_default(),
            None => &mut unplaced,
        }
        .push_str(&test(name, steps));
    }
    let mut outer = BTreeSet::new();
    let mut folders: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for path in modules.keys() {
        let mut child = path.as_str();
        while let Some((folder, name)) = child.rsplit_once('/') {
            folders
                .entry(folder.to_owned())
                .or_default()
                .insert(name.to_owned());
            child = folder;
        }
        outer.insert(child.to_owned());
    }
    let declare = |names: &BTreeSet<String>| {
        names.iter().fold(String::new(), |mut source, name| {
            let _ = writeln!(source, "mod {name};");
            source
        })
    };
    let replay = include_str!("replay.rs.in")
        .replace("SESSION", &format!("{}::{console}::Session", plan.project));
    let mut files: BTreeMap<_, _> = modules
        .into_iter()
        .map(|(module, source)| (format!("{module}.rs"), source.trim_start().to_owned()))
        .collect();
    files.extend(
        folders
            .iter()
            .map(|(folder, names)| (format!("{folder}/mod.rs"), declare(names))),
    );
    files.insert(
        "main.rs".into(),
        replay.replace("MODULES", &declare(&outer)) + &unplaced,
    );
    files
}

pub(super) fn render(plan: &Blueprint, project: &mut Project, root: &Path) -> io::Result<()> {
    let Some(console) = plan.console.as_ref().filter(|_| !plan.scenarios.is_empty()) else {
        return Ok(());
    };
    // Unfinished handlers would fail these, so keep them out of the scaffold's own tests.
    let folder = root.join("scenarios");
    let files = files(plan, console);
    for (path, source) in &files {
        let path = folder.join(path);
        fs::create_dir_all(path.parent().unwrap_or(&folder))?;
        fs::write(path, source)?;
    }
    run(Toolchain::open(root)?
        .command("rustfmt")
        .args(["--edition", "2024"])
        .arg(folder.join("main.rs")))?;
    for path in files.keys() {
        project.add(
            format!("tests/scenarios/{path}"),
            fs::read(folder.join(path))?,
        );
    }
    Ok(())
}
