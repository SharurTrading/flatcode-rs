//! Critical path duration.

use std::collections::{BTreeMap, BTreeSet};

use self::dependency_layers::{PlanError, dependency_layers};
/// Failure to schedule the requested task durations.
#[derive(Debug, PartialEq, Eq)]
pub enum TimingError<K> {
    /// The task graph is invalid.
    Plan(PlanError<K>),
    /// A required task duration is absent.
    Missing(K),
    /// The finish time exceeds the tick range.
    Overflow(K),
}
/// Returns each earliest finish time, relative to tick zero.
///
/// # Errors
/// Graph errors take precedence. The first missing duration or overflow is
/// reported in dependency layer order, then by ascending task ID within a layer.
pub fn critical_path<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
    ticks: &BTreeMap<K, u64>,
) -> Result<BTreeMap<K, u64>, TimingError<K>> {
    let mut finish = BTreeMap::new();
    for task in dependency_layers(requires)
        .map_err(TimingError::Plan)?
        .into_iter()
        .flatten()
    {
        let start = requires
            .get(&task)
            .into_iter()
            .flatten()
            .filter_map(|id| finish.get(id))
            .copied()
            .max()
            .unwrap_or(0u64);
        let duration = ticks.get(&task).ok_or(TimingError::Missing(task))?;
        finish.insert(
            task,
            start
                .checked_add(*duration)
                .ok_or(TimingError::Overflow(task))?,
        );
    }
    Ok(finish)
}

pub mod dependency_layers {
    //! Parallel dependency layers.

    use std::collections::{BTreeMap, BTreeSet};

    use super::{
        missing_dependencies::missing_dependencies, reverse_dependencies::reverse_dependencies,
    };

    /// A graph cannot be executed as submitted.
    #[derive(Debug, PartialEq, Eq)]
    pub enum PlanError<K> {
        /// Undeclared inputs and their direct consumers.
        Missing(BTreeMap<K, BTreeSet<K>>),
        /// Tasks blocked by a cycle, including downstream dependents.
        Blocked(BTreeSet<K>),
    }

    /// Returns stable parallel waves, with prerequisites in earlier waves.
    ///
    /// # Errors
    /// Reports missing prerequisites first, then any tasks left blocked by cycles.
    pub fn dependency_layers<K: Ord + Copy>(
        requires: &BTreeMap<K, BTreeSet<K>>,
    ) -> Result<Vec<Vec<K>>, PlanError<K>> {
        let missing = missing_dependencies(requires);
        if !missing.is_empty() {
            return Err(PlanError::Missing(missing));
        }
        let dependents = reverse_dependencies(requires);
        let mut waiting: BTreeMap<_, _> = requires
            .iter()
            .map(|(&id, inputs)| (id, inputs.len()))
            .collect();
        let mut ready: BTreeSet<_> = waiting
            .iter()
            .filter_map(|(&id, &count)| (count == 0).then_some(id))
            .collect();
        let mut waves = Vec::new();
        while !ready.is_empty() {
            let wave: Vec<_> = std::mem::take(&mut ready).into_iter().collect();
            for id in &wave {
                waiting.remove(id);
                for consumer in dependents.get(id).into_iter().flatten() {
                    if let Some(count) = waiting.get_mut(consumer) {
                        *count = count.saturating_sub(1);
                        if *count == 0 {
                            ready.insert(*consumer);
                        }
                    }
                }
            }
            waves.push(wave);
        }
        if waiting.is_empty() {
            Ok(waves)
        } else {
            Err(PlanError::Blocked(waiting.into_keys().collect()))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn orders_nodes_in_dependency_layers() {
            let edges = BTreeMap::from([
                (1, BTreeSet::new()),
                (2, BTreeSet::from([1])),
                (3, BTreeSet::from([1])),
                (4, BTreeSet::from([2, 3])),
                (5, BTreeSet::new()),
            ]);

            assert_eq!(
                dependency_layers(&edges),
                Ok(vec![vec![1, 5], vec![2, 3], vec![4]])
            );
        }

        #[test]
        fn reports_blocked_nodes_and_missing_dependencies() {
            let edges = BTreeMap::from([
                (1, BTreeSet::new()),
                (2, BTreeSet::from([1])),
                (3, BTreeSet::from([1])),
                (4, BTreeSet::from([2, 3])),
                (5, BTreeSet::new()),
            ]);

            let mut changed = edges;
            changed.insert(2, BTreeSet::from([2]));
            assert_eq!(
                dependency_layers(&changed),
                Err(PlanError::Blocked(BTreeSet::from([2, 4])))
            );
            changed.remove(&3);
            assert!(matches!(
                dependency_layers(&changed),
                Err(PlanError::Missing(_))
            ));
        }
    }
}

pub mod missing_dependencies {
    //! Unresolved dependency diagnostics.

