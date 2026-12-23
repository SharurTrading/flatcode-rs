//! Read-only project queries against edited project source.

use std::{fs, path::Path, process::Command};

fn project() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    fs::write(
        root.path().join(".flatcode.json"),
        r#"{"version":2,"managed":{},"seeds":[],"outline":{"project":"checkout","files":{}}}"#,
    )
    .unwrap();
    root
}

fn query(root: &Path, args: &[&str]) -> Result<String, String> {
    let result = Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    if result.status.success() {
        Ok(String::from_utf8(result.stdout).unwrap())
    } else {
        Err(String::from_utf8(result.stderr).unwrap())
    }
}

#[test]
fn edits_change_the_next_lookup_without_running_build_scripts() {
    let project = project();
    let root = project.path();
    fs::write(
        root.join("build.rs"),
        "fn main(){std::fs::write(\"ran\", \"\").unwrap();}",
    )
    .unwrap();
    let path = root.join("src/pricing.rs");
    fs::write(
        &path,
        "// Café\npub fn volume_discount(count: u32) -> u32 { count / 10 }",
    )
    .unwrap();
    let hits = query(root, &["find", "volume discount"]).unwrap();
    assert!(hits.contains("local volume_discount src/pricing.rs:2"));
    let signature = query(root, &["show", "src/pricing.rs:2"]).unwrap();
    assert!(
        signature.contains("fn volume_discount(count: u32) -> u32"),
        "{signature}"
    );
    fs::write(&path, "fn price() {}").unwrap();
    assert!(query(root, &["find", "volume discount"]).is_err());
    assert!(
        query(root, &["show", "price"])
            .unwrap()
            .contains("pricing.rs:1")
    );
    assert!(!root.join("ran").exists());
}

#[test]
fn an_incomplete_manifest_cannot_silently_switch_to_a_draft_blueprint() {
    let project = project();
    let root = project.path();
    fs::write(
        root.join("blueprint.toml"),
        include_str!("../examples/blueprints/dispatch.toml"),
    )
    .unwrap();
    fs::write(
        root.join(".flatcode.json"),
        r#"{"version":2,"managed":{},"seeds":[]}"#,
    )
    .unwrap();
    let error = query(root, &["show"]).unwrap_err();
    assert!(error.contains("missing field `outline`"), "{error}");
}

#[test]
fn direct_references_and_downstream_tests_remain_distinct_even_in_a_cycle() {
    let project = project();
    let root = project.path();
    fs::write(
        root.join("src/checkout.rs"),
        r#"
fn price() { checkout(); }
fn checkout() { price(); }
fn comment() { /* price() */ }
fn message() { println!("price()"); }
#[test] fn charges_one_pack() { assert_eq!(checkout(), ()); }
"#,
    )
    .unwrap();
    let direct = query(root, &["show", "price"]).unwrap();
    assert!(direct.contains("+1 local checkout"));
    assert!(direct.contains("- checkout src/checkout.rs:3"));
    assert!(!direct.contains("charges_one_pack"));
    let impact = query(root, &["impact", "price"]).unwrap();
    assert!(impact.contains("+2 test charges_one_pack"), "{impact}");
    assert_eq!(impact.matches("+1 local checkout").count(), 1);
    assert!(!impact.contains("local price "));
    assert!(!impact.contains("comment"));
    assert!(!impact.contains("message"));
    let file = query(root, &["impact", "src/checkout.rs"]).unwrap();
    assert!(file.contains("+1 test charges_one_pack"), "{file}");
    assert!(file.contains("+1 local checkout"), "{file}");
}

#[test]
fn duplicate_names_offer_locations_and_qualified_calls_stay_in_their_module() {
    let project = project();
    let root = project.path();
    fs::write(root.join("src/invoice.rs"), "pub fn total() {}").unwrap();
    fs::write(root.join("src/stock.rs"), "pub fn total() {}").unwrap();
    fs::write(
        root.join("src/lib.rs"),
        "fn bill(){ invoice::total(); }\nfn count(){ stock::total(); }",
    )
    .unwrap();
    let choices = query(root, &["show", "total"]).unwrap_err();
    assert!(choices.contains("src/invoice.rs:1") && choices.contains("src/stock.rs:1"));
    let invoice = query(root, &["impact", "src/invoice.rs:1"]).unwrap();
    assert!(invoice.contains("local bill"));
    assert!(!invoice.contains("local count"));
}

