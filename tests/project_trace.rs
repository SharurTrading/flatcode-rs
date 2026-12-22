//! Search and forward tracing from a saved design and current source.

use serde_json::{Value, json};
use std::{fmt::Write as _, fs, path::Path, process::Command};

fn project(files: &Value) -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join(".flatcode.json"),
        json!({"version": 2, "managed": {}, "seeds": [], "outline": {"project": "workshop", "files": files}}).to_string(),
    ).unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    root
}

fn write(root: &Path, path: &str, text: &str) {
    fs::write(root.join(path), text).unwrap();
}

fn query(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .current_dir(root)
        .env("PATH", "")
        .args(args)
        .output()
        .unwrap();
    if output.status.success() {
        Ok(String::from_utf8(output.stdout).unwrap())
    } else {
        assert_eq!(output.stdout, b"");
        Err(String::from_utf8(output.stderr).unwrap())
    }
}

#[test]
fn search_ranks_business_names_and_general_engineering_terms() {
    let project = project(&json!({
        "src/policy.rs": {
            "name": "policy.ready_to_print",
            "detail": "Approve only current jobs with approval and positive copies, including blocked jobs.",
            "uses": [], "starter": null
        },
        "src/production.rs": {
            "name": "workflow.plan_production", "detail": "Prepare jobs using policy.ready_to_print.",
            "uses": ["policy.ready_to_print"], "starter": null
        }
    }));
    let root = project.path();
    write(
        root,
        "src/policy.rs",
        "fn ready_to_print() -> bool { true }",
    );
    write(
        root,
        "src/production.rs",
        "fn plan_production() { ready_to_print(); }",
    );
    write(
        root,
        "src/local.rs",
        "fn approved_memberships() {}\nfn unique_events() {}\nfn volume_discount() {}\nstruct HTTPRequestLog;\n/// Aggregate inventory stock across warehouses.\nfn aggregate() {}",
    );
    for (terms, expected) in [
        ("print eligibility", "ready_to_print"),
        ("membership qualification", "approved_memberships"),
        ("event deduplication", "unique_events"),
        ("vol disc", "volume_discount"),
        ("http request log", "HTTPRequestLog"),
        ("stock warehouses", "aggregate"),
    ] {
        let hits = query(root, &["find", terms]).unwrap();
        assert!(
            hits.lines().next().unwrap().contains(expected),
            "{terms}: {hits}"
        );
    }
    write(
        root,
        "src/exact.rs",
        "fn print_eligibility() {}\nfn print_eligibility_extra() {}",
    );
    let exact = query(root, &["find", "print_eligibility"]).unwrap();
    assert!(
        exact
            .lines()
            .next()
            .unwrap()
            .contains("print_eligibility src/exact.rs:1"),
        "{exact}"
    );
    assert!(query(root, &["find", "print eligibility submarine"]).is_err());
    assert!(
        query(root, &["find", "wareh"]).is_err(),
        "partial documentation words are weak matches"
    );
}

#[test]
fn trace_preserves_design_edges_and_locations_of_current_references() {
    let project = project(&json!({
        "src/workflow.rs": {"name": "workflow.prepare_work", "detail": "Prepare work", "uses": ["service.select", "service.missing"], "starter": null},
        "src/service.rs": {"name": "service.select", "detail": "Select parts", "uses": ["record.Part", "policy.ready"], "starter": null},
        "src/record.rs": {"name": "record.Part", "detail": "Parts", "uses": [], "starter": null},
        "src/policy.rs": {"name": "policy.ready", "detail": "Ready parts", "uses": ["record.Part"], "starter": null}
    }));
    let root = project.path();
    write(root, "src/workflow.rs", "fn prepare_work() { select(); }");
    write(
        root,
        "src/service.rs",
        "fn select() { ready(); }\nfn unrelated() {}",
    );
    write(
        root,
        "src/policy.rs",
        "fn ready() { validate_part(); }\nfn validate_part() {}",
    );
    let trace = query(root, &["trace", "workflow.prepare_work"]).unwrap();
    let (planned, observed) = trace.split_once("Possible source dependencies").unwrap();
    assert!(
        planned
            .contains("+1 workflow.prepare_work src/workflow.rs -> service.select src/service.rs"),
        "{planned}"
    );
    assert!(
        planned.contains("+2 service.select src/service.rs -> policy.ready src/policy.rs"),
        "{planned}"
    );
    assert!(planned.contains("+3 policy.ready src/policy.rs -> record.Part src/record.rs (source unavailable) (already visited)"), "{planned}");
    assert!(planned.contains("service.missing (missing binding)"));
    assert!(
        observed.contains("+1 prepare_work src/workflow.rs:1 -> select src/service.rs:1"),
        "{observed}"
    );
    assert!(observed.contains("+2 select src/service.rs:1 -> ready src/policy.rs:1"));
    assert!(observed.contains("+3 ready src/policy.rs:1 -> validate_part src/policy.rs:2"));
    assert!(!observed.contains("record.Part") && !observed.contains("unrelated"));
    assert!(trace.contains("No checks run"));
    assert_eq!(
        trace,
        query(root, &["trace", "workflow.prepare_work"]).unwrap()
    );
}

