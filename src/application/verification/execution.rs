//! Check selected modules and their dependencies together in one disposable project.
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
};

use crate::application::{
    catalog::Item,
    transactions::{Library, ProjectTools},
};

use super::{Plan, Snapshot};

/// Control local evidence reuse for this development run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckMode {
    /// Always execute the selected checks.
    Fresh,
    /// Consult a prior run for the same isolated build.
    Reuse,
}

/// A single locked selection. Only a finished session may retain its result.
pub trait CheckSession {
    /// Failure observing, executing or persisting a local run.
    type Failure: Error;

    /// Look up a complete local result against live inputs.
    ///
    /// # Errors
    /// Returns an error if current inputs cannot be established.
    fn previous(&mut self) -> Result<Option<Execution>, Self::Failure>;

    /// Execute the unfiltered suite in isolation.
    ///
    /// # Errors
    /// Propagates failures of required checks.
    fn run(&mut self) -> Result<Execution, Self::Failure>;

    /// Retain only the session's own result after the caller checks coverage.
    ///
    /// # Errors
    /// Rejects changed inputs and storage failures.
    fn finish(self) -> Result<(), Self::Failure>;
}

/// Local results only. Reuse never grants registry approval.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Execution {
    /// True only when this invocation avoided execution.
    #[serde(skip)]
    pub reused: bool,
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
    mode: CheckMode,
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
    let pending = library
        .composition()
        .pending_review
        .into_iter()
        .collect::<Vec<_>>();
    let complete = |results: &Execution| {
        check_results(&pins, current, results)?;
        if results.pending_review != pending {
            return Err("visual review obligations differ from the selected modules".to_owned());
        }
        Ok(())
    };
    let mut session = projects
        .begin_checks(library, mode)
        .map_err(|error| error.to_string())?;
    if mode == CheckMode::Reuse
        && let Some(mut previous) = session.previous().map_err(|error| error.to_string())?
        && complete(&previous).is_ok()
    {
        session.finish().map_err(|error| error.to_string())?;
        previous.reused = true;
        return Ok(previous);
    }
    let results = session.run().map_err(|error| error.to_string())?;
    complete(&results)?;
    session.finish().map_err(|error| error.to_string())?;
    Ok(results)
}

pub(crate) fn check_results(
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
        let expected = current
            .modules
            .get(*pin)
            .ok_or_else(|| format!("missing validation inputs for {pin}"))?;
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
