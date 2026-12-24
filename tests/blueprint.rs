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

#[test]
fn direct_selection_borrows_local_rows_without_a_workflow() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("meters");
    let guide = success(apply(
        Path::new("examples/blueprints/direct.toml"),
        &app,
        false,
    ));
    assert!(guide.contains("meters::services::current_readings(&[Reading])"));
    assert!(guide.contains("current_readings(&rows)"));
    for layer in ["ports", "adapters", "workflows"] {
        assert!(!app.join("src").join(layer).exists());
    }
    assert!(app.join("tests/blueprint.rs").is_file());
    fs::write(
        app.join("tests/current.rs"),
        r"
use meters::domain::Reading;

#[test]
fn a_zero_reading_supersedes_the_previous_usage() {
    let first = Reading { site: 1, revision: 3, units: 7 };
    let second = Reading { site: 1, revision: 4, units: 0 };
    let rows = [first, second];
    let selected = meters::services::current_readings(&rows);
    assert_eq!(selected[&1].units, 0);
}
",
    )
    .unwrap();
    success(
        Command::new("cargo")
            .current_dir(app)
            .args(["test", "--locked", "--offline"])
            .output()
            .unwrap(),
    );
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
    assert!(guide.contains("agreed.values().copied().collect()"));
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

const ORDERS: &str = include_str!("../examples/blueprints/orders.toml");

#[test]
fn capabilities_describe_the_feature_and_service_vocabulary() {
    let map: serde_json::Value = serde_json::from_str(&success(
        Command::new(env!("CARGO_BIN_EXE_flatcode"))
            .args(["apply", "--capabilities"])
            .output()
            .unwrap(),
    ))
    .unwrap();
    for feature in ["repository", "versioned_repository", "dependency_scheduler"] {
        assert!(map["features"][feature].is_object());
    }
    for pattern in [
        "lookup",
        "latest",
        "history",
        "changes",
        "search",
        "schedule",
        "consensus",
    ] {
        assert!(map["patterns"][pattern].is_string());
    }
}

#[test]
fn order_features_share_selection_and_preserve_the_shipping_rule_when_intent_changes() {
    let workspace = tempfile::tempdir().unwrap();
    let design = workspace.path().join("orders.toml");
    let project = workspace.path().join("app");
    fs::write(&design, ORDERS).unwrap();
    let report = success(apply(&design, &project, false));
    assert!(report.contains("Release paid orders unless cancelled."));
    let desk = fs::read_to_string(project.join("src/workflows/shipping_desk.rs")).unwrap();
    assert_eq!(desk.matches("services::current_orders(records)").count(), 1);
    let orders = fs::read_to_string(project.join("src/workflows/orders.rs")).unwrap();
    assert_eq!(
        orders.matches("services::orders_history(records)").count(),
        1
    );
    assert!(
        project
            .join("src/ports/purchase_order_repository.rs")
            .exists()
    );
    assert!(project.join("src/services/orders_changes.rs").exists());
    let rule = project.join("src/policies/ready_to_ship.rs");
    let implementation = "pub fn ready_to_ship(order: &crate::domain::PurchaseOrder) -> bool { order.paid && !order.cancelled }\n";
    fs::write(&rule, implementation).unwrap();
    let updated = ORDERS.replace(
        "Release paid orders unless cancelled.",
        "Review paid orders before release.",
    );
    fs::write(&design, updated).unwrap();
    let changes = success(apply(&design, &project, false));
    assert!(changes.contains("Recheck workflow acceptance for dispatch, shipping_desk."));
    assert!(changes.contains("Review application policies ready_to_ship."));
    assert_eq!(fs::read_to_string(rule).unwrap(), implementation);
    assert!(
        fs::read_to_string(project.join("src/lib.rs"))
            .unwrap()
            .contains("Review paid orders before release.")
    );
}

#[test]
fn a_repository_can_use_business_keys_and_an_explicit_port_without_revisions() {
    let workspace = tempfile::tempdir().unwrap();
    let design = workspace.path().join("suppliers.toml");
    let project = workspace.path().join("app");
    fs::write(
        &design,
        r#"
project = "purchasing"
architecture = "onion"
[records.Supplier]
account = "u64"
name = "text"
[features.suppliers]
architecture = "repository"
record = "Supplier"
key = "account"
source = "VendorDirectory"
result = "SupplierList"
capabilities = ["search", "pagination"]
text = ["name"]
"#,
    )
    .unwrap();
    let guide = success(apply(&design, &project, false));
    assert!(guide.contains("MemoryVendorDirectory"));
    assert!(guide.contains("SupplierList"));
    assert!(guide.contains("key account"));
    assert!(!project.join("src/services/suppliers_history.rs").exists());
}

