//! Check that retrieved components work directly in ordinary Rust modules.

use std::{
    collections::BTreeSet,
    fs,
    path::Path,
    process::{Command, Output},
};

const PACKAGE: &str = "[package]\nname = 'sample'\nversion = '0.1.0'\nedition = '2024'\n";

fn get(root: &Path, args: &[&str]) -> Output {
    run_get(env!("CARGO_BIN_EXE_flatcode"), root, args)
}

fn maintainer_get(root: &Path, args: &[&str]) -> Output {
    run_get(env!("CARGO_BIN_EXE_flatcode-dev"), root, args)
}

fn run_get(binary: &str, root: &Path, args: &[&str]) -> Output {
    Command::new(binary)
        .current_dir(root)
        .arg("get")
        .args(args)
        .output()
        .unwrap()
}

fn successful_stdout(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn assert_entries(directory: &Path, names: &[&str]) {
    let actual: BTreeSet<_> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    let expected: BTreeSet<_> = names.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(actual, expected);
}

fn cargo_tests(root: &Path) -> String {
    successful_stdout(
        Command::new("cargo")
            .current_dir(root)
            .env("CARGO_TARGET_DIR", root.join("target"))
            .args(["test", "--offline", "--", "--format", "pretty"])
            .output()
            .unwrap(),
    )
}

fn strict_clippy(root: &Path) {
    successful_stdout(
        Command::new("cargo")
            .current_dir(root)
            .env("CARGO_TARGET_DIR", root.join("target"))
            .args([
                "clippy",
                "--offline",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ])
            .output()
            .unwrap(),
    );
}

fn assert_tests_passed(output: &str, names: &[&str]) {
    for name in names {
        assert!(output.contains(&format!("{name} ... ok")), "{output}");
    }
}

#[test]
fn cycle_detection_is_a_single_nested_rust_module_with_its_dependency_tests() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let destination = "src/scheduling/cycles.rs";

    let output = get(root, &["dependency cycle detection", "--out", destination]);
    let notes = String::from_utf8_lossy(&output.stderr);
    assert!(notes.contains("Parent: mod cycles;"), "{notes}");
    assert!(
        notes.contains("Sibling: use super::cycles::cycle_members;"),
        "{notes}"
    );
    successful_stdout(output);
    let source = fs::read_to_string(root.join(destination)).unwrap();
    assert!(!source.contains("app_components"));
    assert_entries(root, &["src"]);
    assert_entries(&root.join("src"), &["scheduling"]);
    assert_entries(&root.join("src/scheduling"), &["cycles.rs"]);

    fs::write(root.join("Cargo.toml"), PACKAGE).unwrap();
    fs::write(root.join("src/lib.rs"), "pub mod scheduling;\n").unwrap();
    fs::write(
        root.join("src/scheduling/mod.rs"),
        "mod cycles;\npub mod review;\n",
    )
    .unwrap();
    fs::write(
        root.join("src/scheduling/review.rs"),
        r"
use super::cycles::cycle_members;
use std::collections::{BTreeMap, BTreeSet};

pub fn cyclic_jobs(dependencies: &BTreeMap<u64, BTreeSet<u64>>) -> BTreeSet<u64> {
    cycle_members(dependencies)
}

#[test]
fn caller_example() {
    let dependencies = BTreeMap::from([
        (1, BTreeSet::from([2])),
        (2, BTreeSet::from([1])),
        (3, BTreeSet::from([2])),
    ]);
    assert_eq!(cyclic_jobs(&dependencies), BTreeSet::from([1, 2]));
}
",
    )
    .unwrap();
    strict_clippy(root);
    assert_tests_passed(
        &cargo_tests(root),
        &[
            "caller_example",
            "distinguishes_a_cycle_and_self_loop_from_blocked_consumers",
            "compares_every_three_node_graph_with_mutual_reachability",
            "reverses_edges_and_recovers_original_graph_when_reversed_again",
        ],
    );
}

