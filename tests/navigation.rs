//! Read-only project queries against edited source and pre-outline manifests.

use std::{fs, path::Path, process::Command};

fn project() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    fs::write(
        root.path().join(".flatcode.json"),
        r#"{"version":1,"managed":{},"seeds":[]}"#,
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
    assert!(
        query(root, &["issues"])
            .unwrap()
            .contains("No applied outline")
    );
}

#[test]
fn old_projects_can_open_listed_bindings_and_inspect_local_functions() {
    let project = project();
    let root = project.path();
    fs::write(
        root.join("blueprint.toml"),
        include_str!("../examples/blueprints/dispatch.toml"),
    )
    .unwrap();
    fs::write(root.join("src/local.rs"), "fn local_price() {}").unwrap();
    assert!(
        query(root, &["show"])
            .unwrap()
            .contains("service.find_orders")
    );
    for name in ["service.find_orders", "find_orders"] {
        assert!(
            query(root, &["show", name])
                .unwrap()
                .contains("dispatch::services::find_orders")
        );
    }
    assert!(
        query(root, &["show", "local_price"])
            .unwrap()
            .contains("src/local.rs:1")
    );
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
