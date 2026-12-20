//! Exercise blueprint delivery through the agent CLI and an independent application test.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::SystemTime,
};

const DISPATCH: &str = include_str!("../examples/blueprints/dispatch.toml");
const ACCEPTANCE: &str = r#"
use dispatch::{adapters::MemoryOrderBook, domain::WorkOrder, factories::incoming_orders,
    workflows::prepare_dispatch};
use std::{collections::{BTreeMap, BTreeSet}, num::NonZeroUsize};

fn order(order_id: u64, revision: u64, title: &str, prerequisites: Vec<u64>, cancelled: bool) -> WorkOrder {
    WorkOrder { order_id, revision, title: title.into(), crew: "field team".into(), prerequisites, cancelled }
}

#[test]
fn dispatch_uses_current_records() {
    let book = MemoryOrderBook { records: vec![
        order(1, 2, "overhead", vec![], false),
        order(1, 1, "obsolete", vec![], false),
        order(2, 2, "withdrawn", vec![], true),
        order(2, 1, "old booking", vec![], false),
        order(3, 1, "inspection", vec![1], false),
        order(4, 1, "handoff", vec![2], false),
    ] };
    let board = prepare_dispatch(&book);
    let size = NonZeroUsize::MIN;
    assert!(std::ptr::eq(board.find_orders.get(1).unwrap(), &book.records[0]));
    assert_eq!(board.find_orders.page("obsolete", 0, size), (0, vec![]));
    assert_eq!(board.find_orders.page("overhead", 0, size), (1, vec![1]));
    assert_eq!(board.find_orders.page("withdrawn", 0, size), (1, vec![2]));
    let plan = board.dispatch_waves.unwrap();
    assert_eq!(plan.waves, vec![vec![1], vec![3]]);
    assert_eq!(plan.blocked, BTreeMap::from([(4, BTreeSet::from([2]))]));
}

#[test]
fn incoming_capacity_matches_new_design() {
    let mut incoming = incoming_orders().unwrap();
    incoming.try_push(order(1, 1, "one", vec![], false)).unwrap();
    incoming.try_push(order(2, 1, "two", vec![], false)).unwrap();
    assert!(incoming.try_push(order(3, 1, "three", vec![], false)).is_err());
    assert_eq!(incoming.pop().unwrap().order_id, 1);
    assert_eq!(incoming.pop().unwrap().order_id, 2);
}
"#;

fn apply(blueprint: &Path, destination: &Path, preview: bool) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_flatcode"));
    command
        .arg("apply")
        .arg(blueprint)
        .arg("--out")
        .arg(destination);
    if preview {
        command.arg("--preview");
    }
    command.output().unwrap()
}

fn success(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, (Vec<u8>, SystemTime)> {
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(root).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            files.extend(snapshot(&path));
        } else {
            let bytes = fs::read(&path).unwrap();
            files.insert(path, (bytes, entry.metadata().unwrap().modified().unwrap()));
        }
    }
    files
}

fn check_initial_delivery(blueprint: &Path, project: &Path) {
    let handoff = success(apply(blueprint, project, false));
    assert!(handoff.contains("dispatch::workflows::prepare_dispatch(&source)"));
    assert!(handoff.contains("result.find_orders"));
    assert!(handoff.contains("src/policies/ready_for_dispatch.rs"));
    assert!(handoff.contains("reachable missing or excluded IDs"));
    let library = fs::read_to_string(project.join("src/lib.rs")).unwrap();
    assert!(library.contains("Err means the remaining graph"));
    assert!(library.contains("records: Vec<WorkOrder>"));
    assert!(library.contains("from current_orders | text title, crew"));
    let tests = fs::read_to_string(project.join("tests/blueprint.rs")).unwrap();
    assert!(tests.contains("dispatch_waves_applies_ready_for_dispatch_to_a_record"));

    let patterns = fs::read_to_string(project.join("src/patterns/mod.rs")).unwrap();
    for shared in [
        "reverse_dependencies",
        "page_range",
        "snapshot_index",
        "ranked_page",
    ] {
        assert_eq!(
            patterns.matches(&format!("mod {shared};")).count(),
            1,
            "{shared}"
        );
        assert!(project.join(format!("src/patterns/{shared}.rs")).is_file());
    }
    for unused in [
        "record_index",
        "term_postings",
        "term_spans",
        "affected_consumers",
    ] {
        assert!(!project.join(format!("src/patterns/{unused}.rs")).exists());
    }
}

