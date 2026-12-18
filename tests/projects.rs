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
    assert_eq!(modules.len(), 44);
    for module in modules {
        assert!(module["interfaces"][0].is_string());
        assert!(module["assumptions"][0].is_string());
        let pin = module["pin"].as_str().expect("pin");
        let preview = success(&flatcode(&["preview", pin]));
        assert!(preview.contains("fn contract()"), "{pin}");
        let brief = success(&flatcode(&["brief", pin]));
        assert!(brief.contains(pin));
        assert!(brief.contains("unpublished"));
    }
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
        "data.page_count@0.1.0",
        "backend.backoff@9",
        "job.runner",
        "../untrusted",
    ] {
        assert!(
            !flatcode(&["assemble", "data.page_count", out, "--with", other])
                .status
                .success()
        );
        assert!(!path.exists());
    }
    success(&flatcode(&[
        "assemble",
        "data.page_count",
        out,
        "--with",
        "backend.backoff",
        "--with",
        "data.page_range",
    ]));
    let evidence =
        fs::read_to_string(path.join(".flatcode/evidence/local.txt")).expect("read report");
    for (pin, module) in [
        ("data.page_count", "page_count"),
        ("backend.backoff", "backoff"),
        ("data.page_range", "page_range"),
    ] {
        let source =
            fs::read_to_string(path.join(format!("src/{module}.rs"))).expect("read component");
        assert_eq!(source, success(&flatcode(&["preview", pin])));
        assert!(evidence.contains(&format!(
            "Passed {pin}@0.1.0.contract via {module}::tests::contract"
        )));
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
        (
            "all pages including the last partial page",
            "data.page_count",
        ),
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
    assert_eq!(modules.len(), 44);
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
    let source = "// Café\nuse app_components::page_count::page_count;\n\npub fn invoices(n: u64, width: std::num::NonZeroU64) -> u64 {\n    page_count(n, width)\n}\n\npub fn count() -> usize {\n    2\n}\n";
    fs::write(&path, source).expect("write source");
    let propose = || flatcode(&["fix", file, "--with", "data.page_count"]);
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
