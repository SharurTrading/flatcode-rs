//! Generate the console parser and dispatch calls from the same argument list as the handlers.
use super::{
    placement::{exported, handler, module, rust_path, shared, shared_paths},
    render::{Project, check_name},
};
use crate::{
    adapters::projects::snapshot::invalid,
    domain::blueprint::{Blueprint, View},
};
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
    super::placement::validate(plan)?;
    for (name, args, _) in routes(plan) {
        check_name(&handler(name))?;
        if name == "commands" || plan.contracts.contains_key(name) {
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

/// Name what the examples leave open, so the architect can settle it before coding starts.
pub(super) fn gaps(plan: &Blueprint) -> String {
    let unruled = plan.unruled();
    let [accepted, refused] = plan.scenario_gaps();
    let mut text = String::new();
    for (label, names) in [("accepted", accepted), ("refused by its rule", refused)] {
        if !names.is_empty() {
            let _ = write!(text, " Never {label}: {}.", names.join(", "));
        }
    }
    let mut result = String::new();
    if !unruled.is_empty() {
        let _ = write!(
            result,
            "\nNo business rule yet: {}. Add one line for each under [rules].",
            unruled.join(", ")
        );
    }
    if !text.is_empty() {
        let _ = write!(
            result,
            "\nScenario gaps.{text} Add independent examples, including exact limits."
        );
    }
    result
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
    for arg in super::tables::parameters(plan, args) {
        let _ = write!(params, ", {arg}: u64");
    }
    format!("pub(crate) fn {}({params}) -> {reply}", handler(name))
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
        let parameter = |arg: &String| super::tables::parameter(plan, args, arg);
        let mut checks = String::new();
        if let Some(guard) = plan.guards.get(name) {
            if let Some(arg) = &guard.positive {
                let _ = write!(checks, " {} > 0.", parameter(arg));
            }
            if let Some([a, b]) = &guard.distinct {
                let _ = write!(checks, " {} != {}.", parameter(a), parameter(b));
            }
            if let Some(table) = &guard.unused {
                let _ = write!(
                    checks,
                    " {table}({}) is absent.",
                    plan.tables[table]
                        .keys
                        .iter()
                        .map(parameter)
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
            checks.insert_str(0, " Already checked:");
        }
        let rule = plan
            .rules
            .get(name)
            .map_or_else(String::new, |rule| format!("Rule: {rule}\n"));
        let methods = super::tables::guidance(plan, query);
        let (module, handler) = (module(plan, name), handler(name));
        let shared = shared(plan, &module);
        let helpers = super::helpers::guidance(plan);
        let target = rust_path(&module);
        entries.insert(
            format!("module.{name}"),
            format!("src/{module}.rs | {signature}\n{rule}{guidance} Parsing and dispatch are generated. Edit target: {target}::{handler}.{checks}{shared}{helpers}{methods}"),
        );
    }
    super::placement::helper_tasks(plan, entries);
}

fn guard_source(plan: &Blueprint, name: &str, args: &[String]) -> String {
    let Some(guard) = plan.guards.get(name) else {
        return String::new();
    };
    let mut source = String::new();
    for (i, arg) in args.iter().enumerate() {
        let _ = writeln!(source, "let arg_{arg} = number(value{i})?;");
    }
    let mut reject = Vec::new();
    if let Some(arg) = &guard.positive {
        reject.push(format!("arg_{arg} == 0"));
    }
    if let Some([a, b]) = &guard.distinct {
        reject.push(format!("arg_{a} == arg_{b}"));
    }
    if let Some(table) = &guard.unused {
        let keys = plan.tables[table]
            .keys
            .iter()
            .map(|key| format!("arg_{key}"))
            .collect::<Vec<_>>()
            .join(", ");
        reject.push(format!("changes.get_{table}({keys}).is_some()"));
    }
    let _ = writeln!(
        source,
        "if {} {{return Some(Reply::Write(false));}}",
        reject.join(" || ")
    );
    source
}

fn view_arm(name: &str, args: &[String], view: &View) -> String {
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
    format!(
        "[{pattern}] => Reply::Read(changes.get_{}({}).map_or_else(|| {:?}.to_owned(), |row| format!({template:?}, {fields}))),\n",
        view.table,
        keys.join(", "),
        view.missing
    )
}

pub(super) fn declare(plan: &Blueprint, project: &mut Project, root: &mut String) {
    let Some(session) = &plan.console else { return };
    if plan.commands.is_empty() && plan.queries.is_empty() {
        return;
    }
    let mut arms = String::new();
    for (name, args, query) in routes(plan) {
        if let Some(view) = plan.views.get(name) {
            arms.push_str(&view_arm(name, args, view));
            continue;
        }
        let (module, handler) = (module(plan, name), handler(name));
        let signature = signature(plan, session, name, args, query);
        let parameters = super::tables::parameters(plan, args)
            .into_iter()
            .chain(shared_paths(plan, &module))
            .fold(String::from("state"), |all, arg| format!("{all}, {arg}"));
        let mut pattern = format!("\"{}\"", name.to_ascii_uppercase());
        let mut call = String::from(if plan.tables.is_empty() {
            "state"
        } else if query {
            "&changes"
        } else {
            "&mut changes"
        });
        let guards = guard_source(plan, name, args);
        for (i, arg) in args.iter().enumerate() {
            let _ = write!(pattern, ", value{i}");
            if guards.is_empty() {
                let _ = write!(call, ", number(value{i})?");
            } else {
                let _ = write!(call, ", arg_{arg}");
            }
        }
        let stub = format!(
            "{signature} {{\n    let _ = ({parameters},);\n    todo!(\"implement {name}\")\n}}\n"
        );
        project.add_handler(&module, handler, stub);
        let kind = if query { "Read" } else { "Write" };
        let result = if !query && !plan.tables.is_empty() {
            ".is_some()"
        } else {
            ""
        };
        let reply = format!("Reply::{kind}({}({call}){result})", exported(plan, name));
        if guards.is_empty() {
            let _ = writeln!(arms, "[{pattern}] => {reply},");
        } else {
            let _ = writeln!(arms, "[{pattern}] => {{ {guards} {reply} }},");
        }
    }
    let parser = if routes(plan).any(|(_, args, _)| !args.is_empty()) {
        "fn number(value: &str) -> Option<u64> { if !value.bytes().all(|byte| byte.is_ascii_digit()) {return None;} value.parse().ok() }"
    } else {
        ""
    };
    let routed = !plan.tables.is_empty();
    let (imports, owner, begin, finish) = if routed {
        (
            "use super::tables::Changes;",
            "super::session::Session".to_owned(),
            "let mut changes = Changes::begin(&mut state.tables); let reply =",
            "; if matches!(reply, Reply::Write(true)) { changes.publish(); } Some(reply)",
        )
    } else {
        ("", format!("crate::{session}::Session"), "Some(", ")")
    };
    let source = include_str!("dispatch.rs.in")
        .replace("IMPORTS", imports)
        .replace("BEGIN", begin)
        .replace("FINISH", finish)
        .replace("PARSER", parser)
        .replace("SESSION", &owner)
        .replace("ARMS", &arms);
    project.add("src/commands/dispatch.rs", source);
    let mut exports = String::from("mod dispatch;\n");
    if routed {
        exports.push_str("pub mod session;\nmod tables;\n");
        project.add("src/commands/tables.rs", super::tables::source(plan));
    }
    exports.push_str("\npub use dispatch::{Reply, dispatch};\n");
    if routed {
        exports.push_str("pub use tables::Changes;\n");
    }
    project.add("src/commands/mod.rs", exports);
    root.push_str("pub mod commands;\n");
    project.seed_handlers(plan, root);
}
