//! Exercise the architect's rules, scenario gaps and blueprint changes through the command line.
use std::{
    fs,
    path::Path,
    process::{Command, Output},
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
# Architect note kept by later changes.
send = ["id", "depot"]

[rules]
send = "Move a parcel to a different depot."

[guards]
send = { positive = "depot" }

[queries]
place = ["id"]

[views]
place = { table = "parcels", fields = ["depot"], missing = "-" }

[scenarios]
sent = [["SEND 1 7", "OK"], ["SEND 1 0", "ERR"], ["PLACE 1", "7"]]
"#;

fn flatcode(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .args(args)
        .current_dir(root)
        .output()
        .unwrap()
}

fn text(output: &Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn project(change: &str) -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("plan.toml"), PLAN).unwrap();
    fs::write(root.path().join("change.toml"), change).unwrap();
    root
}

#[test]
fn an_assignment_states_the_rule_the_architect_wrote() {
    let root = project("");
    let task = text(&flatcode(
        root.path(),
        &["task", "send", "--plan", "plan.toml"],
    ));
    assert!(
        task.contains("Rule: Move a parcel to a different depot."),
        "{task}"
    );
    for rule in [
        "ship = \"Unknown command.\"",
        "send = \"\"",
        "send = \"a\\nb\"",
    ] {
        fs::write(
            root.path().join("plan.toml"),
            PLAN.replace("send = \"Move a parcel to a different depot.\"", rule),
        )
        .unwrap();
        let rejected = flatcode(root.path(), &["task", "--plan", "plan.toml"]);
        assert!(!rejected.status.success(), "{rule}");
        assert!(String::from_utf8_lossy(&rejected.stderr).contains("rules."));
    }
}

#[test]
fn a_preview_names_commands_without_an_accepted_or_refused_example() {
    let root = project("");
    let preview = |root: &Path| {
        text(&flatcode(
            root,
            &["apply", "plan.toml", "--out", "app", "--preview"],
        ))
    };
    // The dispatcher rejects a zero depot, so that reply says nothing about the handler.
    assert!(preview(root.path()).contains("Never refused by its rule: send."));
    fs::write(
        root.path().join("plan.toml"),
        PLAN.replace("[\"PLACE 1\"", "[\"SEND 1 7\", \"ERR\"], [\"PLACE 1\""),
    )
    .unwrap();
    assert!(!preview(root.path()).contains("Scenario gaps"));
}

#[test]
fn a_change_adds_to_the_plan_and_reports_what_it_replaces() {
    let root = project(
        r#"[records.Parcel]
weight = "u64"
[commands]
# Architect note for the new command.
hold = ["id"]
[guards]
send = { distinct = ["id", "depot"] }
[rules]
send = "Move a parcel that is not on hold."
[scenarios]
held = [["HOLD 1", "ERR"]]
[defaults.Parcel]
depot = 0
weight = 0
"#,
    );
    let output = flatcode(root.path(), &["merge", "plan.toml", "change.toml"]);
    let combined = text(&output);
    assert_eq!(
        String::from_utf8_lossy(&output.stderr).trim(),
        "Replaced: rules.send"
    );
    for kept in [
        "# Architect note kept by later changes.\nsend = [\"id\", \"depot\"]",
        "# Architect note for the new command.\nhold = [\"id\"]",
        "depot = \"u64\"\nweight = \"u64\"",
        "sent = [[\"SEND 1 7\", \"OK\"]",
    ] {
        assert!(combined.contains(kept), "missing {kept}\n{combined}");
    }
    fs::write(root.path().join("next.toml"), combined).unwrap();
    let task = text(&flatcode(
        root.path(),
        &["task", "send", "--plan", "next.toml"],
    ));
    assert!(
        task.contains("Already checked: depot > 0. id != depot."),
        "{task}"
    );
    assert!(task.contains("weight: u64"));
    assert_eq!(
        fs::read_to_string(root.path().join("plan.toml")).unwrap(),
        PLAN
    );
}

#[test]
fn a_section_written_inline_does_not_erase_the_original() {
    let root = project("commands = { hold = [\"id\"] }\n");
    let combined = text(&flatcode(
        root.path(),
        &["merge", "plan.toml", "change.toml"],
    ));
    assert!(combined.contains("send = [\"id\", \"depot\"]"));
    assert!(combined.contains("hold = [\"id\"]"));
}

#[test]
fn a_repeated_or_invalid_change_is_reported() {
    let root = project(PLAN);
    let same = flatcode(root.path(), &["merge", "plan.toml", "change.toml"]);
    assert_eq!(text(&same), PLAN);
    assert_eq!(String::from_utf8_lossy(&same.stderr), "");
    fs::write(root.path().join("change.toml"), "[commands\n").unwrap();
    let invalid = flatcode(root.path(), &["merge", "plan.toml", "change.toml"]);
    assert!(!invalid.status.success());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("change.toml"));
}

