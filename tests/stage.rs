//! Verify the handoff using actual portable files and a separate consumer project.

use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Command, Stdio},
};

use flatcode::{
    adapters::projects::LocalProjects,
    application::catalog::{Completion, SearchRequest},
    interfaces::stage::{self, Session},
};
use serde_json::{Value, json};

fn stage_session(queries: &[&str]) -> Session {
    Session::open(queries.iter().map(|q| SearchRequest::new(q)).collect()).unwrap()
}

fn path_text(path: &Path) -> &str {
    path.to_str().unwrap()
}

#[test]
fn a_question_ends_the_exchange_without_creating_files() {
    let workspace = tempfile::tempdir().unwrap();
    let destination = workspace.path().join("pending");
    let session = stage_session(&["strongly connected components"]);
    let offer = session.offer();
    assert_eq!(
        offer["requests"][0]["options"][0]["name"],
        "Strongly connected components"
    );
    let question = json!({"clarify":"Do you need cycle groups or a build order?"});
    let response = session
        .finish(
            path_text(&destination),
            &question.to_string(),
            &LocalProjects,
        )
        .unwrap();
    assert_eq!(response, question);
    assert!(!destination.exists());
}

#[test]
fn an_empty_or_incompatible_shortlist_never_falls_back() {
    let mut request = SearchRequest::new("data.strong_components");
    request.completion = Some(Completion::Asynchronous);
    assert!(Session::open(vec![request]).is_err());
    assert!(Session::open(vec![]).is_err());
    assert!(Session::open(vec![SearchRequest::new(" ")]).is_err());
    assert!(Session::open(vec![SearchRequest::new("data.page_range@99.1.0")]).is_err());
}

#[test]
fn the_layout_agent_cannot_supply_code_override_checks_or_choose_another_pin() {
    let workspace = tempfile::tempdir().unwrap();
    let destination = workspace.path().join("stage");
    for reply in [
        r#"{"files":[{"choice":1,"path":"src/range.rs","source":"pub fn skip() {}"}]}"#,
        r#"{"files":[{"choice":1,"path":"src/range.rs"}],"reuse":true}"#,
        r#"{"files":[{"choice":1,"path":"src/range.rs"}],"clarify":"Both?"}"#,
        r#"{"files":[{"choice":1,"path":"src/a.rs","path":"src/b.rs"}]}"#,
        r#"{"files":[{"choice":1,"path":"src/../../outside.rs"}]}"#,
        r#"{"files":[{"choice":2,"path":"src/range.rs"}]}"#,
        r#"{"files":[]}"#,
        r#"{"files":[[1,"src/jobs.rs"]]}"#,
        r#"{"clarify":" "}"#,
        r#"{"clarify":"OK?"} {"files":[]}"#,
    ] {
        let result = stage_session(&["data.page_range"]).finish(
            path_text(&destination),
            reply,
            &LocalProjects,
        );
        assert!(result.is_err(), "{reply}");
        assert!(!destination.exists());
    }
    assert!(!workspace.path().join("outside.rs").exists());
}

#[test]
fn a_bad_second_choice_cannot_leave_half_a_stage() {
    let workspace = tempfile::tempdir().unwrap();
    let destination = workspace.path().join("stage");
    for (choice, path) in [
        (1, "src/other.rs"),
        (2, "src/range.rs"),
        (2, "src/range/page.rs"),
        (2, "src/bin/a.rs"),
    ] {
        let reply =
            json!({"files":[{"choice":1,"path":"src/range.rs"},{"choice":choice,"path":path}]});
        let result = stage_session(&["data.page_range", "data.strong_components"]).finish(
            path_text(&destination),
            &reply.to_string(),
            &LocalProjects,
        );
        assert!(result.is_err());
        assert!(!destination.exists());
    }
}