#[test]
fn ambiguous_features_and_mistyped_policy_contracts_stop_before_delivery() {
    let workspace = tempfile::tempdir().unwrap();
    let design = workspace.path().join("orders.toml");
    let project = workspace.path().join("app");
    for (original, change) in [
        ("orders.current", "orders.history"),
        ("versioned_repository", "repository"),
        ("prerequisites =", "dependencies = 'ids'\nprerequisites ="),
        ("returns = \"bool\"", "returns = 'text'"),
        ("input = \"PurchaseOrder\"", "input = 'Customer'"),
        ("Release paid orders unless cancelled.", "   "),
        ("revision = \"u64\"", "edition = 'u64'"),
        ("change_tracking", "search"),
        ("text = [\"reference\", \"supplier\"]", "text = []"),
        ("[workflows.shipping_desk]", "[workflows.orders]"),
    ] {
        assert!(ORDERS.contains(original));
        fs::write(&design, ORDERS.replace(original, change)).unwrap();
        let result = apply(&design, &project, false);
        assert!(!result.status.success(), "accepted {change}");
        assert!(!project.exists());
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn reuse_needs_complete_unchanged_scaffold_evidence_and_never_covers_business_code() {
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path();
    let home = root.join("home");
    fs::create_dir(&home).unwrap();
    let project = root.join("purchasing");
    let design = root.join("orders.toml");
    fs::write(&design, ORDERS).unwrap();
    let real_home = std::env::home_dir().unwrap();
    let run = |options: &[&str]| {
        success(
            Command::new(env!("CARGO_BIN_EXE_flatcode"))
                .env_remove("DYLD_FALLBACK_LIBRARY_PATH")
                .env_remove("LD_LIBRARY_PATH")
                .env("HOME", &home)
                .env(
                    "CARGO_HOME",
                    std::env::var_os("CARGO_HOME")
                        .map_or_else(|| real_home.join(".cargo"), PathBuf::from),
                )
                .env(
                    "RUSTUP_HOME",
                    std::env::var_os("RUSTUP_HOME")
                        .map_or_else(|| real_home.join(".rustup"), PathBuf::from),
                )
                .arg("apply")
                .arg(&design)
                .arg("--out")
                .arg(&project)
                .args(options)
                .output()
                .unwrap(),
        )
    };
    assert!(run(&["--preview"]).contains("Preview only"));
    assert!(!home.join(".flatcode").exists());
    assert!(run(&["--reuse"]).contains("tests passed"));
    fs::write(
        project.join("src/main.rs"),
        "compile_error!(\"application must stay isolated\");",
    )
    .unwrap();
    let hit = run(&["--reuse"]);
    assert!(hit.contains("reused"));
    assert!(hit.contains("acceptance are unchecked"));
    fs::write(
        &design,
        ORDERS.replace("Release paid orders", "Dispatch paid orders"),
    )
    .unwrap();
    assert!(run(&["--reuse"]).contains("tests passed"));
    let evidence = fs::read_dir(home.join(".flatcode/cache/blueprint-v1"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|ext| ext == "json"))
        .unwrap();
    fs::write(evidence, "[]").unwrap();
    assert!(run(&["--reuse"]).contains("tests passed"));
    assert!(run(&[]).contains("tests passed"));
    assert!(run(&["--reuse"]).contains("tests passed"));
}

fn verify_contracts(blueprint: &Path, destination: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .arg("verify")
        .arg(blueprint)
        .arg("--out")
        .arg(destination)
        .output()
        .unwrap()
}

const REPORT_PLAN: &str = r#"
project = "reports"
architecture = "onion"
[records.Invoice]
id = "u64"
[services.invoices]
pattern = "lookup"
record = "Invoice"
[contracts.costing]
responsibility = "Compute the price for the print run."
checks.charge = { kind = "example", ensures = "Bill both packs.", given = [3, 4], expected = 7 }
checks.empty_order = { kind = "unit", ensures = "An empty order costs nothing." }
"#;

#[test]
fn a_contract_needs_a_supported_check_and_complete_example_before_delivery() {
    let temp = tempfile::tempdir().unwrap();
    let plan = temp.path().join("blueprint.toml");
    let project = temp.path().join("app");
    for invalid in [
        REPORT_PLAN.replace("kind = \"unit\"", "kind = \"proof\""),
        REPORT_PLAN.replace(", expected = 7", ""),
        REPORT_PLAN.replace("[3, 4]", "[true, 4]"),
        REPORT_PLAN.replace("Bill both packs.", " "),
        REPORT_PLAN.replace("checks.charge", "checks.\"../charge\""),
        REPORT_PLAN.replace("[contracts.costing]", "[contracts.\"../costing\"]"),
        REPORT_PLAN
            .split("checks.charge")
            .next()
            .unwrap()
            .to_owned(),
    ] {
        fs::write(&plan, invalid).unwrap();
        assert!(!apply(&plan, &project, false).status.success());
        assert!(!project.exists());
    }
}

#[test]
fn application_checks_use_the_external_plan_and_actual_code_without_writing_the_project() {
    let temp = tempfile::tempdir().unwrap();
    let plan = temp.path().join("blueprint.toml");
    let project = temp.path().join("app");
    let checks = temp.path().join("checks");
    let validator = checks.join("costing.rs");
    fs::create_dir(&checks).unwrap();
    fs::write(&plan, REPORT_PLAN).unwrap();
    let handoff = success(apply(&plan, &project, false));
    assert!(handoff.contains("Application contracts pending"));
    let guide = fs::read_to_string(project.join("src/lib.rs")).unwrap();
    assert!(guide.contains("Bill both packs. | [3,4] -> 7"));
    assert!(guide.contains("src/costing.rs"));
    let local_plan = project.join("blueprint.toml");
    fs::write(
        &local_plan,
        REPORT_PLAN.replace("expected = 7", "expected = 0"),
    )
    .unwrap();
    assert!(!verify_contracts(&local_plan, &project).status.success());
    assert!(!verify_contracts(&plan, &project).status.success());

    let calculation = project.join("src/costing.rs");
    let source = "pub fn price(packs: &[u64]) -> u64 {\n    packs.iter().copied().fold(0, u64::saturating_add)\n}\n";
    fs::write(&calculation, source).unwrap();
    fs::write(
        project.join("src/main.rs"),
        "mod costing;\nfn main() {\n    println!(\"{}\", costing::price(&[3, 4]));\n}\n",
    )
    .unwrap();
    fs::write(&validator, "fn charge(packs: Vec<u64>) -> u64 { super::costing::price(&packs) }\nfn empty_order() { assert_eq!(super::costing::price(&[]), 0); }\n").unwrap();
    let before = snapshot(&project);
    let result = success(verify_contracts(&plan, &project));
    assert!(result.contains("costing.charge (example) passed"));
    assert!(result.contains("costing.empty_order (unit) passed"));
    assert_eq!(snapshot(&project), before);

    fs::write(
        &calculation,
        source.replace(
            "packs.iter().copied().fold(0, u64::saturating_add)",
            "packs.iter().copied().fold(0, u64::saturating_add) / 2",
        ),
    )
    .unwrap();
    let reapplied = success(apply(&plan, &project, false));
    assert!(reapplied.contains("contracts pending"));
    let failure = verify_contracts(&plan, &project);
    assert!(!failure.status.success());
    assert!(String::from_utf8_lossy(&failure.stderr).contains("verifies_charge"));
    fs::write(&calculation, source).unwrap();
    fs::write(&validator, "fn charge(_: Vec<u64>) -> u64 { 7 }\n").unwrap();
    assert!(!verify_contracts(&plan, &project).status.success());
    fs::write(project.join("tests/blueprint.rs"), "").unwrap();
    let stale = verify_contracts(&plan, &project);
    assert!(!stale.status.success());
    assert!(String::from_utf8_lossy(&stale.stderr).contains("different from architect plan"));
}

#[test]
fn the_print_shop_prices_scheduled_jobs_and_preserves_the_application_rule() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let app = root.join("app");
    let plan = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/blueprints/pressroom.toml");
    success(apply(&plan, &app, false));
    let src = app.join("src");
    fs::write(
        src.join("policies/ready_to_print.rs"),
        include_str!("fixtures/print_shop/ready_to_print.rs"),
    )
    .unwrap();
    let pricing = include_str!("fixtures/print_shop/costing.rs");
    fs::write(src.join("costing.rs"), pricing).unwrap();
    fs::write(
        src.join("main.rs"),
        include_str!("fixtures/print_shop/main.rs"),
    )
    .unwrap();
    success(apply(&plan, &app, false));
    assert_eq!(fs::read_to_string(src.join("costing.rs")).unwrap(), pricing);
    let evidence = success(verify_contracts(&plan, &app));
    assert!(evidence.contains("costing.saturation (overflow) passed"));
    assert!(evidence.contains("main.pickup (unit) passed"));

    fs::write(
        src.join("costing.rs"),
        pricing.replace("div_ceil(50)", "div_euclid(50)"),
    )
    .unwrap();
    let wrong = verify_contracts(&plan, &app);
    assert!(!wrong.status.success());
    assert!(String::from_utf8_lossy(&wrong.stderr).contains("verifies_packs"));

    let test_only = pricing.replace("price_job", "line_cost")
        + "\n#[cfg(test)]\npub use line_cost as price_job;\n";
    let caller = include_str!("fixtures/print_shop/main.rs")
        .replace("costing::price_job", "costing::line_cost");
    fs::write(src.join("costing.rs"), test_only).unwrap();
    fs::write(src.join("main.rs"), caller).unwrap();
    let missing = verify_contracts(&plan, &app);
    assert!(!missing.status.success());
    let error = String::from_utf8_lossy(&missing.stderr);
    assert!(error.contains("cannot find value `price_job`"), "{error}");
}

#[test]
fn exported_business_code_survives_reapply_and_changes_to_the_library_root() {
    let temp = tempfile::tempdir().unwrap();
    let plan = temp.path().join("dispatch.toml");
    let project = temp.path().join("dispatch");
    let design = format!("exports = [\"credits\"]\n{DISPATCH}");
    fs::write(&plan, &design).unwrap();
    let guide = success(apply(&plan, &project, false));
    assert!(guide.contains("Edit src/credits.rs"));
    let credits = project.join("src/credits.rs");
    let implementation = "pub fn credit() -> u64 { 42 }\n";
    fs::write(&credits, implementation).unwrap();
    let initial = snapshot(&project);
    success(apply(&plan, &project, false));
    assert_eq!(snapshot(&project), initial);

    fs::write(
        &plan,
        format!("exports = [\"credits\", \"claims\"]\n{DISPATCH}"),
    )
    .unwrap();
    success(apply(&plan, &project, false));
    let root = fs::read_to_string(project.join("src/lib.rs")).unwrap();
    assert!(root.contains("pub mod credits;"));
    assert!(root.contains("pub mod claims;"));
    assert_eq!(fs::read_to_string(&credits).unwrap(), implementation);
    let task = success(
        Command::new(env!("CARGO_BIN_EXE_flatcode"))
            .current_dir(&project)
            .args(["task", "module.credits"])
            .output()
            .unwrap(),
    );
    assert!(task.contains("src/credits.rs"));
    assert!(task.contains("thresholds"));
    fs::remove_file(&credits).unwrap();
    assert!(!apply(&plan, &project, true).status.success());
    assert!(!credits.exists());
    fs::write(&credits, implementation).unwrap();
    fs::write(&plan, DISPATCH).unwrap();
    success(apply(&plan, &project, false));
    assert!(
        !fs::read_to_string(project.join("src/lib.rs"))
            .unwrap()
            .contains("pub mod credits;")
    );
    assert_eq!(fs::read_to_string(credits).unwrap(), implementation);
}

#[test]
fn exports_reject_collisions_before_delivery() {
    let temp = tempfile::tempdir().unwrap();
    let plan = temp.path().join("dispatch.toml");
    let project = temp.path().join("dispatch");
    for exports in [
        r#""domain""#,
        r#""main""#,
        r#""../fees""#,
        r#""fees", "fees""#,
    ] {
        fs::write(&plan, format!("exports = [{exports}]\n{DISPATCH}")).unwrap();
        assert!(!apply(&plan, &project, true).status.success());
        assert!(!project.exists());
    }
    fs::write(&plan, format!("exports = [\"credits\"]\n{DISPATCH}")).unwrap();
    fs::create_dir_all(project.join("src/credits")).unwrap();
    fs::write(project.join("src/credits/mod.rs"), "").unwrap();
    assert!(!apply(&plan, &project, true).status.success());
    assert!(!project.join("src/credits.rs").exists());
}

#[test]
fn independent_checks_exercise_the_public_module_used_by_consumers() {
    let temp = tempfile::tempdir().unwrap();
    let plan = temp.path().join("reports.toml");
    let project = temp.path().join("app");
    let checks = temp.path().join("checks");
    fs::create_dir(&checks).unwrap();
    fs::write(&plan, format!("exports = [\"costing\"]\n{REPORT_PLAN}")).unwrap();
    success(apply(&plan, &project, false));
    fs::write(
        checks.join("costing.rs"),
        r"
fn charge(packs: Vec<u64>) -> u64 { reports::costing::price(&packs) }
fn empty_order() { assert_eq!(reports::costing::price(&[]), 0); }
",
    )
    .unwrap();
    let costing = project.join("src/costing.rs");
    fs::write(
        &costing,
        "pub fn price(packs: &[u64]) -> u64 {\n    packs.iter().copied().fold(0, u64::saturating_add)\n}\n",
    )
    .unwrap();
    success(verify_contracts(&plan, &project));
    fs::write(
        &costing,
        "pub fn price(_packs: &[u64]) -> u64 {\n    0\n}\n",
    )
    .unwrap();
    let failure = verify_contracts(&plan, &project);
    assert!(!failure.status.success());
    assert!(String::from_utf8_lossy(&failure.stderr).contains("verifies_charge"));
}

const CREDITS: &str = include_str!("../examples/blueprints/credits.toml");

#[test]
fn handoff_identifies_the_selected_revision_and_rate_contract() {
    let workspace = tempfile::tempdir().unwrap();
    let plan = workspace.path().join("rates.toml");
    fs::write(
        &plan,
        CREDITS.replace("revision =", "sequence =").replace(
            "pattern = \"latest\"",
            "pattern = \"latest\", revision = \"sequence\"",
        ),
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .args(["show", "handoff.meters", "--plan"])
        .arg(plan)
        .output()
        .unwrap();
    let info: serde_json::Value = serde_json::from_str(&success(output)).unwrap();
    assert_eq!(info["outputs"][0]["revision"], "sequence");
    assert_eq!(info["fields"]["sequence"], "u64");
    assert_eq!(info["grouped_rates"]["rebates"]["bands"][1]["rate"], 2);
    for binding in ["record.Reading", "workflow.meters"] {
        assert_eq!(info["bindings"][binding].as_str().unwrap().len(), 64);
    }
}

#[test]
fn inconsistent_rate_contracts_stop_before_delivery() {
    let workspace = tempfile::tempdir().unwrap();
    let plan = workspace.path().join("rates.toml");
    let project = workspace.path().join("app");
    for (original, replacement) in [
        ("through = 10", "through = 0"),
        ("through = 30", "through = 10"),
        ("at = 2", "at = 0"),
        ("group = \"site\"", "group = \"id\""),
        ("quantity = \"units\"", "quantity = \"site\""),
        ("units = \"u64\"", "units = \"text\""),
        ("selection = \"latest_readings\"", "selection = \"other\""),
        ("entry = \"credits\"", "entry = \"bad-name\""),
        ("rate = 4", "rates = 4"),
    ] {
        fs::write(&plan, CREDITS.replace(original, replacement)).unwrap();
        assert!(
            !apply(&plan, &project, false).status.success(),
            "{replacement}"
        );
        assert!(!project.exists());
    }
}

#[test]
fn warehouse_fixtures_exercise_the_real_rules_and_survive_replanning() {
    let root = tempfile::tempdir().unwrap();
    let plan = root.path().join("warehouse.toml");
    let app = root.path().join("app");
    let design = include_str!("../examples/blueprints/warehouse.toml");
    fs::write(&plan, design).unwrap();
    let report = success(apply(&plan, &app, false));
    assert!(report.contains("acceptance are unchecked"));
    let decision = app.join("src/can_reserve.rs");
    let signature = "pub fn can_reserve(input: &crate::domain::Reservation) -> bool";
    assert!(fs::read_to_string(&decision).unwrap().contains(signature));
    fs::write(
        app.join("src/remaining_stock.rs"),
        r"pub fn remaining_stock(input: &crate::domain::Reservation) -> u64 {
    if crate::can_reserve::can_reserve(input) {
        input.available.saturating_sub(input.requested)
    } else {
        input.available
    }
}
",
    )
    .unwrap();
    fs::write(
        &decision,
        format!("{signature} {{\n    input.requested > 0 && input.available > 0\n}}\n"),
    )
    .unwrap();
    let failed = verify_contracts(&plan, &app);
    let error = String::from_utf8_lossy(&failed.stderr);
    assert!(
        !failed.status.success() && error.contains("partial_shortage"),
        "{error}"
    );
    let corrected = format!(
        "{signature} {{\n    input.requested > 0 && input.requested <= input.available\n}}\n"
    );
    fs::write(&decision, &corrected).unwrap();
    fs::write(
        &plan,
        design.replace("partial_shortage", "insufficient_stock"),
    )
    .unwrap();
    success(apply(&plan, &app, false));
    assert_eq!(fs::read_to_string(&decision).unwrap(), corrected);
    let report = success(verify_contracts(&plan, &app));
    assert!(report.contains("can_reserve.insufficient_stock (example) passed"));
    assert!(report.contains("remaining_stock.accepted (example) passed"));
    fs::write(app.join("tests/flatcode_modules.rs"), "").unwrap();
    let changed = verify_contracts(&plan, &app);
    assert!(!changed.status.success());
    assert!(String::from_utf8_lossy(&changed.stderr).contains("different from architect plan"));
}

#[test]
fn assignments_follow_dependencies_and_preserve_text_and_empty_lists() {
    let root = tempfile::tempdir().unwrap();
    let plan = root.path().join("plan.toml");
    let app = root.path().join("app");
    fs::write(
        &plan,
        r#"project = "parcel"
architecture = "onion"
[records.Parcel]
id = "u64"
label = "text"
stops = "ids"
[services.parcels]
pattern = "lookup"
record = "Parcel"
[modules.destinations]
responsibility = "Return the stops for a labelled parcel."
input = "Parcel"
output = "ids"
uses = ["module.label"]
[modules.destinations.examples.unrouted]
given = { id = 1, label = 'box', stops = [] }
expected = []
[modules.label]
responsibility = "Read the label verbatim."
input = "Parcel"
output = "text"
[modules.label.examples.quoted]
given = { id = 2, label = 'box "B"', stops = [7] }
expected = 'box "B"'
"#,
    )
    .unwrap();
    let guide = success(apply(&plan, &app, false));
    assert!(
        guide.find("task module.label").unwrap() < guide.find("task module.destinations").unwrap()
    );
    fs::write(
        app.join("src/label.rs"),
        "pub fn label(input: &crate::domain::Parcel) -> String {\n    input.label.clone()\n}\n",
    )
    .unwrap();
    fs::write(
        app.join("src/destinations.rs"),
        r"pub fn destinations(input: &crate::domain::Parcel) -> Vec<u64> {
    if crate::label::label(input).is_empty() {
        Vec::new()
    } else {
        input.stops.clone()
    }
}
",
    )
    .unwrap();
    let report = success(verify_contracts(&plan, &app));
    assert!(report.contains("label.quoted (example) passed"));
    assert!(report.contains("destinations.unrouted (example) passed"));
}

