use std::collections::BTreeSet;

use super::{Checks, Plan, Reason, Snapshot, plan};

const LEAF: &str = "leaf@1.0.0";
const LEFT: &str = "left@1.0.0";
const RIGHT: &str = "right@1.0.0";
const JOIN: &str = "join@1.0.0";
const CACHE: &str = "cache@1.0.0";
const CACHE_INPUT: &str = "cache_input@1.0.0";

fn snapshot(rows: &[(&str, &[&str])]) -> Snapshot {
    Snapshot {
        context: "execution-context".to_owned(),
        modules: rows
            .iter()
            .map(|(pin, requires)| {
                (
                    (*pin).to_owned(),
                    Checks {
                        digest: format!("{pin}-digest"),
                        requires: requires.iter().map(|input| (*input).to_owned()).collect(),
                        tests: vec![format!("{pin}-test")],
                        proofs: vec![format!("{pin}-proof")],
                        benchmarks: vec![format!("{pin}-benchmark")],
                    },
                )
            })
            .collect(),
    }
}

fn waves(plan: &Plan) -> Vec<Vec<(&str, &Reason)>> {
    plan.waves
        .iter()
        .map(|wave| {
            wave.iter()
                .map(|batch| (batch.pin.as_str(), &batch.reason))
                .collect()
        })
        .collect()
}

#[test]
fn initial_plan_follows_requirements_and_keeps_all_check_categories() -> Result<(), String> {
    let current = snapshot(&[(JOIN, &[LEAF]), (LEAF, &[]), (CACHE, &[])]);
    let result = plan(&current, None, &BTreeSet::new())?;

    assert_eq!(
        waves(&result),
        [
            vec![(CACHE, &Reason::New), (LEAF, &Reason::New)],
            vec![(JOIN, &Reason::New)]
        ]
    );
    for batch in result.waves.iter().flatten() {
        let checks = &current.modules[&batch.pin];
        assert_eq!(batch.tests, checks.tests);
        assert_eq!(batch.proofs, checks.proofs);
        assert_eq!(batch.benchmarks, checks.benchmarks);
    }
    assert_eq!(result.unchanged, Vec::<String>::new());
    assert_eq!(result.retired, Vec::<String>::new());
    Ok(())
}

#[test]
fn changed_leaf_schedules_shared_consumers_once_without_cached_dependency_cost()
-> Result<(), String> {
    let baseline = snapshot(&[
        (JOIN, &[RIGHT, LEFT]),
        (LEAF, &[]),
        (LEFT, &[LEAF, CACHE]),
        (RIGHT, &[LEAF]),
        (CACHE, &[CACHE_INPUT]),
        (CACHE_INPUT, &[]),
    ]);
    let current = {
        let mut current = baseline.clone();
        current
            .modules
            .get_mut(LEAF)
            .expect("leaf")
            .digest
            .push('!');
        current
    };
    let result = plan(&current, Some(&baseline), &BTreeSet::new())?;

    assert_eq!(
        waves(&result),
        [
            vec![(LEAF, &Reason::Changed)],
            vec![(LEFT, &Reason::Dependency), (RIGHT, &Reason::Dependency)],
            vec![(JOIN, &Reason::Dependency)],
        ]
    );
    assert_eq!(result.unchanged, [CACHE, CACHE_INPUT]);
    Ok(())
}

#[test]
fn any_check_or_requirement_change_invalidates_the_module_and_consumer() -> Result<(), String> {
    let baseline = snapshot(&[(LEAF, &[]), (JOIN, &[LEAF]), (CACHE, &[])]);
    let updates: [fn(&mut Checks); 5] = [
        |checks| checks.digest.push('!'),
        |checks| checks.tests.push("new-test".to_owned()),
        |checks| checks.proofs.push("new-proof".to_owned()),
        |checks| checks.benchmarks.push("new-benchmark".to_owned()),
        |checks| checks.requires.push(CACHE.to_owned()),
    ];
    for update in updates {
        let current = {
            let mut current = baseline.clone();
            update(current.modules.get_mut(LEAF).expect("leaf"));
            current
        };
        let result = plan(&current, Some(&baseline), &BTreeSet::new())?;
        assert_eq!(
            waves(&result),
            [
                vec![(LEAF, &Reason::Changed)],
                vec![(JOIN, &Reason::Dependency)]
            ]
        );
        let leaf_batch = &result.waves[0][0];
        let leaf_checks = &current.modules[LEAF];
        assert_eq!(leaf_batch.tests, leaf_checks.tests);
        assert_eq!(leaf_batch.proofs, leaf_checks.proofs);
        assert_eq!(leaf_batch.benchmarks, leaf_checks.benchmarks);
        assert_eq!(result.unchanged, [CACHE]);
    }
    Ok(())
}

