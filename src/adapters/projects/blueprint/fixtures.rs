//! Generate exercises of the blueprint's public service and factory bindings.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::domain::blueprint::{Blueprint, Field, Pattern, Service};

const INVALID_BINDING: &str = "compile_error!(\"invalid workload binding\");\n";

pub(super) fn workloads(plan: &Blueprint) -> (String, String) {
    let mut tests = String::from("//! Behavioral checks of the blueprint bindings.\n");
    let mut benches = String::from(
        "//! Fixed-input service workload timings.\nfn main() {\nif cfg!(debug_assertions) { return; }\n",
    );
    for (name, service) in &plan.services {
        let Some(fields) = plan.records.get(&service.record) else {
            tests.push_str(INVALID_BINDING);
            continue;
        };
        tests.push_str(&service_checks(plan, name, service, fields));
        if service.policy.is_none() {
            benches.push_str(&service_benchmark(plan, name, service, fields));
        }
    }
    for (name, factory) in &plan.factories {
        let Some(fields) = plan.records.get(&factory.record) else {
            tests.push_str(INVALID_BINDING);
            continue;
        };
        tests.push_str(&factory_checks(
            &plan.project,
            name,
            &factory.record,
            factory.capacity,
            fields,
        ));
    }
    benches.push_str("}\n");
    if plan
        .services
        .values()
        .all(|service| service.policy.is_some())
    {
        benches.clear();
    }
    if plan.services.is_empty() && plan.factories.is_empty() {
        tests.clear();
    }
    (tests, benches)
}

pub(super) fn fixture(fields: &BTreeMap<String, Field>, values: &[(&str, &str)]) -> String {
    let mut row = String::from("FixtureRecord { ");
    for (field, value) in values {
        row.push_str(field);
        if field != value {
            row.push_str(": ");
            row.push_str(value);
        }
        row.push_str(", ");
    }
    for (name, kind) in fields {
        if values.iter().any(|(field, _)| *field == name) {
            continue;
        }
        let value = match kind {
            Field::Bool => "false",
            Field::Text => "String::new()",
            Field::U64 => "0",
            Field::Ids => "Vec::new()",
        };
        let _ = write!(row, "{name}: {value}, ");
    }
    row.push_str(" }");
    row
}

fn append_rows(output: &mut String, fields: &BTreeMap<String, Field>, rows: &[&[(&str, &str)]]) {
    output.push_str("let rows = [\n");
    for row in rows {
        output.push_str(&fixture(fields, row));
        output.push_str(",\n");
    }
    output.push_str("];\n");
}

fn changed(field: Field) -> &'static str {
    match field {
        Field::Text => "String::from(\"changed\")",
        Field::U64 => "42",
        Field::Bool => "true",
        Field::Ids => "vec![42]",
    }
}

