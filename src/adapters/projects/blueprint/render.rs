use super::super::{examples, export, files, library, proofs, snapshot::invalid};
use crate::{
    application::blueprint::ResolvedBlueprint,
    domain::blueprint::{Blueprint, Field, Pattern, Service},
};
use std::fmt::Write as _;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::Path,
};

pub(super) type Files = BTreeMap<String, Vec<u8>>;

#[derive(Default)]
pub(super) struct Project {
    pub managed: Files,
    pub seeds: Files,
    pub required: BTreeSet<String>,
    pub exports: BTreeSet<String>,
    /// Handler files, each with its function names and starting code.
    pub handlers: BTreeMap<String, Vec<(String, String)>>,
    pub fixed_console: bool,
    /// Other crates call this one, so it has no program of its own.
    pub library: bool,
}

impl Project {
    pub(super) fn add(&mut self, path: impl Into<String>, source: impl Into<Vec<u8>>) {
        self.managed.insert(path.into(), source.into());
    }

    fn declarations(&mut self, group: &str, names: &BTreeSet<String>, reexport: bool) {
        if names.is_empty() {
            return;
        }
        let mut source = String::new();
        for name in names {
            if reexport {
                let visibility = if group == "services" {
                    "pub(crate) "
                } else {
                    ""
                };
                let _ = writeln!(source, "{visibility}mod {name};\npub use {name}::{name};");
            } else {
                let _ = writeln!(source, "pub mod {name};");
            }
        }
        self.add(format!("src/{group}/mod.rs"), source);
    }

    fn patterns(&mut self, resolved: &ResolvedBlueprint) -> io::Result<()> {
        let mut names = BTreeSet::new();
        for pin in resolved.pins() {
            let module = library::module(pin)?;
            if !names.insert(module.to_owned()) {
                return Err(invalid(format!("duplicate pattern name {module}")));
            }
            let (source, example) =
                examples::portable(&export::relocate(pin, true, false)?, module)?;
            self.add(format!("src/patterns/{module}.rs"), source);
            for case in library::contract_cases(&format!("{pin}.contract"))? {
                if case.contains("::") {
                    self.required.insert(format!("patterns::{case}"));
                } else if !example {
                    return Err(invalid(format!("missing example for {module}")));
                }
            }
            if example {
                self.required
                    .insert(format!("patterns::{module}::tests::caller_example"));
            }
            if let Some(spec) = library::specification(pin)? {
                self.add(
                    format!("proofs/{module}.verus"),
                    proofs::unit(library::source(pin)?, spec)?,
                );
            }
        }
        self.declarations("patterns", &names, false);
        if let Some(source) = self.managed.get_mut("src/patterns/mod.rs") {
            source.splice(0..0, super::safety::component_exception().into_bytes());
        }
        Ok(())
    }

    pub fn write(&self, root: &Path) -> io::Result<()> {
        for (file, bytes) in self.managed.iter().chain(&self.seeds) {
            let path = root.join(file);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, bytes)?;
        }
        Ok(())
    }
}

const LIBRARY_GROUPS: &[&str] = &[
    "adapters",
    "domain",
    "factories",
    "patterns",
    "policies",
    "ports",
    "services",
    "workflows",
];

fn validate_exports(plan: &Blueprint) -> io::Result<()> {
    if plan
        .console
        .as_deref()
        .is_some_and(|name| matches!(name, "main" | "lib" | "mod"))
    {
        return Err(invalid("reserved console module"));
    }
    super::commands::validate(plan)?;
    let mut exports = BTreeSet::new();
    let sections: BTreeSet<_> = plan
        .sections
        .keys()
        .filter_map(|path| path.split('/').next())
        .collect();
    let handlers = plan
        .commands
        .keys()
        .chain(plan.queries.keys())
        .filter(|name| !plan.views.contains_key(*name) && plan.section(name).is_none());
    for name in plan
        .exports
        .iter()
        .chain(plan.modules.keys())
        .cloned()
        .chain(handlers.map(|name| super::placement::handler(name)))
        .chain(sections.into_iter().map(str::to_owned))
    {
        let name = &name;
        check_name(name)?;
        if LIBRARY_GROUPS.contains(&name.as_str())
            || matches!(
                name.as_str(),
                "build" | "scheduled_total" | "search" | "std" | "core" | "alloc"
            )
            || name.starts_with("architect_")
            || name == &plan.project
            || plan
                .contracts
                .get(name)
                .is_some_and(|c| c.scheduled_total.is_some())
        {
            return Err(invalid(format!("reserved library export {name}")));
        }
        if !exports.insert(name.clone()) {
            return Err(invalid(format!("duplicate library export {name}")));
        }
    }
    Ok(())
}