#[cfg(unix)]
#[test]
fn links_cannot_extend_the_scan_beyond_the_project() {
    use std::os::unix::fs::symlink;
    let project = project();
    let outside = tempfile::tempdir().unwrap();
    let source = outside.path().join("outside.rs");
    fs::write(&source, "fn unrelated() {}").unwrap();
    symlink(source, project.path().join("src/link.rs")).unwrap();
    symlink(outside.path(), project.path().join("src/linked")).unwrap();
    assert!(query(project.path(), &["find", "unrelated"]).is_err());
    assert!(
        query(project.path(), &["issues"])
            .unwrap()
            .contains("skipped non-regular entry")
    );
    symlink(outside.path(), project.path().join("tests")).unwrap();
    assert!(query(project.path(), &["map"]).is_err());
}

#[test]
fn a_pasted_diagnostic_finds_the_enclosing_rule_and_its_tests_without_compiling() {
    let project = project();
    let root = project.path();
    let path = root.join("src/price.rs");
    fs::write(
        &path,
        "fn packs(quantity: u64) -> u64 {\n    quantity / 50\n}\n#[test] fn bills_partial_packs() { assert_eq!(packs(51), 2); }",
    )
    .unwrap();
    let report = query(
        root,
        &[
            "diagnose",
            "error[E0308] mismatched types --> src/price.rs:2:5",
        ],
    )
    .unwrap();
    assert!(report.contains("local packs"), "{report}");
    assert!(report.contains("> 2     quantity / 50"));
    assert!(report.contains("bills_partial_packs src/price.rs:4"));
    assert!(report.contains("No checks run"));
    for bad in [
        "../src/price.rs:2",
        "/tmp/src/price.rs:2",
        "src/price.rs:0",
        "src/price.rs:42",
        "E0308",
    ] {
        assert!(query(root, &["diagnose", bad]).is_err(), "{bad}");
    }
    fs::write(&path, "fn packs(\n").unwrap();
    let broken = query(root, &["diagnose", "./src/price.rs:1"]).unwrap();
    assert!(broken.contains("> 1 fn packs("));
    assert!(!broken.contains("bills_partial_packs"));
}

#[test]
fn changes_distinguishes_local_files_from_edits_to_generated_and_business_files() {
    let project = project();
    let root = project.path();
    let manifest = root.join(".flatcode.json");
    assert!(
        query(root, &["changes"])
            .unwrap()
            .contains("No differences")
    );
    fs::write(&manifest, r#"{
        "version":2,
        "managed":{"src/lib.rs":"previous","src/services/rating.rs":"previous"},
        "seeds":["src/pricing.rs"],
        "outline":{"project":"checkout","files":{
            "src/pricing.rs":{"name":"module.pricing","uses":[],"detail":"price","starter":"starter"},
            "src/services/rating.rs":{"name":"service.rating","uses":["module.pricing"],"detail":"rate","starter":null}
        }}
    }"#).unwrap();
    fs::write(root.join("src/lib.rs"), "mod pricing;").unwrap();
    fs::write(root.join("src/pricing.rs"), "fn price() {}").unwrap();
    fs::write(root.join("src/local.rs"), "fn taxes() {}").unwrap();
    let report = query(root, &["changes"]).unwrap();
    for expected in [
        "local src/local.rs",
        "modified generated src/lib.rs",
        "missing generated src/services/rating.rs",
        "modified starter src/pricing.rs module.pricing | planned callers service.rating",
    ] {
        assert!(report.contains(expected), "{report}");
    }
    fs::remove_file(root.join("src/pricing.rs")).unwrap();
    assert!(
        query(root, &["changes"])
            .unwrap()
            .contains("missing application src/pricing.rs")
    );
}

#[test]
fn older_outlines_keep_navigation_without_guessing_a_pin() {
    let project = project();
    let root = project.path();
    fs::write(root.join("src/report.rs"), "fn latest_by_key() {}").unwrap();
    assert!(
        query(root, &["find", "latest_by_key"])
            .unwrap()
            .contains("local latest_by_key")
    );
    assert!(
        query(root, &["find", "data.latest_by_key@0.1.0"])
            .unwrap_err()
            .contains("pins unavailable")
    );
}

