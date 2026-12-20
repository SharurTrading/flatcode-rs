//! Checks the command's exit codes and output streams.

use std::process::Command;

fn flatcode() -> Command {
    Command::new(env!("CARGO_BIN_EXE_flatcode"))
}

#[test]
fn version_reports_the_package_version() {
    let output = flatcode().arg("--version").output().expect("run flatcode");

    assert!(output.status.success());
    assert_eq!(output.stderr, b"");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        format!("flatcode {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn help_exits_successfully() {
    let output = flatcode().arg("--help").output().expect("run flatcode");

    assert!(output.status.success());
    assert_eq!(output.stderr, b"");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("USAGE:"));
    assert!(stdout.contains("--version"));
    assert!(stdout.contains("Choose a new file"));
    assert!(stdout.contains("business rules in pseudocode"));
    assert_eq!(stdout.matches("flatcode get ").count(), 1);
    assert!(!stdout.contains("assemble"));
    assert!(!stdout.contains("stage"));
    let get = flatcode().args(["get", "--help"]).output().unwrap();
    assert!(get.status.success());
    assert_eq!(get.stdout, output.stdout);
    assert_eq!(get.stderr, b"");
}

#[test]
fn unknown_argument_exits_with_usage_error() {
    let output = flatcode().arg("nonsense").output().expect("run flatcode");

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, b"");
    assert!(String::from_utf8_lossy(&output.stderr).contains("unrecognised argument"));
}

#[test]
fn missing_command_reports_usage_on_stderr() {
    let output = flatcode().output().expect("run flatcode");

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, b"");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("no command given"));
    assert!(stderr.contains("USAGE:"));
}

#[test]
fn the_agent_command_cannot_enter_maintenance_workflows() {
    let project = tempfile::tempdir().unwrap();
    let requests: &[&[&str]] = &[
        &["--help", "all"],
        &["--find", "fast search"],
        &["guide"],
        &["stage", "delivery", "fast search"],
        &["impact", "--run", "data.strong_components"],
        &["registry", "candidate"],
        &["get", "--verus", "data.page_range"],
        &["get", "data.page_range", "--reuse"],
        &["get", "--type", "BoundedQueue", "bounded queue"],
    ];
    for &args in requests {
        let output = flatcode()
            .current_dir(project.path())
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains("flatcode get "), "{error}");
        assert!(
            !error.contains("flatcode-dev") && !error.contains("impact"),
            "{error}"
        );
    }
    assert_eq!(project.path().read_dir().unwrap().count(), 0);
}
