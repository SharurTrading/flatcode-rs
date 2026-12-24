//! Exercise the real catalog, renderer, native tools and project boundary.

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn required_tests(source: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut lines = source.lines().map(str::trim);
    while let Some(attribute) = lines.next() {
        if attribute == "#[test]" || attribute.starts_with("#[tokio::test") {
            let case = lines
                .find_map(|line| {
                    line.strip_prefix("async ")
                        .unwrap_or(line)
                        .strip_prefix("fn ")
                })
                .and_then(|signature| signature.split_once('('))
                .expect("test function")
                .0;
            assert_ne!(case, "contract", "name the behavior under test");
            names.push(case);
        }
    }
    assert!(!names.is_empty(), "each module needs behavior tests");
    names
}

fn check_module_report(report: &str, pin: &str, source: &str) {
    let module = pin.rsplit('.').next().unwrap();
    let cases = required_tests(source)
        .iter()
        .map(|case| format!("{module}::tests::{case}"))
        .collect::<Vec<_>>();
    let expected = format!("Passed {pin}@0.1.0.contract via {}", cases.join(", "));
    assert_eq!(
        report.lines().filter(|line| *line == expected).count(),
        1,
        "{pin}"
    );
}

fn flatcode(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_flatcode-dev"))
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
    let overridden = Command::new(env!("CARGO_BIN_EXE_flatcode-dev"))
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
    fs::write(&lock, original.replace("\"45000\"", "\"45s\"")).expect("noncanonical encoding");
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

#[test]
fn equivalent_spellings_produce_identical_rust_and_keep_custom_names() {
    let preview = |args: &[&str]| {
        let mut command = vec!["preview", "numeric.floor_div"];
        command.extend_from_slice(args);
        flatcode(&command)
    };
    let default = success(&preview(&[]));
    let sample = preview(&["full_pages_for_items", "13", "6", "2"]);
    assert_eq!(success(&sample), default);
    assert!(String::from_utf8_lossy(&sample.stderr).contains("example"));
    let repeated = preview(&["numeric.floor_div", "item_count", "page_size", "full_pages"]);
    let explicit = preview(&[
        "full_pages_for_items",
        "item_count",
        "page_size",
        "full_pages",
    ]);
    assert_eq!(success(&repeated), success(&explicit));
    assert!(String::from_utf8_lossy(&repeated.stderr).contains("default job-list function"));
    let custom = success(&preview(&["floor_div", "items", "width", "groups"]));
    assert!(custom.contains("pub fn floor_div("));
    for spelling in [
        "floor_div(items, width) -> groups",
        "floor_div, items, width, groups",
    ] {
        assert_eq!(success(&preview(&[spelling])), custom);
    }
    for ambiguous in [
        ["full_pages_for_items", "13", "6", "3"],
        ["full_pages_for_items", "13", "0", "2"],
        ["other_operation", "13", "6", "2"],
        ["numeric.floor_div", "crates", "width", "boxes"],
        [
            "numeric.floor_div@2.0.0",
            "item_count",
            "page_size",
            "pages",
        ],
    ] {
        let rejected = preview(&ambiguous);
        assert!(!rejected.status.success());
        assert_eq!(rejected.stdout, b"");
    }
}

fn catalog_sources(folder: &Path) -> BTreeSet<PathBuf> {
    let mut sources = BTreeSet::new();
    for entry in fs::read_dir(folder).expect("catalog directory") {
        let path = entry.expect("catalog entry").path();
        if path.is_dir() {
            sources.extend(catalog_sources(&path));
        } else if path.extension().is_some_and(|ext| ext == "rs") && !path.ends_with("index.rs") {
            sources.insert(path);
        }
    }
    sources
}

#[test]
fn catalog_exposes_pinned_previews_with_paging_and_failure_reasons() {
    let browse = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&success(&flatcode(args))).expect("catalog JSON")
    };
    let catalog = browse(&["catalog", "--json"]);
    let rows = catalog["results"].as_array().expect("collection");
    let modules: Vec<_> = rows
        .iter()
        .filter(|entry| entry["use"] == "module")
        .collect();
    let root = Path::new("catalog/rust");
    let mut sources = catalog_sources(root);
    // Paths in the crate root are relative to `catalog`.
    let test_crate = include_str!("../catalog/components.rs");
    let check = |module: &serde_json::Value| {
        assert!(module["interfaces"][0].is_string());
        assert!(module["assumptions"][0].is_string());
        let pin = module["pin"].as_str().expect("pin");
        let preview = success(&flatcode(&["preview", pin]));
        let folder = module["folder"].as_str().expect("folder");
        let name = pin
            .split_once('@')
            .expect("version")
            .0
            .rsplit('.')
            .next()
            .expect("name");
        let source = root.join(folder).join(format!("{name}.rs"));
        assert_eq!(
            root.join(module["source_file"].as_str().expect("source path")),
            source
        );
        assert!(
            test_crate.contains(&format!(r#""rust/{folder}/{name}.rs""#)),
            "{pin}"
        );
        assert_eq!(
            preview,
            fs::read_to_string(source).expect("source"),
            "{pin}"
        );
        assert_eq!(
            module["tests"],
            serde_json::json!(required_tests(&preview)),
            "{pin}"
        );
        let brief = success(&flatcode(&["brief", pin]));
        assert!(brief.contains(pin));
        assert!(brief.contains("unpublished"));
        let imports: Vec<_> = brief
            .lines()
            .filter(|line| line.starts_with("use "))
            .collect();
        let [binding] = imports.as_slice() else {
            panic!("expected one import for {pin}");
        };
        assert!(
            binding.starts_with(&format!("use app_components::{name}::")),
            "{pin}"
        );
        assert!(binding.ends_with(';'), "{pin}");
        assert_eq!(module["import"], *binding, "{pin}");
        assert_eq!(module["parameters"], serde_json::json!([]), "{pin}");
    };
    for module in &modules {
        let source = module["source_file"].as_str().expect("source path");
        assert!(sources.remove(&root.join(source)), "{source}");
    }
    // Each check starts Flatcode twice, so spread them across the processor.
    let lanes = std::thread::available_parallelism().map_or(4, usize::from);
    std::thread::scope(|scope| {
        for share in modules.chunks(modules.len().div_ceil(lanes).max(1)) {
            scope.spawn(|| share.iter().for_each(|module| check(module)));
        }
    });
    assert!(sources.is_empty(), "unindexed sources: {sources:?}");
    let page = browse(&["catalog", "--limit", "2", "--offset", "3", "--json"]);
    assert_eq!(page["results"], serde_json::json!(&rows[3..5]));
    assert_eq!(page["total"], catalog["total"]);
    let sender = browse(&[
        "search",
        "--json",
        "--slot",
        "job_runner.scheduler.command_sender",
        "job.command_sender",
    ]);
    for row in sender["results"].as_array().expect("senders") {
        assert_eq!(row["use"], "unresolved");
        assert!(
            row["reasons"]
                .as_array()
                .is_some_and(|reasons| !reasons.is_empty())
        );
    }
}

#[test]
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn mixed_library_installs_only_the_requested_modules_and_their_evidence() {
    let directory = tempfile::tempdir().expect("temporary parent");
    let path = directory.path().join("sorting");
    let out = path.to_str().expect("UTF-8");
    for other in [
        "data.merge_ranges@0.1.0",
        "backend.backoff@9",
        "job.runner",
        "../untrusted",
    ] {
        assert!(
            !flatcode(&["assemble", "data.merge_ranges", out, "--with", other])
                .status
                .success()
        );
        assert!(!path.exists());
    }
    success(&flatcode(&[
        "assemble",
        "data.merge_ranges",
        out,
        "--with",
        "backend.backoff",
        "--with",
        "data.page_range",
    ]));
    let evidence =
        fs::read_to_string(path.join(".flatcode/evidence/local.txt")).expect("read report");
    for (pin, module) in [
        ("data.merge_ranges", "merge_ranges"),
        ("backend.backoff", "backoff"),
        ("data.page_range", "page_range"),
    ] {
        let source =
            fs::read_to_string(path.join(format!("src/{module}.rs"))).expect("read component");
        assert_eq!(source, success(&flatcode(&["preview", pin])));
        check_module_report(&evidence, pin, &source);
    }
    assert!(!path.join("src/top_k.rs").exists());
    assert!(
        !fs::read_to_string(path.join("Cargo.toml"))
            .expect("manifest")
            .contains("eframe")
    );
    success(&flatcode(&["replay", out]));
    fs::write(path.join("src/backoff.rs"), "untrusted").expect("simulate change");
    assert!(!flatcode(&["replay", out]).status.success());
}

#[test]
fn plain_language_and_api_names_lead_to_the_relevant_contract() {
    for (query, expected) in [
        ("full pages", "numeric.floor_div"),
        ("slice pagination", "data.page_range"),
        ("command sender", "job.command_sender"),
        ("retry with backoff", "backend.backoff"),
        ("find prefix in sorted list", "data.prefix_range"),
        ("ignore stale updates", "backend.revision_gate"),
        ("egui search field", "ui.egui.search_field"),
        ("delay until a user stops typing", "backend.debounce"),
        ("top k", "data.top_k"),
        ("inclusive time window", "backend.time_window"),
        ("rolling sums", "data.rolling_sums"),
        ("sliding windows", "data.sliding_ranges"),
        ("bounded queue", "backend.bounded_queue"),
        ("throttle events", "backend.throttle"),
        ("circuit breaker", "backend.circuit_breaker"),
        ("merge sorted", "data.merge_sorted"),
        ("FixedWindowRateLimiter", "backend.rate_limit"),
    ] {
        let report: serde_json::Value = serde_json::from_str(&success(&flatcode(&[
            "search", "--json", "--limit", "1", query,
        ])))
        .expect("report");
        let best = &report["results"][0];
        assert_eq!(
            best["pin"].as_str().and_then(|pin| pin.split('@').next()),
            Some(expected),
            "{query}"
        );
        if expected == "job.command_sender" {
            assert_eq!(best["compatibility"], "NeedsDecision");
        }
    }
}

#[test]
fn recipe_parameters_are_discoverable_and_aliases_share_one_contract() {
    use flatcode::application::transactions::Build;
    let search = success(&flatcode(&["search", "--json", "job.egui"]));
    let report: serde_json::Value = serde_json::from_str(&search).expect("catalog");
    let settings = &report["results"][0]["parameters"];
    assert_eq!(settings[0]["key"], "eligibility.window");
    assert_eq!(settings[0]["constraints"]["min_ms"], 1);
    assert_eq!(
        settings[0]["required_check_when_set"],
        "inclusive eligibility window"
    );
    assert_eq!(settings[1]["key"], "workspace.title");
    assert_eq!(settings[1]["constraints"]["max_chars"], 24);
    for command in ["brief", "inspect"] {
        let backend = success(&flatcode(&[command, "job.runner"]));
        assert!(backend.contains("--set eligibility.window="));
        assert!(backend.contains("inclusive eligibility window"));
        assert!(!backend.contains("workspace.title"));
        let desktop = success(&flatcode(&[command, "job.egui"]));
        assert!(desktop.contains("--set workspace.title="));
    }
    let select = |args: &[&str]| {
        Build::select(
            "job.egui",
            &args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
        )
    };
    let legacy = select(&["--title", "45s", "--window-ms", "45000"]).expect("legacy");
    for spelling in [
        &[
            "--set",
            "eligibility.window=45s",
            "--set",
            "workspace.title=45s",
        ][..],
        &["--title=45s", "--window-ms=45_000ms"],
        &["--set=workspace.title=45s", "--window-ms", "45", "seconds"],
        &[
            "--set",
            "workspace.title=45s",
            "--set",
            "eligibility.window=45_000",
        ],
    ] {
        let build = select(spelling).expect("alternate spelling");
        assert_eq!(build, legacy);
        assert_eq!(
            build.parameters(),
            ["--window-ms", "45000", "--title", "45s"]
        );
    }
    for invalid in [
        &["--set", "eligibility.window=0ms"][..],
        &["--set", "eligibility.window=1min", "--window-ms=60000"],
        &["--set", "workspace.title=A", "--title", "B"],
        &["--set", "workspace.title=1234567890123456789012345"],
        &["--set", "workspace.title=\n"],
        &["--set", "workspace.title="],
        &["--set", "eligibility.window=18446744073709551615s"],
        &["--set", "eligibility.window=5s", "ms"],
        &["--set", "eligibility.window"],
        &["--set", "unknown=2s"],
        &["--title", "--window-ms=45s"],
        &["--window-ms", "45", ""],
    ] {
        assert!(select(invalid).is_err(), "{invalid:?}");
    }
}

#[test]
fn reusable_module_verifies_without_creating_a_consumer() {
    let output = success(&flatcode(&["verify", "backend.time_window"]));
    assert!(output.contains("Passed local module checks for backend.time_window@0.1.0"));
    assert!(
        !flatcode(&["verify", "backend.time_window@9"])
            .status
            .success()
    );
    assert!(
        !flatcode(&[
            "verify",
            "backend.time_window",
            "--set",
            "eligibility.window=10"
        ])
        .status
        .success()
    );
}

#[test]
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn backend_documentation_examples_run_in_the_generated_library() {
    let parent = tempfile::tempdir().expect("temporary parent");
    let project = parent.path().join("components");
    let examples = [
        "bounded_queue",
        "circuit_breaker",
        "concurrency_limit",
        "lru_cache",
        "ring_buffer",
        "throttle",
    ];
    let mut args = vec![
        "assemble".to_owned(),
        format!("backend.{}", examples[0]),
        project.to_str().expect("UTF-8").to_owned(),
    ];
    for name in &examples[1..] {
        args.extend(["--with".into(), format!("backend.{name}")]);
    }
    success(&flatcode(
        &args.iter().map(String::as_str).collect::<Vec<_>>(),
    ));
    let evidence =
        fs::read_to_string(project.join(".flatcode/evidence/local.txt")).expect("report");
    for name in examples {
        assert!(
            evidence.contains(&format!("src/{name}.rs - {name}::")),
            "missing doctest for {name}"
        );
        assert!(evidence.contains(&format!("Passed backend.{name}@0.1.0.contract")));
    }
}

#[test]
fn module_search_filters_before_paging_and_exposes_the_contract() {
    let browse = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&success(&flatcode(args))).expect("report")
    };
    let all = browse(&["catalog", "--modules", "--json"]);
    let modules = all["results"].as_array().expect("modules");
    assert_eq!(
        modules.len(),
        catalog_sources(Path::new("catalog/rust")).len()
    );
    assert!(modules.iter().all(|entry| entry["use"] == "module"));
    let page = browse(&[
        "catalog",
        "--modules",
        "--json",
        "--offset",
        "20",
        "--limit",
        "5",
    ]);
    assert_eq!(page["results"], serde_json::json!(&modules[20..25]));
    assert_eq!(page["total"], all["total"]);
    assert_eq!(
        browse(&["search", "--modules", "--json", "job.runner"])["total"],
        0
    );
    let combined = success(&flatcode(&[
        "search",
        "--modules",
        "--limit",
        "4",
        "scheduler reservation interval range device registry revision active",
    ]));
    assert!(combined.contains("data.merge_ranges@"));
    assert!(combined.contains("data.latest_by_key@"));
    for (query, pin) in [
        ("merge overlapping intervals", "data.merge_ranges"),
        ("busy calendars free gaps", "data.common_availability"),
        ("paginate latest records score", "data.current_ranked_page"),
        ("searchable list pagination", "ui.egui.results_view"),
        ("latest record per key", "data.latest_by_key"),
        ("top k per group", "data.top_k_by_group"),
        ("most frequent values", "data.frequency_rank"),
        ("maximum rolling sum", "data.peak_window"),
        ("retry schedule", "backend.retry_plan"),
        ("ttl cache", "backend.expiring_cache"),
        ("batch events", "backend.batch_buffer"),
        ("per user rate limit", "backend.keyed_throttle"),
    ] {
        let result = browse(&["search", "--modules", "--json", "--limit", "1", query]);
        let best = &result["results"][0];
        assert_eq!(best["pin"], format!("{pin}@0.1.0"), "{query}");
        let compact = success(&flatcode(&["search", "--modules", "--limit", "1", query]));
        assert!(compact.contains(best["purpose"].as_str().expect("description")));
    }
}

