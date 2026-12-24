//! Working-tree source, assignment and evidence inspection without executing project code.

use std::{fs, path::Path, process::Command};

fn project() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    fs::create_dir(root.path().join("tests")).unwrap();
    fs::write(
        root.path().join(".flatcode.json"),
        r#"{"version":2,"managed":{},"seeds":[],"outline":{"project":"checkout","files":{}}}"#,
    )
    .unwrap();
    root
}

fn query(root: &Path, action: &str, name: &str) -> Result<String, String> {
    let output = Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .args([action, name])
        .current_dir(root)
        .output()
        .unwrap();
    if output.status.success() {
        Ok(String::from_utf8(output.stdout).unwrap())
    } else {
        Err(String::from_utf8(output.stderr).unwrap())
    }
}

#[test]
fn reads_exact_symbol_and_file_source_with_unicode_and_whitespace() {
    let project = project();
    let root = project.path();
    let declaration = "/// Compute the café price.\n#[must_use]\npub fn price(count: u32) -> u32 {\n    count *  3\n}";
    let file = format!("// α\n{declaration}\n\nfn other() {{}}\n\n");
    fs::write(root.join("src/pricing.rs"), &file).unwrap();
    assert_eq!(query(root, "read", "pricing::price").unwrap(), declaration);
    assert_eq!(
        query(root, "read", "src/pricing.rs:4").unwrap(),
        declaration
    );
    assert_eq!(
        query(root, "read", "src/pricing.rs:5").unwrap(),
        declaration
    );
    assert_eq!(query(root, "read", "src/pricing.rs").unwrap(), file);
    let report = query(root, "context", "price").unwrap();
    assert!(report.contains("Compute the café price."), "{report}");
    assert!(report.contains("count *  3"), "{report}");
}

#[test]
fn incomplete_rust_can_be_read_without_accessing_unindexed_files() {
    let project = project();
    let root = project.path();
    fs::write(root.join("src/pricing.rs"), "fn edited(").unwrap();
    fs::write(root.join("private.txt"), "secret").unwrap();
    fs::write(
        root.join("build.rs"),
        "fn main(){std::fs::write(\"ran\", \"\").unwrap();}",
    )
    .unwrap();
    assert_eq!(query(root, "read", "src/pricing.rs").unwrap(), "fn edited(");
    assert!(query(root, "read", "private.txt").is_err());
    assert!(query(root, "read", "build.rs").is_err());
    assert!(!root.join("ran").exists());
}

#[test]
fn context_links_business_assignment_inputs_callers_and_tests() {
    let project = project();
    let root = project.path();
    fs::write(
        root.join(".flatcode.json"),
        r#"{"version":2,"managed":{},"seeds":[],"outline":{"project":"checkout","files":{
            "src/pricing.rs":{"name":"module.pricing","detail":"src/pricing.rs | Calculate the final invoice.\n  example charges_pack | Group a full pack | 5 -> 3","uses":["record.Invoice"],"starter":"different"},
            "src/invoice.rs":{"name":"record.Invoice","detail":"Invoice { items: u64 }","uses":[],"starter":null},
            "src/order.rs":{"name":"workflow.checkout","detail":"Complete checkout","uses":["module.pricing"],"starter":null}
        }}}"#,
    )
    .unwrap();
    fs::write(
        root.join("src/invoice.rs"),
        "pub struct Invoice { pub items: u64 }",
    )
    .unwrap();
    fs::write(root.join("src/pricing.rs"), "pub fn price() -> u64 { 3 }").unwrap();
    fs::write(
        root.join("src/order.rs"),
        "pub fn checkout() -> u64 { price() }",
    )
    .unwrap();
    fs::write(
        root.join("tests/checkout.rs"),
        "#[test]\nfn checks_checkout() { assert_eq!(checkout(), 3); }",
    )
    .unwrap();
    let report = query(root, "context", "module.pricing").unwrap();
    for expected in [
        "Calculate the final invoice",
        "application (assigned)",
        "record.Invoice",
        "items: u64",
        "workflow.checkout",
        "checkout src/order.rs:1",
        "checks_checkout tests/checkout.rs:2",
        "No tests run",
    ] {
        assert!(report.contains(expected), "missing {expected}: {report}");
    }
    let report = query(root, "evidence", "module.pricing").unwrap();
    assert!(report.contains("example charges_pack | Group a full pack"));
    assert!(report.contains("current working-tree source inspection"));
    assert!(report.contains("No matching execution result"));
    assert!(report.contains("No proof claimed"));
}

