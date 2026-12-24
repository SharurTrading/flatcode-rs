//! Exercise the preview's report of names that lack a business rule.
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

[guards]
send = { positive = "depot" }

[queries]
place = ["id"]
near = ["id"]

[views]
place = { table = "parcels", fields = ["depot"], missing = "-" }

[sections]
desk_rules = ["send", "near", "fee"]

[helpers]
fee = "(weight: u64) -> u64"

[scenarios]
sent = [["SEND 1 7", "OK"], ["PLACE 1", "7"]]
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

fn preview(root: &Path) -> String {
    text(&flatcode(
        root,
        &["apply", "plan.toml", "--out", "app", "--preview"],
    ))
}

fn project(plan: &str) -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("plan.toml"), plan).unwrap();
    root
}

#[test]
fn a_preview_names_commands_queries_without_views_and_helpers_without_rules() {
    let root = project(PLAN);
    let output = preview(root.path());
    assert!(
        output.contains(
            "No business rule yet: send, near, fee. Add one line for each under [rules]."
        ),
        "{output}"
    );
}

#[test]
fn a_preview_omits_names_that_have_a_rule() {
    let root = project(&format!(
        "{PLAN}\n[rules]\nsend = \"Move a parcel.\"\nfee = \"Charge for the weight.\"\n"
    ));
    let output = preview(root.path());
    assert!(
        output.contains("No business rule yet: near. Add one line for each under [rules]."),
        "{output}"
    );
}

#[test]
fn a_preview_prints_nothing_about_rules_when_all_names_have_one() {
    let root = project(&format!(
        "{PLAN}\n[rules]\nsend = \"Move a parcel.\"\nnear = \"Find a nearby parcel.\"\nfee = \"Charge for the weight.\"\n"
    ));
    let output = preview(root.path());
    assert!(!output.contains("No business rule yet"), "{output}");
    assert!(!output.contains("business rule"), "{output}");
}

#[test]
fn a_preview_orders_names_by_kind_then_by_name() {
    let plan = PLAN
        .replace(
            "send = [\"id\", \"depot\"]",
            "send = [\"id\", \"depot\"]\nzebra = [\"id\"]",
        )
        .replace("near = [\"id\"]", "near = [\"id\"]\napple = [\"id\"]")
        .replace(
            "fee = \"(weight: u64) -> u64\"",
            "fee = \"(weight: u64) -> u64\"\naaa = \"(weight: u64) -> u64\"",
        )
        .replace(
            "desk_rules = [\"send\", \"near\", \"fee\"]",
            "desk_rules = [\"send\", \"zebra\", \"near\", \"apple\", \"fee\", \"aaa\"]",
        );
    let root = project(&plan);
    let output = preview(root.path());
    assert!(
        output.contains(
            "No business rule yet: send, zebra, apple, near, aaa, fee. Add one line for each under [rules]."
        ),
        "{output}"
    );
}

#[test]
fn a_preview_without_tables_never_names_missing_rules() {
    let plan = format!(
        "components = [\"data.ceil_product_ratio@0.1.0\"]\n{}",
        PLAN.replace(
            "[tables]\nparcels = { record = \"Parcel\", keys = [\"id\"] }\n\n",
            "",
        )
        .replace("[guards]\nsend = { positive = \"depot\" }\n\n", "")
        .replace(
            "[views]\nplace = { table = \"parcels\", fields = [\"depot\"], missing = \"-\" }\n\n",
            "",
        )
        .replace(
            "[scenarios]\nsent = [[\"SEND 1 7\", \"OK\"], [\"PLACE 1\", \"7\"]]\n",
            "",
        )
    );
    let root = project(&plan);
    let output = preview(root.path());
    assert!(!output.contains("No business rule yet"), "{output}");
}