fn check_unchanged_reapply(blueprint: &Path, project: &Path) {
    // A fixed timestamp detects even an identical rewrite on coarse-resolution filesystems.
    for path in snapshot(project).keys() {
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(SystemTime::UNIX_EPOCH)
            .unwrap();
    }
    let before_repeat = snapshot(project);
    let repeat = success(apply(blueprint, project, false));
    assert!(repeat.contains("no changes"));
    assert!(repeat.contains("tests passed"));
    assert!(!repeat.contains("result.find_orders"));
    assert_eq!(snapshot(project), before_repeat);
}

#[test]
fn dispatch_blueprint_creates_updates_and_preserves_business_code() {
    let workspace = tempfile::tempdir().unwrap();
    let blueprint = workspace.path().join("dispatch.toml");
    let project = workspace.path().join("dispatch");
    let starter = success(
        Command::new(env!("CARGO_BIN_EXE_flatcode"))
            .args(["apply", "--help"])
            .output()
            .unwrap(),
    );
    assert!(starter.contains(DISPATCH.trim()));
    assert!(starter.contains("Search and schedule can share policy"));
    fs::write(&blueprint, starter).unwrap();
    assert!(success(apply(&blueprint, &project, true)).contains("src/services/current_orders.rs"));
    assert!(!project.exists());
    check_initial_delivery(&blueprint, &project);
    let owned = [
        (
            "src/policies/ready_for_dispatch.rs",
            "pub fn ready_for_dispatch(record: &crate::domain::WorkOrder) -> bool { !record.cancelled }\n",
        ),
        (
            "src/main.rs",
            "fn main() { let book = dispatch::adapters::MemoryOrderBook::default(); assert!(dispatch::workflows::prepare_dispatch(&book).dispatch_waves.unwrap().waves.is_empty()); }\n",
        ),
        ("tests/acceptance.rs", ACCEPTANCE),
    ];
    for (name, source) in owned {
        fs::write(project.join(name), source).unwrap();
    }
    let before = snapshot(&project);
    let updated = DISPATCH.replace("capacity = 32", "capacity = 2");
    fs::write(&blueprint, &updated).unwrap();
    let factory = "src/factories/incoming_orders.rs";
    let preview = success(apply(&blueprint, &project, true));
    assert!(preview.contains(factory));
    assert!(preview.contains("result.find_orders"));
    assert_eq!(snapshot(&project), before);
    let update = success(apply(&blueprint, &project, false));
    assert!(update.contains(factory));
    assert!(update.contains("src/lib.rs"));
    assert!(!update.contains("result.find_orders"));
    assert!(!update.contains("New policies"));
    let after = snapshot(&project);
    assert_ne!(
        before[&project.join(factory)].0,
        after[&project.join(factory)].0
    );
    for path in [
        "src/services/current_orders.rs",
        "src/patterns/reverse_dependencies.rs",
        "src/patterns/snapshot_index.rs",
    ] {
        assert_eq!(
            before[&project.join(path)],
            after[&project.join(path)],
            "{path}"
        );
    }
    for (name, source) in owned {
        assert_eq!(fs::read_to_string(project.join(name)).unwrap(), source);
    }

    check_unchanged_reapply(&blueprint, &project);
    let tests = success(
        Command::new("cargo")
            .current_dir(&project)
            .env("CARGO_TARGET_DIR", workspace.path().join("target"))
            .args(["test", "--offline", "--locked"])
            .output()
            .unwrap(),
    );
    assert!(
        tests.contains("dispatch_uses_current_records ... ok"),
        "{tests}"
    );
    assert!(
        tests.contains("incoming_capacity_matches_new_design ... ok"),
        "{tests}"
    );

    let protected = project.join("tests/blueprint.rs");
    let mut changed = fs::read(&protected).unwrap();
    changed.extend_from_slice(b"\n// local edit\n");
    fs::write(protected, changed).unwrap();
    let drifted = snapshot(&project);
    fs::write(&blueprint, updated.replace("capacity = 2", "capacity = 4")).unwrap();
    let failure = apply(&blueprint, &project, false);
    assert!(!failure.status.success());
    assert!(String::from_utf8_lossy(&failure.stderr).contains("tests/blueprint.rs"));
    assert_eq!(snapshot(&project), drifted);
}