    use std::collections::{BTreeMap, BTreeSet};

    use super::reverse_dependencies::reverse_dependencies;
    /// Maps undeclared dependencies to all nodes directly requiring them.
    #[must_use]
    pub fn missing_dependencies<K: Ord + Copy>(
        requires: &BTreeMap<K, BTreeSet<K>>,
    ) -> BTreeMap<K, BTreeSet<K>> {
        let mut references = reverse_dependencies(requires);
        references.retain(|id, _| !requires.contains_key(id));
        references
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn complete_graph_has_no_missing_dependencies() {
            let edges = BTreeMap::from([
                (1, BTreeSet::new()),
                (2, BTreeSet::from([1])),
                (3, BTreeSet::from([1])),
                (4, BTreeSet::from([2, 3])),
                (5, BTreeSet::new()),
            ]);

            assert!(missing_dependencies(&edges).is_empty());
        }

        #[test]
        fn reports_consumers_of_missing_dependency() {
            let edges = BTreeMap::from([
                (1, BTreeSet::new()),
                (2, BTreeSet::from([1])),
                (3, BTreeSet::from([1])),
                (4, BTreeSet::from([2, 3])),
                (5, BTreeSet::new()),
            ]);

            let mut broken = edges;
            broken.remove(&1);
            assert_eq!(
                missing_dependencies(&broken),
                BTreeMap::from([(1, BTreeSet::from([2, 3]))])
            );
        }
    }
}

pub mod reverse_dependencies {
    //! Reverse dependency index.

    use std::collections::{BTreeMap, BTreeSet};

    /// Reverses every dependency and retains all mentioned nodes.
    #[must_use]
    pub fn reverse_dependencies<K: Ord + Copy>(
        requires: &BTreeMap<K, BTreeSet<K>>,
    ) -> BTreeMap<K, BTreeSet<K>> {
        let mut result = BTreeMap::<K, BTreeSet<K>>::new();
        for (&node, inputs) in requires {
            result.entry(node).or_default();
            for &input in inputs {
                result.entry(input).or_default().insert(node);
            }
        }
        result
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn reverses_edges_and_recovers_original_graph_when_reversed_again() {
            let edges = BTreeMap::from([
                (1, BTreeSet::new()),
                (2, BTreeSet::from([1])),
                (3, BTreeSet::from([1])),
                (4, BTreeSet::from([2, 3])),
                (5, BTreeSet::new()),
            ]);

            let reverse = reverse_dependencies(&edges);
            assert_eq!(reverse.get(&1), Some(&BTreeSet::from([2, 3])));
            assert_eq!(reverse_dependencies(&reverse), edges);
        }

        #[test]
        fn includes_dependency_without_its_own_graph_entry() {
            assert_eq!(
                reverse_dependencies(&BTreeMap::from([(1, BTreeSet::from([2]))])).get(&2),
                Some(&BTreeSet::from([1]))
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sums_longest_prerequisite_chain() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        let times = BTreeMap::from([(1, 2), (2, 8), (3, 9), (4, 3), (5, 0)]);
        assert_eq!(
            critical_path(&edges, &times)
                .expect("every task has a valid duration")
                .get(&4),
            Some(&14)
        );
    }

    #[test]
    fn reports_duration_overflow_and_missing_duration() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        let mut times = BTreeMap::from([(1, 2), (2, 8), (3, 9), (4, 3), (5, 0)]);
        times.insert(3, u64::MAX);
        assert_eq!(critical_path(&edges, &times), Err(TimingError::Overflow(3)));
        times.remove(&1);
        assert_eq!(critical_path(&edges, &times), Err(TimingError::Missing(1)));
    }

    #[test]
    fn reports_the_first_overflow_by_layer_then_task_id() {
        let requires = BTreeMap::from([
            (10, BTreeSet::new()),
            (20, BTreeSet::from([10])),
            (30, BTreeSet::from([10])),
            (40, BTreeSet::from([10])),
            (1, BTreeSet::from([20])),
        ]);
        let ticks = BTreeMap::from([(10, u64::MAX), (20, 0), (30, 1), (40, 1), (1, 1)]);
        assert_eq!(
            critical_path(&requires, &ticks),
            Err(TimingError::Overflow(30))
        );
    }

    #[test]
    fn invalid_graph_precedes_missing_durations_and_overflow() {
        let requires = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([3])),
        ]);
        let ticks = BTreeMap::from([(1, u64::MAX), (2, 1)]);
        assert_eq!(
            critical_path(&requires, &ticks),
            Err(TimingError::Plan(PlanError::Blocked(BTreeSet::from([3]))))
        );
    }
}
