//! Check the Rust package from the agent's first request to a running caller.
#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const PACKAGE: &str = "[package]\nname = 'sample'\nversion = '0.1.0'\nedition = '2024'\n\n[workspace]\nexclude = ['legacy']\n\n[dependencies]\n# Caller settings\n";

fn package() -> tempfile::TempDir {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "// Existing application.\n").unwrap();
    fs::write(root.join("Cargo.toml"), PACKAGE).unwrap();
    project
}

fn request(root: &Path, query: &str) -> Output {
    requests(root, &[query])
}

fn requests(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_flatcode-dev"))
        .current_dir(root)
        .arg("add")
        .args(args)
        .output()
        .unwrap()
}

fn success(result: &Output) -> String {
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8_lossy(&result.stdout).into_owned()
}

#[test]
fn natural_requests_wire_one_library_and_preserve_the_first_import() {
    let project = package();
    let root = project.path();
    let answer = success(&request(root, "I need a fast search"));
    assert!(answer.contains("use app_components::record_index::RecordIndex;"));
    assert!(!answer.contains("term_postings"));
    assert!(!answer.contains("assemble"));
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("# Caller settings"));
    assert!(manifest.contains("'legacy'"));
    assert!(!root.join("flatcode_parts/.git").exists());

    let booking = success(&request(root, "booking availability"));
    assert!(booking.contains("use app_components::capacity_calendar::CapacityCalendar;"));
    assert!(!booking.contains("weighted_occupancy"));
    assert!(!booking.contains("grid_availability"));
    assert!(booking.contains("Exceeded(tick)"));
    let lock = root.join("flatcode_parts/.flatcode/snippets.lock");
    let selection = fs::read(&lock).unwrap();
    assert_eq!(success(&request(root, "CapacityCalendar")), booking);
    assert_eq!(fs::read(lock).unwrap(), selection);
    assert_eq!(
        fs::read_to_string(root.join("Cargo.toml")).unwrap(),
        manifest
    );
    assert_eq!(
        fs::read_to_string(root.join("src/lib.rs")).unwrap(),
        "// Existing application.\n"
    );

    fs::write(
        root.join("src/main.rs"),
        r#"
use app_components::{capacity_calendar::CapacityCalendar, record_index::RecordIndex};
use std::num::NonZeroU64;
fn main() {
    let mut rooms = RecordIndex::default();
    rooms.replace(7, "studio", "studio");
    assert_eq!(rooms.get(7), Some(&"studio"));
    let mut calendar = CapacityCalendar::new(0..8).unwrap();
    calendar.include(2, 1, [(0..3, 2)]).unwrap();
    let options = calendar.openings(NonZeroU64::MIN, NonZeroU64::MIN, 1).unwrap();
    assert_eq!(options.slots.first(), Some(&(3..4)));
}
"#,
    )
    .unwrap();
    success(
        &Command::new("cargo")
            .current_dir(root)
            .env("CARGO_TARGET_DIR", root.join("target"))
            .args(["run", "--offline", "--quiet"])
            .output()
            .unwrap(),
    );
}

