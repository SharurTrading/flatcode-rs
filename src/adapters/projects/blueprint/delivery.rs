use std::{fs, io, path::Path};

use super::super::{
    export, files,
    snapshot::{LocalProjects, invalid},
    toolchain::Toolchain,
};
use super::{
    render::{self, Project},
    sync,
};
use crate::application::blueprint::{BlueprintStore, ResolvedBlueprint};

fn stage(project: &mut Project, root: &Path) -> io::Result<()> {
    project.write(root)?;
    fs::write(root.join("Cargo.lock"), files::DEPENDENCIES)?;
    let tools = Toolchain::open(root)?;
    tools.cargo(&["tree", "--offline", "--depth", "0"])?;
    tools.cargo(&["fmt", "--all"])?;
    project
        .managed
        .insert("Cargo.lock".into(), fs::read(root.join("Cargo.lock"))?);
    for (name, content) in project.managed.iter_mut().chain(&mut project.seeds) {
        *content = fs::read(root.join(name))?;
    }
    Ok(())
}

fn check(project: &Project, root: &Path) -> io::Result<usize> {
    let tools = Toolchain::open(root)?;
    tools.cargo(&[
        "clippy",
        "--frozen",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ])?;
    let results = tools.cargo(&[
        "test",
        "--frozen",
        "--lib",
        "--tests",
        "--",
        "--format=pretty",
    ])?;
    let tests = export::passed(&results)?;
    if let Some(missing) = project.required.difference(&tests).next() {
        return Err(invalid(format!("required check did not pass: {missing}")));
    }
    if project.required.is_empty() {
        return Err(invalid("no inherited checks"));
    }
    export::passed(&tools.cargo(&["test", "--frozen", "--doc", "--", "--format=pretty"])?)?;
    Ok(tests.len())
}

fn deliver(resolved: &ResolvedBlueprint, destination: &Path, preview: bool) -> io::Result<String> {
    let scratch = tempfile::tempdir()?;
    let mut project = render::render(resolved)?;
    stage(&mut project, scratch.path())?;
    let changes = sync::apply(destination, &project.managed, &project.seeds, true)?;
    if preview {
        let mut report = format!("Preview only. No tests run.\n{changes}");
        super::guide::append(&mut report, resolved.design());
        return Ok(report);
    }
    // Run only the generated project and fresh starter policies. Never execute a destination's code.
    let passed = check(&project, scratch.path())?;
    let changes = sync::apply(destination, &project.managed, &project.seeds, false)?;
    let changes =
        if changes.lines().count() > 8 && changes.lines().all(|line| line.starts_with("add ")) {
            format!(
                "{} file changes. Use --preview to list paths before applying.\n",
                changes.lines().count()
            )
        } else {
            changes
        };
    let mut report = format!(
        "{changes}\nGenerated scaffold: {passed} tests passed. Local business code and acceptance are unchecked."
    );
    if project
        .seeds
        .keys()
        .any(|path| path.starts_with("src/policies/"))
    {
        report.push_str(
            "\nReview src/policies. New policies exclude every record until implemented.",
        );
    }
    if project
        .managed
        .keys()
        .any(|path| path.starts_with("proofs/"))
    {
        report.push_str("\nVerus specifications included. Proofs not run.");
    }
    if resolved
        .library()
        .pins()
        .any(|pin| pin.starts_with("ui.egui."))
    {
        report.push_str("\nReview appearance in the running application.");
    }
    if project.managed.contains_key("benches/workloads.rs") {
        report.push_str("\nBenchmark included. Run cargo bench --bench workloads in the project.");
    }
    super::guide::append(&mut report, resolved.design());
    Ok(report)
}

impl BlueprintStore for LocalProjects {
    fn deliver(
        &self,
        resolved: &ResolvedBlueprint,
        destination: &str,
        preview: bool,
    ) -> Result<String, String> {
        deliver(resolved, Path::new(destination), preview).map_err(|error| error.to_string())
    }
}
