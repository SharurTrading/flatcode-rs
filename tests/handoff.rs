//! Check the small-model views against real expanded blueprints, without running Cargo in them.
use std::{fs, path::Path, process::Command};

const PRINT_SHOP: &str = include_str!("../examples/blueprints/pressroom.toml");

fn query(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new(env!("CARGO_BIN_EXE_flatcode"))
        .current_dir(root)
        .env("PATH", "")
        .args(args)
        .output()
        .unwrap();
    if output.status.success() {
        Ok(String::from_utf8(output.stdout).unwrap())
    } else {
        assert_eq!(output.stdout, b"");
        Err(String::from_utf8(output.stderr).unwrap())
    }
}

#[test]
fn the_print_shop_assigns_its_shared_rule_once_and_keeps_pricing_separate() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    fs::write(root.join("blueprint.toml"), PRINT_SHOP).unwrap();
    assert_eq!(
        query(root, &["task"]).unwrap(),
        "module.costing\nmodule.main\npolicy.ready_to_print\n"
    );
    let rule = query(root, &["task", "ready_to_print"]).unwrap();
    assert!(rule.contains("src/policies/ready_to_print.rs | Approve only current jobs"));
    assert!(rule.contains("pub fn ready_to_print(record: &Job) -> bool"));
    assert!(rule.contains("copies: u64"));
    assert!(rule.contains("Used by: find_pickups press_runs"));
    assert!(!rule.contains("costing"));
    let pricing = query(root, &["task", "module.costing"]).unwrap();
    assert!(pricing.contains("src/costing.rs"));
    assert!(pricing.contains("[[9],[1]] -> [1,9]"));
    assert!(!pricing.contains("ready_to_print"));
    assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    assert_eq!(
        fs::read_to_string(root.join("blueprint.toml")).unwrap(),
        PRINT_SHOP
    );
}

#[test]
fn a_feature_exposes_its_actual_call_and_record_after_expansion() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let orders = include_str!("../examples/blueprints/orders.toml");
    fs::write(root.join("blueprint.toml"), orders).unwrap();
    let list = query(root, &["show"]).unwrap();
    for name in [
        "workflow.shipping_desk",
        "record.PurchaseOrder",
        "service.schedule_dispatch",
    ] {
        assert!(list.lines().any(|entry| entry == name));
    }
    let call = query(root, &["show", "shipping_desk"]).unwrap();
    assert!(call.contains("MemoryPurchaseOrderRepository { records }"));
    assert!(call.contains("purchasing::workflows::shipping_desk(&source)"));
    assert!(call.contains("result.schedule_dispatch Result"));
    assert!(!call.contains("result.orders_history"));
    let record = query(root, &["show", "PurchaseOrder"]).unwrap();
    assert!(record.contains("prerequisites: Vec<u64>"));
    let import = query(root, &["show", "pattern.partial_plan"]).unwrap();
    assert!(import.starts_with("use purchasing::patterns::partial_plan::partial_plan;"));
    let renamed = orders.replace("shipping_desk", "loading_bay");
    fs::write(root.join("blueprint.toml"), renamed).unwrap();
    assert!(query(root, &["show", "shipping_desk"]).is_err());
    assert!(
        query(root, &["show", "loading_bay"])
            .unwrap()
            .contains("::loading_bay(")
    );
}

#[test]
fn missing_intent_does_not_turn_into_an_invented_business_rule() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    fs::write(
        root.join("dispatch.toml"),
        include_str!("../examples/blueprints/dispatch.toml"),
    )
    .unwrap();
    let task = query(
        root,
        &["task", "ready_for_dispatch", "--plan", "dispatch.toml"],
    )
    .unwrap();
    assert!(task.contains("Ask the architect"));
    assert!(task.contains("WorkOrder"));
    let queue = query(
        root,
        &["show", "incoming_orders", "--plan", "dispatch.toml"],
    )
    .unwrap();
    assert!(queue.contains("BoundedQueue<WorkOrder>"));
    assert!(queue.contains("capacity 32"));
}

