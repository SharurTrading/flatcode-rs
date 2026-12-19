use std::{collections::BTreeSet, io};

use super::snapshot::invalid;

const TIME: &str = "acceptance::worker_starts_only_eligible_jobs_at_and_after_the_due_boundary";
const FULL: &str =
    "acceptance::full_queue_preserves_pending_jobs_and_shutdown_drains_accepted_jobs_in_order";
const CLOSED: &str =
    "acceptance::failed_worker_closes_dispatch_and_shutdown_accounts_for_all_outstanding_jobs";
const CANCEL: &str =
    "acceptance::cancelled_queued_job_never_starts_and_duplicate_dispatch_cannot_start_twice";
const STATE: &str = "store::tests::start_and_result_require_the_current_dispatch";
const PROGRESS: &str =
    "service_checks::externally_advanced_progress_does_not_abort_the_worker_or_the_next_job";
const INTAKE: &str = "service_checks::commands_publish_before_reply_and_shutdown_closes_intake";
const PAUSED: &str =
    "acceptance::a_full_queue_keeps_controls_live_and_cancellation_survives_a_stale_snapshot";

fn cases(check: &str) -> io::Result<&'static [&'static str]> {
    Ok(match check {
        "early starts" | "no early starts" => &[TIME],
        "accepted order" | "full queue leaves work pending" | "saturation and ordering" => &[FULL],
        "closed queue returns a typed failure"
        | "worker failure visible"
        | "observe worker exit" => &[CLOSED],
        "capacity and close failure"
        | "account for outstanding jobs on shutdown"
        | "worker failure and shutdown" => &[FULL, CLOSED],
        "queued cancellation"
        | "duplicate dispatch"
        | "cancelled work cannot start"
        | "cancellation before start" => &[CANCEL],
        "duplicate dispatch and late updates rejected" | "legal and rejected state transitions" => {
            &[CANCEL, STATE]
        }
        "inclusive eligibility window" => {
            &["eligibility::tests::accepts_both_endpoints_and_rejects_outside_the_window"]
        }
        "same runner checks" => &[TIME, FULL, CLOSED, CANCEL, STATE],
        "correlate replies and outcomes by job ID" => &[INTAKE, PROGRESS],
        "reject late updates" => &[PROGRESS],
        "disabled action cannot fire" => {
            &["actions::tests::disabled_action_cannot_activate_with_enter"]
        }
        "keyboard activation" => &["actions::tests::focused_action_activates_with_enter"],
        "navigate and edit while worker is paused and queue full" => {
            &[PAUSED, "tests::headless_form_accepts_keyboard_input"]
        }
        "cancel through backend" | "ignore older snapshots" => &[PAUSED],
        "account for jobs on shutdown" => &[
            PAUSED,
            "acceptance::demo_uses_the_live_queue_and_resumes_only_accepted_work",
        ],
        "observe job completion in the desktop" => {
            &["acceptance::completion_and_progress_are_correlated_and_late_reports_are_rejected"]
        }
        _ => return Err(invalid(format!("unsupported required check: {check}"))),
    })
}

pub(super) struct Evidence {
    pub report: String,
    pub executed_tests: Vec<String>,
}

pub(super) fn evidence(checks: &BTreeSet<String>, tests: &str) -> io::Result<Evidence> {
    let mut passed: Vec<_> = tests
        .lines()
        .filter_map(|line| line.strip_prefix("test ")?.strip_suffix(" ... ok"))
        .collect();
    if passed.is_empty() || checks.is_empty() || tests.contains(" ... ignored") {
        return Err(invalid("missing required application tests"));
    }
    passed.sort_unstable();
    let mut records = Vec::new();
    for check in checks {
        if check.ends_with(".contract") {
            let required = super::library::contract_cases(check)?;
            for case in &required {
                if passed.binary_search(&case.as_str()).is_err() {
                    return Err(invalid(format!("unrun component check {case}")));
                }
            }
            records.push(format!("Passed {check} via {}", required.join(", ")));
            continue;
        }
        let names = cases(check)?;
        for name in names {
            if passed.binary_search(name).is_err() {
                return Err(invalid(format!("unrun check {check}: {name}")));
            }
        }
        records.push(format!("Passed {check} via {}", names.join(", ")));
    }
    Ok(Evidence {
        report: format!(
            "{}\n\nExecuted tests\n{}",
            records.join("\n"),
            passed.join("\n")
        ),
        executed_tests: passed.into_iter().map(str::to_owned).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passing_unit_tests_cannot_substitute_for_the_caller_example() {
        use std::fmt::Write;

        let check = "data.shared_slots@0.1.0.contract";
        let checks = BTreeSet::from([check.to_owned()]);
        let cases = super::super::library::contract_cases(check).unwrap();
        let mut log = String::new();
        for case in cases.iter().filter(|case| case.contains("::tests::")) {
            writeln!(log, "test {case} ... ok").unwrap();
        }
        assert!(evidence(&checks, &log).is_err());
        let example = cases.iter().find(|s| s.starts_with("src/")).unwrap();
        assert!(evidence(&checks, &format!("{log}test {example} ... ok\n")).is_ok());
    }

    #[test]
    fn every_named_queue_behavior_must_run_and_pass() {
        use std::fmt::Write;

        let check = "backend.bounded_queue@0.1.0.contract";
        let checks = BTreeSet::from([check.to_owned()]);
        let cases =
            super::super::library::contract_cases(check).expect("queue check is registered");
        assert!(cases.len() >= 5);
        let mut passed = String::new();
        for case in &cases {
            writeln!(passed, "test {case} ... ok").expect("writing to a string");
        }
        assert!(evidence(&checks, &passed).is_ok());
        for case in &cases {
            let line = format!("test {case} ... ok");
            for outcome in ["", "FAILED", "ignored"] {
                let incomplete = passed.replace(&line, &format!("test {case} ... {outcome}"));
                assert!(evidence(&checks, &incomplete).is_err(), "{case} {outcome}");
            }
        }
    }

    #[test]
    fn neither_an_unmapped_requirement_nor_a_partial_run_is_a_pass() {
        let output = format!("test {FULL} ... ok\n");
        assert!(evidence(&BTreeSet::from(["new guarantee".into()]), &output).is_err());
        assert!(
            evidence(
                &BTreeSet::from(["capacity and close failure".into()]),
                &output
            )
            .is_err()
        );
        assert!(evidence(&BTreeSet::from(["accepted order".into()]), &output).is_ok());
    }
}