pub(super) fn check_name(name: &str) -> io::Result<()> {
    if library::is_module_name(name) && !matches!(name, "union" | "macro_rules" | "safe" | "raw") {
        Ok(())
    } else {
        Err(invalid(format!(
            "expected a Rust name in snake_case, got {name:?}"
        )))
    }
}

pub(super) fn validate_names(plan: &Blueprint) -> io::Result<()> {
    validate_exports(plan)?;
    for (name, assignment) in &plan.modules {
        if matches!(name.as_str(), "main" | "lib" | "mod") {
            return Err(invalid(format!("reserved module {name}")));
        }
        for case in assignment.examples.keys() {
            check_name(case)?;
        }
    }
    for (module, contract) in &plan.contracts {
        if module != "main" {
            check_name(module)?;
        }
        if matches!(module.as_str(), "lib" | "mod" | "build" | "search")
            || module.starts_with("architect_")
        {
            return Err(invalid(format!("reserved contract module {module}")));
        }
        if let Some(total) = &contract.scheduled_total {
            if module == "main" {
                return Err(invalid(
                    "a scheduled total needs its own calculation module",
                ));
            }
            check_name(&total.rule)?;
        }
        if let Some(rule) = &contract.grouped_rates {
            check_name(&rule.entry)?;
        }
        for name in contract.checks.keys() {
            check_name(name)?;
        }
    }
    if plan.scheduled_totals().next().is_some() && plan.contracts.contains_key("scheduled_total") {
        return Err(invalid(
            "scheduled_total is reserved for the generated report",
        ));
    }
    check_name(&plan.project)?;
    if matches!(
        plan.project.as_str(),
        "std" | "core" | "alloc" | "test" | "proc_macro" | "workloads" | "blueprint"
    ) {
        return Err(invalid("reserved Rust package name"));
    }
    let mut modules = BTreeSet::new();
    for (name, fields) in &plan.records {
        if matches!(
            name.as_str(),
            "String"
                | "Vec"
                | "BTreeMap"
                | "BTreeSet"
                | "RecordIndex"
                | "BoundedQueue"
                | "ZeroCapacity"
                | "PartialPlan"
                | "PlanError"
                | "Result"
                | "Option"
        ) || !name.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
            || !name.bytes().all(|b| b.is_ascii_alphanumeric())
            || !modules.insert(record_module(name))
        {
            return Err(invalid(format!(
                "expected a distinct PascalCase record name, got {name:?}"
            )));
        }
        check_name(&record_module(name))?;
        for field in fields.keys() {
            check_name(field)?;
        }
    }
    for (name, flow) in &plan.workflows {
        check_name(name)?;
        for ty in [&flow.source, &flow.result] {
            if !ty.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
                || !ty.bytes().all(|b| b.is_ascii_alphanumeric())
                || ty == "Self"
            {
                return Err(invalid(format!("invalid workflow type {ty:?}")));
            }
            check_name(&record_module(ty))?;
        }
    }
    for name in plan
        .services
        .keys()
        .chain(plan.factories.keys())
        .chain(plan.services.values().filter_map(|s| s.policy.as_ref()))
    {
        check_name(name)?;
    }
    Ok(())
}