#[test]
fn trace_handles_cycles_and_rejects_ambiguous_selectors() {
    let project = project(&json!({}));
    let root = project.path();
    write(
        root,
        "src/one.rs",
        "fn first() { second(); }\nfn second() { first(); second(); }\nfn total() {}",
    );
    write(root, "src/two.rs", "fn total() {}");
    let trace = query(root, &["trace", "first"]).unwrap();
    assert!(trace.contains("+1 first src/one.rs:1 -> second src/one.rs:2"));
    assert!(trace.contains("+2 second src/one.rs:2 -> first src/one.rs:1 (already visited)"));
    assert!(trace.contains("+2 second src/one.rs:2 -> second src/one.rs:2 (already visited)"));
    assert_eq!(
        trace.lines().filter(|line| line.starts_with('+')).count(),
        3
    );
    let error = query(root, &["trace", "total"]).unwrap_err();
    assert!(
        error.contains("ambiguous")
            && error.contains("src/one.rs:3")
            && error.contains("src/two.rs:1")
    );
    assert!(
        query(root, &["trace", "two::total"])
            .unwrap()
            .contains("Trace total src/two.rs:1")
    );
    assert!(
        query(root, &["trace", "src/one.rs:3"])
            .unwrap()
            .contains("Trace total src/one.rs:3")
    );
}

#[test]
fn trace_reports_output_limits_on_long_or_wide_reference_graphs() {
    let project = project(&json!({}));
    let root = project.path();
    let mut source = String::new();
    for (current, next) in (0..10).zip(1..=10) {
        writeln!(source, "fn step{current}() {{ step{next}(); }}").unwrap();
    }
    source.push_str("fn step10() {}\nfn wide() {\n");
    for helper in 0..60 {
        writeln!(source, "child{helper}();").unwrap();
    }
    source.push_str("}\n");
    for helper in 0..60 {
        writeln!(source, "fn child{helper}() {{}}").unwrap();
    }
    write(root, "src/graph.rs", &source);
    let long = query(root, &["trace", "step0"]).unwrap();
    assert!(
        long.contains("Trace limit reached") && long.contains("step6") && !long.contains("step7"),
        "{long}"
    );
    let wide = query(root, &["trace", "wide"]).unwrap();
    assert!(wide.contains("Trace limit reached"));
    assert_eq!(
        wide.lines().filter(|line| line.starts_with('+')).count(),
        48
    );
}

#[test]
fn search_can_locate_a_symptom_spanning_a_label_and_a_field_in_one_file() {
    let project = project(&json!({}));
    let root = project.path();
    write(
        root,
        "src/panel.rs",
        r#"
        fn account_badge(order: &Order) -> &str {
            if may_bill(order) { "Pending" } else { "Closed" }
        }
        fn may_bill(order: &Order) -> bool { order.authorized }
    "#,
    );
    write(
        root,
        "src/archive.rs",
        r#"const OLD_STATUS: &str = "Pending";"#,
    );
    let hits = query(root, &["find", "account badge Pending authorized order"]).unwrap();
    assert!(hits.contains("All words in the same file"));
    assert!(hits.contains("src/panel.rs"));
    assert!(!hits.contains("archive.rs"));
    assert!(query(root, &["find", "badge missing"]).is_err());
}