#[test]
fn invalid_blueprints_are_rejected_before_creating_projects() {
    let workspace = tempfile::tempdir().unwrap();
    let blueprint = workspace.path().join("invalid.toml");
    let project = workspace.path().join("project");
    for (valid, invalid) in [
        ("project = \"dispatch\"", "project = \"bad-name\""),
        ("from = \"current_orders\"", "from = \"missing_orders\""),
        ("order_id = \"u64\"", "order_id = \"text\""),
        ("prerequisites = \"ids\"", "prerequisites = \"text\""),
        ("capacity = 32", "capacity = 0"),
        ("pattern = \"latest\"", "pattern = \"eventual\""),
        ("key = \"order_id\"", ""),
        (
            "steps.find_orders = {",
            "steps.find_orders = { key = 'revision',",
        ),
        ("outputs = [", "services = ['current_orders']\noutputs = ["),
        ("[\"find_orders\", \"dispatch_waves\"]", "[]"),
        ("[\"find_orders\", \"dispatch_waves\"]", "['find_orders']"),
        (
            "[\"find_orders\", \"dispatch_waves\"]",
            "['find_orders', 'unknown']",
        ),
        (
            "[factories.incoming_orders]",
            "[services.find_orders]\npattern = 'latest'\nrecord = 'WorkOrder'\nkey = 'order_id'\nrevision = 'revision'\n\n[factories.incoming_orders]",
        ),
        ("[records.WorkOrder]", "[records.\"../Order\"]"),
        ("from = \"current_orders\"", "from = \"dispatch_waves\""),
        (
            "steps.current_orders = {",
            "steps.current_orders = { unknown = 123,",
        ),
        ("[\"title\", \"crew\"]", "[\"title\", \"title\"]"),
    ] {
        assert!(DISPATCH.contains(valid));
        fs::write(&blueprint, DISPATCH.replace(valid, invalid)).unwrap();
        let output = apply(&blueprint, &project, false);
        assert!(!output.status.success(), "accepted {invalid}");
        assert!(!output.stderr.is_empty(), "{invalid}");
        assert!(!project.exists(), "{invalid}");
    }
}

#[test]
fn fulfillment_reuses_order_services_and_exposes_only_the_requested_results() {
    let workspace = tempfile::tempdir().unwrap();
    let design = workspace.path().join("fulfillment.toml");
    let project = workspace.path().join("fulfillment");
    fs::write(
        &design,
        include_str!("../examples/blueprints/fulfillment.toml"),
    )
    .unwrap();
    let guide = success(apply(&design, &project, false));
    assert!(guide.contains("result.agreed_quotes"));
    assert!(guide.contains("agree carrier, fee_cents, accepted"));
    let dispatch = fs::read_to_string(project.join("src/workflows/plan_dispatch.rs")).unwrap();
    assert_eq!(
        dispatch
            .matches("services::current_orders(records)")
            .count(),
        1
    );
    assert!(!dispatch.contains("pub current_orders:"));
    let inquiry = fs::read_to_string(project.join("src/workflows/handle_inquiry.rs")).unwrap();
    assert!(inquiry.contains("pub current_orders:"));
    assert!(inquiry.contains("pub find_orders:"));
    assert!(!inquiry.contains("dispatch_waves"));
}