#[test]
fn an_index_renamed_by_the_caller_has_a_working_sibling_import() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let output = get(
        root,
        &[
            "faceted search index",
            "--full",
            "--out",
            "src/tool_search.rs",
        ],
    );
    let notes = String::from_utf8_lossy(&output.stderr);
    assert!(notes.contains("pub mod tool_search;"), "{notes}");
    assert!(
        notes.contains("Sibling: use crate::tool_search::FacetedRecordIndex;"),
        "{notes}"
    );
    assert!(!notes.contains("app_components"), "{notes}");
    successful_stdout(output);

    fs::write(root.join("Cargo.toml"), PACKAGE).unwrap();
    fs::write(
        root.join("src/lib.rs"),
        "pub mod tool_search;\npub mod hire;\n",
    )
    .unwrap();
    fs::write(
        root.join("src/hire.rs"),
        r"
use crate::tool_search::{FacetedRecordIndex, term_postings::TermPostings};

pub type Inventory = FacetedRecordIndex<String, String>;

pub fn tool_name(tools: &Inventory, id: u64) -> Option<&str> {
    tools.get(id).map(String::as_str)
}

pub fn completion_count(terms: &TermPostings, prefix: &str) -> usize {
    terms.prefix(prefix).count()
}
",
    )
    .unwrap();
    strict_clippy(root);
    let results = cargo_tests(root);
    assert!(
        results.contains("20 passed; 0 failed; 0 ignored"),
        "{results}"
    );
}

#[test]
fn private_indexes_page_ids_without_exposing_the_module_or_suppressing_lints() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    for (query, module, index, checks) in [
        ("fast search", "orders", "RecordIndex", 22),
        ("faceted search index", "tools", "FacetedRecordIndex", 20),
    ] {
        let path = format!("src/{module}.rs");
        let output = get(root, &[query, "--out", &path]);
        let notes = String::from_utf8_lossy(&output.stderr);
        assert!(
            notes.contains(&format!("Parent: mod {module};\n")),
            "{notes}"
        );
        assert!(
            notes.contains(&format!("Sibling: use crate::{module}::{index};")),
            "{notes}"
        );
        assert!(notes.contains("caller test and Clippy passed"), "{notes}");
        assert!(notes.contains(&format!("{checks} tests passed")), "{notes}");
        assert!(!notes.contains("fn get("), "{notes}");
        assert_eq!(successful_stdout(output), "");

        let private = fs::read_to_string(root.join(path)).unwrap();
        assert_eq!(private, successful_stdout(get(root, &[query, "--private"])));
        let full = successful_stdout(get(root, &[query, "--full"]));
        // Only these two methods change visibility. All test bodies must survive byte for byte.
        assert_eq!(
            private,
            full.replace("    pub fn get(", "    #[cfg(test)]\n    fn get(")
                .replace(
                    "        pub fn prefix<",
                    "        #[cfg(test)]\n        fn prefix<"
                )
        );
    }
    fs::write(root.join("Cargo.toml"), PACKAGE).unwrap();
    fs::write(
        root.join("src/lib.rs"),
        r#"
mod orders;
mod tools;
use std::num::NonZeroUsize;

pub fn matching_orders() -> Vec<u64> {
    let mut orders = orders::RecordIndex::default();
    orders.replace(1, (), "drill");
    orders.replace(2, (), "drill");
    orders.remove(1);
    orders.page("drill", 0, NonZeroUsize::MIN).1
}

pub fn available_drills() -> Vec<u64> {
    let mut tools = tools::FacetedRecordIndex::default();
    tools.replace(1, (), "drill", ["out"]);
    tools.replace(2, (), "drill", ["in"]);
    tools.replace(3, (), "drill", ["in"]);
    tools.remove(2);
    tools.page("drill", &[vec!["in"]], 0, NonZeroUsize::MIN).ids
}
"#,
    )
    .unwrap();
    fs::create_dir(root.join("tests")).unwrap();
    fs::write(
        root.join("tests/hire.rs"),
        r"
#[test]
fn private_search_respects_removals_and_availability() {
    assert_eq!(sample::matching_orders(), [2]);
    assert_eq!(sample::available_drills(), [3]);
}
",
    )
    .unwrap();
    strict_clippy(root);
    let results = cargo_tests(root);
    assert!(
        results.contains("42 passed; 0 failed; 0 ignored"),
        "{results}"
    );
    assert_tests_passed(
        &results,
        &["private_search_respects_removals_and_availability"],
    );
}

#[test]
fn scoring_uses_private_postings_without_changing_standalone_postings() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let scores = get(root, &["search.term_scores"]);
    assert!(String::from_utf8_lossy(&scores.stderr).contains("caller test and Clippy passed"));
    let source = successful_stdout(scores);
    assert!(!source.contains("pub fn prefix<"));
    let full = successful_stdout(get(root, &["search.term_scores", "--full"]));
    assert_eq!(
        source,
        full.replace(
            "        pub fn prefix<",
            "        #[cfg(test)]\n        fn prefix<"
        )
    );
    let postings = successful_stdout(get(root, &["search.term_postings"]));
    assert!(postings.contains("pub fn prefix<"));
}