pub(super) fn record_module(name: &str) -> String {
    let mut output = String::new();
    for letter in name.chars() {
        if !output.is_empty() && letter.is_ascii_uppercase() {
            output.push('_');
        }
        output.push(letter.to_ascii_lowercase());
    }
    output
}

pub(super) fn field_type(kind: Field) -> &'static str {
    match kind {
        Field::Text => "String",
        Field::Bool => "bool",
        Field::U64 => "u64",
        Field::Ids => "Vec<u64>",
    }
}

fn record_source(name: &str, fields: &BTreeMap<String, Field>) -> String {
    let mut code = format!("#[derive(Clone,Debug,PartialEq,Eq)]\npub struct {name} {{\n");
    for (field, kind) in fields {
        let ty = field_type(*kind);
        let _ = writeln!(code, "pub {field}: {ty},");
    }
    code.push_str("}\n");
    code
}

// Rust implements Eq on tuples up to twelve elements. Nest larger projections.
fn agreement_payload(fields: &[String]) -> String {
    if let [field] = fields {
        return format!("&record.{field}");
    }
    if fields.len() > 12 {
        let (left, right) = fields.split_at(fields.len() / 2);
        return format!(
            "({}, {})",
            agreement_payload(left),
            agreement_payload(right)
        );
    }
    let fields = fields
        .iter()
        .map(|field| format!("&record.{field}"))
        .collect::<Vec<_>>()
        .join(",");
    format!("({fields})")
}

fn history_source(name: &str, record: &str, key: &str, revision: &str) -> String {
    format!(
        r"
use crate::patterns::group_by_key::group_by_key;
use std::collections::BTreeMap;

/// Group supplied revisions oldest first. The first row wins a revision tie.
pub fn {name}(records: &[{record}]) -> BTreeMap<u64, Vec<&{record}>> {{
    let mut history = group_by_key(records, |row| row.{key});
    for versions in history.values_mut() {{
        versions.sort_by_key(|row| row.{revision});
        versions.dedup_by_key(|row| row.{revision});
    }}
    history
}}"
    )
}

fn changes_source(name: &str, record: &str, from: &str) -> String {
    format!(
        r"
use std::collections::BTreeMap;

/// Compare consecutive observed revisions within each ID, in ascending ID order.
pub fn {name}(records: &[{record}]) -> Vec<(&{record}, &{record})> {{
    from_history(&super::{from}(records))
}}

pub(crate) fn from_history<'a>(history: &BTreeMap<u64, Vec<&'a {record}>>) -> Vec<(&'a {record}, &'a {record})> {{
    history.values()
        .flat_map(|versions| versions.iter().zip(versions.iter().skip(1)))
        .map(|(&before, &after)| (before, after))
        .collect()
}}"
    )
}

fn eligible_rows(service: &Service) -> String {
    let Some(predicate) = &service.policy else {
        return "records".into();
    };
    let rows = if service.from.is_some() {
        "records"
    } else {
        "records.iter()"
    };
    format!("{rows}.filter(|record| crate::policies::{predicate}(record))")
}