#[test]
fn fix_proposes_only_checked_insertions_and_leaves_the_original_untouched() {
    let parent = tempfile::tempdir().expect("scratch");
    let path = parent.path().join("billing.rs");
    let file = path.to_str().expect("UTF-8");
    let source = "// Café\nuse app_components::page_range::page_range;\n\npub fn invoices(n: usize, width: std::num::NonZeroUsize) -> std::ops::Range<usize> {\n    page_range(n, 0, width)\n}\n\npub fn count() -> usize {\n    2\n}\n";
    fs::write(&path, source).expect("write source");
    let propose = || flatcode(&["fix", file, "--with", "data.page_range"]);
    let suggestion = success(&propose());
    assert_eq!(suggestion, source.replace("pub fn", "#[must_use]\npub fn"));
    assert_eq!(fs::read_to_string(&path).expect("original"), source);
    fs::write(&path, &suggestion).expect("accept copy");
    assert_eq!(success(&propose()), suggestion);
    for broken in ["pub fn broken(", "pub fn broken() -> usize { unknown() }"] {
        fs::write(&path, broken).expect("write invalid input");
        let failure = propose();
        assert!(!failure.status.success());
        assert_eq!(failure.stdout, b"");
        assert_eq!(fs::read_to_string(&path).expect("untouched"), broken);
    }
    assert!(
        !flatcode(&["fix", file, "--with", "job.egui"])
            .status
            .success()
    );
}

