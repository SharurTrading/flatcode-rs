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
    for name in plan.scenarios.keys() {
        check_name(name)?;
    }
    for (name, table) in &plan.tables {
        check_name(name)?;
        for key in &table.keys {
            check_name(key)?;
            if key == "value" {
                return Err(invalid("value is reserved for table writes"));
            }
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

fn signature(plan: &Blueprint, session: &str, name: &str, args: &[String], query: bool) -> String {
    let access = if query { "" } else { "mut " };
    let reply = if query {
        "String"
    } else if plan.tables.is_empty() {
        "bool"
    } else {
        "Option<()>"
    };
    let mut params = if plan.tables.is_empty() {
        format!("state: &{access}crate::{session}::Session")
    } else {
        format!("state: &{access}crate::commands::Changes<'_>")
    };
    for arg in args {
        let _ = write!(params, ", {arg}: u64");
    }
    format!("pub(crate) fn {name}({params}) -> {reply}")
}

pub(super) fn tasks(plan: &Blueprint, entries: &mut BTreeMap<String, String>) {
    let Some(session) = &plan.console else { return };
    for (name, args, query) in routes(plan) {
        if plan.views.contains_key(name) {
            continue;
        }
        let signature = signature(plan, session, name, args, query);
        let guidance = if query {
            "Return a single reply line."
        } else if !plan.tables.is_empty() {
            "Some(()) publishes all writes. None rejects all writes. Use checked_add(x)? and get_*()?, never ok_or. Call put_* as a statement without ?. No manual commit or rollback."
        } else {
            "Return true on success. Leave state unchanged on rejection."
        };
        let methods = super::tables::guidance(plan, query);
        entries.insert(
            format!("module.{name}"),
            format!("src/{name}.rs | {signature}\n{guidance} Parsing and dispatch are generated. Edit target: {name}::{name}.{methods}"),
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
        if let Some(view) = plan.views.get(name) {
            let mut pattern = format!("\"{}\"", name.to_ascii_uppercase());
            let mut keys = Vec::new();
            for i in 0..args.len() {
                let _ = write!(pattern, ", value{i}");
                keys.push(format!("number(value{i})?"));
            }
            let template = std::iter::repeat_n("{}", view.fields.len())
                .collect::<Vec<_>>()
                .join(" ");
            let fields = view
                .fields
                .iter()
                .map(|field| format!("row.{field}"))
                .collect::<Vec<_>>()
                .join(", ");
            let _ = writeln!(
                arms,
                "[{pattern}] => Reply::Read(changes.get_{}({}).map_or_else(|| {:?}.to_owned(), |row| format!({template:?}, {fields}))),",
                view.table,
                keys.join(", "),
                view.missing
            );
            continue;
        }
        let _ = writeln!(root, "mod {name};");
        let path = format!("src/{name}.rs");
        project.exports.insert(path.clone());
        let signature = signature(plan, session, name, args, query);
        let mut parameters = String::from("state");
        let mut pattern = format!("\"{}\"", name.to_ascii_uppercase());
        let mut call = String::from(if plan.tables.is_empty() {
            "state"
        } else if query {
            "&changes"
        } else {
            "&mut changes"
        });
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
        let result = if !query && !plan.tables.is_empty() {
            ".is_some()"
        } else {
            ""
        };
        let _ = writeln!(
            arms,
            "[{pattern}] => Reply::{kind}(crate::{name}::{name}({call}){result}),"
        );
    }
    let parser = if routes(plan).any(|(_, args, _)| !args.is_empty()) {
        "fn number(value: &str) -> Option<u64> { if !value.bytes().all(|byte| byte.is_ascii_digit()) {return None;} value.parse().ok() }"
    } else {
        ""
    };
    let (tables, begin, finish) = if plan.tables.is_empty() {
        (String::new(), "Some(", ")")
    } else {
        (
            super::tables::source(plan),
            "let mut changes = Changes::begin(&mut state.tables); let reply =",
            "; if matches!(reply, Reply::Write(true)) { changes.publish(); } Some(reply)",
        )
    };
    let source = include_str!("commands.rs.in")
        .replace("BEGIN", begin)
        .replace("FINISH", finish)
        .replace("PARSER", parser)
        .replace("SESSION", session)
        .replace("TABLES", &tables)
        .replace("ARMS", &arms);
    root.push_str(&source);
}