fn service_source(name: &str, service: &Service) -> io::Result<String> {
    let record = &service.record;
    let key = &service.key;
    let from = &service.from;
    let entry = |output: &str| {
        let mut head = format!("pub fn {name}(records: &[{record}]) -> {output} {{");
        if let Some(upstream) = from {
            let selected = output.replace("'_", "'a");
            let _ = writeln!(head, "
                from_selected(super::{upstream}(records).into_values())
            }}

            pub(crate) fn from_selected<'a>(records: impl Iterator<Item=&'a {record}>) -> {selected} {{");
        }
        head
    };
    let eligible = eligible_rows(service);
    let rev = || {
        service
            .revision
            .as_deref()
            .ok_or_else(|| invalid("missing revision"))
    };
    let selection = from.as_ref().map_or_else(
        || "The last eligible row wins for repeated IDs.".to_owned(),
        |source| format!("Use `{source}` before checking eligibility."),
    );
    let code = match service.pattern {
        Pattern::Lookup => format!(
            r"
use crate::patterns::latest_by_key::latest_by_key;
use std::collections::BTreeMap;

/// Index the first supplied record per ID.
pub fn {name}(records: &[{record}]) -> BTreeMap<u64, &{record}> {{
    latest_by_key(records, |row| row.{key}, |_| ())
}}"
        ),
        Pattern::History => history_source(name, record, key, rev()?),
        Pattern::Changes => changes_source(
            name,
            record,
            from.as_deref().ok_or_else(|| invalid("missing history"))?,
        ),
        Pattern::Latest => format!(
            r"
use crate::patterns::latest_by_key;
use std::collections::BTreeMap;

/// Select the highest revision per key. The first row wins ties.
pub fn {name}(records: &[{record}]) -> BTreeMap<u64,&{record}> {{
    latest_by_key::latest_by_key(records, |record| record.{key}, |record| record.{revision})
}}",
            revision = rev()?
        ),
        Pattern::Consensus => {
            let payload = agreement_payload(&service.agree);
            format!(
                r"
use crate::patterns::latest_consensus;
use std::collections::{{BTreeMap,BTreeSet}};

/// Separate disagreements at the latest revision without falling back to older rows.
/// Reuse the agreed map across views. `agreed.values().copied()` yields `&{record}` without cloning records.
pub fn {name}(records: &[{record}]) -> (BTreeMap<u64,&{record}>,BTreeSet<u64>) {{
    latest_consensus::latest_consensus(records,|record| record.{key}, |record| record.{revision}, |record| {payload})
}}",
                revision = rev()?
            )
        }
        Pattern::Search => {
            let words = service
                .text
                .iter()
                .map(|field| format!("record.{field}.as_str()"))
                .collect::<Vec<_>>()
                .join(",");
            format!(
                r"

/// Index eligible records by ID. {selection}
{head}
    crate::search::SearchResults::new({eligible}, |record| record.{key}, |record| [{words}])
}}",
                head = entry(&format!("crate::search::SearchResults<'_, {record}>"))
            )
        }
        Pattern::Schedule => format!(
            r"
use crate::patterns::partial_plan::{{self,PartialPlan,PlanError}};
use std::collections::BTreeMap;

/// Plan eligible records in waves. Excluded prerequisites count as missing.
/// {selection}
///
/// # Errors
/// Returns the planning error if the remaining graph cannot be scheduled.
{head}
    let mut prerequisites = BTreeMap::new();
    for record in {eligible} {{
        prerequisites.insert(record.{key},record.{requires}.iter().copied().collect());
    }}
    partial_plan::partial_plan(&prerequisites)
}}",
            head = entry("Result<PartialPlan<u64>, PlanError<u64>>"),
            requires = service
                .requires
                .as_deref()
                .ok_or_else(|| invalid("missing prerequisites"))?
        ),
    };
    Ok(format!("use crate::domain::{record};{code}\n"))
}