#[test]
fn agreement_checks_travel_with_the_design_and_stale_helpers_are_pruned() {
    let workspace = tempfile::tempdir().unwrap();
    let design = workspace.path().join("receiving.toml");
    let project = workspace.path().join("receiving");
    fs::write(
        &design,
        include_str!("../examples/blueprints/receiving.toml"),
    )
    .unwrap();
    success(apply(&design, &project, false));
    let tests = fs::read_to_string(project.join("tests/blueprint.rs")).unwrap();
    for field in ["grower", "crates", "accepted"] {
        assert!(tests.contains(&format!(
            "reconcile_deliveries_disputes_a_change_to_{field}"
        )));
    }
    let helper = project.join("src/patterns/latest_consensus.rs");
    assert!(helper.exists());
    let (records, _) = include_str!("../examples/blueprints/receiving.toml")
        .split_once("[services.reconcile_deliveries]")
        .unwrap();
    let grouped = r#"[workflows.review_receipts]
source = "DeliveryRegister"
result = "ReceivingReport"
record = "Delivery"
key = "delivery_id"
steps.reconcile_deliveries = { pattern = "consensus", revision = "revision", agree = ["grower", "crates", "accepted"] }
"#;
    fs::write(&design, format!("{records}{grouped}")).unwrap();
    let preview = success(apply(&design, &project, true));
    assert!(preview.contains("no changes"), "{preview}");
    let business = project.join("src/notes.rs");
    fs::write(&business, "// local notes\n").unwrap();
    fs::write(&design, "project = 'receiving'\narchitecture = 'onion'\ncomponents = ['data.latest_by_key@0.1.0']\n").unwrap();
    let changes = success(apply(&design, &project, false));
    assert!(changes.contains("remove src/patterns/latest_consensus.rs"));
    assert!(!helper.exists());
    assert!(!project.join("benches/workloads.rs").exists());
    assert!(project.join("src/patterns/latest_by_key.rs").exists());
    assert_eq!(fs::read_to_string(business).unwrap(), "// local notes\n");
}

#[test]
fn wide_agreement_compares_every_field_without_inventing_domain_defaults() {
    let workspace = tempfile::tempdir().unwrap();
    let design = workspace.path().join("measurements.toml");
    let project = workspace.path().join("measurements");
    let names = (1..=13)
        .map(|id| format!("sensor_{id}"))
        .collect::<Vec<_>>();
    let fields = names
        .iter()
        .map(|name| format!("{name}='u64'"))
        .collect::<Vec<_>>()
        .join("\n");
    let compare = names
        .iter()
        .map(|name| format!("'{name}'"))
        .collect::<Vec<_>>()
        .join(",");
    fs::write(&design,format!("project='measurements'\narchitecture='onion'\n[records.Reading]\nid='u64'\nrevision='u64'\n{fields}\n[services.review]\npattern='consensus'\nrecord='Reading'\nkey='id'\nrevision='revision'\nagree=[{compare}]\n")).unwrap();
    success(apply(&design, &project, false));
    let record = fs::read_to_string(project.join("src/domain/reading.rs")).unwrap();
    assert!(!record.contains("Default"));
    let tests = fs::read_to_string(project.join("tests/blueprint.rs")).unwrap();
    assert_eq!(
        tests
            .matches("fn review_disputes_a_change_to_sensor_")
            .count(),
        13
    );
}

#[test]
fn explicit_mutable_search_helpers_survive_changes_to_an_unrelated_factory() {
    let workspace = tempfile::tempdir().unwrap();
    let blueprint = workspace.path().join("dispatch.toml");
    let project = workspace.path().join("dispatch");
    let design = format!("components = ['search.record_index@0.1.0']\n{DISPATCH}");
    fs::write(&blueprint, &design).unwrap();
    success(apply(&blueprint, &project, false));
    let patterns = fs::read_to_string(project.join("src/patterns/mod.rs")).unwrap();
    for shared in ["record_index", "term_postings", "search_page", "page_range"] {
        assert_eq!(patterns.matches(&format!("mod {shared};")).count(), 1);
    }
    let before = snapshot(&project);
    fs::write(&blueprint, design.replace("capacity = 32", "capacity = 2")).unwrap();
    success(apply(&blueprint, &project, false));
    let after = snapshot(&project);
    for helper in ["record_index", "term_postings", "search_page"] {
        let path = project.join(format!("src/patterns/{helper}.rs"));
        assert_eq!(before[&path], after[&path]);
    }
    fs::write(&blueprint, DISPATCH).unwrap();
    let preview = success(apply(&blueprint, &project, true));
    assert!(preview.contains("remove src/patterns/term_postings.rs"));
    assert!(preview.contains("Check direct pattern imports"));
}

#[test]
fn search_results_can_also_be_a_business_record_name() {
    let workspace = tempfile::tempdir().unwrap();
    let blueprint = workspace.path().join("search.toml");
    let project = workspace.path().join("search_project");
    fs::write(&blueprint, DISPATCH.replace("WorkOrder", "SearchResults")).unwrap();
    success(apply(&blueprint, &project, false));
}
