//! Generate the console parser and dispatch calls from the same argument list as the handlers.
use super::render::{Project, check_name};
use crate::{adapters::projects::snapshot::invalid, domain::blueprint::Blueprint};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    io,
};

fn routes(plan: &Blueprint) -> impl Iterator<Item = (&String, &Vec<String>, bool)> {
    plan.commands
        .iter()
        .map(|(k, v)| (k, v, false))
        .chain(plan.queries.iter().map(|(k, v)| (k, v, true)))
}

pub(super) fn validate(plan: &Blueprint) -> io::Result<()> {
    if plan.commands.is_empty() && plan.queries.is_empty() {
        return Ok(());
    }
    for name in plan
        .exports
        .iter()
        .chain(plan.modules.keys())
        .chain(plan.contracts.keys())
    {
        if name == "commands" {
            return Err(invalid("commands is reserved for console dispatch"));
        }
    }
    for (name, args, _) in routes(plan) {
        if matches!(name.as_str(), "commands" | "main" | "lib" | "mod")
            || plan.contracts.contains_key(name)
        {
            return Err(invalid(format!("reserved or duplicate route {name}")));
        }
        let mut seen = BTreeSet::new();
        for arg in args {
            check_name(arg)?;
            if arg == "state" || !seen.insert(arg) {
                return Err(invalid(format!(
                    "{name}: duplicate or reserved argument {arg}"
                )));
            }
        }
    }
    Ok(())
}

fn signature(session: &str, name: &str, args: &[String], query: bool) -> String {
    let access = if query { "" } else { "mut " };
    let reply = if query { "String" } else { "bool" };
    let mut params = format!("state: &{access}crate::{session}::Session");
    for arg in args {
        let _ = write!(params, ", {arg}: u64");
    }
    format!("pub(crate) fn {name}({params}) -> {reply}")
}

pub(super) fn tasks(plan: &Blueprint, entries: &mut BTreeMap<String, String>) {
    let Some(session) = &plan.console else { return };
    for (name, args, query) in routes(plan) {
        let signature = signature(session, name, args, query);
        let guidance = if query {
            "Return a single reply line."
        } else {
            "Return true on success. Leave state unchanged on rejection."
        };
        entries.insert(
            format!("module.{name}"),
            format!("src/{name}.rs | {signature}\n{guidance} Parsing and dispatch are generated. Edit target: {name}::{name}."),
        );
    }
}

pub(super) fn declare(plan: &Blueprint, project: &mut Project, root: &mut String) {
    let Some(session) = &plan.console else { return };
    if plan.commands.is_empty() && plan.queries.is_empty() {
        return;
    }
    let mut arms = String::new();
    for (name, args, query) in routes(plan) {
        let _ = writeln!(root, "mod {name};");
        let path = format!("src/{name}.rs");
        project.exports.insert(path.clone());
        let signature = signature(session, name, args, query);
        let mut parameters = String::from("state");
        let mut pattern = format!("\"{}\"", name.to_ascii_uppercase());
        let mut call = String::from("state");
        for (i, arg) in args.iter().enumerate() {
            let _ = write!(parameters, ", {arg}");
            let _ = write!(pattern, ", value{i}");
            let _ = write!(call, ", number(value{i})?");
        }
        project.seeds.insert(
            path,
            format!("{signature} {{ let _ = ({parameters},); todo!(\"implement {name}\") }}\n")
                .into_bytes(),
        );
        let kind = if query { "Read" } else { "Write" };
        let _ = writeln!(
            arms,
            "[{pattern}] => Reply::{kind}(crate::{name}::{name}({call})),"
        );
    }
    let parser = if routes(plan).any(|(_, args, _)| !args.is_empty()) {
        "fn number(value: &str) -> Option<u64> { if !value.bytes().all(|byte| byte.is_ascii_digit()) {return None;} value.parse().ok() }"
    } else {
        ""
    };
    let source = include_str!("commands.rs.in")
        .replace("PARSER", parser)
        .replace("SESSION", session)
        .replace("ARMS", &arms);
    root.push_str(&source);
}
