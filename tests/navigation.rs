//! Read-only project queries against edited project source.

use std::{fs, path::Path, process::Command};

fn project() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    fs::write(
        root.path().join(".flatcode.json"),
        r#"{"version":2,"managed":{},"seeds":[],"outline":{"project":"checkout","files":{}}}"#,
    )
    .unwrap();
    root
}

fn query(root: &Path, args: &[&str]) -> Result<String, String> {
    let result = Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    if result.status.success() {
        Ok(String::from_utf8(result.stdout).unwrap())
    } else {
        Err(String::from_utf8(result.stderr).unwrap())
    }
}

#[test]
fn edits_change_the_next_lookup_without_running_build_scripts() {
    let project = project();
    let root = project.path();
    fs::write(
        root.join("build.rs"),
        "fn main(){std::fs::write(\"ran\", \"\").unwrap();}",
    )
    .unwrap();
    let path = root.join("src/pricing.rs");
    fs::write(
        &path,
        "// Café\npub fn volume_discount(count: u32) -> u32 { count / 10 }",
    )
    .unwrap();
    let hits = query(root, &["find", "volume discount"]).unwrap();
    assert!(hits.contains("local volume_discount src/pricing.rs:2"));
    let signature = query(root, &["show", "src/pricing.rs:2"]).unwrap();
    assert!(
        signature.contains("fn volume_discount(count: u32) -> u32"),
        "{signature}"
    );
    fs::write(&path, "fn price() {}").unwrap();
    assert!(query(root, &["find", "volume discount"]).is_err());
    assert!(
        query(root, &["show", "price"])
            .unwrap()
            .contains("pricing.rs:1")
    );
    assert!(!root.join("ran").exists());
}

#[test]
fn an_incomplete_manifest_cannot_silently_switch_to_a_draft_blueprint() {
    let project = project();
    let root = project.path();
    fs::write(
        root.join("blueprint.toml"),
        include_str!("../examples/blueprints/dispatch.toml"),
    )
    .unwrap();
    fs::write(
        root.join(".flatcode.json"),
        r#"{"version":2,"managed":{},"seeds":[]}"#,
    )
    .unwrap();
    let error = query(root, &["show"]).unwrap_err();
    assert!(error.contains("missing field `outline`"), "{error}");
}

#[test]
fn direct_references_and_downstream_tests_remain_distinct_even_in_a_cycle() {
    let project = project();
    let root = project.path();
    fs::write(
        root.join("src/checkout.rs"),
        r#"
fn price() { checkout(); }
fn checkout() { price(); }
fn comment() { /* price() */ }
fn message() { println!("price()"); }
#[test] fn charges_one_pack() { assert_eq!(checkout(), ()); }
"#,
    )
    .unwrap();
    let direct = query(root, &["show", "price"]).unwrap();
    assert!(direct.contains("+1 local checkout"));
    assert!(direct.contains("- checkout src/checkout.rs:3"));
    assert!(!direct.contains("charges_one_pack"));
    let impact = query(root, &["impact", "price"]).unwrap();
    assert!(impact.contains("+2 test charges_one_pack"), "{impact}");
    assert_eq!(impact.matches("+1 local checkout").count(), 1);
    assert!(!impact.contains("local price "));
    assert!(!impact.contains("comment"));
    assert!(!impact.contains("message"));
    let file = query(root, &["impact", "src/checkout.rs"]).unwrap();
    assert!(file.contains("+1 test charges_one_pack"), "{file}");
    assert!(file.contains("+1 local checkout"), "{file}");
}

#[test]
fn duplicate_names_offer_locations_and_qualified_calls_stay_in_their_module() {
    let project = project();
    let root = project.path();
    fs::write(root.join("src/invoice.rs"), "pub fn total() {}").unwrap();
    fs::write(root.join("src/stock.rs"), "pub fn total() {}").unwrap();
    fs::write(
        root.join("src/lib.rs"),
        "fn bill(){ invoice::total(); }\nfn count(){ stock::total(); }",
    )
    .unwrap();
    let choices = query(root, &["show", "total"]).unwrap_err();
    assert!(choices.contains("src/invoice.rs:1") && choices.contains("src/stock.rs:1"));
    let invoice = query(root, &["impact", "src/invoice.rs:1"]).unwrap();
    assert!(invoice.contains("local bill"));
    assert!(!invoice.contains("local count"));
}