#[test]
fn tests_report_referenced_and_selected_declarations_without_execution() {
    let project = project();
    let root = project.path();
    fs::write(
        root.join("src/price.rs"),
        "fn price() {}\n#[test] fn local_check() { price(); }\n#[test] fn unrelated() {}",
    )
    .unwrap();
    fs::write(
        root.join("tests/prices.rs"),
        "#[test] fn integration_check() { price(); }",
    )
    .unwrap();
    let report = query(root, "tests", "price").unwrap();
    assert!(report.contains("local_check src/price.rs:2"));
    assert!(report.contains("integration_check tests/prices.rs:1"));
    assert!(!report.contains("unrelated"));
    assert!(report.contains("No tests run"));
    let report = query(root, "tests", "src/price.rs").unwrap();
    assert!(report.contains("unrelated src/price.rs:3"));
    let report = query(root, "evidence", "unrelated").unwrap();
    assert!(report.contains("unrelated src/price.rs:3"));
    assert!(report.contains("No matching execution result"));
}

#[test]
fn compact_context_keeps_direct_tests_and_points_at_complete_source_and_test_lists() {
    use std::fmt::Write as _;

    let project = project();
    let root = project.path();
    let mut source = String::from("fn price() {\n");
    for _ in 0..40 {
        source.push_str("    // Business rule.\n");
    }
    source.push_str("}\nfn checkout() { price(); }\n");
    fs::write(root.join("src/pricing.rs"), &source).unwrap();
    let mut test_source = String::new();
    for case in 0..16 {
        writeln!(
            test_source,
            "#[test] fn downstream_{case}() {{ checkout(); }}"
        )
        .unwrap();
    }
    test_source.push_str("#[test] fn direct() { price(); }\n");
    fs::write(root.join("tests/prices.rs"), test_source).unwrap();
    let report = query(root, "context", "price").unwrap();
    assert!(report.contains("Source excerpt truncated. flatcode read src/pricing.rs:1"));
    assert!(report.contains("direct tests/prices.rs:17"));
    assert!(report.contains("12 of 17 shown. flatcode tests src/pricing.rs:1"));
    let all_tests = query(root, "tests", "price").unwrap();
    assert!(all_tests.contains("downstream_15"));
    assert!(all_tests.contains("direct tests/prices.rs:17"));
    assert!(!all_tests.contains("shown"));
}

#[test]
fn evidence_locates_declared_proof_artifacts_without_claiming_proof_results() {
    let project = project();
    let root = project.path();
    fs::create_dir(root.join("src/patterns")).unwrap();
    fs::create_dir(root.join("proofs")).unwrap();
    fs::write(
        root.join(".flatcode.json"),
        r#"{"version":2,"managed":{"src/patterns/price.rs":"old","proofs/price.verus":"old"},"seeds":[],"outline":{"project":"checkout","files":{}}}"#,
    )
    .unwrap();
    fs::write(root.join("src/patterns/price.rs"), "fn price() {}\n").unwrap();
    fs::write(root.join("proofs/price.verus"), "proof fn changed() {}\n").unwrap();
    let report = query(root, "evidence", "price").unwrap();
    assert!(
        report.contains("Declared proof specification (unverified artifact): proofs/price.verus")
    );
    assert!(report.contains("proofs/price.verus generated file changed"));
    assert!(report.contains("No proof claimed"));
}