#[test]
fn batches_select_unique_modules_and_extend_one_library() {
    let project = package();
    let root = project.path();
    let args = [
        "fast",
        "search",
        "--and",
        "--type",
        "CapacityCalendar",
        "booking availability",
        "--and",
        "RecordIndex",
    ];
    let answer = success(&requests(root, &args));
    let search = "use app_components::record_index::RecordIndex;";
    let booking = "use app_components::capacity_calendar::CapacityCalendar;";
    assert_eq!(answer.matches("Local checks passed.").count(), 1);
    assert_eq!(answer.matches(search).count(), 1);
    assert_eq!(answer.matches(booking).count(), 1);
    assert!(answer.find(search).unwrap() < answer.find(booking).unwrap());
    assert!(answer.contains("Blank queries browse by ID."));
    assert!(answer.contains("Exceeded(tick)"));
    assert!(!answer.contains("term_postings"));
    let manifest = fs::read(root.join("Cargo.toml")).unwrap();
    let lock = root.join("flatcode_parts/.flatcode/snippets.lock");
    let selection = fs::read(&lock).unwrap();
    let snapshot: serde_json::Value = serde_json::from_slice(&selection).unwrap();
    assert_eq!(snapshot["package"], "search.record_index@0.1.0");
    assert_eq!(
        snapshot["parameters"],
        serde_json::json!(["--with", "data.capacity_calendar@0.1.0"])
    );
    assert_eq!(success(&requests(root, &args)), answer);
    assert_eq!(fs::read(&lock).unwrap(), selection);

    let extension = success(&requests(
        root,
        &[
            "booking availability",
            "--and",
            "data.page_range",
            "--and",
            "data.merge_ranges",
        ],
    ));
    let page = "use app_components::page_range::page_range;";
    let merge = "use app_components::merge_ranges::merge_ranges;";
    assert!(extension.find(booking).unwrap() < extension.find(page).unwrap());
    assert!(extension.find(page).unwrap() < extension.find(merge).unwrap());
    assert!(!extension.contains(search));
    let snapshot: serde_json::Value = serde_json::from_slice(&fs::read(&lock).unwrap()).unwrap();
    assert_eq!(snapshot["package"], "data.page_range@0.1.0");
    assert_eq!(
        snapshot["parameters"],
        serde_json::json!([
            "--with",
            "data.capacity_calendar@0.1.0",
            "--with",
            "data.merge_ranges@0.1.0",
            "--with",
            "search.record_index@0.1.0"
        ])
    );
    assert_eq!(fs::read(root.join("Cargo.toml")).unwrap(), manifest);
    assert_eq!(
        fs::read_to_string(root.join("src/lib.rs")).unwrap(),
        "// Existing application.\n"
    );
    fs::write(
        root.join("src/lib.rs"),
        format!("pub {search}\npub {booking}\npub {page}\npub {merge}\n"),
    )
    .unwrap();
    success(
        &Command::new("cargo")
            .current_dir(root)
            .env("CARGO_TARGET_DIR", root.join("target"))
            .args(["check", "--offline", "--quiet"])
            .output()
            .unwrap(),
    );
}

#[test]
fn unresolved_batch_leaves_project_and_attached_library_untouched() {
    let project = package();
    let root = project.path();
    let invalid: &[&[&str]] = &[
        &["fast search", "--and", "unfindable987"],
        &["fast search", "--and", "graphs"],
        &["fast search", "--and", ""],
        &["fast search", "--and", "--type", "Range"],
        &["--and", "fast search"],
        &["fast search", "--and"],
        &["fast search", "--and", "--and", "booking availability"],
    ];
    for args in invalid {
        let output = requests(root, args);
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(!root.join("flatcode_parts").exists());
        assert_eq!(
            fs::read_to_string(root.join("Cargo.toml")).unwrap(),
            PACKAGE
        );
    }

    success(&request(root, "data.page_range"));
    let library = root.join("flatcode_parts");
    let lock = library.join(".flatcode/snippets.lock");
    let evidence = library.join(".flatcode/evidence/local.txt");
    let manifest = fs::read(root.join("Cargo.toml")).unwrap();
    let selection = fs::read(&lock).unwrap();
    let checked = fs::read(&evidence).unwrap();
    for args in invalid {
        let output = requests(root, args);
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(!library.join("src/record_index.rs").exists());
        assert_eq!(fs::read(&lock).unwrap(), selection);
        assert_eq!(fs::read(&evidence).unwrap(), checked);
        assert_eq!(fs::read(root.join("Cargo.toml")).unwrap(), manifest);
    }
}

#[test]
fn a_miss_or_broad_topic_leaves_the_project_alone() {
    let project = package();
    let root = project.path();
    for query in [
        "graphs",
        "search unfindable987",
        "unfindable987",
        "data.task_schedule@9",
        "",
    ] {
        assert!(!request(root, query).status.success(), "{query}");
    }
    assert!(!root.join("flatcode_parts").exists());
    assert_eq!(
        fs::read_to_string(root.join("Cargo.toml")).unwrap(),
        PACKAGE
    );
}