pub(super) fn render(resolved: &ResolvedBlueprint) -> io::Result<Project> {
    let plan = resolved.design();
    validate_names(plan)?;
    let mut project = Project {
        library: super::guide::library(plan),
        ..Project::default()
    };
    project.patterns(resolved)?;
    if project.required.is_empty() && !project.library {
        return Err(invalid("no inherited checks"));
    }
    let mut records = String::new();
    let table_records: BTreeSet<_> = plan.tables.values().map(|table| &table.record).collect();
    for (name, fields) in &plan.records {
        let module = record_module(name);
        let _ = writeln!(records, "mod {module};\npub use {module}::{name};");
        let mut source = record_source(name, fields);
        if table_records.contains(name) && super::tables::copyable(plan, name) {
            source.insert_str(0, "#[derive(Copy)]\n");
        }
        if let Some(values) = plan.defaults.get(name) {
            use crate::domain::contracts::Value;
            if values.values().all(|value| match value {
                Value::Flag(v) => !v,
                Value::Number(v) => *v == 0,
                Value::Text(v) => v.is_empty(),
                Value::List(v) => v.is_empty(),
            }) {
                source.insert_str(0, "#[derive(Default)]\n");
            } else {
                let _ = writeln!(
                    source,
                    "impl ::std::default::Default for {name} {{ fn default() -> Self {{ Self {{"
                );
                for (field, value) in values {
                    let _ = writeln!(source, "{field}: {},", super::acceptance::literal(value));
                }
                source.push_str("} } }");
            }
        }
        project.add(format!("src/domain/{module}.rs"), source);
    }
    if !records.is_empty() {
        project.add("src/domain/mod.rs", records);
    }
    let mut policies = BTreeSet::new();
    for (name, service) in &plan.services {
        let mut source = service_source(name, service)?;
        if let Some(policy) = &service.policy
            && let Some(rule) = plan.policies.get(policy)
        {
            source.insert_str(0, &format!("// Policy {policy}: {}\n", rule.intent));
        }
        project.add(format!("src/services/{name}.rs"), source);
        if let Some(policy) = &service.policy {
            policies.insert(policy.clone());
            let record = &service.record;
            let seed = format!(
                "use crate::domain::{record};\n\n/// Exclude every record until the business rule is implemented.\npub fn {policy}(_record: &{record}) -> bool {{ false }}\n"
            );
            project
                .seeds
                .insert(format!("src/policies/{policy}.rs"), seed.into_bytes());
        }
    }
    project.declarations("policies", &policies, true);
    project.declarations("services", &plan.services.keys().cloned().collect(), true);
    for (name, factory) in &plan.factories {
        let record = &factory.record;
        let capacity = factory.capacity;
        project.add(
            format!("src/factories/{name}.rs"),
            format!(
                r"
use crate::domain::{record};
use crate::patterns::bounded_queue::{{BoundedQueue,ZeroCapacity}};

/// Build the queue at its configured limit.
///
/// # Errors
/// Returns an error for a zero limit.
pub fn {name}() -> Result<BoundedQueue<{record}>,ZeroCapacity> {{
    BoundedQueue::new({capacity})
}}
"
            ),
        );
    }
    project.declarations("factories", &plan.factories.keys().cloned().collect(), true);
    if !plan.workflows.is_empty() {
        super::workflow::render(&mut project, plan)?;
    }
    library_root(&mut project, plan);
    manifest(&mut project, resolved)?;
    Ok(project)
}

fn library_root(project: &mut Project, plan: &Blueprint) {
    let mut root = if project.library {
        format!("//! The `{}` library.\n", plan.project)
    } else {
        super::guide::crate_docs(plan)
    };
    root.push_str("#![forbid(unsafe_code)]\n");
    root.push_str(&super::safety::crate_rule());
    if plan.scheduled_totals().next().is_some() {
        super::total::types(project);
        root.push_str("pub mod scheduled_total;\n");
    }
    for group in LIBRARY_GROUPS {
        if project.managed.contains_key(&format!("src/{group}/mod.rs")) {
            let _ = writeln!(root, "pub mod {group};");
        }
    }
    if plan
        .services
        .values()
        .any(|service| service.pattern == Pattern::Search)
    {
        root.push_str("pub mod search;\n");
        project.add("src/search.rs", include_str!("search.rs.in"));
    }
    for module in &plan.exports {
        if !plan.tables.is_empty() && plan.console.as_ref() == Some(module) {
            let session = include_str!("routed_session.rs.in")
                .replace("FIELDS", "pub(crate) tables: super::tables::Tables");
            project.add("src/commands/session.rs", session);
            let _ = writeln!(root, "pub use commands::session as {module};");
            continue;
        }
        let _ = writeln!(root, "pub mod {module};");
        let path = format!("src/{module}.rs");
        project.exports.insert(path.clone());
        project.seeds.insert(
            path,
            if plan.console.as_ref() == Some(module) {
                if plan.commands.is_empty() && plan.queries.is_empty() {
                    include_bytes!("session.rs.in").to_vec()
                } else {
                    include_str!("routed_session.rs.in")
                        .replace("FIELDS", "")
                        .into_bytes()
                }
            } else {
                format!("//! Application code for {module}.\n").into_bytes()
            },
        );
    }
    super::assignments::declare(plan, project, &mut root);
    super::commands::declare(plan, project, &mut root);
    project.add("src/lib.rs", root);
}