fn service_checks(
    plan: &Blueprint,
    name: &str,
    service: &Service,
    fields: &BTreeMap<String, Field>,
) -> String {
    let record = &service.record;
    let project = &plan.project;
    let invoke = format!("{project}::services::{name}");
    let behavior = match service.pattern {
        _ if service.policy.is_some() => "handles_an_empty_input",
        Pattern::Lookup => "keeps_the_first_row_per_id",
        Pattern::History => "orders_revisions_and_keeps_the_first_tie",
        Pattern::Changes => "compares_neighbors_without_crossing_ids",
        Pattern::Latest => "selects_the_first_winner_for_each_id",
        Pattern::Consensus => "accepts_replays_at_the_latest_revision",
        Pattern::Search => "indexes_selected_fields_and_pages_matching_ids",
        Pattern::Schedule => "isolates_missing_prerequisites_and_orders_work",
    };
    let mut output =
        format!("\n#[test]\nfn {name}_{behavior}() {{\nuse {project}::domain::FixtureRecord;\n");
    let empty = match service.pattern {
        Pattern::Lookup | Pattern::History | Pattern::Changes | Pattern::Latest => {
            format!("assert!({invoke}(&[] as &[FixtureRecord]).is_empty());\n")
        }
        Pattern::Consensus => format!(
            "let (selected, disputed) = {invoke}(&[] as &[FixtureRecord]);\nassert!(selected.is_empty() && disputed.is_empty());\n"
        ),
        Pattern::Search => format!(
            "let index = {invoke}(&[] as &[FixtureRecord]);\nassert_eq!(index.page(\"\", 0, std::num::NonZeroUsize::MIN), (0, vec![]));\n"
        ),
        Pattern::Schedule => format!(
            "let schedule = {invoke}(&[] as &[FixtureRecord]).expect(\"empty schedule\");\nassert!(schedule.waves.is_empty() && schedule.blocked.is_empty());\n"
        ),
    };
    output.push_str(&empty);
    if let Some(policy) = &service.policy {
        output.push_str("}\n");
        let _ = writeln!(
            output,
            "\n#[test]\nfn {name}_applies_{policy}_to_a_record() {{\nuse {project}::domain::FixtureRecord;"
        );
        append_rows(&mut output, fields, &[&[(&service.key, "17")]]);
        let _ = writeln!(
            output,
            "let included = {project}::policies::{policy}(&rows[0]);"
        );
        match service.pattern {
            Pattern::Search => {
                let _ = writeln!(
                    output,
                    "let matches = {invoke}(&rows);\nassert_eq!(matches.get(17), included.then_some(&rows[0]));"
                );
            }
            Pattern::Schedule => {
                let _ = writeln!(
                    output,
                    "let plan = {invoke}(&rows).expect(\"one independent record\");\nassert!(plan.blocked.is_empty());\nassert_eq!(plan.waves, if included {{vec![vec![17]]}} else {{vec![]}});"
                );
            }
            _ => return INVALID_BINDING.to_owned(),
        }
    } else {
        let cases = match service.pattern {
            Pattern::Lookup | Pattern::History | Pattern::Changes => {
                record_checks(plan, service, fields, &invoke)
            }
            Pattern::Latest => latest_checks(service, fields, &invoke),
            Pattern::Consensus => consensus_checks(service, fields, &invoke, name, project),
            Pattern::Search => search_checks(plan, service, fields, &invoke),
            Pattern::Schedule => schedule_checks(plan, service, fields, &invoke),
        };
        output.push_str(&cases);
    }
    output.push_str("}\n");
    output.replace("FixtureRecord", record)
}

fn record_checks(
    plan: &Blueprint,
    service: &Service,
    fields: &BTreeMap<String, Field>,
    invoke: &str,
) -> String {
    let mut output = String::new();
    let key = service.key.as_str();
    if service.pattern == Pattern::Lookup {
        append_rows(
            &mut output,
            fields,
            &[&[(key, "4")], &[(key, "1")], &[(key, "4")]],
        );
        let _ = writeln!(
            output,
            "let selected = {invoke}(&rows);\nassert_eq!(selected.len(), 2);\nassert!(std::ptr::eq(selected[&4], &rows[0]));"
        );
        return output;
    }
    let Some(revision) = service
        .revision
        .as_deref()
        .or_else(|| source_revision(plan, service))
    else {
        return INVALID_BINDING.to_owned();
    };
    append_rows(
        &mut output,
        fields,
        &[
            &[(key, "4"), (revision, "9")],
            &[(key, "4"), (revision, "2")],
            &[(key, "1"), (revision, "3")],
            &[(key, "4"), (revision, "9")],
            &[(key, "4"), (revision, "5")],
        ],
    );
    if service.pattern == Pattern::History {
        let _ = writeln!(
            output,
            "let history = {invoke}(&rows);
            assert_eq!(history[&1], [&rows[2]]);
            assert_eq!(history[&4], [&rows[1], &rows[4], &rows[0]]);
            assert!(std::ptr::eq(history[&4][2], &rows[0]));"
        );
    } else {
        let _ = writeln!(
            output,
            "let changes = {invoke}(&rows);
            assert_eq!(changes, [(&rows[1], &rows[4]), (&rows[4], &rows[0])]);
            assert!(std::ptr::eq(changes[1].1, &rows[0]));"
        );
    }
    output
}