#[test]
fn global_context_change_invalidates_every_existing_pin() -> Result<(), String> {
    let baseline = snapshot(&[(JOIN, &[LEAF]), (LEAF, &[]), (CACHE, &[])]);
    let current = Snapshot {
        context: "new-execution-context".to_owned(),
        modules: baseline.modules.clone(),
    };
    let result = plan(&current, Some(&baseline), &BTreeSet::new())?;

    assert_eq!(
        waves(&result),
        [
            vec![(CACHE, &Reason::Context), (LEAF, &Reason::Context)],
            vec![(JOIN, &Reason::Context)]
        ]
    );
    assert_eq!(result.unchanged, Vec::<String>::new());
    Ok(())
}

#[test]
fn requested_pin_refreshes_only_that_version_and_its_consumers() -> Result<(), String> {
    let next_leaf = "leaf@2.0.0";
    let current = snapshot(&[(JOIN, &[LEAF]), (LEAF, &[]), (next_leaf, &[])]);
    let requested = BTreeSet::from([LEAF.to_owned()]);
    let result = plan(&current, Some(&current), &requested)?;

    assert_eq!(
        waves(&result),
        [
            vec![(LEAF, &Reason::Requested)],
            vec![(JOIN, &Reason::Dependency)]
        ]
    );
    assert_eq!(result.unchanged, [next_leaf]);
    Ok(())
}

#[test]
fn version_replacement_retires_old_pin_and_refreshes_current_consumer() -> Result<(), String> {
    let next_leaf = "leaf@2.0.0";
    let baseline = snapshot(&[(JOIN, &[LEAF]), (LEAF, &[]), (CACHE, &[])]);
    let current = snapshot(&[(JOIN, &[next_leaf]), (next_leaf, &[]), (CACHE, &[])]);
    let result = plan(&current, Some(&baseline), &BTreeSet::new())?;

    assert_eq!(
        waves(&result),
        [
            vec![(next_leaf, &Reason::New)],
            vec![(JOIN, &Reason::Changed)]
        ]
    );
    assert_eq!(result.unchanged, [CACHE]);
    assert_eq!(result.retired, [LEAF]);
    Ok(())
}

#[test]
fn unchanged_inputs_have_no_scheduled_checks() -> Result<(), String> {
    let current = snapshot(&[(JOIN, &[LEAF]), (LEAF, &[])]);
    let result = plan(&current, Some(&current), &BTreeSet::new())?;

    assert_eq!(result.waves, Vec::<Vec<super::Batch>>::new());
    assert_eq!(result.unchanged, [JOIN, LEAF]);
    assert_eq!(result.retired, Vec::<String>::new());
    Ok(())
}

#[test]
fn unknown_requested_pin_is_rejected() {
    let current = snapshot(&[(LEAF, &[])]);
    let requested = BTreeSet::from(["leaf@2.0.0".to_owned()]);
    let error = plan(&current, Some(&current), &requested).unwrap_err();

    assert!(error.contains("Unknown requested module"));
    assert!(error.contains("leaf@2.0.0"));
}

#[test]
fn missing_requirement_in_unchanged_branch_is_rejected() {
    let current = snapshot(&[(JOIN, &[LEAF]), (CACHE, &[])]);
    let requested = BTreeSet::from([CACHE.to_owned()]);
    let error = plan(&current, Some(&current), &requested).unwrap_err();

    assert!(error.contains("Undefined"));
    assert!(error.contains(JOIN));
    assert!(error.contains(LEAF));
}

#[test]
fn cycle_in_unchanged_branch_is_rejected_even_without_requested_changes() {
    let current = snapshot(&[(LEFT, &[RIGHT]), (RIGHT, &[LEFT]), (CACHE, &[])]);
    let error = plan(&current, Some(&current), &BTreeSet::new()).unwrap_err();

    assert!(error.contains("Cycles"));
    assert!(error.contains(LEFT));
    assert!(error.contains(RIGHT));
}