#[test]
fn folder_search_filters_subtrees_before_paging_and_reports_inherited_checks() {
    let browse = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&success(&flatcode(args))).expect("catalog JSON")
    };
    let ui = browse(&["catalog", "--folder", "ui/egui", "--limit", "1", "--json"]);
    assert_eq!(
        ui["total"],
        catalog_sources(Path::new("catalog/rust/ui/egui")).len()
    );
    assert_eq!(ui["results"].as_array().expect("page").len(), 1);
    assert_eq!(
        browse(&["catalog", "--folder", "ui/eg", "--json"])["total"],
        0
    );
    assert!(!flatcode(&["catalog", "--folder", "../ui"]).status.success());
    let results = browse(&["search", "--folder", "ui", "--json", "searchable list"]);
    let view = &results["results"][0];
    assert_eq!(view["folder"], "ui/egui/results");
    assert_eq!(view["pin"], "ui.egui.results_view@0.1.0");
    assert_eq!(view["requires"].as_array().expect("dependencies").len(), 6);
    let checks = view["required_checks"].as_array().expect("obligations");
    assert_eq!(checks.len(), 7);
    assert!(checks.contains(&serde_json::json!("data.page_range@0.1.0.contract")));
    let excluded = browse(&["search", "--folder", "ui", "--json", "data.page_range"]);
    assert_eq!(excluded["total"], 0);
}

#[test]
fn shared_dependencies_run_once_and_replay_checks_their_source() {
    let parent = tempfile::tempdir().expect("scratch");
    let path = parent.path().join("calendar");
    let out = path.to_str().expect("UTF-8");
    let primary = "data.common_availability";
    let brief = success(&flatcode(&["brief", primary]));
    assert!(brief.contains("data.coverage@0.1.0"));
    let assembled = success(&flatcode(&[
        "assemble",
        primary,
        out,
        "--with",
        "data.available_slots",
        "--with",
        "data.merge_ranges",
    ]));
    let imports = assembled.lines().skip(1).collect::<Vec<_>>();
    assert_eq!(
        imports,
        [
            "use app_components::common_availability::common_availability;",
            "use app_components::available_slots::available_slots;",
            "use app_components::merge_ranges::merge_ranges;",
        ]
    );
    let lock: serde_json::Value =
        serde_json::from_slice(&fs::read(path.join(".flatcode/snippets.lock")).expect("snapshot"))
            .expect("lock JSON");
    assert_eq!(
        lock["parameters"],
        serde_json::json!([
            "--with",
            "data.available_slots@0.1.0",
            "--with",
            "data.merge_ranges@0.1.0"
        ])
    );
    assert_eq!(lock["composition"].as_array().expect("selection").len(), 5);
    assert_eq!(lock["checks"].as_array().expect("checks").len(), 5);
    let evidence = fs::read_to_string(path.join(".flatcode/evidence/local.txt")).expect("report");
    for name in [
        "common_availability",
        "available_slots",
        "availability",
        "coverage",
        "merge_ranges",
    ] {
        let source = fs::read_to_string(path.join(format!("src/{name}.rs"))).unwrap();
        check_module_report(&evidence, &format!("data.{name}"), &source);
    }
    success(&flatcode(&["replay", out]));
    let lock_path = path.join(".flatcode/snippets.lock");
    let original = fs::read(&lock_path).unwrap();
    let mut stale = lock;
    assert_eq!(stale["modules"].as_object().unwrap().len(), 5);
    stale["modules"]["data.coverage@0.1.0"] = "old digest".into();
    fs::write(&lock_path, stale.to_string()).unwrap();
    assert!(!flatcode(&["replay", out]).status.success());
    stale.as_object_mut().unwrap().remove("modules");
    fs::write(&lock_path, stale.to_string()).unwrap();
    assert!(!flatcode(&["replay", out]).status.success());
    fs::write(&lock_path, original).unwrap();
    fs::write(path.join("src/coverage.rs"), "stale").expect("simulate changed dependency");
    assert!(!flatcode(&["replay", out]).status.success());
}

#[test]
fn agent_guide_gives_one_path_for_simple_and_recursive_requests() {
    let guide = success(&flatcode(&["guide"]));
    assert!(guide.starts_with("flatcode get "));
    assert_eq!(guide.matches("flatcode ").count(), 1);
    assert!(guide.contains("helpers and tests"));
    assert!(guide.contains("Search silently"));
    assert!(guide.contains("cargo test and cargo clippy"));
    assert!(!guide.contains("app_components"));
}

#[test]
fn extended_help_retains_the_catalog_and_shared_library_workflow() {
    let guide = success(&flatcode(&["--help", "all"]));
    for step in [
        "Search and filter silently. Summarize once when the task is complete.",
        "Search by programming concept",
        "flatcode-dev search --uses",
        "Test decisions, boundaries and integration",
        "Reuse the module checks",
        "flatcode-dev find 'merge overlapping intervals'",
        "flatcode-dev search --modules",
        "flatcode-dev brief data.merge_ranges@0.1.0",
        "flatcode-dev assemble data.merge_ranges@0.1.0 ../components --with data.page_range@0.1.0",
        "merge_ranges as merge_shifts",
        "Edited copies need fresh checks",
        "cargo test",
        "cargo clippy",
    ] {
        assert!(guide.contains(step), "{step}");
    }
    assert!(!flatcode(&["guide", "unknown"]).status.success());
    let brief = success(&flatcode(&["brief", "data.top_k_by_group"]));
    assert!(brief.contains("use app_components::top_k_by_group::top_k_by_group;"));
    assert!(brief.contains("only the score"));
    let brief = success(&flatcode(&["brief", "backend.retry_plan"]));
    assert!(brief.contains("use app_components::retry_plan::retry_plan;"));
    assert!(brief.contains("checked_add"));
}

#[test]
fn find_returns_the_first_module_brief_and_preserves_exact_identities() {
    for (query, pin) in [
        ("merge overlapping intervals", "data.merge_ranges@0.1.0"),
        ("searchable list pagination", "ui.egui.results_view@0.1.0"),
        (
            "latest revision top scores per group",
            "data.current_top_by_group@0.1.0",
        ),
        (
            "retry schedule excluding blackout intervals",
            "backend.unblocked_retries@0.1.0",
        ),
    ] {
        let answer = success(&flatcode(&["find", query]));
        let brief = success(&flatcode(&["brief", pin]));
        assert!(answer.starts_with(&brief), "{query}: {answer}");
        assert_eq!(success(&flatcode(&["find", pin])), brief);
        assert_eq!(
            answer
                .lines()
                .filter(|line| line.starts_with("use "))
                .count(),
            1
        );
    }
    let matches = success(&flatcode(&["find", "merge", "overlapping", "intervals"]));
    assert!(matches.contains("Other matches"));
    for query in ["backend.retry_plan@9", "job.runner", "xxnomatchxx"] {
        assert!(success(&flatcode(&["find", query])).starts_with("No matching module"));
    }
    for args in [&["find"][..], &["find", " "], &["find", "--json"]] {
        assert!(!flatcode(args).status.success());
    }
}

