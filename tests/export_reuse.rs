//! Reuse only complete local evidence for the exact single-file export.

#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const QUEUE: &str = "backend.bounded_queue@0.1.0";
const CACHE: &str = "home/.flatcode/cache/export-v1";

fn get(root: &Path, args: &[&str]) -> Command {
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
        .env_remove("DYLD_FALLBACK_LIBRARY_PATH")
        .env_remove("LD_LIBRARY_PATH")
        .env("HOME", home)
        .env("CARGO_HOME", cargo_home)
        .env("RUSTUP_HOME", rustup_home)
        .arg("get")
        .args(args);
    command
}

fn success(command: &mut Command, status: &str) -> Output {
    let output = command.output().unwrap();
    let notes = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{notes}");
    assert!(notes.contains(status), "{notes}");
    assert!(
        notes.contains("Recheck after integration or edits"),
        "{notes}"
    );
    output
}

fn reject(command: &mut Command) {
    let output = command.output().unwrap();
    assert!(!output.status.success(), "{command:?}");
    assert!(output.stdout.is_empty(), "{command:?}");
    assert!(!output.stderr.is_empty(), "{command:?}");
}

fn sole_record(root: &Path) -> PathBuf {
    let records: Vec<_> = fs::read_dir(root.join(CACHE))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    assert_eq!(records.len(), 1);
    records.into_iter().next().unwrap()
}

#[test]
fn reuse_matches_exact_source_and_fails_closed_on_corrupt_or_changed_inputs() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let checked = success(&mut get(root, &["--reuse", QUEUE]), "checked");
    let record = sole_record(root);
    let stamp = record.with_extension("stamp");
    assert!(stamp.is_file());
    assert!(!root.join("home/.flatcode/cache/impact-v1").exists());

    let reused = success(
        &mut get(root, &["--reuse", "backend.bounded_queue"]),
        "reused local evidence",
    );
    assert_eq!(checked.stdout, reused.stdout);
    let output = success(
        &mut get(root, &["--reuse", QUEUE, "--out", "src/queue.rs"]),
        "reused local evidence",
    );
    assert_eq!(output.stdout, b"");
    assert_eq!(fs::read(root.join("src/queue.rs")).unwrap(), checked.stdout);
    let original_stamp = fs::read(&stamp).unwrap();
    reject(&mut get(root, &["--reuse", QUEUE, "--out", "src/queue.rs"]));
    assert_eq!(fs::read(root.join("src/queue.rs")).unwrap(), checked.stdout);
    assert_eq!(fs::read(&stamp).unwrap(), original_stamp);

    let mut incomplete: serde_json::Value =
        serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    incomplete["tests"] = serde_json::json!([]);
    fs::write(&record, incomplete.to_string()).unwrap();
    assert_eq!(
        success(&mut get(root, &["--reuse", QUEUE]), "checked").stdout,
        checked.stdout
    );

    let path = env::var_os("PATH").unwrap();
    let changed =
        env::join_paths(std::iter::once(root.to_owned()).chain(env::split_paths(&path))).unwrap();
    assert_eq!(
        success(
            get(root, &["--reuse", QUEUE]).env("PATH", changed),
            "checked"
        )
        .stdout,
        checked.stdout
    );

    reject(get(root, &["--reuse", QUEUE]).env("RUSTFLAGS", "-C overflow-checks=no"));
    assert!(!stamp.exists());
    assert_eq!(
        success(&mut get(root, &["--reuse", QUEUE]), "checked").stdout,
        checked.stdout
    );

    reject(get(root, &[QUEUE]).env("RUSTFLAGS", "-C overflow-checks=no"));
    assert!(!record.exists());
    assert!(!stamp.exists());
    assert_eq!(
        success(&mut get(root, &[QUEUE]), "checked").stdout,
        checked.stdout
    );
    assert!(!record.exists());
}

#[test]
fn default_export_works_without_a_cache_and_refuses_to_reuse_verus_source() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    success(&mut get(root, &[QUEUE]), "checked");
    assert!(!root.join(CACHE).exists());
    for args in [
        ["--reuse", "--reuse", QUEUE],
        ["--reuse", "--verus", "data.page_range"],
        ["--verus", "--reuse", "data.page_range"],
    ] {
        reject(&mut get(root, &args));
    }
    assert!(!root.join(CACHE).exists());
}