#[test]
fn lending_console_processes_multiple_lines_and_guards_the_entry_point() {
    use std::io::Write as _;
    use std::process::Stdio;
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    let plan = Path::new("examples/blueprints/lending.toml");
    success(apply(plan, &app, false));
    let edit = Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .current_dir(&app)
        .args(["edit", "main"])
        .output()
        .unwrap();
    assert!(!edit.status.success());
    fs::write(
        app.join("src/desk.rs"),
        r#"use std::io;

pub struct Session(u64);

impl Session {
    pub fn open() -> io::Result<Self> {
        Ok(Self(0))
    }

    pub fn execute(&mut self, line: &str) -> io::Result<String> {
        self.0 = self.0.saturating_add(1);
        Ok(format!("{} {line}", self.0))
    }
}
"#,
    )
    .unwrap();
    fs::write(
        app.join("src/rent.rs"),
        r"pub fn rent(input: &crate::domain::Rental) -> u64 {
    let fee = if input.member || input.days == 0 { 0 } else { 25 };
    input.days.saturating_mul(input.daily_cents).saturating_add(fee)
}
",
    )
    .unwrap();
    success(
        Command::new("cargo")
            .args(["fmt", "--all"])
            .current_dir(&app)
            .output()
            .unwrap(),
    );
    success(apply(plan, &app, false));
    let report = success(verify_contracts(plan, &app));
    assert!(report.contains("rent.free_rate (example) passed"));
    let mut child = Command::new("cargo")
        .args(["run", "--offline", "--locked", "--quiet"])
        .current_dir(&app)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"open\n\nclose\n")
        .unwrap();
    assert_eq!(
        success(child.wait_with_output().unwrap()),
        "1 open\n2 \n3 close\n"
    );
    fs::write(app.join("src/main.rs"), "fn main() {}\n").unwrap();
    assert!(!apply(plan, &app, false).status.success());
    assert!(!verify_contracts(plan, &app).status.success());
}

