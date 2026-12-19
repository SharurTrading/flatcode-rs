//! Acceptance coverage for executing an advisory catalog impact plan.

use std::{collections::BTreeSet, fs, path::Path, process::Command};

use serde_json::{Value, json};

const QUEUE: &str = "backend.bounded_queue@0.1.0";

fn impact(root: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_flatcode-dev"));
    command.current_dir(root).arg("impact").args(args);
    command
}

fn read(command: &mut Command) -> Value {
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stderr, b"");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn execution_checks_affected_modules_and_transitive_support_in_isolation() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let snapshot = read(&mut impact(root, &["--snapshot"]));
    let plan = read(&mut impact(
        root,
        &["--json", "backend.bounded_queue", "data.cycle_members"],
    ));
    let result = read(&mut impact(
        root,
        &[
            "--run",
            "--json",
            "backend.bounded_queue",
            "data.cycle_members",
        ],
    ));
    for field in ["advisory", "waves", "unchanged", "retired"] {
        assert_eq!(result[field], plan[field]);
    }
    assert_eq!(result["advisory"], true);
    let execution = &result["execution"];
    assert_eq!(execution["status"], "checked");
    assert_eq!(execution["proofs"], json!({}));
    assert_eq!(execution["pending_review"], json!([]));

    let planned: BTreeSet<_> = result["waves"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|wave| wave.as_array().unwrap())
        .map(|batch| batch["pin"].as_str().unwrap())
        .collect();
    assert!(planned.contains(QUEUE));
    assert!(planned.contains("data.cycle_members@0.1.0"));
    assert!(planned.contains("data.cycle_plan@0.1.0"));

    let mut checked = planned.clone();
    let mut pending: Vec<_> = planned.iter().copied().collect();
    while let Some(pin) = pending.pop() {
        for required in snapshot["modules"][pin]["requires"].as_array().unwrap() {
            let required = required.as_str().unwrap();
            if checked.insert(required) {
                pending.push(required);
            }
        }
    }
    let support: Vec<_> = checked.difference(&planned).copied().collect();
    assert!(support.contains(&"data.strong_components@0.1.0"));
    assert!(support.contains(&"data.reverse_dependencies@0.1.0"));
    assert_eq!(execution["support"], json!(support));
    let tests = execution["tests"].as_object().unwrap();
    assert_eq!(
        tests.keys().map(String::as_str).collect::<BTreeSet<_>>(),
        checked
    );
    for pin in checked {
        let expected = &snapshot["modules"][pin]["tests"];
        assert!(!expected.as_array().unwrap().is_empty(), "{pin}");
        assert_eq!(&tests[pin], expected, "{pin}");
    }
    let queue_tests = tests[QUEUE].as_array().unwrap();
    assert!(queue_tests.contains(&json!("bounded_queue::tests::rejects_zero_capacity")));
    assert!(queue_tests.iter().any(|name| {
        name.as_str()
            .unwrap()
            .starts_with("src/bounded_queue.rs - item doctest (line ")
    }));
    assert!(fs::read_dir(root).unwrap().next().is_none());
}

#[test]
fn matching_snapshot_requires_no_work_even_with_a_rejected_tool_override() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let baseline = root.join("baseline.json");
    let snapshot = read(&mut impact(root, &["--snapshot"])).to_string();
    fs::write(&baseline, &snapshot).unwrap();

    let result = read(
        impact(root, &["--run", "--since", "baseline.json", "--json"])
            .env("RUSTFLAGS", "-C overflow-checks=no"),
    );
    assert_eq!(result["advisory"], true);
    assert_eq!(result["waves"], json!([]));
    assert_eq!(
        result["execution"],
        json!({
            "status": "no_work",
            "tests": {},
            "proofs": {},
            "pending_review": [],
            "support": [],
        })
    );
    assert_eq!(fs::read_to_string(&baseline).unwrap(), snapshot);
    assert_eq!(fs::read_dir(root).unwrap().count(), 1);
}

#[test]
fn rejected_inputs_and_tool_overrides_never_report_successful_execution() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    for args in [
        &["--run", "--snapshot"][..],
        &["--snapshot", "--run"],
        &["--run", "--run", "--json", QUEUE],
        &["--run", "--json", "data.unknown_module"],
        &["--run", "--json", "backend.bounded_queue@9.9.9"],
    ] {
        let output = impact(root, args).output().unwrap();
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(!output.stderr.is_empty(), "{args:?}");
    }
    let output = impact(root, &["--run", "--json", QUEUE])
        .env("RUSTFLAGS", "-C overflow-checks=no")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_eq!(output.stdout, b"");
    assert!(String::from_utf8_lossy(&output.stderr).contains("RUSTFLAGS"));
    assert!(fs::read_dir(root).unwrap().next().is_none());
}
