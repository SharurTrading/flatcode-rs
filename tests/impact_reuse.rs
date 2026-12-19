//! Acceptance coverage for reusing advisory catalog impact results.

#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

use serde_json::{Value, json};

const QUEUE: &str = "backend.bounded_queue@0.1.0";
const CACHE_DIRECTORY: &str = "home/.flatcode/cache/impact-v1";
const REUSE_QUEUE: &[&str] = &["--reuse", "--json", "backend.bounded_queue"];

fn impact(root: &Path, args: &[&str]) -> Command {
    let real_home = env::home_dir().unwrap();
    let cargo_home =
        env::var_os("CARGO_HOME").map_or_else(|| real_home.join(".cargo"), PathBuf::from);
    let rustup_home =
        env::var_os("RUSTUP_HOME").map_or_else(|| real_home.join(".rustup"), PathBuf::from);
    let home = root.join("home");
    fs::create_dir_all(&home).unwrap();

    let mut command = Command::new(env!("CARGO_BIN_EXE_flatcode-dev"));
    command
        .current_dir(root)
        // Cargo adds its own loader search path to integration-test processes.
        .env_remove("DYLD_FALLBACK_LIBRARY_PATH")
        .env_remove("LD_LIBRARY_PATH")
        .env("HOME", home)
        .env("CARGO_HOME", cargo_home)
        .env("RUSTUP_HOME", rustup_home)
        .arg("impact")
        .args(args);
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

fn reject(command: &mut Command) {
    let output = command.output().unwrap();
    assert!(!output.status.success(), "{command:?}");
    assert!(output.stdout.is_empty(), "{command:?}");
    assert!(!output.stderr.is_empty(), "{command:?}");
}

fn sole_record(root: &Path) -> PathBuf {
    let records: Vec<_> = fs::read_dir(root.join(CACHE_DIRECTORY))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    assert_eq!(records.len(), 1);
    records.into_iter().next().unwrap()
}

#[test]
fn reuse_checks_incomplete_evidence_and_invalidates_after_failure_or_fresh_run() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let checked = read(&mut impact(root, REUSE_QUEUE));
    assert_eq!(checked["advisory"], true);
    assert_eq!(checked["execution"]["status"], "checked");
    assert!(
        checked["execution"]["tests"][QUEUE]
            .as_array()
            .unwrap()
            .contains(&json!("bounded_queue::tests::rejects_zero_capacity"))
    );
    assert_eq!(checked["execution"]["proofs"], json!({}));
    assert_eq!(checked["execution"]["pending_review"], json!([]));

    let record = sole_record(root);
    let expected_reused = {
        let mut expected = checked.clone();
        expected["execution"]["status"] = json!("reused");
        expected
    };
    let reused = read(&mut impact(root, &["--reuse", "--json", QUEUE]));
    assert_eq!(reused, expected_reused);
    assert_eq!(sole_record(root), record);

    let incomplete = {
        let mut stored: Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
        assert_eq!(stored["tests"], checked["execution"]["tests"]);
        stored["tests"][QUEUE] = json!([]);
        stored
    };
    fs::write(&record, incomplete.to_string()).unwrap();
    assert_eq!(read(&mut impact(root, REUSE_QUEUE)), checked);

    let path = env::var_os("PATH").unwrap();
    let changed =
        env::join_paths(std::iter::once(root.to_owned()).chain(env::split_paths(&path))).unwrap();
    assert_eq!(
        read(impact(root, REUSE_QUEUE).env("PATH", &changed)),
        checked
    );

    let staging = root.join("staging");
    fs::create_dir(&staging).unwrap();
    for config in ["rustfmt.toml", ".rustfmt.toml"] {
        fs::write(staging.join(config), "hard_tabs = true\n").unwrap();
        reject(
            impact(root, REUSE_QUEUE)
                .env("PATH", &changed)
                .env("TMPDIR", &staging),
        );
        assert!(!record.with_extension("stamp").exists());
        fs::remove_file(staging.join(config)).unwrap();
    }

    assert_eq!(read(&mut impact(root, REUSE_QUEUE)), checked);
    reject(impact(root, REUSE_QUEUE).env("RUSTFLAGS", "-C overflow-checks=no"));
    assert!(!record.with_extension("stamp").exists());
    assert_eq!(read(&mut impact(root, REUSE_QUEUE)), checked);

    assert_eq!(
        read(&mut impact(root, &["--run", "--json", QUEUE])),
        checked
    );
    assert!(!record.exists());
}

#[test]
fn reuse_of_a_matching_snapshot_does_no_work_and_creates_no_cache() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let baseline = root.join("baseline.json");
    let snapshot = read(&mut impact(root, &["--snapshot"])).to_string();
    fs::write(&baseline, &snapshot).unwrap();

    let result = read(
        impact(root, &["--reuse", "--since", "baseline.json", "--json"])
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
    assert!(!root.join(CACHE_DIRECTORY).exists());
}

#[test]
fn reuse_rejects_conflicting_options_and_unknown_pins_without_creating_a_cache() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    for args in [
        &["--reuse", "--run", "--json", QUEUE][..],
        &["--run", "--reuse", "--json", QUEUE],
        &["--reuse", "--reuse", "--json", QUEUE],
        &["--reuse", "--snapshot"],
        &["--snapshot", "--reuse"],
        &["--reuse", "--json", "data.unknown_module"],
        &["--reuse", "--json", "backend.bounded_queue@9.9.9"],
    ] {
        reject(&mut impact(root, args));
    }
    assert!(!root.join(CACHE_DIRECTORY).exists());
}