#[test]
fn private_exports_reject_unsupported_components_and_conflicting_modes_before_writing() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    for query in ["search.term_postings", "backend.bounded_queue"] {
        let output = get(root, &[query, "--private", "--out", "src/helper.rs"]);
        assert!(!output.status.success());
        assert_eq!(output.stdout, b"");
        assert!(String::from_utf8_lossy(&output.stderr).contains("--private supports"));
    }
    for flag in ["--private", "--verus", "--reuse", "--full"] {
        let output = maintainer_get(
            root,
            &[flag, "--private", "fast search", "--out", "src/orders.rs"],
        );
        assert!(!output.status.success());
        assert_eq!(output.stdout, b"");
        assert!(String::from_utf8_lossy(&output.stderr).contains("one export mode"));
    }
    assert_entries(root, &[]);
}

#[test]
fn stdout_is_source_and_file_output_leaves_the_existing_package_untouched() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let existing = "// Existing library.\n";
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("Cargo.toml"), PACKAGE).unwrap();
    fs::write(root.join("src/lib.rs"), existing).unwrap();

    let source = successful_stdout(maintainer_get(
        root,
        &["--type", "BoundedQueue", "backend.bounded_queue"],
    ));
    assert!(!source.contains("app_components"));
    assert_entries(root, &["Cargo.toml", "src"]);
    assert_entries(&root.join("src"), &["lib.rs"]);

    successful_stdout(get(
        root,
        &["--out", "src/queue_copy.rs", "backend.bounded_queue"],
    ));
    assert_eq!(
        fs::read_to_string(root.join("Cargo.toml")).unwrap(),
        PACKAGE
    );
    assert_eq!(
        fs::read_to_string(root.join("src/lib.rs")).unwrap(),
        existing
    );
    assert_entries(root, &["Cargo.toml", "src"]);
    assert_entries(&root.join("src"), &["lib.rs", "queue_copy.rs"]);
    assert!(
        !fs::read_to_string(root.join("src/queue_copy.rs"))
            .unwrap()
            .contains("app_components")
    );

    fs::write(root.join("src/bounded_queue.rs"), source).unwrap();
    fs::write(
        root.join("src/lib.rs"),
        r"
pub mod bounded_queue;
pub mod queue_copy;

#[test]
fn caller_example() {
    use bounded_queue::BoundedQueue;

    let mut queue = BoundedQueue::new(1).unwrap();
    queue.try_push(10).unwrap();
    assert_eq!(queue.try_push(20).unwrap_err().into_item(), 20);
    assert_eq!(queue.pop(), Some(10));
    assert!(queue_copy::BoundedQueue::<i32>::new(1).unwrap().is_empty());
}
",
    )
    .unwrap();
    assert_tests_passed(
        &cargo_tests(root),
        &[
            "caller_example",
            "full_queue_returns_original_owned_item_for_retry",
        ],
    );
}

#[test]
fn copying_the_help_placeholders_cannot_suggest_an_unrelated_component() {
    let project = tempfile::tempdir().unwrap();
    let usage = successful_stdout(get(project.path(), &["--help"]));
    assert!(usage.contains("flatcode get 'FEATURE' --out src/NAME.rs"));
    let output = get(project.path(), &["FEATURE", "--out", "src/NAME.rs"]);
    assert!(!output.status.success());
    let advice = String::from_utf8(output.stderr).unwrap();
    assert!(advice.contains("Try a data structure"), "{advice}");
    assert!(!advice.contains(" · "), "{advice}");
    assert_entries(project.path(), &[]);
}

