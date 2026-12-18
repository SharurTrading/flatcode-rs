//! Exercise the real catalog, renderer, native tools and project boundary.

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn flatcode(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .args(args)
        .output()
        .expect("execute CLI")
}

fn success(output: &Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn discovery_distinguishes_details_from_parameter_guidance() {
    let found = success(&flatcode(&["search", "editor header chrome"]));
    assert!(found.contains("ui.egui.chrome@0.1.0"));
    assert!(found.contains("unpublished"));
    let details = success(&flatcode(&["search", "--details", "job.egui"]));
    assert!(details.contains("ui.egui.actions@0.1.0"));
    assert!(details.contains("job_runner.scheduler.is_due"));
    let briefing = success(&flatcode(&["brief", "numeric.floor_div"]));
    assert!(briefing.contains("FUNCTION_NAME COUNT_PARAMETER SIZE_PARAMETER RESULT_NAME"));
    assert!(!flatcode(&["brief", "job.runner@42"]).status.success());
}

#[test]
fn invalid_input_never_installs_or_overwrites_a_project() {
    let temp = tempfile::tempdir().expect("scratch directory");
    let root = temp.path().join("result");
    let out = root.to_str().expect("valid path");
    for args in [
        vec!["assemble", "job.service", out, "--title", "unexpected"],
        vec!["assemble", "job.runner", out, "--window-ms", "0"],
        vec!["assemble", "job.egui", out, "--title", "line\nbreak"],
        vec![
            "assemble", "job.egui", out, "--title", "one", "--title", "two",
        ],
        vec![
            "assemble",
            "numeric.floor_div",
            out,
            "pages",
            "count",
            "count",
            "result",
        ],
    ] {
        assert!(!flatcode(&args).status.success());
        assert!(!root.exists());
    }
    fs::write(&root, "keep this").expect("existing file");
    let collision = flatcode(&["assemble", "job.runner", out]);
    assert!(!collision.status.success());
    assert!(String::from_utf8_lossy(&collision.stderr).contains("already exists"));
    assert_eq!(fs::read(&root).expect("original"), b"keep this");
}

fn git(directory: &Path, args: &[&str]) -> String {
    success(
        &Command::new("git")
            .current_dir(directory)
            .args(args)
            .output()
            .expect("run git"),
    )
}

#[test]
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn frozen_project_replays_from_a_clean_clone_and_rejects_untrusted_changes() {
    let temp = tempfile::tempdir().expect("scratch directory");
    let path = temp.path();
    let project = path.join("project");
    let clone = path.join("clone");
    let destination = clone.to_str().expect("valid path");
    success(&flatcode(&[
        "assemble",
        "job.runner",
        project.to_str().expect("valid path"),
        "--window-ms",
        "45000",
    ]));
    assert_eq!(git(&project, &["status", "--porcelain"]), "");
    git(
        path,
        &["clone", "--quiet", "--no-local", "project", "clone"],
    );
    success(&flatcode(&["replay", destination]));
    let overridden = Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .args(["replay", destination])
        .env("RUSTFLAGS", "-C overflow-checks=no")
        .output()
        .expect("attempt to override checks");
    assert!(!overridden.status.success());
    assert!(
        String::from_utf8_lossy(&overridden.stderr).contains("unsupported project tool override")
    );
    let lock = clone.join(".flatcode/snippets.lock");
    let original = fs::read_to_string(&lock).expect("lock");
    assert!(original.contains("job.command_sender@0.1.0#immediate"));
    assert!(original.contains("job_runner.scheduler.is_due=within-45000-ms"));
    fs::write(
        &lock,
        original.replace("accepted order", "altered requirement"),
    )
    .expect("change requirement");
    assert!(!flatcode(&["replay", destination]).status.success());
    fs::write(&lock, original.replace("\"45000\"", "\"30000\"")).expect("alter binding");
    assert!(!flatcode(&["replay", destination]).status.success());
    fs::write(lock, original).expect("restore lock");
    for file in [
        "src/job_runner/eligibility.rs",
        ".flatcode/evidence/local.txt",
        "build.rs",
    ] {
        let changed = clone.join(file);
        let prior = fs::read(&changed).ok();
        fs::write(&changed, "invalid input").expect("change input");
        let stale = flatcode(&["replay", destination]);
        assert!(!stale.status.success());
        assert!(String::from_utf8_lossy(&stale.stderr).contains("stale project"));
        assert_eq!(fs::read(&changed).expect("kept input"), b"invalid input");
        if let Some(previous) = prior {
            fs::write(changed, previous).expect("restore");
        } else {
            fs::remove_file(changed).expect("remove test file");
        }
    }
    assert_eq!(git(&clone, &["status", "--porcelain"]), "");
}