#[test]
fn a_caller_dependency_cannot_be_taken_over() {
    let project = package();
    let manifest = project.path().join("Cargo.toml");
    let root = project.path();
    fs::create_dir_all(root.join("old/src")).unwrap();
    fs::write(root.join("old/src/lib.rs"), "").unwrap();
    fs::write(
        root.join("old/Cargo.toml"),
        "[package]\nname='app_components'\nversion='0.1.0'\nedition='2024'\n",
    )
    .unwrap();
    for dependency in [
        "app_components",
        "app-components",
        "[dev-dependencies]\nlegacy",
        "[dev-dependencies]\napp_components",
        "[build-dependencies]\napp_components",
        "[target.'cfg(unix)'.dependencies]\napp_components",
        "[target.'cfg(windows)'.dev-dependencies]\napp_components",
    ] {
        let before =
            format!("{PACKAGE}{dependency} = {{ package = 'app_components', path = 'old' }}\n");
        fs::write(&manifest, &before).unwrap();
        let output = request(root, "fast search");
        assert!(!output.status.success(), "{dependency}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("already defined"),
            "{dependency}"
        );
        assert_eq!(fs::read_to_string(&manifest).unwrap(), before);
        assert!(!root.join("flatcode_parts").exists());
        success(
            &Command::new("cargo")
                .current_dir(root)
                .env("CARGO_TARGET_DIR", root.join("target"))
                .args(["check", "--all-targets", "--offline"])
                .output()
                .unwrap(),
        );
    }
}

#[test]
fn an_edited_library_is_never_replaced() {
    let project = package();
    let root = project.path();
    success(&request(root, "data.page_range"));
    let source = root.join("flatcode_parts/src/page_range.rs");
    fs::write(&source, "// local edits").unwrap();
    assert!(!request(root, "fast search").status.success());
    assert!(
        !requests(root, &["fast search", "--and", "booking availability"])
            .status
            .success()
    );
    assert_eq!(fs::read_to_string(source).unwrap(), "// local edits");
    assert!(!root.join("flatcode_parts/src/record_index.rs").exists());
    assert!(
        !root
            .join("flatcode_parts/src/capacity_calendar.rs")
            .exists()
    );
}

#[test]
fn extending_the_library_preserves_untracked_build_files() {
    let project = package();
    let root = project.path();
    success(&request(root, "data.page_range"));
    let library = root.join("flatcode_parts");
    let lock = library.join(".flatcode/snippets.lock");
    let before = fs::read(&lock).unwrap();
    fs::create_dir(library.join("target")).unwrap();
    let file = library.join("target/keep");
    fs::write(&file, "local build").unwrap();

    assert!(!request(root, "fast search").status.success());
    assert_eq!(fs::read_to_string(file).unwrap(), "local build");
    assert_eq!(fs::read(lock).unwrap(), before);
    assert!(!library.join("src/record_index.rs").exists());
}

#[test]
fn nested_members_share_a_single_library_excluded_from_the_parent_workspace() {
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = ['ui', 'service']\nresolver = '3'\n",
    )
    .unwrap();
    for name in ["ui", "service"] {
        let member = root.join(name);
        fs::create_dir_all(member.join("src")).unwrap();
        fs::write(member.join("src/lib.rs"), "").unwrap();
        fs::write(
            member.join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n"),
        )
        .unwrap();
    }
    for name in ["ui", "service"] {
        success(&request(&root.join(name), "fast search"));
        fs::write(
            root.join(name).join("src/lib.rs"),
            "pub use app_components::record_index::RecordIndex;\n",
        )
        .unwrap();
    }
    success(&request(&root.join("service"), "booking availability"));
    assert!(
        root.join("flatcode_parts/src/capacity_calendar.rs")
            .is_file()
    );
    success(
        &Command::new("cargo")
            .current_dir(root)
            .env("CARGO_TARGET_DIR", root.join("target"))
            .args(["check", "--workspace", "--offline"])
            .output()
            .unwrap(),
    );
}

#[test]
fn another_members_inherited_path_dependency_keeps_its_lockfile_identity() {
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path();
    let manifest = "[workspace]\nmembers = ['ui', 'service']\nexclude = ['old']\nresolver = '3'\n[workspace.dependencies]\nlegacy = { package = 'app_components', path = 'old' }\n";
    fs::write(root.join("Cargo.toml"), manifest).unwrap();
    for (directory, package, dependencies) in [
        ("old", "app_components", ""),
        ("ui", "ui", ""),
        (
            "service",
            "service",
            "[dependencies]\nlegacy.workspace = true",
        ),
    ] {
        let member = root.join(directory);
        fs::create_dir_all(member.join("src")).unwrap();
        fs::write(member.join("src/lib.rs"), "").unwrap();
        fs::write(
            member.join("Cargo.toml"),
            format!("[package]\nname='{package}'\nversion='0.1.0'\nedition='2024'\n{dependencies}"),
        )
        .unwrap();
    }
    let ui = root.join("ui");
    let before = fs::read(ui.join("Cargo.toml")).unwrap();
    let output = request(&ui, "fast search");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("already defined"));
    assert_eq!(fs::read(ui.join("Cargo.toml")).unwrap(), before);
    assert_eq!(
        fs::read_to_string(root.join("Cargo.toml")).unwrap(),
        manifest
    );
    assert!(!root.join("flatcode_parts").exists());
    assert!(!root.join("Cargo.lock").exists());
    success(
        &Command::new("cargo")
            .current_dir(root)
            .env("CARGO_TARGET_DIR", root.join("target"))
            .args(["check", "--workspace", "--offline"])
            .output()
            .unwrap(),
    );
}