#[cfg(unix)]
#[test]
fn links_cannot_extend_the_scan_beyond_the_project() {
    use std::os::unix::fs::symlink;
    let project = project();
    let outside = tempfile::tempdir().unwrap();
    let source = outside.path().join("outside.rs");
    fs::write(&source, "fn unrelated() {}").unwrap();
    symlink(source, project.path().join("src/link.rs")).unwrap();
    symlink(outside.path(), project.path().join("src/linked")).unwrap();
    assert!(query(project.path(), &["find", "unrelated"]).is_err());
    assert!(
        query(project.path(), &["issues"])
            .unwrap()
            .contains("skipped non-regular entry")
    );
    symlink(outside.path(), project.path().join("tests")).unwrap();
    assert!(query(project.path(), &["map"]).is_err());
}

#[test]
fn a_pasted_diagnostic_finds_the_enclosing_rule_and_its_tests_without_compiling() {
    let project = project();
    let root = project.path();
    let path = root.join("src/price.rs");
    fs::write(
        &path,
        "fn packs(quantity: u64) -> u64 {\n    quantity / 50\n}\n#[test] fn bills_partial_packs() { assert_eq!(packs(51), 2); }",
    )
    .unwrap();
    let report = query(
        root,
        &[
            "diagnose",
            "error[E0308] mismatched types --> src/price.rs:2:5",
        ],
    )
    .unwrap();
    assert!(report.contains("local packs"), "{report}");
    assert!(report.contains("> 2     quantity / 50"));
    assert!(report.contains("bills_partial_packs src/price.rs:4"));
    assert!(report.contains("No checks run"));
    for bad in [
        "../src/price.rs:2",
        "/tmp/src/price.rs:2",
        "src/price.rs:0",
        "src/price.rs:42",
        "E0308",
    ] {
        assert!(query(root, &["diagnose", bad]).is_err(), "{bad}");
    }
    fs::write(&path, "fn packs(\n").unwrap();
    let broken = query(root, &["diagnose", "./src/price.rs:1"]).unwrap();
    assert!(broken.contains("> 1 fn packs("));
    assert!(!broken.contains("bills_partial_packs"));
}

#[test]
fn changes_distinguishes_local_files_from_edits_to_generated_and_business_files() {
    let project = project();
    let root = project.path();
    let manifest = root.join(".flatcode.json");
    assert!(
        query(root, &["changes"])
            .unwrap()
            .contains("No differences")
    );
    fs::write(&manifest, r#"{
        "version":2,
        "managed":{"src/lib.rs":"previous","src/services/rating.rs":"previous"},
        "seeds":["src/pricing.rs"],
        "outline":{"project":"checkout","files":{
            "src/pricing.rs":{"name":"module.pricing","uses":[],"detail":"price","starter":"starter"},
            "src/services/rating.rs":{"name":"service.rating","uses":["module.pricing"],"detail":"rate","starter":null}
        }}
    }"#).unwrap();
    fs::write(root.join("src/lib.rs"), "mod pricing;").unwrap();
    fs::write(root.join("src/pricing.rs"), "fn price() {}").unwrap();
    fs::write(root.join("src/local.rs"), "fn taxes() {}").unwrap();
    let report = query(root, &["changes"]).unwrap();
    for expected in [
        "local src/local.rs",
        "modified generated src/lib.rs",
        "missing generated src/services/rating.rs",
        "modified starter src/pricing.rs module.pricing | planned callers service.rating",
    ] {
        assert!(report.contains(expected), "{report}");
    }
    fs::remove_file(root.join("src/pricing.rs")).unwrap();
    assert!(
        query(root, &["changes"])
            .unwrap()
            .contains("missing application src/pricing.rs")
    );
}