#[test]
fn console_routes_validate_before_mutation_and_survive_an_upgrade() {
    use std::{io::Write as _, process::Stdio};
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("counter");
    let plan = root.path().join("counter.toml");
    let design = format!(
        "console = \"desk\"\nexports = [\"desk\"]\n{}\n[commands]\nadd = [\"units\"]\n",
        include_str!("../examples/blueprints/direct.toml")
    );
    fs::write(&plan, &design).unwrap();
    success(apply(&plan, &app, false));
    let desk = app.join("src/desk.rs");
    let source = fs::read_to_string(&desk)
        .unwrap()
        .replace("Session {}", "Session { pub(crate) total: u64 }");
    fs::write(desk, source).unwrap();
    let add = "pub(crate) fn add(state: &mut crate::desk::Session, units: u64) -> bool { state.total=state.total.saturating_add(units); true }";
    fs::write(app.join("src/add.rs"), add).unwrap();
    fs::write(&plan, format!("{design}\n[queries]\ntotal = []\n")).unwrap();
    success(apply(&plan, &app, false));
    assert_eq!(fs::read_to_string(app.join("src/add.rs")).unwrap(), add);
    fs::write(
        app.join("src/total.rs"),
        "pub(crate) fn total(state: &crate::desk::Session) -> String { state.total.to_string() }",
    )
    .unwrap();
    let mut child = Command::new("cargo")
        .args(["run", "--offline", "--locked", "--quiet"])
        .current_dir(&app)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"ADD 3\nADD 4 extra\nADD +1\nADD 18446744073709551616\nADD\nTOTAL\n")
        .unwrap();
    assert_eq!(
        success(child.wait_with_output().unwrap()),
        "OK\nERR\nERR\nERR\nERR\n3\n"
    );
}

