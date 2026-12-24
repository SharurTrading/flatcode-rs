//! Exercise sections, which keep related command handlers and their helpers in one module.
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
lose = ["id"]

[queries]
place = ["id"]

[views]
place = { table = "parcels", fields = ["depot"], missing = "-" }
"#;
const SECTIONS: &str = "\n[sections]\ntransit = [\"send\", \"lose\"]\n";
const SEND: &str = "pub(crate) fn send(state: &mut crate::commands::Changes<'_>, id: u64, depot: u64) -> Option<()> {
    state.put_parcels(id, crate::domain::Parcel { depot });
    Some(())
}
";

fn flatcode(root: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .args(args)
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn passes(root: &Path, args: &[&str], input: &str) -> String {
    let output = flatcode(root, args, input);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn fails(root: &Path, args: &[&str], input: &str) -> String {
    let output = flatcode(root, args, input);
    assert!(!output.status.success(), "expected a refusal");
    String::from_utf8(output.stderr).unwrap()
}

fn apply(root: &Path, plan: &str) -> String {
    fs::write(root.join("plan.toml"), plan).unwrap();
    passes(root, &["apply", "plan.toml", "--out", "app"], "")
}

fn edit(app: &Path, target: &str, source: &str) -> String {
    let view = passes(app, &["edit", target], "");
    let version = view.lines().next().unwrap();
    passes(app, &["edit", target, version], source)
}

#[test]
fn commands_in_a_section_share_one_module() {
    let root = tempfile::tempdir().unwrap();
    apply(root.path(), &format!("{PLAN}{SECTIONS}"));
    let app = root.path().join("app");
    let source = fs::read_to_string(app.join("src/transit.rs")).unwrap();
    // The architect lists send first, so the file reads in that order.
    assert!(source.find("fn send(").unwrap() < source.find("fn lose(").unwrap());
    assert!(!app.join("src/send.rs").exists());
    let task = passes(root.path(), &["task", "send", "--plan", "plan.toml"], "");
    assert!(task.contains("src/transit.rs |"), "{task}");
    assert!(task.contains("Edit target: transit::send."), "{task}");
}

#[test]
fn a_section_can_share_its_name_with_a_generated_view() {
    let root = tempfile::tempdir().unwrap();
    apply(
        root.path(),
        &format!("{PLAN}{}", SECTIONS.replace("transit", "place")),
    );
    assert!(root.path().join("app/src/place.rs").exists());
}

#[test]
fn a_new_command_joins_the_existing_file_without_touching_finished_code() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    apply(root.path(), &format!("{PLAN}{SECTIONS}"));
    edit(&app, "transit::send", SEND);
    let before = fs::read_to_string(app.join("src/transit.rs")).unwrap();
    let grown = format!("{PLAN}{SECTIONS}")
        .replace(
            "lose = [\"id\"]",
            "lose = [\"id\"]\nfind = [\"id\", \"depot\"]",
        )
        .replace("\"lose\"]", "\"lose\", \"find\"]");
    let report = apply(root.path(), &grown);
    assert!(report.contains("update src/transit.rs"), "{report}");
    let after = fs::read_to_string(app.join("src/transit.rs")).unwrap();
    assert!(after.starts_with(before.trim_end()), "{after}");
    assert!(after.contains("fn find("));
    assert!(!apply(root.path(), &grown).contains("transit.rs"));
}

#[test]
fn grouping_moves_finished_handlers_into_the_section() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    apply(root.path(), PLAN);
    edit(&app, "send::send", SEND);
    let handler = fs::read_to_string(app.join("src/send.rs")).unwrap();
    fs::write(
        app.join("src/send.rs"),
        format!(
            "use crate::domain::Parcel;\n\n{}",
            handler.replace("crate::domain::Parcel {", "Parcel {")
        ),
    )
    .unwrap();
    let report = apply(root.path(), &format!("{PLAN}{SECTIONS}"));
    assert!(report.contains("remove src/send.rs"), "{report}");
    assert!(!app.join("src/send.rs").exists() && !app.join("src/lose.rs").exists());
    let source = fs::read_to_string(app.join("src/transit.rs")).unwrap();
    assert!(
        source.starts_with("use crate::domain::Parcel;\n"),
        "{source}"
    );
    assert!(source.contains("state.put_parcels(id, Parcel { depot });"));
    assert!(apply(root.path(), &format!("{PLAN}{SECTIONS}")).contains("no changes"));
}

