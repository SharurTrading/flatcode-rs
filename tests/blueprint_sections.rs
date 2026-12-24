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
fn a_finished_command_moves_to_its_new_section() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    apply(root.path(), &format!("{PLAN}{SECTIONS}"));
    edit(&app, "transit::send", SEND);
    let split = "\n[sections]\ntransit = [\"lose\"]\narrivals = [\"send\"]\n";
    apply(root.path(), &format!("{PLAN}{split}"));
    let read = |name: &str| fs::read_to_string(app.join("src").join(name)).unwrap();
    assert!(read("arrivals.rs").contains("state.put_parcels(id,"));
    assert!(!read("transit.rs").contains("fn send("));
    assert!(read("transit.rs").contains("fn lose("));
    compiles(&app);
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
        ("transit.mod = [\"send\"]", "got \"mod\""),
        ("transit = {}", "name at least one"),
        (
            "transit = [\"send\"]\n[helpers]\nfee = \"() -> u64\"",
            "list it in a section",
        ),
        (
            "transit = [\"send\", \"fee\"]\n[helpers]\nfee = \"days\"",
            "helpers.fee",
        ),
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

/// Two finished commands that share one private calculation and an import.
fn finished_transit(root: &Path) -> std::path::PathBuf {
    let app = root.join("app");
    apply(root, &format!("{PLAN}{SECTIONS}"));
    fs::write(
        app.join("src/transit.rs"),
        r"use crate::domain::Parcel;

pub(crate) fn send(state: &mut crate::commands::Changes<'_>, id: u64, depot: u64) -> Option<()> {
    let depot = nearest(depot);
    state.put_parcels(id, Parcel { depot });
    Some(())
}

// Lost parcels go back to the first depot.
pub(crate) fn lose(state: &mut crate::commands::Changes<'_>, id: u64) -> Option<()> {
    let mut parcel = state.get_parcels(id)?;
    parcel.depot = nearest(first());
    state.put_parcels(id, parcel);
    Some(())
}

fn nearest(depot: u64) -> u64 {
    depot.max(1)
}

fn first() -> u64 {
    1
}
",
    )
    .unwrap();
    compiles(&app);
    app
}

fn compiles(app: &Path) {
    let output = Command::new("cargo")
        .args(["check", "--offline", "--locked", "--quiet"])
        .current_dir(app)
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .unwrap();
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{errors}");
    assert!(!errors.contains("unused import"), "{errors}");
    let format = Command::new("cargo")
        .args(["fmt", "--check"])
        .current_dir(app)
        .output()
        .unwrap();
    assert!(
        format.status.success(),
        "{}",
        String::from_utf8_lossy(&format.stdout)
    );
}