#[test]
fn table_commands_publish_all_edits_only_after_success() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("returns");
    let plan = root.path().join("returns.toml");
    let design = r#"
project = "returns"
architecture = "onion"
console = "desk"
exports = ["desk"]
[records.Count]
units = "u64"
[tables]
inventory = { record = "Count", keys = ["site", "sku"] }
refunds = { record = "Count", keys = ["customer"] }
[commands]
restore = ["units"]
[queries]
totals = []
stock = ["site", "sku"]
[views]
stock = { table = "inventory", fields = ["units"], missing = "-" }
[defaults.Count]
units = 0
[scenarios]
unchanged = [["STOCK 0 1", "-"], ["RESTORE 7", "OK"], ["RESTORE 18446744073709551615", "ERR"], ["STOCK 0 1", "7"]]
"#;
    fs::write(&plan, design).unwrap();
    success(apply(&plan, &app, false));
    let handler = r"use crate::domain::Count;
pub(crate) fn restore(state: &mut crate::commands::Changes<'_>, units: u64) -> Option<()> {
    state.put_inventory(0, 1, Count { units });
    let restored = state.get_inventory(0, 1)?;
    state.put_refunds(0, restored);
    units.checked_add(1)?;
    Some(())
}";
    fs::write(app.join("src/restore.rs"), handler).unwrap();
    fs::write(
        app.join("src/totals.rs"),
        r#"pub(crate) fn totals(state: &crate::commands::Changes<'_>) -> String {
    let stock = state.get_inventory(0, 1).map(|row| row.units);
    let refunds = state.get_refunds(0).map(|row| row.units);
    format!("{stock:?} {refunds:?}")
}"#,
    )
    .unwrap();
    success(apply(&plan, &app, false));
    assert_eq!(
        fs::read_to_string(app.join("src/restore.rs")).unwrap(),
        handler
    );
    assert!(!app.join("src/stock.rs").exists());
    success(
        Command::new("cargo")
            .arg("fmt")
            .current_dir(&app)
            .output()
            .unwrap(),
    );
    let report = success(verify_contracts(&plan, &app));
    assert!(report.contains("unchanged (console scenario) passed"));
    fs::create_dir_all(app.join("tests")).unwrap();
    fs::write(
        app.join("tests/rejection.rs"),
        r#"#[test]
fn rejection_preserves_existing_records_and_missing_keys() {
    let mut desk = returns::desk::Session::default();
    for initial in [None,Some(7)] {
        if initial.is_some() {assert_eq!(desk.execute("RESTORE 7").unwrap(),"OK");}
        let expected = format!("{initial:?} {initial:?}");
        assert_eq!(desk.execute("TOTALS").unwrap(),expected);
        assert_eq!(desk.execute("RESTORE 18446744073709551615").unwrap(),"ERR");
        assert_eq!(desk.execute("RESTORE 1 extra").unwrap(),"ERR");
        assert_eq!(desk.execute("TOTALS").unwrap(),expected);
    }
}"#,
    )
    .unwrap();
    success(
        Command::new("cargo")
            .args(["test", "--locked", "--offline"])
            .current_dir(&app)
            .output()
            .unwrap(),
    );
    fs::write(app.join("tests/flatcode_modules.rs"), "").unwrap();
    assert!(!verify_contracts(&plan, &app).status.success());
    for invalid in [
        design.replace("units = 0", "units = true"),
        design.replace("fields = [\"units\"]", "fields = [\"missing\"]"),
        design.replace("unchanged = [[", "unchanged = []\n# [["),
        design.replace("stock = [\"site\", \"sku\"]", "stock = [\"sku\"]"),
        design.replace("record = \"Count\"", "record = \"Unknown\""),
        design.replace("[\"site\", \"sku\"]", "[\"site\", \"site\"]"),
        design.replace("[\"customer\"]", "[\"value\"]"),
        design.replace("[\"customer\"]", "[]"),
    ] {
        fs::write(&plan, invalid).unwrap();
        assert!(!apply(&plan, &app, false).status.success());
    }
}