#[test]
fn discover_architectures_by_folder_and_completion_before_paging() {
    let response = success(&flatcode(&[
        "catalog",
        "--modules",
        "--architectures",
        "--completion",
        "async",
        "--folder",
        "runtime",
        "--limit",
        "1",
        "--json",
    ]));
    let report: serde_json::Value = serde_json::from_str(&response).expect("architecture report");
    assert!(report["total"].as_u64().expect("count") >= 2);
    let results = report["results"].as_array().expect("page");
    assert_eq!(results.len(), 1);
    let item = &results[0];
    assert_eq!(item["kind"], "Shape");
    assert_eq!(item["completion"], "async");
    assert_eq!(item["executors"], serde_json::json!(["tokio"]));
    assert!(item["requires"].as_array().expect("pinned children").len() >= 2);

    for (mode, query, pin) in [
        (
            "async",
            "bounded supervised request worker",
            "runtime.worker_service",
        ),
        ("sync", "local record store", "storage.local_store"),
        ("sync", "desktop shell", "ui.egui.workbench"),
    ] {
        let found = success(&flatcode(&[
            "find",
            "--architectures",
            "--completion",
            mode,
            query,
        ]));
        assert!(found.starts_with(pin), "{found}");
    }
    let excluded = success(&flatcode(&[
        "find",
        "--completion",
        "sync",
        "runtime.worker_service",
    ]));
    assert!(excluded.starts_with("No matching module"));
    for args in [
        &["search", "--completion", "unknown", "worker"][..],
        &["catalog", "--completion", "async", "--completion", "sync"],
        &["find", "--folder", "../data", "ranking"],
        &["find", "--completion", "async"],
    ] {
        assert!(!flatcode(args).status.success(), "{args:?}");
    }
}

#[test]
fn mixed_service_and_store_install_only_the_selected_runtime_and_verified_children() {
    let directory = tempfile::tempdir().expect("temporary worktree");
    let library = directory.path().join("library");
    let out = library.to_str().expect("UTF-8");
    success(&flatcode(&[
        "assemble",
        "runtime.worker_service",
        out,
        "--with",
        "storage.local_store",
    ]));
    let manifest = fs::read_to_string(library.join("Cargo.toml")).expect("manifest");
    assert_eq!(manifest.matches("tokio = ").count(), 1);
    assert!(!manifest.contains("eframe"));
    assert!(!library.join("src/latest_pipeline.rs").exists());
    let report = fs::read_to_string(library.join(".flatcode/evidence/local.txt")).expect("report");
    for module in [
        "worker_service",
        "request_client",
        "mailbox_capacity",
        "local_store",
        "journal_file",
        "mutation",
    ] {
        assert!(library.join(format!("src/{module}.rs")).is_file());
        let source = fs::read_to_string(library.join(format!("src/{module}.rs"))).unwrap();
        for name in required_tests(&source) {
            assert!(
                report
                    .lines()
                    .any(|line| line == format!("{module}::tests::{name}")),
                "{module} {name}"
            );
        }
    }
    success(&flatcode(&["replay", out]));
}

#[test]
fn optional_proof_requires_the_pinned_implementation_and_specification() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("parts");
    let root = path.to_str().unwrap();
    let pin = "data.page_range@0.1.0";
    success(&flatcode(&["assemble", pin, root]));
    let proof = path.join(".flatcode/proofs/page_range.verus");
    let production = fs::read_to_string(path.join("src/page_range.rs")).unwrap();
    let unit = fs::read_to_string(&proof).unwrap();
    assert!(unit.contains("#[verus_spec(result => ensures"));
    assert!(
        unit.ends_with(
            production
                .split_once("#[must_use]")
                .unwrap()
                .1
                .split_once("\n#[cfg(test)]")
                .unwrap()
                .0
        )
    );
    assert!(!unit.contains("mod tests"));
    let brief = success(&flatcode(&["brief", pin]));
    assert!(brief.contains("flatcode-dev prove data.page_range@0.1.0"));
    for (args, message) in [
        (vec!["prove", "backend.time_window", root], "absent"),
        (
            vec!["prove", "data.top_k_by_group"],
            "no formal specification",
        ),
    ] {
        let output = flatcode(&args);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(message));
    }
    fs::write(&proof, unit.replace("result.start <= result.end", "true")).unwrap();
    for args in [vec!["prove", pin, root], vec!["replay", root]] {
        let output = flatcode(&args);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("stale"));
    }
}

#[test]
fn catalog_evidence_is_scoped_to_the_selected_module() {
    let evidence = |pin: &str| {
        let selection: serde_json::Value =
            serde_json::from_str(&success(&flatcode(&["select", "--json", pin]))).unwrap();
        selection["selected"]["evidence"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let deadline = evidence("backend.job_slack");
    assert!(deadline.contains("bounded Kani scenario"));
    assert!(deadline.contains("formal specification"));
    assert!(!deadline.contains("headless"));
    let editor = evidence("ui.egui.collection_editor");
    assert!(editor.contains("headless interaction"));
    assert!(!editor.contains("formal specification"));
}

#[test]
fn discovery_map_tracks_folders_and_offers_pinned_choices() {
    let read = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&success(&flatcode(args))).unwrap()
    };
    let map = read(&["explore", "--json"]);
    let guide = success(&flatcode(&["--help", "all"]));
    let catalog = read(&["catalog", "--modules", "--json"]);
    for item in catalog["results"].as_array().unwrap() {
        let path = item["folder"].as_str().unwrap();
        let (area, tail) = path.split_once('/').unwrap();
        let group = tail.split('/').next().unwrap();
        assert!(
            map["children"][area]
                .as_array()
                .unwrap()
                .contains(&serde_json::json!(group)),
            "{path}"
        );
        assert!(
            guide
                .lines()
                .any(|line| line.starts_with(&format!("{area} / "))
                    && line.split_whitespace().any(|word| word == group)),
            "{path}"
        );
    }
    let branch = read(&["explore", "--limit", "1", "--json", "backend/scheduling"]);
    assert_eq!(branch["results"].as_array().unwrap().len(), 1);
    assert!(
        branch["folders"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("backend/scheduling/policy"))
    );
    let available = read(&["explore", "--proof", "--json", "backend/scheduling"]);
    let targets: BTreeSet<_> = available["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["pin"].as_str().unwrap())
        .collect();
    assert_eq!(available["total"], targets.len());
    assert_eq!(
        targets,
        BTreeSet::from([
            "backend.jittered_delay@0.1.0",
            "backend.job_slack@0.1.0",
            "backend.next_periodic_tick@0.1.0",
        ])
    );
    let selected = read(&[
        "select",
        "--json",
        "--overflow",
        "return_none",
        "--boundary",
        "exclusive",
        "periodic_deadline",
    ]);
    assert_eq!(
        selected["selected"]["pin"],
        "backend.next_periodic_tick@0.1.0"
    );
    assert_eq!(selected["selected"]["boundary"], "exclusive");
    assert_eq!(selected["selected"]["overflow"], "return_none");
    assert!(selected["selected"]["proof_available"].is_string());
    let expiry = read(&["select", "--json", "--overflow", "reject", "backend.expiry"]);
    assert_eq!(expiry["selected"]["boundary"], "inclusive");
    for args in [
        &["select", "--overflow", "reject", "periodic_deadline"][..],
        &["select", "--boundary", "inclusive", "data.page_range"],
        &["select", "--proof", "data.current_ranked_page"],
        &["select", "--completion", "async", "periodic_deadline"],
        &["select", "backend.next_periodic_tick@0.0.0"],
        &["select", "leaderboard"],
        &["select", "data.page_range", "--overflow", "reject"],
        &["explore", "../backend"],
        &["catalog", "--boundary", "open"],
        &["catalog", "--overflow", "wrap"],
        &[
            "find",
            "--boundary",
            "exclusive",
            "--boundary",
            "inclusive",
            "time",
        ],
    ] {
        assert!(!flatcode(args).status.success(), "{args:?}");
    }
}

#[test]
fn version_numbers_do_not_suggest_unrelated_algorithms() {
    let pinned = success(&flatcode(&["brief", "data.merge_ranges@0.1.0"]));
    assert_eq!(pinned, success(&flatcode(&["brief", "data.merge_ranges"])));
    assert!(!pinned.contains("Related (optional)"));
    assert!(
        success(&flatcode(&["--find", "0/1 knapsack"]))
            .contains("flatcode get data.knapsack_selection@0.1.0")
    );
}

#[test]
fn recommendations_are_not_inherited_checks_or_assembly_inputs() {
    let task = "paginate latest records by score and calculate recurring deadlines using an inclusive time window";
    let pin = "data.current_ranked_page";
    let answer = success(&flatcode(&["find", task]));
    assert!(answer.contains("Related (optional) backend.next_periodic_tick@"));
    assert!(answer.contains("same clock and unit for all inputs"));
    let selected: serde_json::Value =
        serde_json::from_str(&success(&flatcode(&["select", "--json", pin, task]))).unwrap();
    assert_eq!(
        selected["included_proof_targets"],
        serde_json::json!(["data.page_range@0.1.0"])
    );
    assert_eq!(selected["related"].as_array().unwrap().len(), 2);
    let temp = tempfile::tempdir().unwrap();
    let out = temp.path().join("parts");
    success(&flatcode(&["assemble", pin, out.to_str().unwrap()]));
    let lock = fs::read_to_string(out.join(".flatcode/snippets.lock")).unwrap();
    assert!(lock.contains("data.page_range@0.1.0.contract"));
    for suggestion in selected["related"].as_array().unwrap() {
        let optional = suggestion["pin"].as_str().unwrap();
        assert!(suggestion["assumption"].is_string());
        assert!(!lock.contains(optional));
        assert!(
            !selected["selected"]["requires"]
                .to_string()
                .contains(optional)
        );
        assert!(
            !selected["selected"]["required_checks"]
                .to_string()
                .contains(optional)
        );
    }
}

#[test]
fn search_narrows_a_concept_to_interfaces_and_callable_names() {
    let read = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&success(&flatcode(args))).unwrap()
    };
    let graphs = read(&["search", "--json", "graphs"]);
    assert_eq!(graphs, read(&["search", "--json", "data/graphs"]));
    assert_eq!(graphs["results"][0]["pin"], "data.change_schedule@0.1.0");
    assert_eq!(graphs["results"][1]["pin"], "data.rebuild_plan@0.1.0");
    assert!(
        graphs["results"]
            .as_array()
            .unwrap()
            .iter()
            .all(|hit| hit["folder"].as_str().unwrap().starts_with("data/graphs/"))
    );
    assert!(
        success(&flatcode(&["search", "graphs"]))
            .contains("uses data.affected_consumers, data.dependency_layers")
    );
    assert_eq!(read(&["search", "--json", "data/unknown"])["total"], 0);
    for (query, id) in [
        ("topological_sort", "data.dependency_layers"),
        ("merge_ranges", "data.merge_ranges"),
        ("merge_ranges()", "data.merge_ranges"),
        ("within_window", "backend.time_window"),
        ("encode_snapshot", "storage.snapshot_codec"),
    ] {
        let result = read(&["search", "--json", query]);
        assert_eq!(result["total"], 1, "{query}");
        assert_eq!(result["results"][0]["pin"], format!("{id}@0.1.0"));
        let details = success(&flatcode(&["inspect", query]));
        assert!(details.contains(id) && details.contains("Interface="));
        assert_eq!(details, success(&flatcode(&["inspect", id])));
    }
    for name in ["Range", "BTreeMap", "Future"] {
        let exact = read(&["search", "--json", "--type", name]);
        assert!(exact["total"].as_u64().unwrap() > 0);
        assert_eq!(exact, read(&["search", "--json", name]));
    }
    let proven = read(&["search", "--json", "--proof", "--type", "Range"]);
    assert!(
        proven["results"]
            .as_array()
            .unwrap()
            .iter()
            .any(|hit| hit["pin"] == "data.page_range@0.1.0")
    );
    let page = read(&[
        "search",
        "--json",
        "--type",
        "Range",
        "--proof",
        "intervals",
    ]);
    assert_eq!(page["total"], 0);
    let async_only = read(&[
        "search",
        "--json",
        "--type",
        "Future",
        "--completion",
        "sync",
    ]);
    assert_eq!(async_only["total"], 0);
    let restricted = read(&[
        "search",
        "--json",
        "--type",
        "Range",
        "--folder",
        "data/intervals",
        "--limit",
        "1",
        "--offset",
        "1",
    ]);
    assert_eq!(restricted["results"].as_array().unwrap().len(), 1);
    assert!(restricted["total"].as_u64().unwrap() > 1);
    assert_eq!(read(&["search", "--json", "--type", "BTreeMa"])["total"], 0);
}