fn manifest(project: &mut Project, resolved: &ResolvedBlueprint) -> io::Result<()> {
    let plan = resolved.design();
    project.add("rust-toolchain.toml", files::TOOLCHAIN);
    project
        .seeds
        .insert(".gitignore".into(), b"/target\n".to_vec());
    let mut main = if plan.console.is_some() {
        String::new()
    } else {
        String::from(
            "//! Wire inputs here. Keep business calculations in a named sibling module.\n",
        )
    };
    for (module, contract) in &plan.contracts {
        if module != "main" {
            if !plan.exports.contains(module) {
                let _ = writeln!(main, "mod {module};");
            }
            let mut seed = format!("//! {}\n", contract.responsibility);
            if let Some(total) = &contract.scheduled_total {
                let signature = super::total::signature(total);
                let _ = writeln!(
                    seed,
                    "//! Implement `{signature}` for a single accepted line."
                );
            }
            project
                .seeds
                .insert(format!("src/{module}.rs"), seed.into_bytes());
        }
    }
    if let Some(module) = &plan.console {
        project.fixed_console = true;
        // Numeric commands refuse a line with invalid text. Other consoles stop, because they could store it.
        let (lines, text) = if plan.commands.is_empty() && plan.queries.is_empty() {
            ("lines()", "line?")
        } else {
            (
                r"split(b'\n')",
                "String::from_utf8_lossy(&line?).into_owned()",
            )
        };
        main = include_str!("console.rs.in")
            .replace("LINES", lines)
            .replace("TEXT", text)
            .replace("PACKAGE", &plan.project)
            .replace("MODULE", module)
            + &main;
    } else {
        main.push_str("fn main() {}\n");
    }
    if !project.library {
        project
            .seeds
            .insert("src/main.rs".into(), main.as_bytes().to_vec());
    }
    let (mut tests, bench) = super::fixtures::workloads(plan);
    for (module, total) in plan.scheduled_totals() {
        super::total::checks(
            &mut tests,
            plan,
            module,
            total,
            total.selection(plan).map_err(invalid)?,
        );
    }
    if !tests.trim().is_empty() {
        for case in tests.split("#[test]").skip(1) {
            let (name, _) = case
                .trim_start()
                .strip_prefix("fn ")
                .and_then(|s| s.split_once('('))
                .ok_or_else(|| invalid("missing generated test name"))?;
            if !project.required.insert(name.to_owned()) {
                return Err(invalid(format!("duplicate generated check {name}")));
            }
        }
        project.add("tests/blueprint.rs", tests);
    }
    let mut manifest = package(resolved)?;
    if !bench.trim().is_empty() {
        project.add("benches/workloads.rs", bench);
        manifest.push_str("\n[[bench]]\nname = \"workloads\"\nharness = false\n");
    }
    super::safety::settings(project, plan, &mut manifest);
    project.add("Cargo.toml", manifest);
    Ok(())
}

/// The generated crate's name and the libraries its plan allows.
fn package(resolved: &ResolvedBlueprint) -> io::Result<String> {
    let plan = resolved.design();
    let mut manifest = format!(
        "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\n",
        plan.project
    );
    let mut dependencies = library::dependencies(resolved.pins());
    for name in &plan.libraries {
        dependencies.insert(files::library(name)?);
    }
    for dep in dependencies {
        manifest.push_str(dep);
        manifest.push('\n');
    }
    if !plan.test_libraries.is_empty() {
        manifest.push_str("\n[dev-dependencies]\n");
        for name in &plan.test_libraries {
            manifest.push_str(files::test_library(name)?);
            manifest.push('\n');
        }
    }
    Ok(manifest)
}