#[test]
fn reservation_guards_reject_invalid_requests_before_an_unconditional_write() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("rooms");
    let plan = root.path().join("rooms.toml");
    let design = r#"
project = "rooms"
architecture = "onion"
console = "desk"
exports = ["desk"]
[records.Meeting]
minutes = "u64"
[records.Room]
label = "text"
[tables]
rooms_by_id = { record = "Room", keys = ["room"] }
schedule = { record = "Meeting", keys = ["room", "day"] }
[commands]
reserve = ["day", "host", "room", "guest", "minutes"]
[guards]
reserve = { positive = "minutes", distinct = ["host", "guest"], unused = "schedule" }
[queries]
duration = ["room", "day"]
[views]
duration = { table = "schedule", fields = ["minutes"], missing = "-" }
[scenarios]
valid_meeting = [
    ["RESERVE 2 0 7 1 0", "ERR"], ["RESERVE 2 0 7 0 1", "ERR"], ["DURATION 7 2", "-"],
    ["RESERVE 2 0 7 1 1", "OK"], ["RESERVE 2 1 7 2 9", "ERR"], ["DURATION 7 2", "1"],
    ["RESERVE 3 0 7 1 9", "OK"], ["DURATION 7 3", "9"],
]
"#;
    for invalid in [
        design.replace("positive = \"minutes\"", "positive = \"hours\""),
        design.replace("[\"host\", \"guest\"]", "[\"host\", \"host\"]"),
        design.replace("unused = \"schedule\"", "unused = \"unknown\""),
        design.replace("reserve = {", "duration = {"),
        design.replace("reserve = [\"day\",", "reserve = ["),
    ] {
        fs::write(&plan, invalid).unwrap();
        assert!(!apply(&plan, &app, false).status.success());
        assert!(!app.exists());
    }
    fs::write(&plan, design).unwrap();
    success(apply(&plan, &app, false));
    fs::write(app.join("src/reserve.rs"), r"pub(crate) fn reserve(state: &mut crate::commands::Changes<'_>, day: u64, _host: u64, room: u64, _guest: u64, minutes: u64) -> Option<()> {
        let meeting = crate::domain::Meeting { minutes };
        state.put_schedule(room, day, meeting);
        if state.get_schedule(room, day) != Some(meeting) {
            return None;
        }
        Some(())
    }").unwrap();
    success(
        Command::new("cargo")
            .arg("fmt")
            .current_dir(&app)
            .output()
            .unwrap(),
    );
    assert!(
        success(verify_contracts(&plan, &app)).contains("valid_meeting (console scenario) passed")
    );
    fs::write(&plan, design.replace("positive = \"minutes\", ", "")).unwrap();
    success(apply(&plan, &app, false));
    assert!(!verify_contracts(&plan, &app).status.success());
}