#[test]
fn a_key_argument_cannot_be_confused_with_the_row_it_loads() {
    let root = project("");
    let task = |plan: &str| {
        fs::write(root.path().join("plan.toml"), plan).unwrap();
        text(&flatcode(
            root.path(),
            &["task", "send", "--plan", "plan.toml"],
        ))
    };
    let shared = PLAN
        .replace("keys = [\"id\"]", "keys = [\"parcel\"]")
        .replace("[\"id\", \"depot\"]", "[\"parcel\", \"depot\"]")
        .replace("place = [\"id\"]", "place = [\"parcel\"]")
        .replace("{ positive = \"depot\" }", "{ unused = \"parcels\" }");
    let named = task(&shared);
    assert!(named.contains("parcel_id: u64, depot: u64"), "{named}");
    assert!(
        named.contains("state.get_parcels(parcel_id: u64)"),
        "{named}"
    );
    assert!(named.contains("parcels(parcel_id) is absent"), "{named}");
    // Names that already read as an ID stay unchanged.
    assert!(task(PLAN).contains("id: u64, depot: u64"));
    assert!(!task(PLAN).contains("id_id"));
    let taken = shared.replace("\"depot\"]\n\n[rules]", "\"parcel_id\"]\n\n[rules]");
    assert!(task(&taken).contains("parcel: u64, parcel_id: u64"));
}

#[test]
fn a_selected_component_reaches_the_coder_and_its_absence_is_reported() {
    let root = project("");
    let app = root.path().join("app");
    fs::write(
        root.path().join("plan.toml"),
        format!("components = [\"data.ceil_product_ratio@0.1.0\"]\n{PLAN}"),
    )
    .unwrap();
    let run = |args: &[&str]| text(&flatcode(root.path(), args));
    let task = run(&["task", "send", "--plan", "plan.toml"]);
    assert!(
        task.contains("crate::patterns::ceil_product_ratio::ceil_product_ratio"),
        "{task}"
    );
    assert!(task.contains("divisor: std::num::NonZeroU64) -> Option<u64>"));
    run(&["apply", "plan.toml", "--out", "app"]);
    let handler = |body: &str| {
        fs::write(
            app.join("src/send.rs"),
            format!(
                "pub(crate) fn send(state: &mut crate::commands::Changes<'_>, id: u64, depot: u64) -> Option<()> {{\n{body}    state.put_parcels(id, crate::domain::Parcel {{ depot }});\n    Some(())\n}}\n"
            ),
        )
        .unwrap();
        run(&["verify", "plan.toml", "--out", "app"])
    };
    let unused = "Chosen components the application never mentions: ceil_product_ratio.";
    let report = handler("");
    assert!(report.contains(unused), "{report}");
    let called = handler(
        "    let depot = crate::patterns::ceil_product_ratio::ceil_product_ratio(\n        depot,\n        1,\n        std::num::NonZeroU64::MIN,\n    )?;\n",
    );
    assert!(!called.contains("never mentions"), "{called}");
}

#[test]
fn an_incomplete_default_explains_when_to_omit_it() {
    let root = project("");
    fs::write(
        root.path().join("plan.toml"),
        format!(
            "{PLAN}\n[records.Van]\nseats = \"u64\"\ndepot = \"u64\"\n[defaults.Van]\nseats = 0\n"
        ),
    )
    .unwrap();
    let output = flatcode(
        root.path(),
        &["apply", "plan.toml", "--out", "app", "--preview"],
    );
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        error.contains("omit the section unless a missing Van should read as these values"),
        "{error}"
    );
}

#[test]
fn a_change_can_remove_entries() {
    let root = project(
        "remove = [\"scenarios.sent\", \"guards.send\"]\n\n[scenarios]\nlost = [[\"PLACE 2\", \"-\"]]\n",
    );
    let output = flatcode(root.path(), &["merge", "plan.toml", "change.toml"]);
    let merged = text(&output);
    assert!(
        !merged.contains("sent =") && !merged.contains("remove"),
        "{merged}"
    );
    assert!(!merged.contains("positive"), "{merged}");
    assert!(merged.contains("lost = ") && merged.contains("# Architect note"));
    let notes = String::from_utf8(output.stderr).unwrap();
    assert!(
        notes.contains("Removed: scenarios.sent, guards.send"),
        "{notes}"
    );
}

#[test]
fn removing_an_unknown_entry_is_an_error() {
    for (entry, reason) in [
        ("\"scenarios.nothing\"", "scenarios.nothing"),
        ("\"nothing.sent\"", "nothing.sent"),
        ("\"project.name\"", "project.name"),
        ("7", "remove"),
    ] {
        let root = project(&format!("remove = [{entry}]\n"));
        let output = flatcode(root.path(), &["merge", "plan.toml", "change.toml"]);
        assert!(!output.status.success(), "{entry}");
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains(reason), "{error}");
    }
}