#[test]
fn unresolved_and_malformed_requests_write_nothing() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let invalid: &[&[&str]] = &[
        &["graphs", "--out", "new/module.rs"],
        &["unfindable987", "--out", "new/module.rs"],
        &["--out", "new/module.rs"],
        &["backend.bounded_queue", "--out"],
        &[
            "backend.bounded_queue",
            "--out",
            "new/module.rs",
            "--out",
            "other.rs",
        ],
        &["backend.bounded_queue", "--and", "data.cycle_members"],
        &["--unknown", "backend.bounded_queue"],
        &["--reuse", "--verus", "data.page_range"],
        &["--verus", "--reuse", "data.page_range"],
        &["--reuse", "--reuse", "data.page_range"],
        &["-", "data.page_range"],
        &["--limit", "1", "-"],
    ];
    for args in invalid {
        let developer = maintainer_get(root, args);
        assert!(!developer.status.success(), "{args:?}");
        assert_eq!(developer.stdout, b"", "{args:?}");
        let output = get(root, args);
        assert!(!output.status.success(), "{args:?}");
        assert_eq!(output.stdout, b"", "{args:?}");
        assert!(!output.stderr.is_empty(), "{args:?}");
        assert!(!String::from_utf8_lossy(&output.stderr).contains("Usage: search"));
        assert_entries(root, &[]);
    }
}

#[test]
fn refuses_to_overwrite_an_existing_destination() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let existing = "// Existing code.\n";
    fs::write(root.join("queue.rs"), existing).unwrap();

    let output = get(root, &["backend.bounded_queue", "--out", "queue.rs"]);
    assert!(!output.status.success());
    assert_eq!(output.stdout, b"");
    assert!(String::from_utf8_lossy(&output.stderr).contains("Choose a new file for --out"));
    assert_eq!(fs::read_to_string(root.join("queue.rs")).unwrap(), existing);
    assert_entries(root, &["queue.rs"]);
}

#[cfg(unix)]
#[test]
fn refuses_existing_and_dangling_destination_symlinks() {
    use std::os::unix::fs::symlink;

    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let existing = "// Existing target.\n";
    fs::write(root.join("existing.rs"), existing).unwrap();
    for target in ["existing.rs", "missing.rs"] {
        let link = root.join("queue.rs");
        symlink(target, &link).unwrap();

        let output = get(root, &["backend.bounded_queue", "--out", "queue.rs"]);
        assert!(!output.status.success(), "{target}");
        assert_eq!(output.stdout, b"", "{target}");
        assert_eq!(fs::read_link(&link).unwrap(), Path::new(target));
        assert_eq!(
            fs::read_to_string(root.join("existing.rs")).unwrap(),
            existing
        );
        assert_entries(root, &["existing.rs", "queue.rs"]);
        fs::remove_file(link).unwrap();
    }
}

#[test]
fn relocated_caller_example_runs_without_a_known_crate_name() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let output = get(root, &["data.shared_slots"]);
    let notes = String::from_utf8_lossy(&output.stderr);
    assert!(notes.contains("shared_slots("), "{notes}");
    assert!(!notes.contains("app_components"));
    let source = successful_stdout(output);
    assert!(!source.contains("app_components"));
    assert!(source.contains("fn caller_example()"));
    assert!(source.contains("super::CalendarError::ReversedBusy"));
    assert_entries(root, &[]);
}

#[test]
fn verification_source_is_optional_and_never_reported_as_a_proof() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let output = get(root, &["data.page_range"]);
    let notes = String::from_utf8_lossy(&output.stderr);
    assert!(notes.contains("Keep this file unchanged."));
    assert!(notes.contains("Keep inherited checks intact."));
    assert!(notes.contains("Preserve lints."));
    assert!(!notes.contains("Sibling:"));
    assert!(notes.contains("Formal specification available. Proof not run."));
    assert!(!notes.contains("--verus"));
    assert!(!successful_stdout(output).contains("verus_spec"));
    let file = "checks/pages.verus";
    let proof = maintainer_get(root, &["--verus", "data.page_range", "--out", file]);
    assert!(String::from_utf8_lossy(&proof.stderr).contains("Proof not run"));
    assert_eq!(successful_stdout(proof), "");
    let source = fs::read_to_string(root.join(file)).unwrap();
    assert!(source.contains(include_str!(
        "../catalog/rust/data/ranking/pages/page_range.verus"
    )));
    assert!(source.contains("pub fn page_range("));
    assert_entries(root, &["checks"]);

    let missing = maintainer_get(
        root,
        &["--verus", "backend.bounded_queue", "--out", "queue.verus"],
    );
    assert!(!missing.status.success());
    assert_eq!(missing.stdout, b"");
    assert_entries(root, &["checks"]);
}

