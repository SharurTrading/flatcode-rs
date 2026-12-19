//! Acceptance coverage for advisory catalog change planning.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::{Command, Output},
};

use flatcode::application::catalog::{Catalog, SearchRequest};
use serde_json::{Value, json};

const ID: &str = "data.page_range";
const PIN: &str = "data.page_range@0.1.0";

fn impact(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_flatcode-dev"))
        .current_dir(root)
        .arg("impact")
        .args(args)
        .output()
        .unwrap()
}

fn read(root: &Path, args: &[&str]) -> Value {
    let output = impact(root, args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stderr, b"");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn assert_plan(plan: &Value, snapshot: &Value, expected: &BTreeSet<&str>, reason: &str) {
    assert_eq!(plan["advisory"], true);
    let modules = snapshot["modules"].as_object().unwrap();
    let mut positions = BTreeMap::new();
    for (wave, items) in plan["waves"].as_array().unwrap().iter().enumerate() {
        let items = items.as_array().unwrap();
        assert_ne!(items, &Vec::<Value>::new());
        for item in items {
            let pin = item["pin"].as_str().unwrap();
            assert!(positions.insert(pin, wave).is_none(), "duplicate {pin}");
            let expected_reason = if pin == PIN || reason == "new" || reason == "context" {
                reason
            } else {
                "dependency"
            };
            assert_eq!(item["reason"], expected_reason, "{pin}");
            for key in ["tests", "proofs", "benchmarks"] {
                assert!(item[key].is_array(), "{key} missing for {pin}");
                assert_eq!(item[key], modules[pin][key], "{key} for {pin}");
            }
        }
    }
    assert_eq!(
        positions.keys().copied().collect::<BTreeSet<_>>(),
        *expected
    );
    for (&pin, &wave) in &positions {
        for required in modules[pin]["requires"].as_array().unwrap() {
            if let Some(required_wave) = positions.get(required.as_str().unwrap()) {
                assert!(*required_wave < wave, "{required} must precede {pin}");
            }
        }
    }
    let unchanged = modules
        .keys()
        .map(String::as_str)
        .filter(|pin| !expected.contains(pin));
    assert_eq!(plan["unchanged"], json!(unchanged.collect::<BTreeSet<_>>()));
    assert_eq!(plan["retired"], json!([]));
}

#[test]
fn snapshot_and_recheck_plans_agree_with_catalog_dependencies() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let snapshot = read(root, &["--snapshot"]);
    assert_eq!(snapshot, read(root, &["--snapshot"]));
    assert_eq!(snapshot["context"].as_str().unwrap().len(), 64);
    let modules = snapshot["modules"].as_object().unwrap();
    let catalog = Catalog::pilot().unwrap();
    let mut request = SearchRequest::new("");
    request.modules_only = true;
    request.limit = usize::MAX;
    let report = catalog.search(&request);
    let mut affected = BTreeSet::new();
    assert_eq!(modules.len(), report.results.len());
    for hit in &report.results {
        let pin = hit.package.pin.to_string();
        let module = &modules[&pin];
        let digest = module["digest"].as_str().unwrap();
        assert_eq!(digest.len(), 64);
        assert!(digest.bytes().all(|byte| byte.is_ascii_hexdigit()));
        let listed = module["requires"].as_array().unwrap();
        assert_eq!(listed.len(), hit.variant.required_children.len(), "{pin}");
        for child in &hit.variant.required_children {
            assert!(listed.contains(&json!(child.pin.to_string())), "{pin}");
        }
        assert_eq!(
            module["proofs"].as_array().unwrap().is_empty(),
            hit.proof_available().is_none(),
            "{pin}"
        );
        if pin == PIN
            || hit
                .required_children
                .iter()
                .any(|child| child.child.pin.to_string() == PIN)
        {
            affected.insert(modules.get_key_value(&pin).unwrap().0.as_str());
        }
    }
    assert!(affected.contains("data.current_ranked_page@0.1.0"));
    assert!(affected.contains("ui.egui.record_browser@0.1.0"));
    assert!(
        modules[PIN]["tests"]
            .to_string()
            .contains("out_of_range_pages_are_empty_even_for_maximum_index")
    );
    let cold_text = impact(root, &[]);
    assert!(cold_text.status.success());
    assert!(String::from_utf8_lossy(&cold_text.stdout).contains(PIN));
    assert!(fs::read_dir(root).unwrap().next().is_none());

    let all: BTreeSet<_> = modules.keys().map(String::as_str).collect();
    assert_plan(&read(root, &["--json"]), &snapshot, &all, "new");
    let requested = read(root, &["--json", ID]);
    assert_plan(&requested, &snapshot, &affected, "requested");
    assert_plan(
        &read(root, &["--json", PIN]),
        &snapshot,
        &affected,
        "requested",
    );

    let baseline = root.join("baseline.json");
    fs::write(&baseline, snapshot.to_string()).unwrap();
    let since = &["--since", "baseline.json", "--json"];
    assert_plan(&read(root, since), &snapshot, &BTreeSet::new(), "changed");
    assert_plan(
        &read(root, &["--since", "baseline.json", "--json", ID]),
        &snapshot,
        &affected,
        "requested",
    );
    let mut previous = snapshot.clone();
    previous["modules"][PIN]["digest"] = json!("0".repeat(64));
    assert_ne!(previous["modules"][PIN]["digest"], modules[PIN]["digest"]);
    fs::write(&baseline, previous.to_string()).unwrap();
    let changed = read(root, since);
    assert_plan(&changed, &snapshot, &affected, "changed");
    assert_eq!(changed, read(root, since));
    assert_eq!(fs::read_to_string(&baseline).unwrap(), previous.to_string());

    previous = snapshot.clone();
    previous["context"] = json!("1".repeat(64));
    assert_ne!(previous["context"], snapshot["context"]);
    fs::write(&baseline, previous.to_string()).unwrap();
    assert_plan(&read(root, since), &snapshot, &all, "context");
    assert_eq!(fs::read_dir(root).unwrap().count(), 1);
}

