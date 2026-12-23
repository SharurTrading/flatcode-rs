//! The application owns function bodies. The architect owns signatures and examples.
use super::{
    acceptance::literal,
    render::{Project, field_type},
};
use crate::{
    adapters::projects::{snapshot::run, toolchain::Toolchain},
    domain::{assignments::Assignment, blueprint::Blueprint},
};
use std::{fmt::Write as _, fs, io, path::Path};

pub(super) fn signature(name: &str, rule: &Assignment) -> String {
    format!(
        "pub fn {name}(input: &crate::domain::{}) -> {}",
        rule.input,
        field_type(rule.output)
    )
}

pub(super) fn binding(package: &str, name: &str, rule: &Assignment) -> String {
    format!(
        "{package}::{name}::{name}(&{package}::domain::{}) -> {}",
        rule.input,
        field_type(rule.output)
    )
}

pub(super) fn declare(plan: &Blueprint, project: &mut Project, root: &mut String) {
    for (name, rule) in &plan.modules {
        let _ = writeln!(
            root,
            "pub mod {name};\nconst _: fn(&domain::{}) -> {} = {name}::{name};",
            rule.input,
            field_type(rule.output)
        );
        let path = format!("src/{name}.rs");
        project.exports.insert(path.clone());
        let source = format!(
            "{} {{\n    let _ = input;\n    todo!(\"implement {name}\")\n}}\n",
            signature(name, rule)
        );
        project.seeds.insert(path, source.into_bytes());
    }
}

pub(super) fn fixtures(plan: &Blueprint, project: &mut Project, root: &Path) -> io::Result<()> {
    if plan.modules.is_empty() && plan.scenarios.is_empty() {
        return Ok(());
    }
    let package = &plan.project;
    let mut source = String::from("//! Architect examples against the public application API.\n");
    for (name, rule) in &plan.modules {
        let _ = writeln!(source, "mod rule_{name} {{");
        for (case, example) in &rule.examples {
            let _ = writeln!(
                source,
                "#[test] fn {case}() {{ let input = ::{package}::domain::{} {{",
                rule.input
            );
            for (field, value) in &example.given {
                let _ = writeln!(source, "{field}: {},", literal(value));
            }
            let _ = writeln!(
                source,
                "}}; let actual = ::{package}::{name}::{name}(&input);"
            );
            let _ = writeln!(
                source,
                "let expected: {} = {}; assert_eq!(actual,expected); }}",
                field_type(rule.output),
                literal(example.expected.as_ref().ok_or_else(|| {
                    crate::adapters::projects::snapshot::invalid("missing expected result")
                })?)
            );
        }
        source.push_str("}\n");
    }
    if let Some(console) = &plan.console {
        for (name, steps) in &plan.scenarios {
            let _ = writeln!(
                source,
                "#[test] fn scenario_{name}() {{ let mut session = ::{package}::{console}::Session::default();"
            );
            for (index, [line, expected]) in steps.iter().enumerate() {
                let step = index.saturating_add(1);
                let _ = writeln!(
                    source,
                    "assert_eq!(session.execute({line:?}).expect(\"command failed\"), {expected:?}, \"step {step}: {{}}\", {line:?});"
                );
            }
            source.push_str("}\n");
        }
    }
    // Keep application tests outside Cargo discovery in the scaffold-only workspace.
    let file = root.join("flatcode_modules.rs");
    fs::write(&file, source)?;
    run(Toolchain::open(root)?
        .command("rustfmt")
        .args(["--edition", "2024"])
        .arg(&file))?;
    project.add("tests/flatcode_modules.rs", fs::read(file)?);
    Ok(())
}