#[test]
fn a_module_and_policy_sharing_a_name_need_qualification() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    fs::write(
        root.join("blueprint.toml"),
        PRINT_SHOP.replace("ready_to_print", "costing"),
    )
    .unwrap();
    let error = query(root, &["task", "costing"]).unwrap_err();
    assert!(error.contains("module.costing") && error.contains("policy.costing"));
    assert!(
        query(root, &["task", "policy.costing"])
            .unwrap()
            .starts_with("src/policies/costing.rs")
    );
}

#[test]
fn invalid_plans_and_extra_arguments_never_emit_a_partial_answer() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    fs::write(
        root.join("blueprint.toml"),
        PRINT_SHOP.replace("title = \"text\"", "title = \"bool\""),
    )
    .unwrap();
    assert!(query(root, &["task"]).is_err());
    assert!(query(root, &["show", "Job"]).is_err());
    assert!(query(root, &["task", "main", "extra"]).is_err());
    assert!(query(root, &["show", "--plan"]).is_err());
}

#[test]
fn a_pattern_names_its_transitive_errors_in_the_generated_package() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    fs::write(
        root.join("blueprint.toml"),
        r#"project = "roster"
architecture = "onion"
components = ["data.task_windows@0.1.0"]
"#,
    )
    .unwrap();
    let detail = query(root, &["show", "task_windows"]).unwrap();
    assert!(detail.contains("roster::patterns::task_windows::task_windows"));
    assert!(detail.contains("roster::patterns::critical_path::TimingError"));
    assert!(!detail.contains("app_components::"));
}

#[test]
fn scheduled_totals_require_a_compatible_pair_of_exposed_outputs() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    for (valid, invalid) in [
        ("plan_production.press_runs", "plan_production.find_jobs"),
        (
            "review_quotes.current_quotes",
            "plan_production.current_quotes",
        ),
        ("review_quotes.current_quotes", "current_quotes"),
        ("[\"current_jobs\", \"find_jobs\"", "[\"find_jobs\""),
        ("[\"cents_per_pack\", \"accepted\"]", "[\"accepted\"]"),
        ("[\"cents_per_pack\", \"accepted\"]", "[\"cents_per_pack\"]"),
        ("quantity = \"copies\"", "quantity = \"title\""),
        ("quantity = \"copies\"", "quantity = \"revision\""),
        ("accepted = \"accepted\"", "accepted = \"agent\""),
        ("price_job", "../bad"),
    ] {
        let malformed = PRINT_SHOP.replace(valid, invalid);
        assert_ne!(malformed, PRINT_SHOP);
        fs::write(root.join("blueprint.toml"), malformed).unwrap();
        assert!(query(root, &["task"]).is_err(), "{invalid}");
        assert!(query(root, &["show"]).is_err(), "{invalid}");
    }
}

#[test]
fn the_worker_receives_one_calculation_and_the_integrator_gets_the_real_calls() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    fs::write(root.join("blueprint.toml"), PRINT_SHOP).unwrap();
    let calculation = query(root, &["task", "costing"]).unwrap();
    assert!(calculation.contains("pub fn price_job(copies: u64, cents_per_pack: u64) -> u64"));
    assert!(!calculation.contains("BTreeMap"));
    let workflow = query(root, &["show", "plan_production"]).unwrap();
    assert!(workflow.contains("result.costing(&review, costing::price_job)"));
    assert!(workflow.contains("result.find_jobs.page(query, page, size)"));
    assert!(workflow.contains("result.press_runs.as_ref()"));
    let quotes = query(root, &["show", "review_quotes"]).unwrap();
    assert!(quotes.contains("let (agreed, disputed) = &result.current_quotes;"));
}

const WAREHOUSE: &str = include_str!("../examples/blueprints/warehouse.toml");