fn latest_checks(service: &Service, fields: &BTreeMap<String, Field>, invoke: &str) -> String {
    let key = service.key.as_str();
    let Some(revision) = service.revision.as_deref() else {
        return INVALID_BINDING.to_owned();
    };
    let mut output = String::new();
    append_rows(
        &mut output,
        fields,
        &[
            &[(key, "17"), (revision, "2")],
            &[(key, "9"), (revision, "3")],
            &[(key, "17"), (revision, "5")],
            &[(key, "17"), (revision, "5")],
            &[(key, "9"), (revision, "1")],
        ],
    );
    let _ = writeln!(
        output,
        "let selected = {invoke}(&rows);\nassert_eq!(selected.keys().copied().collect::<Vec<_>>(), [9, 17]);\nassert!(std::ptr::eq(selected[&9], &rows[1]));\nassert!(std::ptr::eq(selected[&17], &rows[2]));"
    );
    output
}

fn consensus_checks(
    service: &Service,
    fields: &BTreeMap<String, Field>,
    invoke: &str,
    name: &str,
    project: &str,
) -> String {
    let key = service.key.as_str();
    let Some(revision) = service.revision.as_deref() else {
        return INVALID_BINDING.to_owned();
    };
    let mut output = String::new();
    let old = [(key, "7"), (revision, "1")];
    let newest = [(key, "7"), (revision, "5")];
    let mut tied = newest.to_vec();
    if let Some((field, ty)) = fields.iter().find(|(field, _)| {
        field.as_str() != key && field.as_str() != revision && !service.agree.contains(field)
    }) {
        tied.push((field.as_str(), changed(*ty)));
    }
    append_rows(&mut output, fields, &[&old, &newest, &tied]);
    let _ = writeln!(
        output,
        "let (selected, disputed) = {invoke}(&rows);\nassert!(disputed.is_empty());\nassert_eq!(selected.len(), 1);\nassert!(std::ptr::eq(selected[&7], &rows[1]));"
    );
    for field in &service.agree {
        let Some(ty) = fields.get(field) else {
            return INVALID_BINDING.to_owned();
        };
        let _ = writeln!(
            output,
            "}}\n\n#[test]\nfn {name}_disputes_a_change_to_{field}() {{\nuse {project}::domain::FixtureRecord;"
        );
        let different = [(key, "7"), (revision, "5"), (field, changed(*ty))];
        append_rows(&mut output, fields, &[&old, &newest, &different]);
        let _ = writeln!(
            output,
            "let (selected, disputed) = {invoke}(&rows);\nassert!(selected.is_empty());\nassert_eq!(disputed, std::collections::BTreeSet::from([7]));"
        );
    }
    output
}

fn source_revision<'a>(plan: &'a Blueprint, service: &Service) -> Option<&'a str> {
    let source = plan.services.get(service.from.as_deref()?)?;
    source.revision.as_deref()
}