#[test]
fn commands_named_after_rust_keywords_dispatch_to_a_renamed_handler() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("parcels");
    let plan = root.path().join("parcels.toml");
    let design = r#"
project = "parcels"
architecture = "onion"
console = "desk"
exports = ["desk"]
[records.Parcel]
depot = "u64"
[tables]
parcels = { record = "Parcel", keys = ["id"] }
[commands]
move = ["id", "depot"]
[guards]
move = { positive = "depot" }
[queries]
where = ["id"]
[views]
where = { table = "parcels", fields = ["depot"], missing = "-" }
[scenarios]
parcel_moves = [["MOVE 1 0", "ERR"], ["WHERE 1", "-"], ["MOVE 1 7", "OK"], ["WHERE 1", "7"]]
"#;
    fs::write(
        &plan,
        design.replace("[guards]", "move_ = [\"id\"]\n[guards]"),
    )
    .unwrap();
    assert!(!apply(&plan, &app, false).status.success());
    fs::write(&plan, design).unwrap();
    success(apply(&plan, &app, false));
    let flatcode = |args: &[&str]| {
        success(
            Command::new(env!("CARGO_BIN_EXE_flatcode"))
                .args(args)
                .current_dir(&app)
                .output()
                .unwrap(),
        )
    };
    assert!(flatcode(&["task", "move"]).contains("Edit target: move_::move_."));
    assert!(flatcode(&["edit", "move_::move_"]).contains("fn move_("));
    fs::write(
        app.join("src/move_.rs"),
        r"pub(crate) fn move_(state: &mut crate::commands::Changes<'_>, id: u64, depot: u64) -> Option<()> {
    state.put_parcels(id, crate::domain::Parcel { depot });
    Some(())
}",
    )
    .unwrap();
    success(
        Command::new("cargo")
            .arg("fmt")
            .current_dir(&app)
            .output()
            .unwrap(),
    );
    assert!(
        success(verify_contracts(&plan, &app)).contains("parcel_moves (console scenario) passed")
    );
}