#[test]
fn separate_features_can_test_their_own_copy_of_the_journal_in_parallel() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    successful_stdout(get(
        root,
        &["storage.journal_file", "--out", "src/audit.rs"],
    ));
    successful_stdout(get(
        root,
        &["storage.local_store", "--out", "src/inventory.rs"],
    ));
    fs::write(root.join("Cargo.toml"), PACKAGE).unwrap();
    fs::write(
        root.join("src/lib.rs"),
        "pub mod audit;\npub mod inventory;\n",
    )
    .unwrap();
    let results = cargo_tests(root);
    assert_tests_passed(
        &results,
        &[
            "audit::tests::exclusive_open_replays_records_rejects_corruption_and_poisons_failed_writer",
            "inventory::journal_file::tests::exclusive_open_replays_records_rejects_corruption_and_poisons_failed_writer",
        ],
    );
}

#[test]
fn a_request_for_components_and_scheduling_offers_the_schedule() {
    assert_graph_choices(
        "directed graph strongly connected components topological dependency scheduling",
        "data.change_schedule",
    );
}

#[test]
fn a_request_for_components_and_blocked_packages_offers_diagnostics() {
    assert_graph_choices(
        "iterative strongly connected components and dependency blockage propagation for a package registry graph",
        "data.dependency_issues",
    );
}

fn assert_graph_choices(query: &str, workflow: &str) {
    let project = tempfile::tempdir().unwrap();
    let output = get(project.path(), &[query, "--out", "src/plan.rs"]);
    assert!(!output.status.success());
    assert_eq!(output.stdout, b"");
    let advice = String::from_utf8(output.stderr).unwrap();
    assert!(!advice.contains(query));
    assert!(advice.contains("only if it fits"), "{advice}");
    assert!(advice.contains("just the ID"), "{advice}");
    let suggestions = advice
        .lines()
        .filter_map(|line| line.split_once(" · ").map(|(id, _)| id))
        .collect::<Vec<_>>();
    assert_eq!(suggestions, [workflow, "data.strong_components"]);
    assert_entries(project.path(), &[]);
}

#[test]
fn a_caller_can_schedule_borrowed_records_without_building_index_maps() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let output = get(
        root,
        &["incremental scheduling", "--out", "src/production.rs"],
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("schedule_records("));
    let api = String::from_utf8_lossy(&output.stderr);
    assert!(api.contains("pub fn plan_records<K, Inputs>"));
    assert!(api.contains("pub times: BTreeMap<K, TaskTime>"));
    assert!(api.contains("pub slack: u64"));
    assert!(!api.contains("fn record_graph"));
    assert!(!api.contains("fn cycle_plan"));
    assert_eq!(successful_stdout(output), "");
    fs::write(root.join("Cargo.toml"), PACKAGE).unwrap();
    fs::write(
        root.join("src/lib.rs"),
        r"
pub mod production;

#[test]
fn only_revised_orders_and_their_shipments_count_toward_delivery() {
    struct Order {
        id: u32,
        inputs: Vec<u32>,
        days: u64,
    }
    let orders = [
        Order { id: 1, inputs: vec![], days: u64::MAX },
        Order { id: 2, inputs: vec![1], days: 3 },
        Order { id: 3, inputs: vec![2], days: 1 },
    ];
    let revised = [2];
    let inputs = orders.iter().map(|order| (order.id, &order.inputs));
    let waves = production::plan_records(inputs, revised).unwrap();
    assert_eq!(waves, [vec![2], vec![3]]);
    let rows = orders.iter().map(|order| (order.id, &order.inputs, order.days));
    let delivery = production::schedule_records(rows, revised).unwrap();
    assert_eq!(delivery.layers, [vec![2], vec![3]]);
    assert_eq!(delivery.finish, 4);
}
",
    )
    .unwrap();
    assert_tests_passed(
        &cargo_tests(root),
        &["only_revised_orders_and_their_shipments_count_toward_delivery"],
    );
}