#[test]
fn reservation_assignment_includes_its_peer_and_examples() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("blueprint.toml"), WAREHOUSE).unwrap();
    let task = query(root.path(), &["task", "module.remaining_stock"]).unwrap();
    assert!(task.contains("src/remaining_stock.rs"));
    assert!(task.contains("crate::can_reserve::can_reserve(&crate::domain::Reservation) -> bool"));
    assert!(task.contains("accepted:") && task.contains(" -> 5"));
    assert!(!task.contains("partial_shortage"));
    let call = query(root.path(), &["show", "module.can_reserve"]).unwrap();
    assert!(
        call.contains(
            "warehouse::can_reserve::can_reserve(&warehouse::domain::Reservation) -> bool"
        )
    );
}

#[test]
fn invalid_assignments_are_rejected_before_coding() {
    let root = tempfile::tempdir().unwrap();
    for (from, to, reason) in [
        ("available = 3, ", "", "exactly the fields"),
        ("available = 3", "available = true", "wrong type"),
        ("expected = false", "expected = 1", "wrong output"),
        ("module.can_reserve", "module.unknown", "unknown dependency"),
        ("module.can_reserve", "module.remaining_stock", "cycle"),
        (
            "[modules.can_reserve]",
            "[modules.can_reserve]\nuses = [\"module.remaining_stock\"]",
            "cycle",
        ),
        ("partial_shortage", "bad-name", "snake_case"),
        (
            "input = \"Reservation\"",
            "input = \"Missing\"",
            "unknown input",
        ),
    ] {
        fs::write(
            root.path().join("blueprint.toml"),
            WAREHOUSE.replacen(from, to, 1),
        )
        .unwrap();
        let error = query(root.path(), &["task"]).unwrap_err();
        assert!(error.contains(reason), "{from}: {error}");
    }
}

#[test]
fn lending_rules_compute_expected_amounts_and_reject_configuration_errors() {
    let root = tempfile::tempdir().unwrap();
    let plan = root.path().join("blueprint.toml");
    let design = include_str!("../examples/blueprints/lending.toml");
    fs::write(&plan, design).unwrap();
    assert!(
        !query(root.path(), &["task"])
            .unwrap()
            .contains("module.main")
    );
    assert!(
        query(root.path(), &["task", "desk"])
            .unwrap()
            .contains("Session::open")
    );
    let task = query(root.path(), &["task", "rent"]).unwrap();
    for amount in ["265", "240", "0", "25", "18446744073709551615"] {
        assert!(
            task.lines()
                .any(|line| line.ends_with(&format!(" -> {amount}")))
        );
    }
    for (old, new) in [
        ("console = \"desk\"", "console = \"unknown\""),
        ("quantity = \"days\"", "quantity = \"member\""),
        ("waive_if = \"member\"", "waive_if = \"days\""),
        ("fee = 25, ", ""),
        (
            "[modules.rent.examples.standard]",
            "[modules.rent.examples.standard]\nexpected = 240",
        ),
    ] {
        fs::write(&plan, design.replace(old, new)).unwrap();
        assert!(query(root.path(), &["task"]).is_err(), "{new}");
    }
}

#[test]
fn freight_handlers_have_distinct_read_and_write_interfaces() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("blueprint.toml");
    let plan = include_str!("../examples/blueprints/freight.toml");
    fs::write(&file, plan).unwrap();
    assert!(
        query(root.path(), &["task", "book"])
            .unwrap()
            .contains("state: &mut crate::office::Session")
    );
    assert!(
        query(root.path(), &["task", "order"])
            .unwrap()
            .contains("state: &crate::office::Session")
    );
    assert!(
        query(root.path(), &["task", "limit"])
            .unwrap()
            .contains("limit::limit")
    );
    fs::write(&file, plan.replacen("limit =", "fn =", 1)).unwrap();
    assert!(
        query(root.path(), &["task", "fn"])
            .unwrap()
            .contains("Edit target: fn_::fn_.")
    );
    for (from, to) in [
        ("order =", "ship ="),
        ("book =", "office ="),
        ("credit =", "commands ="),
        ("limit =", "Limit ="),
        ("\"depot\", \"sku\"", "\"sku\", \"sku\""),
        ("console = \"office\"", ""),
    ] {
        fs::write(&file, plan.replacen(from, to, 1)).unwrap();
        assert!(query(root.path(), &["task"]).is_err(), "{to}");
    }
}
