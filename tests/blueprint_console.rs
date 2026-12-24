//! Exercise a generated console app from the outside: its input, entry point and test libraries.
use std::{
    fs,
    io::Write as _,
    path::Path,
    process::{Command, Output, Stdio},
};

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
"#;

fn run(program: &str, root: &Path, args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(program)
        .args(args)
        .current_dir(root)
        .env_remove("CARGO_TARGET_DIR")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn flatcode(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = run(env!("CARGO_BIN_EXE_flatcode"), root, args, b"");
    if output.status.success() {
        Ok(String::from_utf8(output.stdout).unwrap())
    } else {
        Err(String::from_utf8(output.stderr).unwrap())
    }
}

fn apply(root: &Path, plan: &str) -> Result<String, String> {
    fs::write(root.join("plan.toml"), plan).unwrap();
    flatcode(root, &["apply", "plan.toml", "--out", "app"])
}

#[test]
fn a_line_that_is_not_text_gets_a_refusal_and_the_app_carries_on() {
    let root = tempfile::tempdir().unwrap();
    apply(root.path(), PLAN).unwrap();
    let output = run(
        "cargo",
        &root.path().join("app"),
        &["run", "--quiet", "--offline"],
        b"PLACE 1\r\nPLACE \xff\n\xff\nPLACE 1\xff\nPLACE 2",
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "-\nERR\nERR\nERR\n-\n",
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn applying_again_updates_an_untouched_entry_point_and_keeps_an_edited_one() {
    let root = tempfile::tempdir().unwrap();
    apply(root.path(), PLAN).unwrap();
    let main = root.path().join("app/src/main.rs");
    let first = fs::read_to_string(&main).unwrap();
    // Renaming the project changes the entry point, as a newer Flatcode can.
    let renamed = PLAN.replace("\"parcels\"\narch", "\"depots\"\narch");
    apply(root.path(), &renamed).unwrap();
    let second = fs::read_to_string(&main).unwrap();
    assert_ne!(first, second);
    assert!(second.contains("use depots::desk::Session;"), "{second}");

    fs::write(&main, format!("{second}// Edited.\n")).unwrap();
    let error = apply(root.path(), PLAN).unwrap_err();
    assert!(error.contains("console entry point"), "{error}");
}

#[test]
fn the_architect_can_choose_a_test_library() {
    let root = tempfile::tempdir().unwrap();
    let plan = format!(
        "test_libraries = [\"bolero\"]\n{PLAN}\n[scenarios]\nunknown = [[\"PLACE 1\", \"-\"]]\n"
    );
    apply(root.path(), &plan).unwrap();
    let app = root.path().join("app");
    let manifest = fs::read_to_string(app.join("Cargo.toml")).unwrap();
    assert!(
        manifest.contains("[dev-dependencies]\nbolero = \"=0.13.7\""),
        "{manifest}"
    );
    fs::write(
        app.join("tests/any_parcel.rs"),
        "//! Whatever is asked, an empty depot holds nothing.\n\n#[test]\nfn unknown_parcels_have_no_place() {\n    bolero::check!()\n        .with_type::<u64>()\n        .for_each(|id| {\n            let mut desk = parcels::desk::Session::default();\n            assert_eq!(desk.execute(&format!(\"PLACE {id}\")).unwrap(), \"-\");\n        });\n}\n",
    )
    .unwrap();
    fs::write(
        app.join("src/send.rs"),
        "pub(crate) fn send(changes: &mut crate::commands::Changes<'_>, id: u64, depot: u64) -> Option<()> {\n    changes.put_parcels(id, crate::domain::Parcel { depot });\n    Some(())\n}\n",
    )
    .unwrap();
    let formatted = run("cargo", &app, &["fmt"], b"");
    assert!(formatted.status.success());
    let report = flatcode(root.path(), &["verify", "plan.toml", "--out", "app"]).unwrap();
    assert!(report.contains("named tests passed"), "{report}");

    // The app still has no runtime dependency, and dropping the choice removes the crate.
    apply(root.path(), PLAN).unwrap();
    for file in ["Cargo.toml", "Cargo.lock"] {
        let text = fs::read_to_string(app.join(file)).unwrap();
        assert!(!text.contains("bolero"), "{file}");
    }
}

#[test]
fn tests_of_waiting_code_can_pause_the_clock() {
    let root = tempfile::tempdir().unwrap();
    let plan = format!(
        "test_libraries = [\"tokio\"]\ncomponents = [\"runtime.bounded_spawn_gate@0.1.0\"]\n{PLAN}"
    );
    apply(root.path(), &plan).unwrap();
    let app = root.path().join("app");
    fs::create_dir_all(app.join("tests")).unwrap();
    fs::write(
        app.join("tests/waiting.rs"),
        "//! An hour passes at once on a paused clock.\n\n#[tokio::test(start_paused = true)]\nasync fn an_hour_passes_at_once() {\n    let started = tokio::time::Instant::now();\n    tokio::time::sleep(std::time::Duration::from_secs(3600)).await;\n    assert_eq!(started.elapsed().as_secs(), 3600);\n}\n",
    )
    .unwrap();
    let args = ["test", "--offline", "--locked", "--test", "waiting"];
    let output = run("cargo", &app, &args, b"");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn an_unsupported_test_library_is_refused_by_name() {
    let root = tempfile::tempdir().unwrap();
    let error = apply(
        root.path(),
        &format!("test_libraries = [\"quickcheck\"]\n{PLAN}"),
    )
    .unwrap_err();
    assert!(
        error.contains("quickcheck") && error.contains("bolero"),
        "{error}"
    );
}

#[test]
fn the_toolshed_example_generates_the_documented_layout_and_verifies() {
    let root = tempfile::tempdir().unwrap();
    let shed = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/toolshed");
    let finished = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/toolshed");
    let plan = fs::read_to_string(shed.join("blueprint.toml")).unwrap();
    let report = apply(root.path(), &plan).unwrap();
    assert!(
        !report.contains("no business rule") && !report.contains("Scenario gaps"),
        "{report}"
    );
    let app = root.path().join("app");
    let exports = fs::read_to_string(app.join("src/shed/mod.rs")).unwrap();
    assert_eq!(
        exports,
        "mod fees;\nmod loans;\nmod stock;\n\npub(crate) use loans::{lend, take_back};\npub(crate) use stock::{add, quote};\n"
    );
    for file in [
        "accounts.rs",
        "shed/fees.rs",
        "shed/loans.rs",
        "shed/stock.rs",
    ] {
        assert!(app.join("src").join(file).exists(), "{file}");
        fs::copy(finished.join(file), app.join("src").join(file)).unwrap();
    }
    fs::copy(shed.join("invariants.rs"), app.join("tests/invariants.rs")).unwrap();
    let loans = fs::read_to_string(finished.join("shed/loans.rs")).unwrap();
    let lend = &loans[loans.find("pub(crate) fn lend").unwrap()..];
    let lend = &lend[..=lend.find("\n}\n").unwrap() + 1];
    let coder = include_str!("../.agents/skills/flatcode-coder/SKILL.md");
    assert!(coder.contains(lend), "the coder guide shows other code");
    let architect = include_str!("../.agents/skills/flatcode-architect/SKILL.md");
    for line in ["shed.loans = [\"lend\", \"take_back\"]", "late_fee = \"("] {
        assert!(architect.contains(line) && plan.contains(line), "{line}");
    }
    let report = flatcode(root.path(), &["verify", "plan.toml", "--out", "app"]).unwrap();
    assert!(report.contains("14 named tests passed"), "{report}");
}