#[test]
fn map_gives_readable_paths_for_generated_services_modules_and_local_code() {
    let project = tempfile::tempdir().unwrap();
    fs::write(
        project.path().join("plan.toml"),
        include_str!("../examples/blueprints/dispatch.toml"),
    )
    .unwrap();
    query(project.path(), &["apply", "plan.toml", "--out", "app"]).unwrap();
    let app = project.path().join("app");
    fs::write(app.join("src/reporting.rs"), "pub fn packing_list() {}").unwrap();

    let map = query(&app, &["map"]).unwrap();
    assert!(map.contains("service.current_orders src/services/current_orders.rs"));
    assert!(map.contains("record.WorkOrder src/domain/work_order.rs"));
    assert!(map.contains("workflow.prepare_dispatch src/workflows/prepare_dispatch.rs -> "));
    assert!(map.contains("local src/reporting.rs"));

    let mut read = vec!["read"];
    for path in ["src/services/mod.rs", "src/domain/mod.rs", "src/lib.rs"] {
        read.push(
            map.split_whitespace()
                .find(|word| *word == path)
                .unwrap_or_else(|| panic!("missing {path} in {map}")),
        );
    }
    let sources = query(&app, &read).unwrap();
    assert!(sources.contains("mod current_orders"));
    assert!(sources.contains("mod work_order"));
    assert!(sources.contains("mod services"));
}

#[test]
fn applied_pins_distinguish_shared_calls_selections_and_current_candidates() {
    let project = tempfile::tempdir().unwrap();
    let plan = format!(
        "components = ['data.page_range@0.1.0']\n{}{}",
        include_str!("../examples/blueprints/dispatch.toml"),
        r#"
[services.lookup_orders]
pattern = "lookup"
record = "WorkOrder"
key = "order_id"

[services.order_versions]
pattern = "history"
record = "WorkOrder"
key = "order_id"
revision = "revision"

[services.order_changes]
pattern = "changes"
from = "order_versions"
"#
    );
    fs::write(project.path().join("plan.toml"), plan).unwrap();
    query(project.path(), &["apply", "plan.toml", "--out", "app"]).unwrap();
    let app = project.path().join("app");
    let find = |name| query(&app, &["find", name]).unwrap();
    let pin = "data.latest_by_key@0.1.0";
    let report = find(pin);
    assert_eq!(report, find("pattern.latest_by_key"));
    assert_eq!(report, find("data.latest_by_key"));
    assert!(find("highest revision").contains(pin));
    assert!(query(&app, &["find", "data.latest_by_key@9.9.9"]).is_err());
    assert!(
        report.contains("src/patterns/latest_by_key.rs:13-37"),
        "{report}"
    );
    assert_eq!(report.matches("generated call").count(), 2, "{report}");
    for name in ["current_orders", "lookup_orders"] {
        assert!(
            report.contains(&format!("src/services/{name}.rs:7-7 column 5")),
            "{report}"
        );
    }
    assert!(find("search.snapshot_index").contains("src/services/find_orders.rs:11-15"));
    assert!(find("backend.bounded_queue").contains("src/factories/incoming_orders.rs:"));
    let groups = find("data.group_by_key");
    assert!(groups.contains("indirect selection src/services/order_changes.rs"));
    assert_eq!(groups.matches("generated call").count(), 1);
    let dependency = find("data.root_blockers");
    assert!(dependency.contains("Required by data.partial_plan@0.1.0"));
    assert!(
        dependency.contains("dependency candidate partial_plan src/patterns/partial_plan.rs:25-25")
    );
    let explicit = find("data.page_range");
    assert!(explicit.contains("Selected component"));
    assert!(!explicit.contains("generated call"));

    let report_path = app.join("src/report.rs");
    let calls = "latest_by_key(); ".repeat(17);
    fs::write(&report_path, format!("fn report() {{\n{calls}\n}}\n#[test] fn check() {{ latest_by_key(); }}\n// latest_by_key()")).unwrap();
    let candidates = find(pin);
    assert_eq!(
        candidates.matches("local candidate").count(),
        17,
        "{candidates}"
    );
    assert!(candidates.contains("src/report.rs:2-2 column 1\n"));
    assert!(candidates.contains("src/report.rs:2-2 column 18\n"));
    assert_eq!(
        candidates
            .matches("test candidate check src/report.rs:4-4 ")
            .count(),
        1
    );
    assert_eq!(
        candidates
            .lines()
            .filter(|line| line.starts_with("test candidate ")
                && line.contains("src/patterns/latest_by_key.rs:"))
            .count(),
        3
    );
    assert_eq!(candidates.matches("test candidate").count(), 4);
    fs::write(report_path, "fn report() {}").unwrap();
    fs::write(app.join("src/search.rs"), "// removed re-export").unwrap();
    assert!(!find("search.snapshot_index").contains("generated call"));
    fs::write(
        app.join("src/services/current_orders.rs"),
        "fn current_orders() { latest_by_key(); }",
    )
    .unwrap();
    let drift = find(pin);
    assert!(!drift.contains("local candidate"));
    assert_eq!(drift.matches("generated call").count(), 1);
    assert!(drift.contains("applied selection src/services/current_orders.rs"));
    fs::remove_file(app.join("src/patterns/latest_by_key.rs")).unwrap();
    let missing = find(pin);
    assert!(missing.contains("definition unavailable"));
    assert!(!missing.contains("generated call"));
}