fn search_checks(
    plan: &Blueprint,
    service: &Service,
    fields: &BTreeMap<String, Field>,
    invoke: &str,
) -> String {
    let key = service.key.as_str();
    let Some(first_text) = service.text.first() else {
        return INVALID_BINDING.to_owned();
    };
    let words: Vec<_> = service
        .text
        .iter()
        .enumerate()
        .map(|(index, field)| (field.as_str(), format!("needle{index}")))
        .collect();
    let literals: Vec<_> = words
        .iter()
        .map(|(field, word)| (*field, format!("String::from(\"{word}\")")))
        .collect();
    let mut current = vec![(key, "11")];
    current.extend(
        literals
            .iter()
            .map(|(field, value)| (*field, value.as_str())),
    );
    let mut other = vec![
        (key, "22"),
        (first_text.as_str(), "String::from(\"needle0 ΟΣ\")"),
    ];
    if let Some((field, _)) = fields
        .iter()
        .find(|(field, ty)| matches!(ty, Field::Text) && !service.text.contains(field))
    {
        current.push((field, "String::from(\"excludedword\")"));
    }
    let mut stale = vec![
        (key, "11"),
        (first_text.as_str(), "String::from(\"staleword\")"),
    ];
    let mut rows = vec![current.as_slice(), other.as_slice()];
    if service.from.is_some() {
        if let Some(revision) = source_revision(plan, service) {
            current.push((revision, "5"));
            other.push((revision, "3"));
            stale.push((revision, "1"));
        }
        rows = vec![&current, &other, &stale];
    }
    let mut output = String::new();
    append_rows(&mut output, fields, &rows);
    let _ = writeln!(
        output,
        "let index = {invoke}(&rows);\nlet size = std::num::NonZeroUsize::MIN;\nassert_eq!(index.get(11), Some(&rows[0]));\nassert_eq!(index.get(22), Some(&rows[1]));\nassert_eq!(index.page(\"\", 0, size), (2, vec![11]));\nassert_eq!(index.page(\"needle0\", 0, size), (2, vec![11]));\nassert_eq!(index.page(\"needle0\", 1, size), (2, vec![22]));\nassert_eq!(index.page(\"ος\", 0, size), (1, vec![22]));\nassert_eq!(index.page(\"needle0\", usize::MAX, size), (2, vec![]));\nassert_eq!(index.page(\"excludedword\", 0, size), (0, vec![]));\nassert_eq!(index.page(\"staleword\", 0, size), (0, vec![]));"
    );
    for (_, word) in words.iter().skip(1) {
        let _ = writeln!(
            output,
            "assert_eq!(index.page(\"{word}\", 0, size), (1, vec![11]));"
        );
    }
    output
}

fn schedule_checks(
    plan: &Blueprint,
    service: &Service,
    fields: &BTreeMap<String, Field>,
    invoke: &str,
) -> String {
    let key = service.key.as_str();
    let Some(requires) = service.requires.as_deref() else {
        return INVALID_BINDING.to_owned();
    };
    let mut inputs = [
        vec![(key, "12")],
        vec![(key, "4"), (requires, "vec![12]")],
        vec![(key, "19"), (requires, "vec![99]")],
        vec![(key, "23"), (requires, "vec![19]")],
        vec![(key, "30"), (requires, "vec![30]")],
    ];
    let mut stale = vec![(key, "4"), (requires, "vec![77]")];
    if let Some(revision) = source_revision(plan, service) {
        for row in &mut inputs {
            row.push((revision, "5"));
        }
        stale.push((revision, "1"));
    }
    let mut rows: Vec<_> = inputs.iter().map(Vec::as_slice).collect();
    if service.from.is_some() {
        rows.push(&stale);
    }
    let mut output = String::new();
    append_rows(&mut output, fields, &rows);
    let _ = writeln!(
        output,
        "let schedule = {invoke}(&rows).expect(\"valid schedule fixture\");\nassert_eq!(schedule.waves, vec![vec![12], vec![4]]);\nassert_eq!(schedule.blocked, std::collections::BTreeMap::from([(19, std::collections::BTreeSet::from([99])), (23, std::collections::BTreeSet::from([99])), (30, std::collections::BTreeSet::from([30]))]));"
    );
    output
}