#[test]
fn graph_diagnostics_and_rebuild_plans_share_the_missing_input_and_impact_checks() {
    let read = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&success(&flatcode(args))).unwrap()
    };
    let indirect = read(&[
        "search",
        "--json",
        "--uses",
        "missing_dependencies",
        "affected_consumers",
    ]);
    assert_eq!(
        indirect["results"][0]["pin"],
        "data.dependency_issues@0.1.0"
    );
    assert_eq!(indirect["results"][1]["pin"], "data.rebuild_plan@0.1.0");
}

#[test]
fn partial_plans_share_one_reverse_graph_across_blockers() {
    let output = success(&flatcode(&[
        "search",
        "--json",
        "--uses",
        "dependency_layers",
        "root_blockers",
        "reverse_dependencies",
        "reachable_nodes",
    ]));
    let partial: serde_json::Value = serde_json::from_str(&output).unwrap();
    assert_eq!(partial["total"], 1);
    assert_eq!(partial["results"][0]["pin"], "data.partial_plan@0.1.0");
}

#[test]
fn optional_compositions_cover_every_requested_part_before_paging() {
    let read = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&success(&flatcode(args))).unwrap()
    };
    let parent = "data.rebuild_plan@0.1.0";
    let pair = read(&[
        "search",
        "--json",
        "--uses",
        "dependency_layers",
        "data.affected_consumers@0.1.0",
    ]);
    assert_eq!(pair["total"], 2);
    assert_eq!(pair["results"][0]["pin"], parent);
    assert_eq!(pair["results"][1]["pin"], "data.change_schedule@0.1.0");
    let timed = read(&[
        "search",
        "--json",
        "--uses",
        "dependency_layers",
        "affected_consumers",
        "task_schedule",
    ]);
    assert_eq!(timed["total"], 1);
    assert_eq!(timed["results"][0], pair["results"][1]);
    assert_eq!(
        pair,
        read(&[
            "search",
            "--uses",
            "--json",
            "affected_consumers",
            "topological_sort"
        ])
    );
    let selected = read(&["select", "--json", "dependency_layers"]);
    assert!(
        selected["compositions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|hit| hit["pin"] == parent)
    );
    assert!(
        !selected["selected"]["requires"]
            .to_string()
            .contains(parent)
    );
    assert!(
        !selected["selected"]["required_checks"]
            .to_string()
            .contains(parent)
    );
    assert!(success(&flatcode(&["brief", "dependency_layers"])).contains(parent));
    let filtered = read(&["select", "--json", "--proof", "data.page_range"]);
    assert_eq!(filtered["compositions"], serde_json::json!([]));
    for args in [
        &[
            "search",
            "--json",
            "--uses",
            "dependency_layers",
            "data.page_range",
        ][..],
        &["search", "--json", "--proof", "--uses", "dependency_layers"],
        &[
            "search",
            "--json",
            "--folder",
            "runtime",
            "--uses",
            "affected_consumers",
        ],
    ] {
        assert_eq!(read(args)["total"], 0);
    }
    for args in [
        &["search", "--uses"][..],
        &["search", "--uses", "leaderboard"],
        &[
            "search",
            "--uses",
            "dependency_layers",
            "data.affected_consumers@9",
        ],
        &["search", "--type", ""],
        &["search", "--type", "Range<T>"],
        &["search", "--type", "9"],
        &["search", "--type", "Range", "--type", "Vec"],
    ] {
        assert!(!flatcode(args).status.success(), "{args:?}");
    }
}

#[test]
fn direct_discovery_uses_the_same_filters_and_fails_atomically() {
    let queries = ["--find", "--proof", "page_range", "--find", "time buckets"];
    let direct = success(&flatcode(&queries));
    assert_eq!(
        direct,
        success(&flatcode(&[&["guide"][..], &queries].concat()))
    );
    let invalid = flatcode(&[
        "--find",
        "time buckets",
        "--find",
        "--completion",
        "unknown",
        "jobs",
    ]);
    assert!(!invalid.status.success());
    assert_eq!(invalid.stdout, b"");
}

fn run_in_caller(caller: &Path, args: &[&str], brief: &[u8]) -> Output {
    let input = caller.join("brief.md");
    fs::write(&input, brief).unwrap();
    Command::new(env!("CARGO_BIN_EXE_flatcode-dev"))
        .current_dir(caller)
        .args(args)
        .stdin(fs::File::open(input).unwrap())
        .output()
        .expect("execute CLI in the caller")
}

#[test]
fn a_piped_brief_is_one_query_and_never_supplies_cli_options() {
    let caller = tempfile::tempdir().unwrap();
    let query = "merge overlapping intervals\n--find --completion async --with";
    let piped = run_in_caller(caller.path(), &["--find", "-"], query.as_bytes());
    assert_eq!(success(&piped), success(&flatcode(&["--find", query])));
    assert!(!caller.path().join("parts").exists());

    let batch = run_in_caller(
        caller.path(),
        &[
            "guide",
            "--find",
            "--completion",
            "async",
            "-",
            "--find",
            "data.page_range",
        ],
        b"data.page_range@0.1.0\n",
    );
    let report = success(&batch);
    assert!(report.contains("1. No matching module"));
    assert!(report.contains("2. data.page_range@0.1.0"));
    let miss = run_in_caller(caller.path(), &["--find", "-"], b"data.page_range@9\n");
    let message = success(&miss);
    assert!(!message.contains("assemble"));
    assert!(!message.contains("app_components"));
}

