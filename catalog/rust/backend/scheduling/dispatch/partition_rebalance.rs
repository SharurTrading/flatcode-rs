//! Deterministic balanced partition reassignment preserving existing owners when possible.

use std::collections::{BTreeMap, BTreeSet};

/// Validation failure before planning a rebalance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RebalanceError {
    /// Multiple entries name the same available worker.
    DuplicateWorker,
    /// At least one partition exists but no workers are available.
    NoWorkers,
    /// The computed quotas could not account for every partition.
    QuotaExhausted,
}

/// Computes a balanced owner for each partition, minimizing changed assignments.
///
/// Workers are unique and ordered by their key. Each receives either floor or
/// ceiling of partitions/workers. Larger quotas go first to workers whose
/// previous assignment count exceeds the floor, minimizing ownership changes.
/// Remaining ties use worker-key order. Unknown or missing owners are reassigned.
///
/// # Errors
/// Rejects duplicate workers or an empty worker set for a nonempty partition list.
pub fn partition_rebalance<K: Ord + Clone>(
    current: &[Option<K>],
    workers: &[K],
) -> Result<Vec<K>, RebalanceError> {
    let worker_set: BTreeSet<_> = workers.iter().collect();
    if worker_set.len() != workers.len() {
        return Err(RebalanceError::DuplicateWorker);
    }
    if workers.is_empty() {
        return if current.is_empty() {
            Ok(Vec::new())
        } else {
            Err(RebalanceError::NoWorkers)
        };
    }
    let base = current
        .len()
        .checked_div(workers.len())
        .ok_or(RebalanceError::NoWorkers)?;
    let extras = current
        .len()
        .checked_rem(workers.len())
        .ok_or(RebalanceError::NoWorkers)?;
    let mut counts = BTreeMap::new();
    for worker in current
        .iter()
        .flatten()
        .filter(|worker| worker_set.contains(worker))
    {
        let count = counts.entry(worker).or_insert(0_usize);
        *count = count.saturating_add(1);
    }
    let mut ordered: Vec<_> = worker_set.iter().copied().collect();
    ordered.sort_by_key(|worker| {
        (
            counts.get(worker).is_none_or(|count| *count <= base),
            *worker,
        )
    });
    let mut quota: BTreeMap<_, _> = ordered
        .into_iter()
        .enumerate()
        .map(|(index, worker)| (worker, base.saturating_add(usize::from(index < extras))))
        .collect();
    let mut result: Vec<Option<&K>> = current
        .iter()
        .map(|owner| {
            let owner = owner.as_ref()?;
            let remaining = quota.get_mut(owner)?;
            if *remaining == 0 {
                return None;
            }
            *remaining = remaining.saturating_sub(1);
            Some(owner)
        })
        .collect();
    let mut unassigned = quota
        .into_iter()
        .flat_map(|(worker, count)| std::iter::repeat_n(worker, count));
    for owner in &mut result {
        if owner.is_none() {
            *owner = unassigned.next();
        }
    }
    result
        .into_iter()
        .map(|owner| owner.cloned().ok_or(RebalanceError::QuotaExhausted))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_and_duplicate_workers_and_accepts_empty_assignment() {
        assert_eq!(
            partition_rebalance(&[Some("a")], &[]),
            Err(RebalanceError::NoWorkers)
        );
        assert_eq!(
            partition_rebalance(&[None], &["a", "a"]),
            Err(RebalanceError::DuplicateWorker)
        );
        assert_eq!(partition_rebalance::<u8>(&[], &[]), Ok(Vec::new()));
    }

    #[test]
    fn preserves_assignments_while_balancing_and_reassigning_partitions() {
        let before = [Some("b"), Some("b"), Some("b"), Some("x"), Some("a")];
        let result = partition_rebalance(&before, &["a", "b"])
            .expect("two distinct workers can share five partitions");
        assert_eq!(result, ["b", "b", "b", "a", "a"]);
        let result = partition_rebalance(
            &[Some("a"), Some("a"), Some("a"), Some("a")],
            &["b", "a", "c"],
        )
        .expect("three distinct workers can share four partitions");
        assert_eq!(result, ["a", "a", "b", "c"]);
        assert_eq!(
            partition_rebalance(&[Some("b"), None], &["a", "b", "c"])
                .expect("workers are available for unassigned partition"),
            ["b", "a"]
        );
    }
}