#[test]
fn context_shows_observed_usage_and_downstream_workflows_without_echoing_comments() {
    let project = project();
    let root = project.path();
    for directory in ["src/policies", "src/services", "src/workflows"] {
        fs::create_dir(root.join(directory)).unwrap();
    }
    fs::write(
        root.join(".flatcode.json"),
        r#"{"version":2,"managed":{},"seeds":[],"outline":{"project":"checkout","files":{
            "src/policies/eligible.rs":{"name":"policy.eligible","detail":"Approve qualifying work","uses":[],"starter":"different"},
            "src/services/allowed.rs":{"name":"service.allowed","detail":"Select qualifying work","uses":["policy.eligible"],"starter":null},
            "src/workflows/deliver.rs":{"name":"workflow.deliver","detail":"Deliver qualifying work","uses":["service.allowed"],"starter":null},
            "src/workflows/other.rs":{"name":"workflow.other","detail":"Unrelated workflow","uses":[],"starter":null}
        }}}"#,
    )
    .unwrap();
    fs::write(
        root.join("src/policies/eligible.rs"),
        "pub fn eligible() -> bool { true }",
    )
    .unwrap();
    fs::write(
        root.join("src/other.rs"),
        "pub fn eligible() -> bool { false }",
    )
    .unwrap();
    fs::write(
        root.join("src/services/allowed.rs"),
        "fn allowed() -> bool {\n    // Mention eligible in a comment.\n    let _ = \"eligible\";\n    crate::policies::eligible()\n}",
    )
    .unwrap();
    fs::write(
        root.join("src/workflows/deliver.rs"),
        "fn deliver() { allowed(); }",
    )
    .unwrap();
    fs::write(
        root.join("tests/checks.rs"),
        "#[test]\nfn invokes_rule() {\n    let _ = \"eligible\";\n    assert_eq!(eligible::eligible(), true);\n}\n#[test]\nfn invokes_other() { assert!(other::eligible()); }\n#[test]\nfn opaque() { table! { fn eligible => 1 }; }",
    )
    .unwrap();
    let report = query(root, "context", "policy.eligible").unwrap();
    assert!(
        report.contains("Downstream planned workflow workflow.deliver src/workflows/deliver.rs"),
        "{report}"
    );
    assert!(!report.contains("workflow.other"), "{report}");
    assert!(
        report.contains("Possible use src/services/allowed.rs:4 |     crate::policies::eligible()"),
        "{report}"
    );
    assert!(
        report.contains(
            "Possible use tests/checks.rs:4 |     assert_eq!(eligible::eligible(), true);"
        ),
        "{report}"
    );
    assert!(
        !report.contains("Mention eligible in a comment"),
        "{report}"
    );
    assert!(!report.contains("let _ = \"eligible\";"), "{report}");
    assert!(!report.contains("invokes_other"), "{report}");
    assert!(
        report.contains("opaque tests/checks.rs:9 | possible direct reference"),
        "{report}"
    );
    assert!(
        !report.contains("Possible use tests/checks.rs:9"),
        "{report}"
    );
}

#[test]
fn grouped_reads_label_each_selection_in_request_order_or_return_no_source() {
    let root = project();
    fs::write(
        root.path().join("src/billing.rs"),
        "fn charge() {}\nfn unrelated() {}",
    )
    .unwrap();
    fs::write(
        root.path().join("tests/packs.rs"),
        "#[test] fn packs() { charge(); }\n",
    )
    .unwrap();
    let run = |selector: &str| {
        Command::new(env!("CARGO_BIN_EXE_flatcode"))
            .args(["read", "tests/packs.rs", selector])
            .current_dir(root.path())
            .output()
            .unwrap()
    };
    let pair = run("charge");
    assert!(pair.status.success());
    assert_eq!(
        String::from_utf8(pair.stdout).unwrap(),
        "== tests/packs.rs ==\n#[test] fn packs() { charge(); }\n== src/billing.rs:1 ==\nfn charge() {}\n"
    );
    for invalid in ["missing", "--out", "../outside.rs", ""] {
        let failed = run(invalid);
        assert!(!failed.status.success());
        assert_eq!(failed.stdout, b"");
    }
}

#[test]
fn source_offsets_follow_file_prefixes_without_stripping_attributes_or_newlines() {
    let project = project();
    let root = project.path();
    let item = "pub fn price() -> u32 { 7 }";
    let record = "struct Invoice;";
    for prefix in [
        "\u{feff}",
        "#!/usr/bin/env rust-script\n",
        "\u{feff}#!/usr/bin/env rust-script\r\n",
        "#![allow(dead_code)]\n",
    ] {
        let text = format!("{prefix}{item}\n{record}\n");
        fs::write(root.join("src/input.rs"), &text).unwrap();
        assert_eq!(query(root, "read", "src/input.rs").unwrap(), text);
        assert_eq!(query(root, "read", "price").unwrap(), item);
        let show = query(root, "show", "price").unwrap();
        assert!(show.contains("fn price() -> u32"), "{show}");
        let group = Command::new(env!("CARGO_BIN_EXE_flatcode"))
            .args(["read", "price", "Invoice"])
            .current_dir(root)
            .output()
            .unwrap();
        let (line, next) = if prefix.ends_with('\n') {
            (2, 3)
        } else {
            (1, 2)
        };
        let expected =
            format!("== src/input.rs:{line} ==\n{item}\n== src/input.rs:{next} ==\n{record}\n");
        assert_eq!(String::from_utf8(group.stdout).unwrap(), expected);
    }
}

