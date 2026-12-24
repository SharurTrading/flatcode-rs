//! Beginner mistakes that compile must not pass verification in a generated app.
use std::{fs, path::Path, process::Command, thread};

const PLAN: &str = r#"project = "parcels"
architecture = "onion"
console = "desk"
exports = ["desk"]

[records.Parcel]
depot = "u64"

[tables]
parcels = { record = "Parcel", keys = ["id"] }

[commands]
send = ["id", "depot"]

[queries]
place = ["id"]

[views]
place = { table = "parcels", fields = ["depot"], missing = "-" }

[scenarios]
sends_a_parcel = [["SEND 1 2", "OK"], ["PLACE 1", "2"]]
"#;

fn flatcode(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .args(args)
        .current_dir(root)
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .unwrap();
    if output.status.success() {
        Ok(String::from_utf8(output.stdout).unwrap())
    } else {
        Err(String::from_utf8(output.stderr).unwrap())
    }
}

/// Generate the app, write `send` with these statements and verify it.
fn verify(before: &str, statements: &str) -> Result<String, String> {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("plan.toml"), PLAN).unwrap();
    flatcode(root.path(), &["apply", "plan.toml", "--out", "app"])?;
    let file = root.path().join("app/src/send.rs");
    assert!(file.exists(), "the starter moved");
    let source = format!(
        "use crate::{{commands::Changes, domain::Parcel}};\n\n{before}pub(crate) fn send(state: &mut Changes<'_>, id: u64, depot: u64) -> Option<()> {{\n{statements}\n    state.put_parcels(id, Parcel {{ depot }});\n    Some(())\n}}\n"
    );
    fs::write(&file, source).unwrap();
    let formatted = Command::new("rustfmt")
        .args(["--edition", "2024"])
        .arg(&file)
        .status()
        .unwrap();
    assert!(formatted.success());
    flatcode(root.path(), &["verify", "plan.toml", "--out", "app"])
}

#[test]
fn verification_refuses_code_that_can_panic_or_never_finish() {
    let mistakes = [
        (
            "unwrap",
            "    let _depot = Some(depot).filter(|&d| d > 0).unwrap();",
            "unwrap_used",
        ),
        (
            "expect",
            "    let _depot = Some(depot).filter(|&d| d > 0).expect(\"a depot\");",
            "expect_used",
        ),
        (
            "panic",
            "    if depot == 0 {\n        panic!(\"no depot\");\n    }",
            "clippy::panic",
        ),
        (
            "unreachable",
            "    if depot == 0 {\n        unreachable!();\n    }",
            "unreachable",
        ),
        (
            "todo",
            "    if depot == 0 {\n        todo!();\n    }",
            "todo",
        ),
        (
            "exit",
            "    if depot == 0 {\n        std::process::exit(1);\n    }",
            "exit",
        ),
        (
            "abort",
            "    if depot == 0 {\n        std::process::abort();\n    }",
            "abort",
        ),
        (
            "endless loop",
            "    if depot == 0 {\n        loop {\n            std::thread::yield_now();\n        }\n    }",
            "infinite_loop",
        ),
        (
            "overflow",
            "    let depot = depot + id;",
            "arithmetic_side_effects",
        ),
        (
            "indexing",
            "    let depot = [depot, id].as_slice()[usize::from(depot == 0)];",
            "indexing_slicing",
        ),
    ];
    let mut unnoticed = Vec::new();
    thread::scope(|scope| {
        for batch in mistakes.chunks(4) {
            let checks: Vec<_> = batch
                .iter()
                .map(|&(name, statements, lint)| {
                    (name, lint, scope.spawn(move || verify("", statements)))
                })
                .collect();
            for (name, lint, check) in checks {
                match check.join().unwrap() {
                    Err(error) if error.contains(lint) => {}
                    other => unnoticed.push((name, other)),
                }
            }
        }
    });
    assert!(unnoticed.is_empty(), "{unnoticed:#?}");
}

#[test]
fn verification_refuses_code_that_switches_a_rule_off() {
    let error = verify(
        "#[allow(clippy::unwrap_used)]\n",
        "    let _depot = Some(depot).filter(|&d| d > 0).unwrap();",
    )
    .unwrap_err();
    assert!(
        error.contains("src/send.rs") && error.contains("clippy::unwrap_used"),
        "{error}"
    );
}

#[test]
fn checked_code_passes() {
    let report = verify("", "    let depot = depot.checked_add(0)?;").unwrap();
    assert!(report.contains("named tests passed"), "{report}");
}
