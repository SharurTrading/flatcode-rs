use std::{collections::BTreeSet, fs, io, path::Path};

use super::super::{
    export, files,
    snapshot::{LocalProjects, invalid},
    toolchain::Toolchain,
};
use super::{
    evidence,
    render::{self, Project},
    sync,
};
use crate::application::blueprint::{BlueprintStore, Delivery, ResolvedBlueprint};

fn stage(resolved: &ResolvedBlueprint, project: &mut Project, root: &Path) -> io::Result<()> {
    project.write(root)?;
    let versions = files::versions(!resolved.design().test_libraries.is_empty());
    fs::write(root.join("Cargo.lock"), versions)?;
    let tools = Toolchain::open(root)?;
    tools.cargo(&["tree", "--offline", "--depth", "0"])?;
    tools.cargo(&["fmt", "--all"])?;
    project
        .managed
        .insert("Cargo.lock".into(), fs::read(root.join("Cargo.lock"))?);
    for (name, content) in project.managed.iter_mut().chain(&mut project.seeds) {
        *content = fs::read(root.join(name))?;
    }
    super::assignments::fixtures(resolved.design(), project, root)
}

pub(super) fn check(
    project: &Project,
    root: &Path,
    extra_lints: &[&str],
) -> io::Result<BTreeSet<String>> {
    let tools = Toolchain::open(root)?;
    let lint = [
        "clippy",
        "--frozen",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ];
    tools.cargo(&[&lint, extra_lints].concat())?;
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
    Ok(tests)
}

fn deliver(
    resolved: &ResolvedBlueprint,
    destination: &Path,
    delivery: Delivery<'_>,
) -> io::Result<String> {
    match delivery {
        Delivery::Task(name) => return super::handoff::task(resolved.design(), name),
        Delivery::Show(name) => return super::handoff::show(resolved, name),
        Delivery::Verify(_) | Delivery::Preview | Delivery::Fresh | Delivery::Reuse => {}
    }
    let scratch = tempfile::tempdir()?;
    let mut project = render::render(resolved)?;
    let slot = evidence::open(resolved, delivery)?;
    stage(resolved, &mut project, scratch.path())?;
    if let Delivery::Verify(plan) = delivery {
        return super::acceptance::verify(
            resolved.design(),
            &mut project,
            scratch.path(),
            destination,
            Path::new(plan),
        );
    }
    let outline = super::index::outline(resolved, &project.seeds)?;
    let changes = sync::apply(destination, &project, &outline, true)?;
    if delivery == Delivery::Preview {
        let mut report = format!("Preview only. No tests run.\n{}", changes.paths);
        if changes.removed_pattern {
            report.push_str(
                "Check direct pattern imports. Pin helpers you still use in components.\n",
            );
        }
        super::guide::impact(&mut report, resolved.design(), &changes);
        super::guide::append(&mut report, resolved.design());
        return Ok(report);
    }
    // Run only the generated project and fresh starter policies. Never execute a destination's code.
    let evidence = if delivery == Delivery::Reuse {
        let slot = slot.ok_or_else(|| invalid("local scaffold reuse unavailable"))?;
        Some(evidence::validate(
            slot,
            resolved,
            &project,
            scratch.path(),
        )?)
    } else {
        None
    };
    let (passed, reused) = match &evidence {
        Some(receipt) => (receipt.count(), receipt.reused),
        None => (check(&project, scratch.path(), &[])?.len(), false),
    };
    let changes = sync::apply(destination, &project, &outline, false)?;
    let mut follow_up = String::new();
    if let Some(receipt) = evidence
        && let Err(error) = receipt.publish()
    {
        use std::fmt::Write as _;
        let _ = write!(follow_up, "\nCould not save local evidence: {error}");
    }
    super::guide::impact(&mut follow_up, resolved.design(), &changes);
    let paths = paths_summary(changes.initial, changes.paths);
    let outcome = if reused {
        format!(
            "reused {passed} previously passing tests from identical local inputs. No tests run."
        )
    } else {
        format!("{passed} tests passed.")
    };
    let mut report = format!(
        "{paths}\nGenerated scaffold: {outcome} Local business code and acceptance are unchecked.{follow_up}"
    );
    if changes.removed_pattern {
        report.push_str("\nCheck direct pattern imports. Pin helpers you still use in components.");
    }
    if changes.added_policy {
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
    if !resolved.design().contracts.is_empty() {
        report.push_str("\nApplication contracts pending. Run flatcode verify with the independent plan after implementation.");
    }
    if changes.initial {
        super::guide::append(&mut report, resolved.design());
    } else if !resolved.design().workflows.is_empty() {
        report.push_str("\nWorkflow bindings in src/lib.rs.");
    }
    Ok(report)
}

impl BlueprintStore for LocalProjects {
    fn deliver(
        &self,
        resolved: &ResolvedBlueprint,
        destination: &str,
        delivery: Delivery<'_>,
    ) -> Result<String, String> {
        let mut report = deliver(resolved, Path::new(destination), delivery)
            .map_err(|error| error.to_string())?;
        if !matches!(delivery, Delivery::Task(_) | Delivery::Show(_)) {
            report.push_str(&super::commands::gaps(resolved.design()));
        }
        Ok(report)
    }
}

fn paths_summary(initial: bool, paths: String) -> String {
    if initial && paths.lines().count() > 8 {
        format!(
            "{} file changes. Use --preview to list paths before applying.\n",
            paths.lines().count()
        )
    } else {
        paths
    }
}