#[test]
fn a_symptom_can_match_words_inside_one_rule_without_claiming_an_exact_match() {
    let project = project();
    let root = project.path();
    fs::write(
        root.join("src/dispatch.rs"),
        "
        fn ship(order: Order) -> bool { order.paid || order.cancelled }
        fn refund(order: Order) -> bool { order.paid }
    ",
    )
    .unwrap();
    let matches = query(
        root,
        &["find", "Cancelled orders still ship after a refund"],
    )
    .unwrap();
    assert!(matches.starts_with("Partial word matches"));
    assert!(matches.contains("local ship src/dispatch.rs:2"));
    assert!(query(root, &["find", "unexpected refund appears twice"]).is_err());
    assert!(
        query(root, &["find", "ship"])
            .unwrap()
            .starts_with("local ship ")
    );
}

fn cached_invoices(root: &Path, cache: &Path) -> String {
    let result = Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .env("FLATCODE_CACHE_DIR", cache)
        .current_dir(root)
        .args(["find", "invoice"])
        .output()
        .unwrap();
    let output = String::from_utf8(result.stdout).unwrap();
    let fresh = query(root, &["find", "invoice"]);
    assert_eq!(result.status.success(), fresh.is_ok());
    assert_eq!(output, fresh.unwrap_or_default());
    output
}

#[test]
fn cached_lookups_follow_edits_deletions_and_parse_errors() {
    let cache = tempfile::tempdir().unwrap();
    let project = project();
    let lookup = || cached_invoices(project.path(), cache.path());
    let invoice = project.path().join("src/billing.rs");
    fs::write(&invoice, "fn invoice_total() {}").unwrap();
    assert!(lookup().contains("invoice_total"));
    fs::write(&invoice, "fn invoice_sum() {}").unwrap();
    assert!(lookup().contains("invoice_sum"));
    fs::write(&invoice, "fn broken(").unwrap();
    assert_eq!(lookup(), "");
    fs::remove_file(invoice).unwrap();
    assert_eq!(lookup(), "");
}

#[test]
fn checkouts_use_separate_databases_outside_the_project() {
    let cache = tempfile::tempdir().unwrap();
    for _ in 0..2 {
        let checkout = project();
        let root = checkout.path();
        fs::write(root.join("src/billing.rs"), "fn invoice_due() {}").unwrap();
        assert!(cached_invoices(root, cache.path()).contains("invoice_due"));
        let local = root.join("local-cache");
        fs::create_dir(&local).unwrap();
        assert!(cached_invoices(root, &local).contains("invoice_due"));
        assert_eq!(fs::read_dir(local).unwrap().count(), 0);
    }
    assert_eq!(fs::read_dir(cache.path()).unwrap().count(), 2);
}

#[test]
fn damaged_or_busy_cache_falls_back_to_current_source() {
    let cache = tempfile::tempdir().unwrap();
    let project = project();
    let lookup = || cached_invoices(project.path(), cache.path());
    fs::write(
        project.path().join("src/billing.rs"),
        "fn invoice_total() {}",
    )
    .unwrap();
    assert!(lookup().contains("invoice_total"));
    let db = fs::read_dir(cache.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let connection = rusqlite::Connection::open(db).unwrap();
    assert_eq!(
        connection
            .execute("UPDATE symbols SET data=x'00'", [])
            .unwrap(),
        1
    );
    assert!(lookup().contains("invoice_total"));
    assert_eq!(
        connection
            .execute("DELETE FROM symbols WHERE data=x'00'", [])
            .unwrap(),
        0
    );
    connection.execute_batch("BEGIN EXCLUSIVE").unwrap();
    assert!(lookup().contains("invoice_total"));
    connection.execute_batch("ROLLBACK").unwrap();
}
