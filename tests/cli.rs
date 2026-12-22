//! Checks the command's exit codes and output streams.

use std::process::Command;

fn flatcode() -> Command {
    Command::new(env!("CARGO_BIN_EXE_flatcode"))
}

fn skill_example(skill: &str, directory: &std::path::Path, args: &[&str]) -> String {
    let example = format!("flatcode {}", args.join(" "));
    assert!(
        skill.lines().any(|line| line == example),
        "Missing {example}"
    );
    let output = flatcode()
        .current_dir(directory)
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{example} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn author_example_exports_the_queue_with_its_behavior_tests() {
    let skill = include_str!("../.agents/skills/flatcode-author/SKILL.md");
    let project = tempfile::tempdir().unwrap();

    let source = skill_example(skill, project.path(), &["get", "bounded_queue"]);

    assert!(source.contains("pub struct BoundedQueue"));
    assert!(source.contains("fn full_queue_returns_original_owned_item_for_retry()"));
    assert_eq!(project.path().read_dir().unwrap().count(), 0);
}

#[test]
fn architect_examples_locate_the_policy_and_workflow_before_generation() {
    let skill = include_str!("../.agents/skills/flatcode-architect/SKILL.md");
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let starter = flatcode().args(["apply", "--help"]).output().unwrap();
    assert!(starter.status.success());
    std::fs::write(root.join("blueprint.toml"), starter.stdout).unwrap();

    let task = skill_example(skill, root, &["task", "policy.ready_for_dispatch"]);
    let call = skill_example(skill, root, &["show", "workflow.prepare_dispatch"]);
    let preview = skill_example(
        skill,
        root,
        &["apply", "blueprint.toml", "--out", "app", "--preview"],
    );

    assert!(task.contains("src/policies/ready_for_dispatch.rs"));
    assert!(call.contains("dispatch::workflows::prepare_dispatch(&source)"));
    assert!(preview.contains("add src/policies/ready_for_dispatch.rs"));
    assert!(!root.join("app").exists());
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