#[test]
fn a_finished_handler_is_never_replaced_by_a_stub_in_another_section() {
    let root = tempfile::tempdir().unwrap();
    apply(root.path(), &format!("{PLAN}{SECTIONS}"));
    let split = "\n[sections]\ntransit = [\"lose\"]\narrivals = [\"send\"]\n";
    fs::write(root.path().join("plan.toml"), format!("{PLAN}{split}")).unwrap();
    let error = fails(root.path(), &["apply", "plan.toml", "--out", "app"], "");
    assert!(
        error.contains("send is already in src/transit.rs"),
        "{error}"
    );
    assert!(!root.path().join("app/src/arrivals.rs").exists());
}

#[test]
fn an_edit_places_helpers_and_imports_beside_the_function() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    apply(root.path(), &format!("{PLAN}{SECTIONS}"));
    let source = format!(
        "use crate::domain::Parcel;\n\n{}\nfn nearest(depot: u64) -> u64 {{\n    depot.max(1)\n}}\n",
        SEND.replace(
            "crate::domain::Parcel { depot }",
            "Parcel { depot: nearest(depot) }"
        )
    );
    edit(&app, "transit::send", &source);
    let text = fs::read_to_string(app.join("src/transit.rs")).unwrap();
    assert!(text.starts_with("use crate::domain::Parcel;\n"), "{text}");
    assert_eq!(text.matches("fn send(").count(), 1);
    assert!(text.contains("fn nearest(depot: u64) -> u64"));
    let view = passes(&app, &["edit", "transit::lose"], "");
    assert!(
        view.contains("// In this file: fn nearest(depot: u64) -> u64"),
        "{view}"
    );

    let version = view.lines().next().unwrap();
    let lose = "pub(crate) fn lose(state: &mut crate::commands::Changes<'_>, id: u64) -> Option<()> { None }";
    for (extra, reason) in [
        (
            "fn nearest(depot: u64) -> u64 { depot }",
            "nearest is already defined",
        ),
        ("pub fn open() {}", "private helper"),
    ] {
        let error = fails(
            &app,
            &["edit", "transit::lose", version],
            &format!("{lose}\n{extra}\n"),
        );
        assert!(error.contains(reason), "{error}");
    }
    assert_eq!(
        fs::read_to_string(app.join("src/transit.rs")).unwrap(),
        text
    );
}

#[test]
fn a_section_must_name_each_handler_once() {
    let root = tempfile::tempdir().unwrap();
    for (sections, reason) in [
        ("transit = [\"fly\"]", "fly has no handler"),
        ("transit = [\"place\"]", "place has no handler"),
        ("a = [\"send\"]\nb = [\"send\"]", "send is already in"),
        ("lose = [\"send\"]", "duplicate library export lose"),
        ("domain = [\"send\"]", "reserved library export domain"),
        ("main = [\"send\"]", "reserved section main"),
    ] {
        fs::write(
            root.path().join("plan.toml"),
            format!("{PLAN}\n[sections]\n{sections}\n"),
        )
        .unwrap();
        let args = ["apply", "plan.toml", "--out", "app", "--preview"];
        let error = fails(root.path(), &args, "");
        assert!(error.contains(reason), "{sections}: {error}");
    }
}

#[test]
fn unrelated_application_code_does_not_block_a_new_command() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    let plan = PLAN.replace(
        "exports = [\"desk\"]",
        "exports = [\"desk\", \"tools\", \"notes\"]",
    );
    apply(root.path(), &plan);
    fs::write(
        app.join("src/tools.rs"),
        "pub fn find(id: u64) -> u64 { id }\n",
    )
    .unwrap();
    fs::write(app.join("src/notes.rs"), "pub fn unfinished( {\n").unwrap();
    let grown = plan.replace("lose = [\"id\"]", "lose = [\"id\"]\nfind = [\"id\"]");
    let report = apply(root.path(), &grown);
    assert!(report.contains("src/find.rs"), "{report}");
}
