//! Check that generated scenario tests sit beside the modules they exercise and stay readable.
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
send = ["id", "depot"]
lose = ["id"]
move = ["id", "depot"]

[queries]
place = ["id"]

[views]
place = { table = "parcels", fields = ["depot"], missing = "-" }

[sections]
transit.outbound = ["send", "move"]
transit.returns.lost = ["lose"]

[scenarios]
sent_parcel_is_at_its_depot = [["SEND 1 4", "OK"], ["PLACE 1", "4"]]
lost_after_sending = [["SEND 1 4", "OK"], ["LOSE 1", "ERR"], ["PLACE 1", "4"]]
every_parcel_stays_put = [["SEND 1 4", "OK"], ["SEND 2 5", "OK"], ["PLACE 1", "4"], ["PLACE 2", "5"]]
unknown_parcel = [["PLACE 9", "-"]]
send_without_a_depot = [["send 1", "ERR"]]
"#;

fn flatcode(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .args(args)
        .current_dir(root)
        .output()
        .unwrap()
}

fn passes(root: &Path, args: &[&str]) -> String {
    let output = flatcode(root, args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn apply(root: &Path, plan: &str) -> String {
    fs::write(root.join("plan.toml"), plan).unwrap();
    passes(root, &["apply", "plan.toml", "--out", "app"])
}

fn finish(root: &Path) {
    let src = root.join("app/src/transit");
    let outbound = "pub(crate) fn send(state: &mut crate::commands::Changes<'_>, id: u64, depot: u64) -> Option<()> {
    state.put_parcels(id, crate::domain::Parcel { depot });
    Some(())
}

pub(crate) fn move_(state: &mut crate::commands::Changes<'_>, id: u64, depot: u64) -> Option<()> {
    state.get_parcels(id)?;
    send(state, id, depot)
}
";
    fs::write(src.join("outbound.rs"), outbound).unwrap();
    let lost = "pub(crate) fn lose(_: &mut crate::commands::Changes<'_>, _: u64) -> Option<()> {
    None
}
";
    fs::write(src.join("returns/lost.rs"), lost).unwrap();
    let format = Command::new("cargo")
        .args(["fmt", "--all"])
        .current_dir(root.join("app"))
        .status()
        .unwrap();
    assert!(format.success());
}

#[test]
fn scenarios_sit_in_a_test_file_for_the_module_they_exercise() {
    let root = tempfile::tempdir().unwrap();
    apply(root.path(), PLAN);
    let tests = root.path().join("app/tests/scenarios");
    let read = |name: &str| fs::read_to_string(tests.join(name)).unwrap();
    let outbound = read("transit/outbound.rs");
    assert!(
        outbound.contains("fn sent_parcel_is_at_its_depot()"),
        "{outbound}"
    );
    assert!(outbound.contains("fn send_without_a_depot()"), "{outbound}");
    assert!(!outbound.contains("lost_after_sending"), "{outbound}");
    assert!(read("transit/returns/lost.rs").contains("fn lost_after_sending()"));
    assert!(read("main.rs").contains("fn unknown_parcel()"));
    for folder in ["transit/mod.rs", "transit/returns/mod.rs"] {
        let source = read(folder);
        assert!(
            source.lines().all(|line| line.starts_with("mod ")),
            "{source}"
        );
    }
    assert!(!root.path().join("app/tests/flatcode_modules.rs").exists());
}

#[test]
fn a_scenario_reads_as_a_list_of_steps() {
    let root = tempfile::tempdir().unwrap();
    apply(root.path(), PLAN);
    let tests = root.path().join("app/tests/scenarios/transit");
    let long = fs::read_to_string(tests.join("outbound.rs")).unwrap();
    let steps = [
        r#"("SEND 1 4", "OK"),"#,
        r#"("SEND 2 5", "OK"),"#,
        r#"("PLACE 1", "4"),"#,
        r#"("PLACE 2", "5"),"#,
    ];
    let steps = steps.map(|step| format!("        {step}\n")).concat();
    assert!(long.contains(&steps), "{long}");
    let short = fs::read_to_string(tests.join("returns/lost.rs")).unwrap();
    let step = r#"crate::replay(&[("SEND 1 4", "OK"), ("LOSE 1", "ERR"), ("PLACE 1", "4")]);"#;
    assert!(short.contains(step), "{short}");
}

#[test]
fn verification_requires_every_scenario_and_names_the_failing_step() {
    let root = tempfile::tempdir().unwrap();
    apply(root.path(), PLAN);
    finish(root.path());
    let verify = ["verify", "plan.toml", "--out", "app"];
    let report = passes(root.path(), &verify);
    assert!(report.contains("lost_after_sending (console scenario) passed"));

    let lost = root.path().join("app/src/transit/returns/lost.rs");
    let source = fs::read_to_string(&lost).unwrap();
    fs::write(&lost, source.replace("None", "Some(())")).unwrap();
    let failed = flatcode(root.path(), &verify);
    assert!(!failed.status.success());
    let error = String::from_utf8_lossy(&failed.stderr) + String::from_utf8_lossy(&failed.stdout);
    assert!(error.contains("step 2: LOSE 1"), "{error}");

    fs::write(&lost, source).unwrap();
    fs::write(
        root.path()
            .join("app/tests/scenarios/transit/returns/lost.rs"),
        "",
    )
    .unwrap();
    let changed = flatcode(root.path(), &verify);
    assert!(String::from_utf8_lossy(&changed.stderr).contains("different from architect plan"));
}

#[test]
fn regrouping_moves_generated_tests_and_keeps_the_teams_own() {
    let root = tempfile::tempdir().unwrap();
    apply(root.path(), PLAN);
    finish(root.path());
    let app = root.path().join("app/tests");
    fs::write(app.join("smoke.rs"), "#[test]\nfn ours() {}\n").unwrap();
    apply(
        root.path(),
        &PLAN.replace("transit.returns.lost", "transit.lost"),
    );
    assert!(app.join("scenarios/transit/lost.rs").exists());
    assert!(!app.join("scenarios/transit/returns/lost.rs").exists());
    assert!(!app.join("scenarios/transit/returns/mod.rs").exists());
    assert!(app.join("smoke.rs").exists());
    passes(root.path(), &["verify", "plan.toml", "--out", "app"]);
}
