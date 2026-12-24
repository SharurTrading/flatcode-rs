//! A generated library: no program, no unused files and its own tests as evidence.
use std::{fs, path::Path, process::Command};

const PLAN: &str = r#"project = "relay"
architecture = "onion"
exports = ["queue"]
libraries = ["tokio"]
test_libraries = ["tokio"]
"#;

const QUEUE: &str = "//! Work waiting its turn.
use std::time::Duration;

/// Wait, then hand back the value.
pub async fn later(value: u64, wait: Duration) -> u64 {
    tokio::time::sleep(wait).await;
    value
}
";

const CHECK: &str = "//! What a caller sees.
use relay::queue::later;
use std::time::Duration;

#[tokio::test(start_paused = true)]
async fn a_long_wait_returns_the_value() {
    assert_eq!(later(7, Duration::from_secs(3600)).await, 7);
}

#[tokio::test(flavor = \"multi_thread\")]
async fn it_runs_on_several_threads() {
    assert_eq!(later(8, Duration::ZERO).await, 8);
}
";

fn flatcode(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .args(args)
        .current_dir(root)
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .unwrap();
    if output.status.success() {
        Ok(String::from_utf8(output.stdout).unwrap())
    } else {
        Err(String::from_utf8(output.stderr).unwrap())
    }
}

#[test]
fn a_library_needs_no_component_or_program_and_is_judged_by_its_tests() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    fs::write(root.join("plan.toml"), PLAN).unwrap();
    flatcode(root, &["apply", "plan.toml", "--out", "app"]).unwrap();
    assert!(!root.join("app/src/main.rs").exists());
    let docs = fs::read_to_string(root.join("app/src/lib.rs")).unwrap();
    for missing in ["crate::domain", "src/main.rs", "tests/blueprint.rs"] {
        assert!(!docs.contains(missing), "{missing} does not exist: {docs}");
    }
    let verify = ["verify", "plan.toml", "--out", "app"];
    let error = flatcode(root, &verify).unwrap_err();
    assert!(error.contains("no tests"), "{error}");

    fs::write(root.join("app/src/queue.rs"), QUEUE).unwrap();
    fs::create_dir_all(root.join("app/tests")).unwrap();
    fs::write(root.join("app/tests/queue.rs"), CHECK).unwrap();
    let report = flatcode(root, &verify).unwrap();
    assert!(
        report.contains("2 named tests passed") && report.contains("the application's own tests"),
        "{report}"
    );
}

#[test]
fn a_plan_with_nothing_to_build_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let plan = "project = \"relay\"\narchitecture = \"onion\"\n";
    fs::write(root.path().join("plan.toml"), plan).unwrap();
    let error = flatcode(root.path(), &["apply", "plan.toml", "--out", "app"]).unwrap_err();
    assert!(error.contains("exported module"), "{error}");
}

#[test]
fn an_unknown_library_is_refused_with_the_choices() {
    let root = tempfile::tempdir().unwrap();
    let plan = PLAN.replacen("[\"tokio\"]", "[\"serde\"]", 1);
    fs::write(root.path().join("plan.toml"), plan).unwrap();
    let error = flatcode(root.path(), &["apply", "plan.toml", "--out", "app"]).unwrap_err();
    assert!(
        error.contains("libraries: serde") && error.contains("tokio"),
        "{error}"
    );
}
