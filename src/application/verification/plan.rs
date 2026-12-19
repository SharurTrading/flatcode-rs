use std::collections::{BTreeMap, BTreeSet};

use super::{Batch, Plan, Reason, Snapshot};
use crate::{dependency_layers::PlanError, rebuild_plan::rebuild_plan};

/// Plan required validation for changed inputs and their transitive consumers.
///
/// # Errors
/// Rejects undeclared requirements, cycles and unknown requested pins.
pub(crate) fn plan(
    current: &Snapshot,
    baseline: Option<&Snapshot>,
    requested: &BTreeSet<String>,
) -> Result<Plan, String> {
    let context_changed = baseline.is_some_and(|prior| prior.context != current.context);
    let roots: BTreeMap<_, _> = current
        .modules
        .iter()
        .filter_map(|(pin, checks)| {
            let reason = match baseline.and_then(|prior| prior.modules.get(pin)) {
                None => Reason::New,
                Some(prior) if prior != checks => Reason::Changed,
                Some(_) if context_changed => Reason::Context,
                Some(_) if requested.contains(pin) => Reason::Requested,
                Some(_) => return None,
            };
            Some((pin.as_str(), reason))
        })
        .collect();

    let graph = current
        .modules
        .iter()
        .map(|(pin, checks)| {
            (
                pin.as_str(),
                checks.requires.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    let layers = rebuild_plan(&graph, roots.keys().copied()).map_err(|error| match error {
        PlanError::Missing(inputs) => format!("Undefined validation inputs {inputs:?}"),
        PlanError::Blocked(tasks) => format!("Cycles block validation of {tasks:?}"),
    })?;
    if let Some(unknown) = requested
        .iter()
        .find(|pin| !current.modules.contains_key(*pin))
    {
        return Err(format!("Unknown requested module {unknown}"));
    }
    let affected: BTreeSet<_> = layers.iter().flatten().copied().collect();
    let unchanged = current
        .modules
        .keys()
        .filter(|pin| !affected.contains(pin.as_str()))
        .cloned()
        .collect();
    let retired = baseline
        .into_iter()
        .flat_map(|prior| prior.modules.keys())
        .filter(|pin| !current.modules.contains_key(*pin))
        .cloned()
        .collect();
    let waves = layers
        .into_iter()
        .map(|layer| {
            layer
                .into_iter()
                .map(|pin| {
                    let checks = &current.modules[pin];
                    Batch {
                        pin: pin.to_owned(),
                        reason: roots.get(pin).copied().unwrap_or(Reason::Dependency),
                        tests: checks.tests.clone(),
                        proofs: checks.proofs.clone(),
                        benchmarks: checks.benchmarks.clone(),
                    }
                })
                .collect()
        })
        .collect();
    Ok(Plan {
        waves,
        unchanged,
        retired,
    })
}