fn factory_checks(
    project: &str,
    name: &str,
    record: &str,
    capacity: usize,
    fields: &BTreeMap<String, Field>,
) -> String {
    let other = fixture(fields, &[]);
    let first = fields.first_key_value().map_or_else(
        || INVALID_BINDING.to_owned(),
        |(field, ty)| fixture(fields, &[(field.as_str(), changed(*ty))]),
    );
    let mut output = format!(
        "\n#[test]\nfn {name}_preserves_arrival_order() {{\nuse {project}::domain::FixtureRecord;\nlet mut queue = {project}::factories::{name}().expect(\"positive capacity\");\nassert!(queue.is_empty());\nlet first = {first};\nqueue.try_push(first.clone()).expect(\"first item fits\");\n"
    );
    if capacity > 1 {
        let _ = writeln!(output, "let next = {other};");
    }
    if capacity <= 128 {
        if capacity > 1 {
            let _ = writeln!(
                output,
                "for _ in 1..{capacity} {{ queue.try_push(next.clone()).expect(\"item fits\"); }}"
            );
        }
        let _ = writeln!(
            output,
            "assert_eq!(queue.len(), {capacity});\nlet rejected = queue.try_push(first.clone()).expect_err(\"capacity reached\");\nassert_eq!(rejected.into_item(), first);"
        );
    } else {
        output.push_str(
            "queue.try_push(next.clone()).expect(\"second item fits\");\nassert_eq!(queue.len(), 2);\n",
        );
    }
    output.push_str("assert_eq!(queue.pop(), Some(first));\n");
    if capacity > 128 {
        output.push_str("assert_eq!(queue.pop(), Some(next.clone()));\n");
    } else if capacity > 1 {
        let _ = writeln!(
            output,
            "for _ in 1..{capacity} {{ assert_eq!(queue.pop(), Some(next.clone())); }}"
        );
    }
    output.push_str("assert_eq!(queue.pop(), None);\nassert!(queue.is_empty());\n}\n");
    output.replace("FixtureRecord", record)
}

fn service_benchmark(
    plan: &Blueprint,
    name: &str,
    service: &Service,
    fields: &BTreeMap<String, Field>,
) -> String {
    let project = &plan.project;
    let record = &service.record;
    let mut values = vec![(service.key.as_str(), "sequence")];
    let invocation = format!("{project}::services::{name}(std::hint::black_box(&rows))");
    let operation = match service.pattern {
        Pattern::Lookup => invocation,
        Pattern::Latest | Pattern::History | Pattern::Changes | Pattern::Consensus => {
            let Some(revision) = service
                .revision
                .as_deref()
                .or_else(|| source_revision(plan, service))
            else {
                return INVALID_BINDING.to_owned();
            };
            values = vec![
                (service.key.as_str(), "sequence / 2"),
                (revision, "sequence"),
            ];
            invocation
        }
        Pattern::Search => {
            let Some(text) = service.text.first() else {
                return INVALID_BINDING.to_owned();
            };
            values.push((text, "String::from(\"needle\")"));
            format!("{invocation}.page(\"needle\", 0, std::num::NonZeroUsize::MIN)")
        }
        Pattern::Schedule => {
            let Some(requires) = service.requires.as_deref() else {
                return INVALID_BINDING.to_owned();
            };
            values.push((requires, "if sequence == 1 { Vec::new() } else { vec![1] }"));
            format!("{invocation}.expect(\"valid workload schedule\")")
        }
    };
    if service.pattern != Pattern::Changes
        && let Some(revision) = source_revision(plan, service)
    {
        values.push((revision, "sequence"));
    }
    let input = fixture(fields, &values);
    format!(
        r#"{{
use {project}::domain::FixtureRecord;
let rows: Vec<_> = (1_u64..=128).map(|sequence| {input}).collect();
let start = std::time::Instant::now();
for _ in 0..16 {{
    drop(std::hint::black_box({operation}));
}}
println!("{name}: 128 records, 16 iterations, {{:?}} total", start.elapsed());
}}
"#
    )
    .replace("FixtureRecord", record)
}