fn export_brief(root: &Path, filters: &[&str], brief: &str) -> Output {
    use std::{io::Write, process::Stdio};

    let binary = if filters.is_empty() {
        env!("CARGO_BIN_EXE_flatcode")
    } else {
        env!("CARGO_BIN_EXE_flatcode-dev")
    };
    let mut child = Command::new(binary)
        .current_dir(root)
        .arg("get")
        .args(filters)
        .args(["-", "--out", "inventory.rs"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(brief.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn a_piped_brief_selects_a_module_and_never_supplies_flags() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let output = export_brief(
        root,
        &["--completion", "sync"],
        "Parse quoted CSV records from a byte stream.\nThe app accepts --out other.rs",
    );
    let notes = String::from_utf8_lossy(&output.stderr);
    assert!(notes.starts_with("data.csv_reader@"), "{notes}");
    assert!(notes.contains("pub fn read_record("));
    assert!(notes.contains("csv_dialect::CsvDialect"));
    assert!(notes.contains("csv_limits::CsvLimits"));
    assert_eq!(successful_stdout(output), "");
    assert_entries(root, &["inventory.rs"]);
}

#[test]
fn uncertain_or_incompatible_briefs_leave_the_project_untouched() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let cases: &[(&[&str], &str)] = &[
        (&[], "   \n"),
        (&[], "find search records"),
        (
            &[],
            "directed graph strongly connected components topological dependency scheduling",
        ),
        (&["--completion", "async"], "CsvReader"),
        (&["--folder", "ui/egui"], "data.csv_reader"),
        (&[], "data.csv_reader@99.0.0"),
    ];
    for (flags, brief) in cases {
        let result = export_brief(root, flags, brief);
        assert!(!result.status.success(), "{brief}");
        assert!(result.stdout.is_empty(), "{brief}");
        assert!(!result.stderr.is_empty(), "{brief}");
        assert_entries(root, &[]);
    }
}

#[test]
fn the_readme_request_and_example_work_in_a_plain_rust_binary() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    assert!(include_str!("../README.md").contains("[catalog](catalog/rust/README.md)"));
    let readme = include_str!("../catalog/rust/README.md");
    let command = "flatcode get \"fast search\" --out src/customers.rs";
    assert!(readme.contains(command));
    let example = readme
        .split_once("```rust\n")
        .unwrap()
        .1
        .split_once("```")
        .unwrap()
        .0;

    let output = get(root, &["fast search", "--out", "src/customers.rs"]);
    assert_eq!(successful_stdout(output), "");
    assert_entries(root, &["src"]);
    assert_entries(&root.join("src"), &["customers.rs"]);
    fs::write(root.join("Cargo.toml"), PACKAGE).unwrap();
    fs::write(root.join("src/main.rs"), example).unwrap();

    let tests = cargo_tests(root);
    assert!(tests.contains("customers::tests::"));
    assert!(tests.contains("customers::term_postings::tests::"));
    for args in [
        &["run", "--offline"][..],
        &[
            "clippy",
            "--offline",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    ] {
        successful_stdout(
            Command::new("cargo")
                .current_dir(root)
                .env("CARGO_TARGET_DIR", root.join("target"))
                .args(args)
                .output()
                .unwrap(),
        );
    }
}

#[test]
fn one_graph_request_carries_cross_component_regressions_and_shared_helpers_once() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let destination = "src/dependencies.rs";
    let output = get(
        root,
        &["missing dependencies and cycles", "--out", destination],
    );
    assert_eq!(successful_stdout(output), "");
    let source = fs::read_to_string(root.join(destination)).unwrap();
    assert_eq!(source.matches("pub mod reverse_dependencies {").count(), 1);
    assert!(!source.contains("app_components"));
    assert_entries(root, &["src"]);
    assert_entries(&root.join("src"), &["dependencies.rs"]);

    fs::write(root.join("Cargo.toml"), PACKAGE).unwrap();
    fs::write(root.join("src/lib.rs"), "pub mod dependencies;\n").unwrap();
    assert_tests_passed(
        &cargo_tests(root),
        &[
            "dependencies::tests::a_cycle_affects_its_consumers_but_spares_its_healthy_prerequisite",
            "dependencies::tests::a_one_way_dependency_keeps_two_cycles_separate_and_sorted",
            "dependencies::strong_components::tests::compares_every_three_node_graph_with_mutual_reachability",
            "dependencies::affected_consumers::tests::finds_transitive_consumers_including_changed_nodes",
        ],
    );
}

#[test]
fn a_qualified_algorithm_request_exports_the_same_source_as_its_id() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let query = "iterative strongly connected components for dependency graphs";
    let output = get(root, &[query, "--out", "src/components.rs"]);
    let notes = String::from_utf8_lossy(&output.stderr);
    assert!(notes.starts_with("data.strong_components@"), "{notes}");
    assert_eq!(successful_stdout(output), "");
    let expected = successful_stdout(get(root, &["data.strong_components"]));
    assert_eq!(
        fs::read_to_string(root.join("src/components.rs")).unwrap(),
        expected
    );
}