#[test]
fn invalid_or_reused_stdin_produces_no_partial_suggestions() {
    let caller = tempfile::tempdir().unwrap();
    for brief in [b"".as_slice(), b" \n", b"\xff"] {
        let result = run_in_caller(
            caller.path(),
            &["--find", "page_range", "--find", "-"],
            brief,
        );
        assert!(!result.status.success());
        assert_eq!(result.stdout, b"");
    }
    let reused = run_in_caller(
        caller.path(),
        &["--find", "-", "--find", "-"],
        b"page_range",
    );
    assert!(!reused.status.success());
    assert_eq!(reused.stdout, b"");
}

#[test]
fn preview_suggests_a_single_file_and_assembly_remains_explicit() {
    let temp = tempfile::tempdir().unwrap();
    let caller = temp.path();
    let manifest = caller.join("Cargo.toml");
    let original = "[workspace]\nexclude = [\"fixtures\"]\n";
    fs::write(&manifest, original).unwrap();
    let brief = b"data.page_range@0.1.0\n";
    let report = success(&run_in_caller(caller, &["--find", "--proof", "-"], brief));
    assert!(report.contains("proof available"));
    assert!(report.contains("Select one zero-based page"));
    assert!(report.contains("Positive page size"));
    assert!(!report.contains("Checked "));
    assert!(!caller.join("parts").exists());
    let command = report
        .lines()
        .find_map(|line| line.strip_prefix("flatcode "))
        .unwrap();
    assert_eq!(command, "get data.page_range@0.1.0 --out src/page_range.rs");
    assert!(report.contains("pub mod page_range;\nuse page_range::page_range;"));
    assert!(!report.contains("app_components"));
    let direct = command.split_whitespace().collect::<Vec<_>>();
    success(&run_in_caller(caller, &direct, brief));
    assert!(caller.join("src/page_range.rs").is_file());
    assert!(!caller.join("parts").exists());
    assert_eq!(fs::read_to_string(&manifest).unwrap(), original);
    let args = ["assemble", "data.page_range@0.1.0"];
    let instructions = success(&run_in_caller(caller, &args, brief));
    for line in [
        r#"app_components = { path = "parts" }"#,
        r#"exclude = ["parts"]"#,
        "use app_components::page_range::page_range;",
    ] {
        assert!(!report.lines().any(|entry| entry == line), "{line}");
        assert!(instructions.lines().any(|entry| entry == line), "{line}");
    }
    assert_eq!(fs::read_to_string(manifest).unwrap(), original);
    assert!(!run_in_caller(caller, &args, brief).status.success());
    success(&run_in_caller(caller, &["replay", "parts"], brief));
}

#[test]
fn only_modules_can_omit_the_destination_and_combine_with_other_modules() {
    let temp = tempfile::tempdir().unwrap();
    let caller = temp.path();
    for args in [
        &["assemble", "job.runner"][..],
        &["assemble", "numeric.floor_div"],
        &["assemble", "data.page_range", "--unknown"],
        &["assemble", "data.page_range", "-h"],
        &["assemble", "data.page_range", "--with"],
    ] {
        assert!(
            !run_in_caller(caller, args, b"").status.success(),
            "{args:?}"
        );
    }
    assert!(!caller.join("parts").exists());
    let installed = success(&run_in_caller(
        caller,
        &["assemble", "data.page_range", "--with", "data.merge_ranges"],
        b"",
    ));
    assert!(installed.contains("use app_components::page_range::page_range;"));
    assert!(installed.contains("use app_components::merge_ranges::merge_ranges;"));
}

#[test]
fn factory_search_distinguishes_registration_from_batch_preflight() {
    let registry = success(&flatcode(&["--find", "register typed plugin constructors"]));
    assert!(registry.contains("flatcode get backend.factory_registry@0.1.0"));
    assert!(registry.contains("DuplicateFactory"));
    let batch = success(&flatcode(&[
        "--find",
        "check all factory keys before running constructors",
    ]));
    assert!(batch.contains("flatcode get backend.factory_batch@0.1.0"));
    assert!(batch.contains("Earlier side effects can persist"));
}

#[test]
fn path_requests_distinguish_one_destination_one_source_and_every_pair() {
    for (query, name) in [
        ("weighted shortest path", "weighted_route"),
        ("minimum path from source to target", "weighted_route"),
        ("one source to all vertices", "weighted_distances"),
        (
            "shortest paths in a directed weighted graph",
            "weighted_distances",
        ),
        ("one source many destinations", "weighted_distances"),
        ("all pairs shortest paths", "all_pairs_costs"),
    ] {
        let answer = success(&flatcode(&["--find", query]));
        assert!(
            answer.contains(&format!("flatcode get data.{name}@")),
            "{query}: {answer}"
        );
    }
}

#[test]
fn weighted_capacity_and_grid_search_return_the_distinct_operations() {
    let answer = success(&flatcode(&[
        "--find",
        "weighted interval occupancy",
        "--find",
        "free gaps and grid slots",
    ]));
    assert!(answer.contains("1. data.weighted_occupancy@"));
    assert!(answer.contains("weighted_occupancy::CapacityError"));
    assert!(answer.contains("2. data.grid_availability@"));
    assert!(answer.contains("gaps, slots"));
}

#[test]
fn one_schedule_answers_a_request_for_both_layers_and_slack() {
    let answer = success(&flatcode(&["--find", "dependency layers and slack"]));
    assert!(answer.contains("flatcode get data.task_schedule@"));
    assert!(answer.contains("use task_schedule::task_schedule;"));
    assert!(answer.contains("task_schedule::ScheduleError"));
    assert!(answer.contains("TaskTime { start, finish, slack }"));
    assert!(answer.contains("Cycles(exact members as BTreeSet)"));
    assert!(answer.contains("Missing(id) or Overflow(id) in layer order"));
}

#[test]
fn timing_search_exposes_error_type_and_deterministic_failure_order() {
    for (module, expected) in [
        ("data.critical_path", "critical_path::TimingError"),
        (
            "data.task_windows",
            "task_windows::critical_path::TimingError",
        ),
        ("data.task_slack", "task_slack::critical_path::TimingError"),
    ] {
        let answer = success(&flatcode(&["--find", "--overflow", "reject", module]));
        assert!(answer.contains(&format!("flatcode get {module}@")));
        assert!(answer.contains(expected), "{answer}");
        assert!(!answer.contains("app_components"));
        assert!(answer.contains("first Missing(id) or Overflow(id)"));
        assert!(answer.contains("dependency layer and ascending ID within each layer"));
    }
}

#[test]
fn all_pairs_search_describes_the_signed_cost_matrix() {
    let answer = success(&flatcode(&["--find", "all pairs shortest paths"]));
    assert!(answer.contains("matrix of minimum signed costs for every ordered pair"));
    assert!(answer.contains("Result<Vec<Vec<Option<i128>>>, PairCostError>"));
    assert!(answer.contains("Matrix entries are None if unreachable"));
}

#[test]
fn a_combined_operation_names_only_the_requests_it_groups() {
    let answer = success(&flatcode(&[
        "--find",
        "data.counter_deltas",
        "--find",
        "data.threshold_runs",
        "--find",
        "data.time_buckets",
        "--find",
        "data.counter_deltas",
    ]));
    assert!(answer.contains("2. data.threshold_runs@"));
    assert!(answer.contains("4. same as #1"));
    assert!(
        answer.contains(
            "Optional composition for #1, #3, #4 only (check API): data.period_counter_totals@"
        ),
        "{answer}"
    );
    assert_eq!(answer.matches("data.period_counter_totals").count(), 1);
}

#[test]
fn a_group_cannot_override_a_filter_or_hide_an_unresolved_request() {
    let constrained = success(&flatcode(&[
        "--find",
        "--folder",
        "data/measurements/series",
        "data.counter_deltas",
        "--find",
        "data.time_buckets",
        "--find",
        "data.threshold_runs",
    ]));
    assert!(
        !constrained.contains("Optional composition"),
        "{constrained}"
    );
    let missing = success(&flatcode(&[
        "--find",
        "data.counter_deltas",
        "--find",
        "data.time_buckets",
        "--find",
        "data.threshold_runs",
        "--find",
        "data.page_range@9",
    ]));
    assert!(missing.contains("4. No matching module"));
    assert!(!missing.contains("Optional composition"), "{missing}");
}