#[test]
fn a_failed_validator_leaves_no_delivery() {
    let workspace = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_flatcode-dev"))
        .current_dir(workspace.path())
        .env("RUSTFLAGS", "-C overflow-checks=no")
        .args(["stage", "delivery", "data.page_range"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(br#"{"files":[{"choice":1,"path":"src/pages.rs"}]}"#)
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(!output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap().lines().count(), 1);
    assert!(!workspace.path().join("delivery").exists());
}

fn install_catalog(workspace: &Path) -> String {
    let root = workspace.join("planned");
    let mut child = Command::new(env!("CARGO_BIN_EXE_flatcode-dev"))
        .current_dir(workspace)
        .args([
            "stage",
            "planned",
            "--completion",
            "sync",
            "data.strong_components",
            "--and",
            "--proof",
            "data.page_range",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap()).lines();
    let offer: Value = serde_json::from_str(&output.next().unwrap().unwrap()).unwrap();
    assert!(!root.exists());
    let files = json!({"files":[
        {"choice":offer["requests"][0]["options"][0]["choice"],"path":"src/catalog/groups.rs"},
        {"choice":offer["requests"][1]["options"][0]["choice"],"path":"src/catalog/paging.rs"}
    ]});
    child
        .stdin
        .take()
        .unwrap()
        .write_all(files.to_string().as_bytes())
        .unwrap();
    // Drain the receipt before waiting. It can exceed the pipe buffer.
    let lines = output.collect::<std::io::Result<Vec<_>>>();
    let status = child.wait().unwrap();
    assert!(status.success(), "{status}");
    let [receipt]: [String; 1] = lines.unwrap().try_into().unwrap();
    receipt
}

#[test]
fn a_coordinator_can_compile_both_module_roots_and_check_the_delivery() {
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path().join("planned");
    let receipt = install_catalog(workspace.path());
    let delivery: Value = serde_json::from_str(&receipt).unwrap();
    assert_eq!(delivery["business"]["roots"], json!(["catalog"]));
    assert_eq!(
        delivery["business"]["files"][0]["pin"],
        "data.strong_components@0.1.0"
    );
    assert!(
        delivery["business"]["files"][1]["notes"]
            .as_str()
            .unwrap()
            .contains("flatcode-dev get --verus data.page_range@0.1.0")
    );
    assert_eq!(delivery["inventory"].as_object().unwrap().len(), 3);
    assert_eq!(
        fs::read_to_string(root.join("src/catalog/mod.rs")).unwrap(),
        "pub mod groups;\npub mod paging;\n"
    );

    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='pilot'\nversion='0.1.0'\nedition='2024'\n",
    )
    .unwrap();
    fs::write(
        root.join("src/lib.rs"),
        r"
pub mod catalog;

#[test]
fn circular_orders_share_a_group() {
    use catalog::groups::strong_components as dependency_groups;
    let orders = [(1, [2].into()), (2, [1].into())].into();
    assert_eq!(dependency_groups(&orders), vec![[1, 2].into()]);
}
",
    )
    .unwrap();
    let tests = Command::new("cargo")
        .args(["test", "--offline"])
        .current_dir(&root)
        .env("CARGO_TARGET_DIR", root.join("target"))
        .output()
        .unwrap();
    assert!(
        tests.status.success(),
        "{}",
        String::from_utf8_lossy(&tests.stderr)
    );
    stage::check(path_text(&root), &receipt, &LocalProjects).unwrap();
    let mut verify = Command::new(env!("CARGO_BIN_EXE_flatcode-dev"))
        .args(["stage", "--check", "."])
        .current_dir(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    verify
        .stdin
        .take()
        .unwrap()
        .write_all(receipt.as_bytes())
        .unwrap();
    assert!(verify.wait_with_output().unwrap().status.success());
}

#[test]
fn a_saved_delivery_rejects_incomplete_inventories_edits_and_links() {
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path().join("planned");
    let receipt = install_catalog(workspace.path());
    let mut delivery: Value = serde_json::from_str(&receipt).unwrap();
    delivery["inventory"]
        .as_object_mut()
        .unwrap()
        .remove("src/catalog/mod.rs");
    assert!(stage::check(path_text(&root), &delivery.to_string(), &LocalProjects).is_err());
    #[cfg(unix)]
    {
        let linked = workspace.path().join("other");
        std::os::unix::fs::symlink(&root, &linked).unwrap();
        assert!(stage::check(path_text(&linked), &receipt, &LocalProjects).is_err());
    }
    let supplied = root.join("src/catalog/groups.rs");
    let original = fs::read(&supplied).unwrap();
    assert!(
        stage_session(&["data.page_range"])
            .finish(
                path_text(&root),
                r#"{"files":[{"choice":1,"path":"src/pages.rs"}]}"#,
                &LocalProjects
            )
            .is_err()
    );
    assert_eq!(fs::read(&supplied).unwrap(), original);
    fs::write(&supplied, "").unwrap();
    assert!(stage::check(path_text(&root), &receipt, &LocalProjects).is_err());
    #[cfg(unix)]
    {
        let target = root.join("copy.rs");
        fs::write(&target, original).unwrap();
        fs::remove_file(&supplied).unwrap();
        std::os::unix::fs::symlink(target, &supplied).unwrap();
        assert!(stage::check(path_text(&root), &receipt, &LocalProjects).is_err());
    }
}