const FOLDER: &str = "
[sections]
transit.outbound = [\"send\"]
transit.returns.lost = [\"lose\"]
transit.routing = [\"nearest\"]

[helpers]
nearest = \"(depot: u64) -> u64\"
";

#[test]
fn a_section_can_be_a_folder_whose_mod_file_only_exports() {
    let root = tempfile::tempdir().unwrap();
    let plan = format!("{PLAN}{FOLDER}\n[rules]\nnearest = \"Depot 0 means depot 1.\"\n");
    apply(root.path(), &plan);
    let src = root.path().join("app/src");
    for path in ["transit/mod.rs", "transit/returns/mod.rs"] {
        let source = fs::read_to_string(src.join(path)).unwrap();
        let code: Vec<_> = source
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with("//!"))
            .collect();
        assert!(
            code.iter()
                .all(|line| line.starts_with("mod ") || line.starts_with("pub(crate) use ")),
            "{source}"
        );
    }
    assert!(src.join("transit/returns/lost.rs").exists());
    assert!(!src.join("transit.rs").exists());
    let task = |name| passes(root.path(), &["task", name, "--plan", "plan.toml"], "");
    let send = task("send");
    assert!(send.contains("src/transit/outbound.rs |"), "{send}");
    assert!(
        send.contains("Edit target: transit::outbound::send."),
        "{send}"
    );
    assert!(
        send.contains("crate::transit::routing::nearest(depot: u64) -> u64"),
        "{send}"
    );
    let nearest = task("nearest");
    assert!(
        nearest.contains("src/transit/routing.rs | pub(super) fn nearest(depot: u64) -> u64"),
        "{nearest}"
    );
    assert!(nearest.contains("Depot 0 means depot 1."), "{nearest}");
    let app = root.path().join("app");
    edit(&app, "transit::routing::nearest", "{ depot.max(1) }");
    edit(
        &app,
        "transit::outbound::send",
        "{ let _ = (state, id, depot); None }",
    );
}

#[test]
fn the_crate_root_only_declares_modules() {
    let root = tempfile::tempdir().unwrap();
    apply(root.path(), PLAN);
    let source = fs::read_to_string(root.path().join("app/src/lib.rs")).unwrap();
    for line in source
        .lines()
        .filter(|line| !line.starts_with("//!") && !line.is_empty())
    {
        assert!(
            line.ends_with(';') || line.starts_with('#') && line.ends_with(']'),
            "{line}"
        );
    }
    for name in ["mod", "dispatch", "tables", "session"] {
        assert!(
            root.path()
                .join(format!("app/src/commands/{name}.rs"))
                .exists()
        );
    }
}

#[test]
fn a_finished_file_splits_into_a_folder_and_back() {
    let root = tempfile::tempdir().unwrap();
    let app = finished_transit(root.path());
    apply(root.path(), &format!("{PLAN}{FOLDER}"));
    let read = |name: &str| fs::read_to_string(app.join("src/transit").join(name)).unwrap();
    assert!(!app.join("src/transit.rs").exists());
    assert!(read("outbound.rs").contains("use crate::domain::Parcel;"));
    assert!(read("outbound.rs").contains("use crate::transit::routing::nearest;"));
    let lost = read("returns/lost.rs");
    assert!(lost.contains("fn first() -> u64") && lost.contains("// Lost parcels go back"));
    assert!(!lost.contains("Parcel;"), "{lost}");
    assert!(read("routing.rs").contains("pub(super) fn nearest(depot: u64) -> u64"));
    compiles(&app);

    let joined = "\n[sections]\ntransit.all = [\"send\", \"lose\", \"nearest\"]\n\n[helpers]\nnearest = \"(depot: u64) -> u64\"\n";
    apply(root.path(), &format!("{PLAN}{joined}"));
    let all = read("all.rs");
    assert!(all.find("fn send(").unwrap() < all.find("fn lose(").unwrap());
    assert!(!app.join("src/transit/routing.rs").exists());
    compiles(&app);
}

#[test]
fn splitting_asks_the_architect_to_place_code_two_files_need() {
    let root = tempfile::tempdir().unwrap();
    let app = finished_transit(root.path());
    let before = fs::read_to_string(app.join("src/transit.rs")).unwrap();
    let split = "\n[sections]\ntransit.outbound = [\"send\"]\ntransit.lost = [\"lose\"]\n";
    fs::write(root.path().join("plan.toml"), format!("{PLAN}{split}")).unwrap();
    let error = fails(root.path(), &["apply", "plan.toml", "--out", "app"], "");
    assert!(
        error.contains("nearest") && error.contains("[helpers]"),
        "{error}"
    );
    assert_eq!(
        fs::read_to_string(app.join("src/transit.rs")).unwrap(),
        before
    );
    assert!(!app.join("src/transit").exists());
}

#[test]
fn moving_a_shared_function_leaves_calls_to_similar_names_alone() {
    let root = tempfile::tempdir().unwrap();
    let plan = |sections: &str| {
        format!(
            "{PLAN}\n[sections]\ntransit.outbound = [\"send\", \"lose\"]\n{sections}\n[helpers]\nnearest = \"(depot: u64) -> u64\"\nnearest_open = \"(depot: u64) -> u64\"\n"
        )
    };
    apply(
        root.path(),
        &plan("transit.routing = [\"nearest\", \"nearest_open\"]\n"),
    );
    let transit = root.path().join("app/src/transit");
    fs::write(
        transit.join("routing.rs"),
        "pub(super) fn nearest(depot: u64) -> u64 {\n    depot.max(1)\n}\n\npub(super) fn nearest_open(depot: u64) -> u64 {\n    depot.max(2)\n}\n",
    )
    .unwrap();
    fs::write(
        transit.join("outbound.rs"),
        "use crate::transit::routing::nearest_open;

pub(crate) fn send(state: &mut crate::commands::Changes<'_>, id: u64, depot: u64) -> Option<()> {
    let depot = crate::transit::routing::nearest(depot);
    state.put_parcels(id, crate::domain::Parcel { depot });
    Some(())
}

pub(crate) fn lose(state: &mut crate::commands::Changes<'_>, id: u64) -> Option<()> {
    let depot = nearest_open(id);
    state.put_parcels(id, crate::domain::Parcel { depot });
    Some(())
}
",
    )
    .unwrap();
    apply(
        root.path(),
        &plan("transit.depots = [\"nearest\"]\ntransit.routing = [\"nearest_open\"]\n"),
    );
    let outbound = fs::read_to_string(transit.join("outbound.rs")).unwrap();
    assert!(
        outbound.contains("use crate::transit::routing::nearest_open;"),
        "{outbound}"
    );
    assert!(
        outbound.contains("crate::transit::depots::nearest(depot)"),
        "{outbound}"
    );
    compiles(&root.path().join("app"));
}

#[test]
fn a_shared_function_can_take_the_apps_own_records() {
    let root = tempfile::tempdir().unwrap();
    let plan = "\n[sections]\ntransit.outbound = [\"send\"]\ntransit.lost = [\"lose\"]\ntransit.routing = [\"redirect\"]\n\n[helpers]\nredirect = \"(parcel: &mut Parcel, others: Vec<crate::domain::Parcel>) -> Option<Parcel>\"\n";
    apply(root.path(), &format!("{PLAN}{plan}"));
    compiles(&root.path().join("app"));
    let task = passes(
        root.path(),
        &["task", "redirect", "--plan", "plan.toml"],
        "",
    );
    assert!(
        task.contains("(parcel: &mut crate::domain::Parcel, others: Vec<crate::domain::Parcel>) -> Option<crate::domain::Parcel>"),
        "{task}"
    );
}

#[test]
fn a_shared_function_that_can_refuse_warns_when_its_answer_is_ignored() {
    let root = tempfile::tempdir().unwrap();
    let plan = format!(
        "{PLAN}\n[sections]\ntransit = [\"send\", \"fee\", \"zone\"]\n[helpers]\nfee = \"(depot: u64) -> Option<u64>\"\nzone = \"(depot: u64) -> u64\"\n"
    );
    apply(root.path(), &plan);
    let source = fs::read_to_string(root.path().join("app/src/transit.rs")).unwrap();
    assert!(
        source.contains("#[must_use]\npub(super) fn fee("),
        "{source}"
    );
    assert_eq!(source.matches("#[must_use]").count(), 1, "{source}");
}