#[test]
fn competing_groups_leave_the_choice_to_the_architect() {
    let answer = success(&flatcode(&[
        "--find",
        "data.counter_deltas",
        "--find",
        "data.time_buckets",
        "--find",
        "data.regular_ticks",
        "--find",
        "data.linear_samples",
    ]));
    assert!(!answer.contains("Optional composition"), "{answer}");
}

#[test]
fn task_guide_shows_one_combined_contract_for_related_operations() {
    let guide = success(&flatcode(&[
        "guide",
        "--find",
        "data.latest_by_key",
        "--find",
        "data.ranked_page",
    ]));
    assert!(guide.contains("1. data.latest_by_key@"));
    assert!(guide.contains("2. data.ranked_page@"));
    assert!(guide.contains("Optional composition (check API): data.current_ranked_page@0.1.0"));
    assert!(guide.contains("First wins highest revision ties"));
    assert!(guide.contains("Reuse caller types and signatures"));
}

#[test]
fn task_guide_references_existing_contracts_without_repeating_them() {
    let guide = success(&flatcode(&[
        "guide",
        "--find",
        "backend.tracked_worker",
        "--find",
        "ui.egui.job_monitor",
        "--find",
        "backend.tracked_worker@0.1.0",
    ]));
    assert_eq!(guide.matches("TrackedWorker<T").count(), 1);
    assert!(guide.contains("3. same as #1"));
    assert!(
        guide
            .trim_end()
            .ends_with("Optional composition (check API): #2")
    );
}

#[test]
fn equally_small_dependency_graphs_leave_the_choice_open() {
    let guide = success(&flatcode(&[
        "--find",
        "data.reachable_nodes",
        "--find",
        "data.reverse_dependencies",
    ]));
    assert!(guide.contains("1. data.reachable_nodes@"));
    assert!(guide.contains("2. data.reverse_dependencies@"));
    assert!(!guide.contains("Optional composition"), "{guide}");
}

#[test]
fn task_guide_never_combines_a_partial_or_incompatible_selection() {
    for args in [
        &[
            "--find",
            "data.current_records",
            "--find",
            "data.ranked_page",
            "--find",
            "data.page_range@9",
        ][..],
        &[
            "--find",
            "data.current_records",
            "--find",
            "--folder",
            "data/ranking",
            "data.ranked_page",
        ],
        &[
            "--find",
            "--proof",
            "data.page_range",
            "--find",
            "search.record_index",
        ],
        &["--find", "data.page_range", "--find", "data.merge_ranges"],
        &["--find", "data.page_range", "--find", "data.page_range"],
    ] {
        let guide = success(&flatcode(&[&["guide"][..], args].concat()));
        assert!(guide.contains("1. data."));
        assert!(!guide.contains("2. No matching module"));
        assert!(!guide.contains("Optional composition"), "{guide}");
    }
}

#[test]
fn task_guide_offers_a_retry_instead_of_assembly_when_nothing_matches() {
    let guide = success(&flatcode(&[
        "guide",
        "--find",
        "unknown.module",
        "--find",
        "data.page_range@9",
    ]));
    assert!(guide.contains("Retry --find"));
    assert!(guide.contains("1. No matching module"));
    assert!(guide.contains("2. No matching module"));
    assert!(!guide.contains("assemble"));
}

#[test]
fn task_guide_includes_interfaces_and_assumptions_in_query_order() {
    let guide = success(&flatcode(&[
        "guide",
        "--find",
        "merge",
        "overlapping",
        "intervals",
        "--find",
        "page boundaries",
    ]));
    let first = guide.find("1. data.merge_ranges@0.1.0").unwrap();
    let second = guide.find("2. data.page_range@0.1.0").unwrap();
    assert!(first < second);
    assert!(guide[..first].contains("Search and filter silently"));
    assert!(guide[..first].contains("cargo test and cargo clippy"));
    assert!(guide[..first].contains("flatcode get ID --out PATH.rs"));
    assert!(!guide.contains("assemble"));
    assert!(guide[..first].contains("unpublished"));
    assert!(guide[first..second].contains("merge_ranges(ranges: &[Range<u64>])"));
    assert!(guide[first..second].contains("reject reversed endpoints"));
    assert!(guide[second..].contains("Positive page size"));
    assert!(guide[second..].contains("proof available"));
    assert!(!guide.contains("proven"));
    let buckets = success(&flatcode(&["guide", "--find", "time buckets"]));
    assert!(buckets.contains("flatcode get data.time_buckets@"));
    assert!(!buckets.contains("data.latency_by_period"));
    let alternatives = success(&flatcode(&["search", "time buckets"]));
    assert_eq!(alternatives.matches("data.latency_by_period").count(), 1);
}

#[test]
fn task_guide_keeps_filters_and_misses_local_to_each_operation() {
    let guide = success(&flatcode(&[
        "guide",
        "--find",
        "--completion",
        "sync",
        "runtime.worker_service",
        "--find",
        "runtime.worker_service",
        "--find",
        "--type",
        "Range",
        "--proof",
        "page_range",
        "--find",
        "data.page_range@9",
        "--find",
        "--folder",
        "runtime",
        "data.merge_ranges",
    ]));
    assert!(guide.contains("1. No matching module"));
    assert!(guide.contains("2. runtime.worker_service@0.1.0 [async]"));
    assert!(guide.contains("3. data.page_range@0.1.0"));
    assert!(guide.contains("4. No matching module"));
    assert!(guide.contains("5. No matching module"));
    assert!(!guide.contains("data.merge_ranges"));
    for args in [
        &["guide", "--find"][..],
        &["guide", "--find", " ", "--find", "graphs"],
        &["guide", "--find", "graphs", "--find"],
        &["guide", "--find", "graphs", "--proof"],
        &["guide", "--find", "--completion", "invalid", "graphs"],
        &["guide", "--find", "--json", "graphs"],
        &["guide", "--find", "--slot", "job_desktop.chrome", "chrome"],
    ] {
        let result = flatcode(args);
        assert!(
            !result.status.success() && result.stdout.is_empty(),
            "{args:?}"
        );
    }
}

#[test]
fn plain_requests_shortlist_choices_before_showing_the_source() {
    let query = "I need a fast search";
    let choices = success(&flatcode(&["search", query]));
    assert_eq!(
        choices,
        success(&flatcode(&["search", "I", "need", "a", "fast", "search"]))
    );
    assert!(
        choices
            .lines()
            .nth(1)
            .unwrap()
            .starts_with("search.record_index@")
    );
    assert!(choices.contains("Index text once"));
    assert!(choices.contains("--offset 3"));
    assert_eq!(
        choices,
        success(&flatcode(&["search", "--limit", "3", query]))
    );
    assert!(choices.contains("ui.egui.record_browser@"));
    assert!(choices.contains("search.all_terms@"));
    assert_eq!(choices.matches("@0.1.0").count(), 3);
    assert!(choices.contains("flatcode-dev preview"));
    assert!(!choices.contains("term_postings"));
    assert!(!choices.contains("RecordIndex<T>"));
    assert_eq!(
        success(&flatcode(&["search", "--limit", "5", query]))
            .matches("@0.1.0")
            .count(),
        5
    );
    let brief = success(&flatcode(&["brief", "search.record_index"]));
    assert!(brief.contains("Use stable IDs"));
    let source = success(&flatcode(&["preview", "search.record_index"]));
    assert!(source.contains("pub struct RecordIndex<T>"));
    assert!(required_tests(&source).contains(&"replacement_updates_record_and_term_postings"));
}

#[test]
fn record_browser_includes_shared_pagination_and_its_check_once() {
    let results: serde_json::Value = serde_json::from_str(&success(&flatcode(&[
        "search",
        "--architectures",
        "--json",
        "--uses",
        "search.record_index",
    ])))
    .unwrap();
    let browser = &results["results"][0];
    assert_eq!(browser["pin"], "ui.egui.record_browser@0.1.0");
    let required = browser["requires"].as_array().unwrap();
    let checks = browser["required_checks"].as_array().unwrap();
    assert_eq!(checks.len(), required.len() + 1);
    assert_eq!(
        required
            .iter()
            .filter(|pin| **pin == "data.page_range@0.1.0#default")
            .count(),
        1
    );
    for pin in [
        "data.page_range",
        "ui.egui.record_browser",
        "search.record_index",
    ] {
        let contract = format!("{pin}@0.1.0.contract");
        assert_eq!(checks.iter().filter(|check| **check == contract).count(), 1);
    }
}