fn replace_body(root: &Path, name: &str, version: &str, body: &str) -> std::process::Output {
    submit(root, &["edit", name, version], body)
}

fn submit(root: &Path, args: &[&str], body: &str) -> std::process::Output {
    use std::{io::Write as _, process::Stdio};
    let mut child = Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .args(args)
        .current_dir(root)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(body.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn changing_a_body_preserves_docs_signature_and_neighbors_and_refreshes_reads() {
    let project = project();
    let root = project.path();
    let path = root.join("src/pricing.rs");
    let source =
        "// α\n/// Café {price}\n#[must_use]\npub fn price(n: u32) -> u32 { n }\nfn other() {}\n";
    fs::write(&path, source).unwrap();
    let view = query(root, "edit", "pricing::price").unwrap();
    let (version, decl) = view.split_once('\n').unwrap();
    let declaration = query(root, "read", "price").unwrap();
    assert_eq!(
        decl.trim_end(),
        format!("{declaration}\n// In this file: fn other()")
    );
    let changed = replace_body(root, "price", version, "{ n.saturating_mul(2) }\n");
    assert!(changed.status.success(), "{changed:?}");
    let expected = source.replace("{ n }", "{ n.saturating_mul(2) }");
    assert_eq!(fs::read_to_string(&path).unwrap(), expected);
    assert!(
        query(root, "read", "price")
            .unwrap()
            .contains("saturating_mul")
    );
    assert!(
        !replace_body(root, "price", version, "{ 0 }")
            .status
            .success()
    );
    assert_eq!(fs::read_to_string(path).unwrap(), expected);
}

#[test]
fn rejects_line_drift_wrong_target_and_extra_declarations_without_writing() {
    let project = project();
    let root = project.path();
    let path = root.join("src/pricing.rs");
    let source = "fn price() {}\nfn tax() {}";
    fs::write(&path, source).unwrap();
    let view = query(root, "edit", "price").unwrap();
    let version = view.lines().next().unwrap();
    for (name, body) in [
        ("tax", "{}"),
        ("price", "{} fn extra() {}"),
        ("price", "{ let }"),
        ("price", "{} //"),
    ] {
        assert!(!replace_body(root, name, version, body).status.success());
        assert_eq!(fs::read_to_string(&path).unwrap(), source);
    }
    let moved = format!("// moved\n{source}");
    fs::write(&path, &moved).unwrap();
    let stale = replace_body(root, "price", version, "{ return; }");
    assert!(
        String::from_utf8_lossy(&stale.stderr).contains("stale"),
        "{stale:?}"
    );
    assert_eq!(fs::read_to_string(path).unwrap(), moved);
}

#[test]
fn edit_requires_an_unambiguous_application_function() {
    let project = project();
    let root = project.path();
    fs::write(root.join(".flatcode.json"),r#"{"version":2,"managed":{"src/lib.rs":"old"},"seeds":[],"outline":{"project":"checkout","files":{}}}"#).unwrap();
    fs::write(root.join("src/lib.rs"), "fn generated() {}").unwrap();
    fs::write(root.join("tests/orders.rs"), "fn fixture() {}").unwrap();
    fs::write(
        root.join("src/orders.rs"),
        "fn price() {}\n#[test] fn checks() {}\nstruct Order;",
    )
    .unwrap();
    fs::write(root.join("src/fees.rs"), "fn price() {}").unwrap();
    for name in [
        "generated",
        "fixture",
        "price",
        "checks",
        "Order",
        "src/orders.rs:1",
        "src/orders.rs",
    ] {
        assert!(query(root, "edit", name).is_err(), "{name}");
    }
    assert!(query(root, "edit", "orders::price").is_ok());
}

const TESTS_PATH: &str = "src/pricing/tests.rs";
const CASES: &str = "// café\nuse super::price;\nfn amount() -> u64 { 987 }\n#[test]\nfn free() { assert_eq!(price(0), 0); }\n";

fn pricing_project() -> tempfile::TempDir {
    let temp = project();
    let root = temp.path();
    fs::create_dir(root.join("src/pricing")).unwrap();
    fs::write(root.join(TESTS_PATH), CASES).unwrap();
    fs::write(root.join("src/pricing.rs"),"const RATE: u64=3;\nconst OTHER:u64=7;\nfn price(n:u64)->u64{RATE*n}\n#[cfg(test)] mod tests;\n").unwrap();
    temp
}

#[test]
fn maintenance_view_includes_rates_and_helpers_without_repeating_existing_cases() {
    let temp = pricing_project();
    let root = temp.path();
    let view = submit(root, &["edit", "price", "--tests", TESTS_PATH], "");
    assert!(view.status.success(), "{view:?}");
    let output = String::from_utf8(view.stdout).unwrap();
    for expected in [
        "const RATE",
        "fn price",
        "use super::price;",
        "fn amount() -> u64",
        "test free",
    ] {
        assert!(output.contains(expected), "{output}");
    }
    for private in ["987", "OTHER", "assert_eq!"] {
        assert!(!output.contains(private));
    }
    let (code, tests) = output.lines().next().unwrap().split_once(' ').unwrap();
    let additions = "#[test]\nfn one() { assert_eq!(price(1), 3); }\n#[test]\nfn two() { assert_eq!(price(2), 6); }";
    assert!(
        replace_body(root, "price", code, "{ n * RATE }")
            .status
            .success()
    );
    let append = submit(
        root,
        &["edit-tests", TESTS_PATH, "--apply", tests],
        additions,
    );
    assert!(append.status.success(), "{append:?}");
    assert_eq!(
        fs::read_to_string(root.join(TESTS_PATH)).unwrap(),
        format!("{CASES}\n{additions}\n")
    );
    assert!(query(root, "read", "two").unwrap().contains("price(2)"));
    assert!(
        !submit(
            root,
            &["edit-tests", TESTS_PATH, "--apply", tests],
            "#[test] fn more() { check(); }"
        )
        .status
        .success()
    );
}

#[test]
fn replacement_is_bound_to_one_plain_test_and_keeps_its_declaration() {
    let temp = pricing_project();
    let root = temp.path();
    let view = submit(root, &["edit-tests", TESTS_PATH, "free"], "");
    let output = String::from_utf8(view.stdout).unwrap();
    assert!(output.contains("fn free() { assert_eq!"), "{output}");
    let version = output.lines().next().unwrap();
    for name in ["amount", "missing"] {
        assert!(
            !submit(root, &["edit-tests", TESTS_PATH, name], "")
                .status
                .success()
        );
    }
    let args = ["edit-tests", TESTS_PATH, "free", "--apply", version];
    assert!(!submit(root, &args, "{} fn extra() {}").status.success());
    assert!(
        !submit(
            root,
            &["edit-tests", TESTS_PATH, "--apply", version],
            "#[test] fn extra() {}"
        )
        .status
        .success()
    );
    assert!(!submit(root, &args, "{ /* removed */ }").status.success());
    let body = "{ assert_eq!(price(0), 0, \"free\"); }";
    assert!(submit(root, &args, body).status.success());
    assert!(!submit(root, &args, "{}").status.success());
    assert_eq!(
        fs::read_to_string(root.join(TESTS_PATH)).unwrap(),
        CASES.replace("{ assert_eq!(price(0), 0); }", body)
    );
}

#[test]
fn rejected_test_batches_leave_the_module_unchanged() {
    let temp = pricing_project();
    let root = temp.path();
    let overview = query(root, "edit-tests", TESTS_PATH).unwrap();
    let version = overview.lines().next().unwrap();
    for input in [
        "",
        "fn helper() {}",
        "#[test] fn empty() {}",
        "#[test] fn free() { check(); }",
        "#[test] fn r#free() { check(); }",
        "#[test] fn extra() { check(); } #[test] fn extra() { check(); }",
        "#[test] fn extra() { check(); } mod other;",
        "#[ignore] #[test] fn ignored() {}",
        "#![allow(unused)] #[test] fn extra() {}",
        "#[test] fn wrong(n:u8) {}",
        "#[test] fn invalid() {",
    ] {
        assert!(
            !submit(root, &["edit-tests", TESTS_PATH, "--apply", version], input)
                .status
                .success(),
            "{input}"
        );
    }
    assert_eq!(fs::read_to_string(root.join(TESTS_PATH)).unwrap(), CASES);
    fs::write(root.join("tests/tests.rs"), CASES).unwrap();
    fs::write(root.join(".flatcode.json"),r#"{"version":2,"managed":{"src/pricing/tests.rs":"old"},"seeds":[],"outline":{"project":"checkout","files":{}}}"#).unwrap();
    for path in [
        "tests/tests.rs",
        TESTS_PATH,
        "src/pricing.rs",
        "src/../tests/tests.rs",
    ] {
        assert!(query(root, "edit-tests", path).is_err(), "{path}");
    }
}

#[test]
fn fenced_function_edits_keep_the_original_signature_and_reject_public_items() {
    let project = pricing_project();
    let root = project.path();
    let view = query(root, "edit", "price").unwrap();
    let version = view.lines().next().unwrap();
    for invalid in [
        "fn other(n:u64)->u64 {n}",
        "fn price(n:u32)->u64 {n.into()}",
        "#[inline] fn price(n:u64)->u64 {n}",
        "fn price(n:u64)->u64 {n} pub fn other() {}",
        "fn price(n:u64)->u64 {n} struct Other;",
        "```python\n{ n }\n```",
        "```rust\n{ n }\n```\n```\n{ n }\n```",
    ] {
        assert!(
            !replace_body(root, "price", version, invalid)
                .status
                .success()
        );
    }
    let file = root.join("src/pricing.rs");
    let before = fs::read_to_string(&file).unwrap();
    let valid = "```rust\nfn price(n: u64) -> u64 { n.saturating_mul(RATE) }\n```";
    assert!(replace_body(root, "price", version, valid).status.success());
    assert_eq!(
        fs::read_to_string(file).unwrap(),
        before.replace("{RATE*n}", "{ n.saturating_mul(RATE) }")
    );
}

#[test]
fn full_test_reply_can_only_replace_the_selected_plain_test_body() {
    let temp = pricing_project();
    let root = temp.path();
    let view = submit(root, &["edit-tests", TESTS_PATH, "free"], "");
    let output = String::from_utf8(view.stdout).unwrap();
    let args = [
        "edit-tests",
        TESTS_PATH,
        "free",
        "--apply",
        output.lines().next().unwrap(),
    ];
    for invalid in [
        "#[test] fn paid() { check(); }",
        "#[ignore] #[test] fn free() { check(); }",
        "#[test] fn free() {}",
        "#[test] fn free() { check(); } #[test] fn other() { check(); }",
    ] {
        assert!(!submit(root, &args, invalid).status.success());
    }
    let input = "```rs\r\n#[test]\r\nfn free() { assert_eq!(0, price(0)); }\r\n```";
    assert!(submit(root, &args, input).status.success());
    assert_eq!(
        fs::read_to_string(root.join(TESTS_PATH)).unwrap(),
        CASES.replace("price(0), 0", "0, price(0)")
    );
}

#[test]
fn inline_test_additions_preserve_the_surrounding_application() {
    let temp = pricing_project();
    let root = temp.path();
    let path = "src/pricing.rs";
    let file = root.join(path);
    let before = format!(
        "// café\nfn price(n:u64)->u64{{n*3}}\n#[cfg(test)] mod tests {{\n{CASES}}}\nfn later() {{}}\n"
    );
    fs::write(&file, &before).unwrap();
    let view = query(root, "edit-tests", path).unwrap();
    assert!(view.contains("test free"));
    assert!(!view.contains("fn price") && !view.contains("later"));
    assert!(
        !submit(root, &["edit-tests", path, "free"], "")
            .status
            .success()
    );
    let args = ["edit-tests", path, "--apply", view.lines().next().unwrap()];
    for bad in [
        "#[test] fn free() { check(); }",
        "#[test] #[ignore] fn skipped() { check(); }",
        "fn helper() {}",
    ] {
        assert!(!submit(root, &args, bad).status.success());
    }
    assert_eq!(fs::read_to_string(&file).unwrap(), before);
    let addition = "#[test] fn single() { assert_eq!(price(1), 3); }";
    fs::write(&file, before.replace("n*3", "n*4")).unwrap();
    assert!(!submit(root, &args, addition).status.success());
    fs::write(&file, &before).unwrap();
    assert!(submit(root, &args, addition).status.success());
    assert_eq!(
        fs::read_to_string(file).unwrap(),
        before.replace(CASES, &format!("{CASES}\n    {addition}\n"))
    );
}

#[test]
fn inline_tests_require_one_unambiguous_test_only_module() {
    let temp = pricing_project();
    let root = temp.path();
    for source in [
        "mod tests {}",
        "#[cfg(test)] mod tests;",
        "#[cfg(any())] mod tests {}",
        "#[cfg(test)] mod tests {} mod tests {}",
        "#[cfg(test)] #[cfg(any())] mod tests {}",
    ] {
        fs::write(root.join("src/pricing.rs"), source).unwrap();
        assert!(
            query(root, "edit-tests", "src/pricing.rs").is_err(),
            "{source}"
        );
    }
}
