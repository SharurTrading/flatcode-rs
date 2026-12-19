//! Check selected modules and their dependencies together in one disposable project.
use std::collections::{BTreeMap, BTreeSet};

use crate::application::{
    catalog::Item,
    transactions::{Library, ProjectTools},
};

use super::{Plan, Snapshot};

/// Local results only. No registry approval or reuse decision is implied.
#[derive(Debug, Default)]
pub struct Execution {
    /// Test names matched against successful execution, by exact module pin.
    pub tests: BTreeMap<String, Vec<String>>,
    /// Validated reports in the verifier adapter's format, by pin.
    pub proofs: BTreeMap<String, String>,
    /// Checks requiring human review after automatic execution.
    pub pending_review: Vec<String>,
}

pub(crate) fn execute(
    plan: &Plan,
    current: &Snapshot,
    projects: &impl ProjectTools,
) -> Result<Execution, String> {
    let mut roots = plan.waves.iter().flatten().map(|batch| {
        Item::lookup(&batch.pin)
            .filter(|item| item.pin == batch.pin)
            .ok_or_else(|| format!("missing pinned input {}", batch.pin))
    });
    let Some(first) = roots.next().transpose()? else {
        return Ok(Execution::default());
    };
    let library = Library::from_items(first, roots.collect::<Result<_, _>>()?)
        .map_err(|error| error.to_string())?;
    let pins = library.pins().collect::<BTreeSet<_>>();
    for pin in &pins {
        let checks = current
            .modules
            .get(*pin)
            .ok_or_else(|| format!("missing validation inputs for {pin}"))?;
        if !checks.benchmarks.is_empty() {
            return Err(format!("benchmark execution unsupported for {pin}"));
        }
    }
    let results = projects
        .run_checks(library)
        .map_err(|error| error.to_string())?;
    check_results(&pins, current, &results)?;
    Ok(results)
}

fn check_results(
    pins: &BTreeSet<&str>,
    current: &Snapshot,
    results: &Execution,
) -> Result<(), String> {
    if results.tests.len() != pins.len()
        || results
            .proofs
            .keys()
            .any(|key| !pins.contains(key.as_str()))
    {
        return Err("validation scope differs from the selected modules".into());
    }
    for pin in pins {
        let expected = &current.modules[*pin];
        if expected.tests.is_empty() || results.tests.get(*pin) != Some(&expected.tests) {
            return Err(format!("incomplete test execution for {pin}"));
        }
        match (expected.proofs.as_slice(), results.proofs.get(*pin)) {
            ([], None) => {}
            ([_], Some(report)) if !report.is_empty() => {}
            _ => return Err(format!("incomplete or unexpected proof for {pin}")),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::verification::Checks;

    #[test]
    fn passing_tests_cannot_replace_a_required_proof_or_expand_its_scope() {
        let pin = "ranges@1";
        let pins = BTreeSet::from([pin]);
        let checks = Checks {
            digest: "original".into(),
            requires: Vec::new(),
            tests: vec!["empty range".into()],
            proofs: vec!["bounds".into()],
            benchmarks: Vec::new(),
        };
        let mut results = Execution {
            tests: BTreeMap::from([(pin.into(), checks.tests.clone())]),
            ..Execution::default()
        };
        let current = Snapshot {
            context: "local".into(),
            modules: BTreeMap::from([(pin.into(), checks)]),
        };
        assert!(check_results(&pins, &current, &results).is_err());
        results.proofs.insert(pin.into(), "verified report".into());
        assert_eq!(check_results(&pins, &current, &results), Ok(()));
        results
            .proofs
            .insert("other@1".into(), "unrequested report".into());
        assert!(check_results(&pins, &current, &results).is_err());
    }
}
