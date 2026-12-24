//! Rebuild from the architect's plan. Only the explicit verification command executes application code.
use super::{delivery, render::Project};
use crate::{
    adapters::projects::{
        snapshot::{invalid, inventory},
        toolchain::Toolchain,
    },
    domain::{blueprint::Blueprint, contracts::Value},
};
use std::{fmt::Write as _, fs, io, path::Path};

pub(super) fn literal(value: &Value) -> String {
    match value {
        Value::Flag(flag) => flag.to_string(),
        Value::Number(n) => format!("{n}u64"),
        Value::Text(text) => format!("String::from({text:?})"),
        Value::List(items) => {
            let elements = items.iter().map(literal).collect::<Vec<_>>().join(", ");
            format!("vec![{elements}]")
        }
    }
}

fn regular(path: &Path) -> io::Result<Vec<u8>> {
    if !path.symlink_metadata()?.is_file() {
        return Err(invalid(format!(
            "expected a regular file: {}",
            path.display()
        )));
    }
    fs::read(path)
}

fn copy_sources(from: &Path, to: &Path) -> io::Result<()> {
    if !from.symlink_metadata()?.is_dir() {
        return Err(invalid(format!(
            "expected a source directory: {}",
            from.display()
        )));
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let path = entry.path();
        let target = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_sources(&path, &target)?;
        } else if !kind.is_file() {
            return Err(invalid(format!(
                "unexpected source entry: {}",
                path.display()
            )));
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            fs::write(target, fs::read(path)?)?;
        }
    }
    Ok(())
}

fn stage_application(project: &Project, root: &Path, destination: &Path) -> io::Result<()> {
    for path in ["build.rs", "src/bin", ".cargo/config", ".cargo/config.toml"] {
        if destination.join(path).try_exists()? {
            return Err(invalid(format!("unsupported application input: {path}")));
        }
    }
    for (path, bytes) in &project.managed {
        if regular(&destination.join(path))? != *bytes {
            return Err(invalid(format!("different from architect plan: {path}")));
        }
    }
    for path in project.seeds.keys().filter(|p| p.starts_with("src/")) {
        regular(&destination.join(path)).map_err(|e| invalid(format!("{path}: {e}")))?;
    }
    copy_sources(&destination.join("src"), &root.join("src"))?;
    if destination.join("tests").try_exists()? {
        copy_sources(&destination.join("tests"), &root.join("tests"))?;
    }
    for (path, bytes) in &project.managed {
        if fs::read(root.join(path))? != *bytes {
            return Err(invalid(format!("staged source changed: {path}")));
        }
    }
    Ok(())
}

fn add_checks(
    plan: &Blueprint,
    root: &Path,
    checks: &Path,
    project: &mut Project,
) -> io::Result<String> {
    // Checks call the crate as its users do. A library without a program borrows an empty one.
    let entry = root.join("src/main.rs");
    let mut main = if project.library && !entry.try_exists()? {
        String::from("fn main() {}\n")
    } else {
        fs::read_to_string(&entry)?
    };
    let mut report = String::new();
    for (module, contract) in &plan.contracts {
        let path = checks.join(format!("{module}.rs"));
        let mut source = String::from_utf8(
            regular(&path).map_err(|e| invalid(format!("{}: {e}", path.display())))?,
        )
        .map_err(|_| invalid("check source must be UTF-8"))?;
        if let Some(total) = &contract.scheduled_total {
            let rule = &total.rule;
            let _ = writeln!(
                main,
                "\nconst _: fn(u64, u64) -> u64 = crate::{module}::{rule};"
            );
        }
        let suite = format!("architect_{module}");
        let _ = writeln!(main, "\n#[cfg(test)] mod {suite};");
        for (name, check) in &contract.checks {
            let case = format!("verifies_{name}");
            let assertion = match (&check.given, &check.expected) {
                (Some(input), Some(output)) => format!(
                    "assert_eq!({name}({}), {});",
                    literal(input),
                    literal(output)
                ),
                _ => format!("let () = {name}();"),
            };
            let _ = writeln!(source, "\n#[test] fn {case}() {{ {assertion} }}");
            project.required.insert(format!("{suite}::{case}"));
            let _ = writeln!(
                report,
                "{module}.{name} ({}) passed: {}",
                check.kind.label(),
                check.ensures
            );
        }
        let file = root.join(format!("src/{suite}.rs"));
        if file.try_exists()? {
            return Err(invalid(format!("reserved verification module {suite}")));
        }
        fs::write(file, source)?;
    }
    main.insert_str(0, &super::safety::crate_rule());
    fs::write(entry, main)?;
    Ok(report)
}

pub(super) fn verify(
    plan: &Blueprint,
    project: &mut Project,
    root: &Path,
    destination: &Path,
    blueprint: &Path,
) -> io::Result<String> {
    let own_tests =
        plan.contracts.is_empty() && plan.modules.is_empty() && plan.scenarios.is_empty();
    if own_tests && !project.library {
        return Err(invalid("no application contracts to verify"));
    }
    let trusted = blueprint.canonicalize()?;
    let checks = trusted.with_file_name("checks");
    let application = destination.canonicalize()?;
    if trusted.starts_with(&application)
        || checks.starts_with(&application)
        || (!plan.contracts.is_empty() && !checks.symlink_metadata()?.is_dir())
    {
        return Err(invalid(
            "keep the architect plan and checks outside the application",
        ));
    }
    if plan.console.is_some()
        && regular(&destination.join("src/main.rs"))? != project.seeds["src/main.rs"]
    {
        return Err(invalid("console entry point differs from architect plan"));
    }
    stage_application(project, root, destination)?;
    super::safety::unchanged(project, root)?;
    Toolchain::open(root)?.cargo(&["fmt", "--all", "--", "--check"])?;
    let mut report = add_checks(plan, root, &checks, project)?;
    for (module, assignment) in &plan.modules {
        for case in assignment.examples.keys() {
            project.required.insert(format!("rule_{module}::{case}"));
            let _ = writeln!(report, "{module}.{case} (example) passed");
        }
    }
    for (name, steps) in &plan.scenarios {
        let test = super::scenarios::test_name(plan, name, steps);
        project.required.insert(test);
        let _ = writeln!(report, "{name} (console scenario) passed");
    }
    let unmentioned = super::helpers::unmentioned(plan, &project.managed, root)?;
    let inputs = inventory(root)?;
    let passed = delivery::check(project, root, super::safety::UNFINISHED)?;
    if own_tests {
        if passed.is_subset(&project.required) {
            return Err(invalid(
                "no tests of the application itself. Add some in tests/",
            ));
        }
        report.push_str("The plan holds no examples, so these are the application's own tests. Review them too.\n");
    }
    if inventory(root)? != inputs {
        return Err(invalid("staged application changed during verification"));
    }
    Ok(format!(
        "{report}{} named tests passed on the staged application. No formal proof claimed.{unmentioned}",
        passed.len()
    ))
}