#[test]
fn close_matches_keep_alternatives_and_explicit_paging_is_stable() {
    let query = "merge intervals";
    let close = success(&flatcode(&["search", "--modules", "queue"]));
    assert_eq!(close.matches("@0.1.0").count(), 3);
    let explicit = success(&flatcode(&["search", "--modules", "--limit", "3", query]));
    let next = success(&flatcode(&[
        "search",
        "--modules",
        "--limit",
        "2",
        "--offset",
        "1",
        query,
    ]));
    assert!(
        explicit
            .lines()
            .skip(2)
            .take(2)
            .eq(next.lines().skip(1).take(2))
    );
}

#[test]
fn a_type_finds_its_definition_while_the_type_filter_finds_its_users() {
    let read = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&success(&flatcode(args))).unwrap()
    };
    let owner = read(&["search", "--json", "TermPostings"]);
    assert_eq!(owner["total"], 1);
    assert_eq!(owner["results"][0]["pin"], "search.term_postings@0.1.0");
    let references = read(&["search", "--json", "--type", "TermPostings"]);
    assert!(references["total"].as_u64().unwrap() > 1);
    assert_eq!(
        read(&["search", "--folder", "ui", "--json", "TermPostings"])["total"],
        0
    );
    let hidden = read(&["search", "--json", "ActionEmphasis"]);
    assert_eq!(hidden["results"][0]["pin"], "ui.egui.action_toolbar@0.1.0");
    assert_eq!(
        read(&["search", "--json", "--type", "ActionEmphasis"])["total"],
        0
    );
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn create_caller_workspace(root: &Path) {
    fs::create_dir(root.join("src")).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        r#"[package]
name = "proof_desk"
version = "0.1.0"
edition = "2024"

[workspace]
exclude = ["parts"]

[dependencies]
app_components = { path = "parts" }
"#,
    )
    .unwrap();
}

#[test]
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn nested_parts_compile_without_joining_the_callers_workspace() {
    let client = tempfile::tempdir().unwrap();
    let root = client.path();
    create_caller_workspace(root);
    fs::write(
        root.join("src/lib.rs"),
        "pub use app_components::serial_worker::SerialWorker as ProofPress;",
    )
    .unwrap();
    let parts = root.join("parts");
    let assembly = success(&flatcode(&[
        "assemble",
        "backend.serial_worker",
        parts.to_str().unwrap(),
    ]));
    assert!(assembly.contains("Cargo path dependency: app_components"));
    assert!(assembly.contains("[workspace]"));
    assert!(assembly.contains("exclude"));
    assert!(assembly.contains("use app_components::serial_worker::SerialWorker;"));
    let check = Command::new(env!("CARGO"))
        .current_dir(root)
        .env("CARGO_TARGET_DIR", root.join("target"))
        .args(["check", "--offline"])
        .output()
        .unwrap();
    success(&check);
    success(&flatcode(&["replay", parts.to_str().unwrap()]));
}

#[test]
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn caller_examples_in_search_and_handoffs_run_in_the_assembled_library() {
    let parent = tempfile::tempdir().unwrap();
    create_caller_workspace(parent.path());
    let callers = parent.path().join("src/bin");
    fs::create_dir(&callers).unwrap();
    let parts = parent.path().join("parts");
    let directory = parts.to_str().unwrap();
    let modules = [
        "data.latest_ranked_slice",
        "data.shared_slots",
        "data.weighted_distances",
        "data.knapsack_selection",
        "data.time_buckets",
        "data.period_counter_totals",
        "data.threshold_runs",
    ];
    let mut command = vec!["assemble", modules[0], directory];
    for pin in &modules[1..] {
        command.extend(["--with", *pin]);
    }
    success(&flatcode(&command));
    let report = fs::read_to_string(parts.join(".flatcode/evidence/local.txt")).unwrap();

    for pin in modules {
        let name = pin.strip_prefix("data.").unwrap();
        let source = fs::read_to_string(parts.join(format!("src/{name}.rs"))).unwrap();
        let example = source.split_once("//! ```rust\n").unwrap().1;
        let code = example.split_once("//! ```").unwrap().0;
        let rust = code.replace("//! ", "");
        // Clippy normally skips doctests. Compile each handoff as its own caller.
        fs::write(
            callers.join(format!("{name}.rs")),
            format!("fn main() -> impl std::process::Termination {{\n{rust}}}\n"),
        )
        .unwrap();
        let (binding, body) = rust.split_once('\n').unwrap();
        let preview = success(&flatcode(&["--find", pin]));
        let local = binding.replace("app_components::", "");
        assert!(preview.contains(&format!("pub mod {name};\n{local}")));
        let portable = body.trim_end().replace("app_components::", "");
        assert!(preview.contains(&portable), "{pin}");
        assert!(!preview.contains("app_components"));
        for output in [
            success(&flatcode(&["brief", pin])),
            success(&flatcode(&["handoff", directory, pin])),
        ] {
            assert_eq!(output.matches(binding).count(), 1, "{pin}");
            assert!(output.contains(body.trim_end()), "{pin}");
        }
        let case = format!("src/{name}.rs - {name} (line ");
        assert!(report.lines().any(|line| line.starts_with(&case)));
    }
    let lint = Command::new(env!("CARGO"))
        .current_dir(parent.path())
        .env("CARGO_TARGET_DIR", parent.path().join("target"))
        .args(["clippy", "--bins", "--offline", "--", "-D", "warnings"])
        .output()
        .unwrap();
    success(&lint);
    success(&flatcode(&["replay", directory]));
}

#[test]
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn feature_agents_receive_only_their_assigned_interfaces_from_one_library() {
    let parent = tempfile::tempdir().unwrap();
    let parts = parent.path().join("parts");
    let directory = parts.to_str().unwrap();
    let station = "backend.tracked_worker";
    let manifest = "data.page_range";
    success(&flatcode(&[
        "assemble", station, directory, "--with", manifest,
    ]));

    let station_brief = success(&flatcode(&["handoff", directory, station]));
    assert!(station_brief.contains("Skip listings and source reads unless a detail is missing"));
    assert!(station_brief.contains("backend.tracked_worker@0.1.0 [sync]"));
    assert!(station_brief.contains("Run one job at a time."));
    assert!(station_brief.contains("use app_components::tracked_worker::TrackedWorker;"));
    assert!(station_brief.contains("handle.status()"));
    assert!(station_brief.contains("error.into_item()"));
    assert!(station_brief.contains("Caller owns IDs"));
    assert!(station_brief.contains("checks not rerun"));
    assert!(!station_brief.contains("page_range"));
    assert!(!station_brief.contains("serial_worker"));

    let manifest_brief = success(&flatcode(&["handoff", directory, "data.page_range@0.1.0"]));
    assert!(manifest_brief.contains("page_range(item_count: usize"));
    assert!(manifest_brief.contains("Positive page size"));
    assert!(!manifest_brief.contains("tracked_worker"));

    for request in [
        vec!["handoff", directory],
        vec!["handoff", directory, station, "backend.serial_worker"],
        vec!["handoff", directory, manifest, "data.page_range@0.1.0"],
        vec!["handoff", directory, "data.page_range@9"],
        vec!["handoff", directory, "storage.publish_bytes"],
    ] {
        let rejected = flatcode(&request);
        assert!(!rejected.status.success(), "{request:?}");
        assert_eq!(rejected.stdout, b"", "{request:?}");
    }
    fs::write(parts.join("src/serial_worker.rs"), "changed child").unwrap();
    let stale = flatcode(&["handoff", directory, station]);
    assert!(!stale.status.success());
    assert_eq!(stale.stdout, b"");
    assert!(String::from_utf8_lossy(&stale.stderr).contains("stale project"));
}

#[test]
fn search_keeps_execution_mode_with_each_pin_and_defers_source_details() {
    for (query, pin, mode) in [
        ("egui export queue", "ui.egui.job_monitor@0.1.0", "sync"),
        (
            "runtime.latest_pipeline",
            "runtime.latest_pipeline@0.1.0",
            "async",
        ),
    ] {
        let answer = success(&flatcode(&["search", query]));
        let mut lines = answer.lines();
        let header = lines.next().unwrap();
        assert!(header.contains("unpublished"));
        let mut fields = lines.next().unwrap().split('\t');
        assert_eq!(fields.next(), Some(pin));
        assert_eq!(fields.next(), Some(mode));
        assert!(
            fields
                .next()
                .is_some_and(|description| !description.is_empty())
        );
        assert!(!answer.contains("use app_components"));
        assert!(!answer.contains("required_checks"));
        assert!(!answer.contains("uses "));
    }
}