#[test]
fn a_new_pin_replaces_a_retired_terminal_module() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let mut previous = read(root, &["--snapshot"]);
    let modules = previous["modules"].as_object_mut().unwrap();
    let new_pin = "ui.egui.query_revision@0.1.0";
    let retired_pin = "ui.egui.query_revision@0.0.9";
    let historical = modules.remove(new_pin).unwrap();
    modules.insert(retired_pin.into(), historical);
    fs::write(root.join("baseline.json"), previous.to_string()).unwrap();

    let plan = read(root, &["--since", "baseline.json", "--json"]);
    let waves = plan["waves"].as_array().unwrap();
    assert_eq!(waves.len(), 1);
    let wave = waves[0].as_array().unwrap();
    assert_eq!(wave.len(), 1);
    assert_eq!(wave[0]["pin"], new_pin);
    assert_eq!(wave[0]["reason"], "new");
    assert_eq!(plan["retired"], json!([retired_pin]));
}

#[test]
fn invalid_selectors_and_snapshots_fail_without_a_plan() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    fs::write(root.join("invalid.json"), "not JSON").unwrap();
    fs::write(root.join("unscoped.json"), r#"{"context":"","modules":{}}"#).unwrap();
    for args in [
        &["--json", "--since", "unscoped.json"][..],
        &["--json", "--snapshot"],
        &["--since", "--json"],
        &["--json", "page_range"][..],
        &["--json", "data.unknown_module"],
        &["--json", "data.page_range@9.9.9"],
        &["--since"],
        &["--json", "--since", "missing.json"],
        &["--json", "--since", "invalid.json"],
    ] {
        let output = impact(root, args);
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(!output.stderr.is_empty(), "{args:?}");
    }
    assert_eq!(fs::read_dir(root).unwrap().count(), 2);
}
