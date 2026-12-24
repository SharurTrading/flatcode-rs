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
fn architect_examples_export_totals_and_resource_selection_with_tests() {
    let skill = include_str!("../.agents/skills/flatcode-architect/SKILL.md");
    let project = tempfile::tempdir().unwrap();
    let totals = skill_example(skill, project.path(), &["get", "saturating_totals"]);
    assert!(totals.contains("pub fn saturating_totals"));
    assert!(totals.contains("fn overflow_stays_local_to_one_key()"));

    let pool = skill_example(skill, project.path(), &["get", "best_fit_pool"]);
    assert!(pool.contains("pub struct BestFitPool"));
    assert!(pool.contains("fn rounds_match_a_fresh_scan_with_changing_eligibility()"));
}

#[test]
fn architect_can_export_staged_edits_and_the_rejected_transfer_test() {
    let skill = include_str!("../.agents/skills/flatcode-architect/SKILL.md");
    let project = tempfile::tempdir().unwrap();
    let source = skill_example(skill, project.path(), &["get", "sparse_transaction"]);
    assert!(source.contains("pub struct SparseTransaction"));
    assert!(source.contains("fn rejected_transfer_leaves_both_accounts_unchanged()"));
}

#[test]
fn architect_examples_locate_the_policy_and_workflow_before_generation() {
    let skill = include_str!("../.agents/skills/flatcode-architect/SKILL.md");
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let starter = flatcode().args(["apply", "--help"]).output().unwrap();
    assert!(String::from_utf8_lossy(&starter.stdout).contains("prerequisite IDs"));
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
fn each_command_explains_itself() {
    for command in [
        "merge",
        "task",
        "show",
        "verify",
        "edit",
        "edit-tests",
        "map",
        "find",
        "read",
        "context",
        "trace",
        "impact",
        "tests",
        "evidence",
        "changes",
        "diagnose",
        "issues",
    ] {
        for flag in ["--help", "-h"] {
            let output = flatcode().args([command, flag]).output().unwrap();
            let help = String::from_utf8(output.stdout).unwrap();
            assert!(output.status.success(), "{command} {flag}");
            assert_eq!(output.stderr, b"", "{command} {flag}");
            assert!(!help.is_empty(), "{command}");
            for line in help.lines() {
                assert_eq!(line.split_whitespace().nth(1), Some(command), "{help}");
            }
        }
    }
    let unknown = flatcode().args(["nonsense", "--help"]).output().unwrap();
    assert_eq!(unknown.status.code(), Some(2));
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

#[test]
fn architect_can_trace_a_policy_from_the_generated_project_without_the_original_plan() {
    let skill = include_str!("../.agents/skills/flatcode-architect/SKILL.md");
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    std::fs::write(
        root.join("design.toml"),
        include_str!("../examples/blueprints/dispatch.toml"),
    )
    .unwrap();
    let output = flatcode()
        .current_dir(root)
        .args(["apply", "design.toml", "--out", "app"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let app = root.join("app");
    let pattern = flatcode()
        .current_dir(root)
        .args(["show", "pattern.bounded_queue", "--plan", "design.toml"])
        .output()
        .unwrap();
    assert!(pattern.status.success());
    assert!(String::from_utf8_lossy(&pattern.stdout).contains("Catalog snapshot"));
    let manifest = app.join(".flatcode.json");
    let initial = std::fs::read(&manifest).unwrap();

    let assignment = skill_example(skill, &app, &["task", "policy.ready_for_dispatch"]);
    assert!(assignment.contains("Used by: dispatch_waves"));
    let menu = flatcode().current_dir(&app).arg("show").output().unwrap();
    assert!(menu.status.success());
    assert!(String::from_utf8_lossy(&menu.stdout).contains("workflow.prepare_dispatch"));
    let map = skill_example(skill, &app, &["map"]);
    assert!(
        map.contains("workflow.prepare_dispatch src/workflows/prepare_dispatch.rs -> service.find_orders service.dispatch_waves"),
        "{map}"
    );
    assert!(
        map.contains(
            "factory.incoming_orders src/factories/incoming_orders.rs -> record.WorkOrder"
        ),
        "{map}"
    );
    assert!(map.contains("pattern.bounded_queue"), "{map}");
    assert!(map.contains("local policy.ready_for_dispatch"));
    let search = skill_example(skill, &app, &["find", "eligibility"]);
    assert!(search.contains("policy.ready_for_dispatch"));
    let policy = skill_example(skill, &app, &["show", "ready_for_dispatch"]);
    assert!(policy.contains("src/policies/ready_for_dispatch.rs:"));
    assert!(policy.contains("fn ready_for_dispatch("));
    assert!(policy.contains("Planned caller service.dispatch_waves"));
    assert!(
        policy.contains("test dispatch_waves_applies_ready_for_dispatch_to_a_record"),
        "{policy}"
    );
    let impact = skill_example(skill, &app, &["impact", "ready_for_dispatch"]);
    assert!(
        impact.contains("prepare_dispatch src/workflows/prepare_dispatch.rs:"),
        "{impact}"
    );
    assert!(!impact.contains("src/services/find_orders.rs:"), "{impact}");
    let issues = skill_example(skill, &app, &["issues"]);
    assert!(issues.contains("ready_for_dispatch.rs unchanged starter"));
    assert_eq!(std::fs::read(&manifest).unwrap(), initial);

    std::fs::write(
        app.join("src/policies/ready_for_dispatch.rs"),
        "pub fn renamed() {}",
    )
    .unwrap();
    std::fs::write(app.join("src/services/find_orders.rs"), "fn unfinished(").unwrap();
    std::fs::remove_file(app.join("src/domain/work_order.rs")).unwrap();
    let drift = skill_example(skill, &app, &["issues"]);
    assert!(
        drift.contains("missing policy ready_for_dispatch"),
        "{drift}"
    );
    assert!(drift.contains("find_orders.rs generated file changed"));
    assert!(drift.contains("find_orders.rs line 1"));
    assert!(drift.contains("work_order.rs missing generated file"));
    assert!(!drift.contains("ready_for_dispatch.rs unchanged starter"));
    assert_eq!(std::fs::read(&manifest).unwrap(), initial);
}