#[test]
fn renaming_a_managed_import_prevents_adding_a_second_name_for_it() {
    let project = package();
    let root = project.path();
    success(&request(root, "data.page_range"));
    let manifest = root.join("Cargo.toml");
    let original = fs::read_to_string(&manifest).unwrap();
    let renamed = original.replace(
        "app_components = {",
        "helpers = { package = 'app_components',",
    );
    assert_ne!(renamed, original);
    fs::write(&manifest, &renamed).unwrap();
    let output = request(root, "fast search");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("already defined"));
    assert_eq!(fs::read_to_string(manifest).unwrap(), renamed);
    assert!(!root.join("flatcode_parts/src/record_index.rs").exists());
    success(
        &Command::new("cargo")
            .current_dir(root)
            .env("CARGO_TARGET_DIR", root.join("target"))
            .args(["check", "--offline"])
            .output()
            .unwrap(),
    );
}

#[test]
fn a_partial_match_offers_a_short_actionable_list_without_installing() {
    let project = package();
    let root = project.path();
    let output = request(root, "fast search unspecified987");
    assert!(!output.status.success());
    let response = String::from_utf8(output.stderr).unwrap();
    let choices = response
        .lines()
        .filter_map(|line| line.split_once(" · "))
        .collect::<Vec<_>>();
    assert!((1..=3).contains(&choices.len()), "{response}");
    assert!(
        choices
            .iter()
            .any(|(id, purpose)| *id == "search.record_index" && purpose.contains("ranked"))
    );
    assert!(!root.join("flatcode_parts").exists());
    assert_eq!(
        fs::read_to_string(root.join("Cargo.toml")).unwrap(),
        PACKAGE
    );
    for option in ["--offset", "--limit"] {
        let output = Command::new(env!("CARGO_BIN_EXE_flatcode-dev"))
            .current_dir(root)
            .args(["add", option, "1", "fast search"])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(!root.join("flatcode_parts").exists());
    }
    let answer = success(&request(root, "search.record_index"));
    assert!(answer.contains("RecordIndex"));
}

#[test]
fn catalog_tool_can_page_and_schedule_records_using_only_the_two_root_imports() {
    let project = package();
    let root = project.path();
    let response = success(&requests(
        root,
        &["faceted records", "--and", "change impact schedule"],
    ));
    assert!(response.contains("use app_components::faceted_record_index::FacetedRecordIndex;"));
    assert!(response.contains("use app_components::change_schedule::change_schedule;"));
    fs::write(root.join("src/main.rs"),r#"
use app_components::faceted_record_index::FacetedRecordIndex;
use app_components::change_schedule::change_schedule;
use std::{collections::{BTreeMap,BTreeSet},num::NonZeroUsize};
fn main(){
    let mut catalog = FacetedRecordIndex::default();
    catalog.replace(2,"index","record index",["search"]);
    catalog.replace(3,"browser","record browser",["desktop"]);
    let results = catalog.page("record",&[vec!["search"]],0,NonZeroUsize::MIN);
    let changed = results.ids.into_iter().collect();
    let inputs = BTreeMap::from([(1,BTreeSet::new()),(2,BTreeSet::from([1])),(3,BTreeSet::from([2]))]);
    let estimates = BTreeMap::from([(2,4),(3,6)]);
    let plan = change_schedule(&inputs,&estimates,&changed).unwrap();
    assert_eq!(plan.layers,vec![vec![2],vec![3]]);
    assert_eq!(plan.finish,10);
}
"#).unwrap();
    success(
        &Command::new("cargo")
            .current_dir(root)
            .env("CARGO_TARGET_DIR", root.join("target"))
            .args(["run", "--offline", "--quiet"])
            .output()
            .unwrap(),
    );
}
